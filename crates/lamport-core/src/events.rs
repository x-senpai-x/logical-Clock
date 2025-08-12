use crate::{ProcessId, LogicalTime, PhysicalTime};
use serde::{Deserialize, Serialize};

/// Represents an event in the distributed system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub id: u64,
    pub process_id: ProcessId,
    pub logical_timestamp: LogicalTime,
    pub physical_timestamp: Option<PhysicalTime>,
    pub event_type: EventType,
    pub description: String,
}

/// Different types of events that can occur in the system
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EventType {
    /// Internal event within a process
    Internal,
    /// Event of sending a message
    MessageSend { message_id: u64, to: ProcessId },
    /// Event of receiving a message
    MessageReceive { message_id: u64, from: ProcessId },
}

/// Represents a message sent between processes
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: u64,
    pub from: ProcessId,
    pub to: ProcessId,
    pub timestamp: LogicalTime,  // Tm = Ci(a) where a is the sending event
    pub physical_send_time: Option<PhysicalTime>,
    pub content: String,
}

impl Event {
    pub fn new_internal(id: u64, process_id: ProcessId, logical_timestamp: LogicalTime, description: String) -> Self {
        Self {
            id,
            process_id,
            logical_timestamp,
            physical_timestamp: None,
            event_type: EventType::Internal,
            description,
        }
    }

    pub fn new_message_send(id: u64, process_id: ProcessId, logical_timestamp: LogicalTime, 
                           message_id: u64, to: ProcessId, description: String) -> Self {
        Self {
            id,
            process_id,
            logical_timestamp,
            physical_timestamp: None,
            event_type: EventType::MessageSend { message_id, to },
            description,
        }
    }

    pub fn new_message_receive(id: u64, process_id: ProcessId, logical_timestamp: LogicalTime,
                              message_id: u64, from: ProcessId, description: String) -> Self {
        Self {
            id,
            process_id,
            logical_timestamp,
            physical_timestamp: None,
            event_type: EventType::MessageReceive { message_id, from },
            description,
        }
    }
}

impl Message {
    pub fn new(id: u64, from: ProcessId, to: ProcessId, timestamp: LogicalTime, content: String) -> Self {
        Self {
            id,
            from,
            to,
            timestamp,
            physical_send_time: None,
            content,
        }
    }
}
