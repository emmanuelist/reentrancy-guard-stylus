#![no_std]
extern crate alloc;
use alloc::vec;
use alloc::vec::Vec;
use stylus_sdk::{
    alloy_primitives::{Address, U256},
    storage::{StorageAddress, StorageU256, StorageMap},
    stylus_proc::{entrypoint, public, storage},
    ArbResult,
};
use stylus_sdk::prelude::{HostAccess, StorageType, MessageAccess, MemoryAccess, CalldataAccess, StorageAccess};

// Import our reentrancy guard
mod reentrancy;
use reentrancy::ReentrancyGuard;

/// Example contract demonstrating ReentrancyGuard usage
/// This is a simplified bank contract that holds user balances
#[storage]
#[entrypoint]
pub struct BankContract {
    /// Reentrancy protection
    guard: ReentrancyGuard,
    
    /// User balances
    balances: StorageMap<Address, StorageU256>,
    
    /// Total contract balance
    total_balance: StorageU256,
    
    /// Owner of the contract
    owner: StorageAddress,
    
    /// Contract pause state (inspired by OZ Pausable)
    paused: StorageU256, // 0 = not paused, 1 = paused
}

impl BankContract {
    /// Initialize the contract
    pub fn init(&mut self) -> ArbResult {
        self.guard.initialize();
    self.owner.set(self.vm().msg_sender());
        self.paused.set(U256::ZERO);
        self.total_balance.set(U256::ZERO);
        Ok(vec![])
    }

    /// Modifier-like function to check if contract is not paused
    fn when_not_paused(&self) -> ArbResult {
        if self.paused.get() != U256::ZERO {
            return Err(b"Contract is paused".to_vec().into());
        }
        Ok(vec![])
    }

    /// Only owner modifier
    fn only_owner(&self) -> ArbResult {
    if self.vm().msg_sender() != self.owner.get() {
            return Err(b"Not the owner".to_vec().into());
        }
        Ok(vec![])
    }
}

#[public]
impl BankContract {
    /// Deposit ETH into the contract (protected by reentrancy guard)
    #[payable]
    pub fn deposit(&mut self) -> ArbResult {
        self.when_not_paused()?;
        
        // Use the non_reentrant macro to protect this function
        non_reentrant!(self.guard, {
            let sender = self.vm().msg_sender();
            let amount = self.vm().msg_value();
            // Update user balance
            let current_balance = self.balances.get(sender);
            self.balances.insert(sender, current_balance + amount);
            // Update total balance
            let total = self.total_balance.get();
            self.total_balance.set(total + amount);
            Ok(vec![])
        })
    }

    /// Withdraw all user's balance (VULNERABLE VERSION - without reentrancy protection)
    /// This demonstrates what happens without protection
    pub fn withdraw_vulnerable(&mut self) -> ArbResult {
        self.when_not_paused()?;
        
    let sender = self.vm().msg_sender();
    let balance = self.balances.get(sender);
        
        if balance == U256::ZERO {
            return Err(b"No balance to withdraw".to_vec().into());
        }

        // VULNERABILITY: External call before state update
        // A malicious contract can re-enter during this call
    // TODO: Update to new Call API for sending value. The following is deprecated:
    // Call::new()
    //     .value(balance)
    //     .call(sender, &[]);

        // State update after external call - this can be exploited!
    self.balances.insert(sender, U256::ZERO);
        let total = self.total_balance.get();
        self.total_balance.set(total - balance);

    Ok(vec![])
    }

    /// Withdraw all user's balance (PROTECTED VERSION - with reentrancy guard)
    pub fn withdraw_safe(&mut self) -> ArbResult {
        self.when_not_paused()?;
        
        non_reentrant!(self.guard, {
            let sender = self.vm().msg_sender();
            let balance = self.balances.get(sender);
            if balance == U256::ZERO {
                return Err(b"No balance to withdraw".to_vec().into());
            }
            // Update state BEFORE external call (CEI pattern)
            self.balances.insert(sender, U256::ZERO);
            let total = self.total_balance.get();
            self.total_balance.set(total - balance);
            // TODO: Update to new Call API for sending value. The following is deprecated:
            // Call::new()
            //     .value(balance)
            //     .call(sender, &[]);
            Ok(vec![])
        })
    }

    /// Partial withdrawal with reentrancy protection
    pub fn withdraw_amount(&mut self, amount: U256) -> ArbResult {
        self.when_not_paused()?;
        
        non_reentrant!(self.guard, {
            let sender = self.vm().msg_sender();
            let balance = self.balances.get(sender);
            if balance < amount {
                return Err(b"Insufficient balance".to_vec().into());
            }
            // Update state first (CEI pattern)
            self.balances.insert(sender, balance - amount);
            let total = self.total_balance.get();
            self.total_balance.set(total - amount);
            // TODO: Update to new Call API for sending value. The following is deprecated:
            // Call::new()
            //     .value(amount)
            //     .call(sender, &[]);
            Ok(vec![])
        })
    }

    /// Emergency pause function (only owner)
    pub fn pause(&mut self) -> ArbResult {
        self.only_owner()?;
        self.paused.set(U256::from(1));
        Ok(vec![])
    }

    /// Unpause function (only owner)
    pub fn unpause(&mut self) -> ArbResult {
        self.only_owner()?;
        self.paused.set(U256::ZERO);
        Ok(vec![])
    }

    /// Get user balance
    pub fn get_balance(&self, user: Address) -> U256 {
        self.balances.get(user)
    }

    /// Get total contract balance
    pub fn get_total_balance(&self) -> U256 {
        self.total_balance.get()
    }

    /// Check if contract is paused
    pub fn is_paused(&self) -> bool {
        self.paused.get() != U256::ZERO
    }

    /// Get reentrancy status (for debugging)
    pub fn get_reentrancy_status(&self) -> U256 {
        self.guard.get_status()
    }

    /// Get contract owner
    pub fn get_owner(&self) -> Address {
        self.owner.get()
    }
}