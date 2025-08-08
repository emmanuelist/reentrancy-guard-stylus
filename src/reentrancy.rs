// ...existing code...
use stylus_sdk::{
    alloy_primitives::U256,
    storage::{StorageU256},
    stylus_proc::{storage},
    ArbResult,
};
use alloc::vec;
use alloc::vec::Vec;
use stylus_sdk::prelude::{HostAccess, StorageType};

// Storage constants for reentrancy status
const NOT_ENTERED: U256 = U256::from_limbs([1, 0, 0, 0]);
const ENTERED: U256 = U256::from_limbs([2, 0, 0, 0]);

/// ReentrancyGuard provides protection against reentrant calls
/// Similar to OpenZeppelin's ReentrancyGuard but adapted for Stylus
#[storage]
pub struct ReentrancyGuard {
    /// Current reentrancy status
    /// 1 = NOT_ENTERED, 2 = ENTERED
    status: StorageU256,
}

impl ReentrancyGuard {
    /// Initialize the ReentrancyGuard
    pub fn initialize(&mut self) {
        self.status.set(NOT_ENTERED);
    }

    /// Enter the protected section
    /// Returns error if already entered (reentrant call detected)
    pub fn enter(&mut self) -> ArbResult {
        if self.status.get() == ENTERED {
            return Err(b"ReentrancyGuard: reentrant call".to_vec().into());
        }
        // Set status to entered before the external call
        self.status.set(ENTERED);
        Ok(vec![])
    }

    /// Exit the protected section
    pub fn exit(&mut self) {
        // Reset status to not entered after the external call
        self.status.set(NOT_ENTERED);
    }

    /// Get current status for debugging
    pub fn get_status(&self) -> U256 {
        self.status.get()
    }
}

/// Macro to easily apply reentrancy protection to functions
/// Usage: non_reentrant!(guard, { your_protected_code })
#[macro_export]
macro_rules! non_reentrant {
    ($guard:expr, $code:block) => {{
        $guard.enter()?;
        let result = (|| -> stylus_sdk::ArbResult {
            $code
        })();
        $guard.exit();
        result
    }};
}

// #[cfg(test)]
// mod tests {
//     use super::*;
//     use stylus_sdk::storage::StorageU256;
//     #[test]
//     fn test_reentrancy_guard_initialization() {
//         let mut guard = ReentrancyGuard {
//             status: StorageU256::new(),
//             __stylus_host: Default::default(),
//         };
//         guard.initialize();
//         assert!(guard.not_entered());
//         assert_eq!(guard.get_status(), NOT_ENTERED);
//     }
//     #[test]
//     fn test_enter_and_exit() {
//         let mut guard = ReentrancyGuard {
//             status: StorageU256::new(),
//             __stylus_host: Default::default(),
//         };
//         guard.initialize();
//         assert!(guard.enter().is_ok());
//         assert_eq!(guard.get_status(), ENTERED);
//         assert!(!guard.not_entered());
//         assert!(guard.enter().is_err());
//         guard.exit();
//         assert!(guard.not_entered());
//         assert_eq!(guard.get_status(), NOT_ENTERED);
//     }
// }