//! Startup recovery discovery across backups and autosave snapshots.
//!
//! This module only discovers and validates recovery candidates.
//! Applying a candidate to an active document remains an explicit operation.

mod candidate;
mod coordinator;
mod error;
mod report;

pub use candidate::{StartupRecoveryCandidate, StartupRecoverySource};
pub use coordinator::{StartupRecoveryCoordinator, StartupRecoveryOptions};
pub use error::StartupRecoveryError;
pub use report::{RejectedStartupRecovery, StartupRecoveryReport, StartupRecoverySourceError};
