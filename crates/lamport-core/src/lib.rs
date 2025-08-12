//! # Lamport Core
//! 
//! Implementation of Lamport's logical clocks and distributed algorithms
//! from the seminal paper "Time, Clocks, and the Ordering of Events in a Distributed System"
//! 
//! This crate provides:
//! - Logical clocks and happens-before relation
//! - Total ordering of events
//! - Distributed mutual exclusion algorithm
//! - Physical clock synchronization
//! - State machines for distributed synchronization

pub mod events;
pub mod logical_clocks;
pub mod physical_clocks;
pub mod mutual_exclusion;
pub mod ordering;
pub mod state_machine;
pub mod network;

// Re-export main types
pub use events::{Event, EventType, Message};
pub use logical_clocks::{LogicalClock, LogicalClockSystem};
pub use physical_clocks::{PhysicalClock, PhysicalClockSystem, ClockSynchronizationTheorem};
pub use mutual_exclusion::{DistributedMutualExclusion, RequestMessage, MutexMessageType};
pub use ordering::TotalOrdering;
pub use state_machine::StateMachine;
pub use network::{NetworkTopology, MessageTransmission, CompletePhysicalClockSystem};

/// Common type definitions
pub type ProcessId = u64;
pub type LogicalTime = u64;
pub type PhysicalTime = f64;
