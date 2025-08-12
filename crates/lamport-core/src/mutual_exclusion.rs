use crate::{ProcessId, LogicalTime, LogicalClock, Message};
use std::collections::{BTreeMap, HashMap};
use serde::{Deserialize, Serialize};

/// Implementation of the Distributed Mutual Exclusion Algorithm
/// Solves the mutual exclusion problem with three conditions:
/// (I) A process granted the resource must release it before it can be granted to another
/// (II) Different requests must be granted in the order they are made
/// (III) If every granted process eventually releases, then every request is eventually granted
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistributedMutualExclusion {
    pub process_id: ProcessId,
    pub clock: LogicalClock,
    /// Request queue ordered by ⇒ relation (timestamp, process_id)
    pub request_queue: BTreeMap<(LogicalTime, ProcessId), RequestMessage>,
    /// Messages received from other processes with their timestamps
    pub received_messages: HashMap<ProcessId, LogicalTime>,
    /// All processes in the system
    pub all_processes: Vec<ProcessId>,
    /// Whether this process currently holds the resource
    pub has_resource: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestMessage {
    pub timestamp: LogicalTime,
    pub process_id: ProcessId,
    pub message_type: MutexMessageType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MutexMessageType {
    Request,
    Release,
    Acknowledgment,
}

impl DistributedMutualExclusion {
    pub fn new(process_id: ProcessId, all_processes: Vec<ProcessId>) -> Self {
        let mut request_queue = BTreeMap::new();
        
        // Initially, request queue contains "T0:P0 requests resource" 
        // where T0 < initial value of any clock
        if process_id == 0 || all_processes.is_empty() {
            request_queue.insert((0, 0), RequestMessage {
                timestamp: 0,
                process_id: 0,
                message_type: MutexMessageType::Request,
            });
        }

        Self {
            process_id,
            clock: LogicalClock::new(process_id),
            request_queue,
            received_messages: HashMap::new(),
            all_processes,
            has_resource: process_id == 0, // Process 0 initially has resource
        }
    }

    /// Rule 1: To request the resource, process Pi sends message "Tm:Pi requests resource"
    /// to every other process, and puts that message on its request queue
    pub fn request_resource(&mut self) -> Vec<Message> {
        self.clock.increment();
        let timestamp = self.clock.current_time();
        
        // Add request to own queue
        self.request_queue.insert((timestamp, self.process_id), RequestMessage {
            timestamp,
            process_id: self.process_id,
            message_type: MutexMessageType::Request,
        });

        // Send request to all other processes
        let mut messages = Vec::new();
        for &other_process in &self.all_processes {
            if other_process != self.process_id {
                let message = Message {
                    id: timestamp,
                    from: self.process_id,
                    to: other_process,
                    timestamp,
                    physical_send_time: None,
                    content: format!("{}:{} requests resource", timestamp, self.process_id),
                };
                messages.push(message);
            }
        }
        messages
    }

    /// Rule 2: When process Pj receives message "Tm:Pi requests resource",
    /// it places it on its request queue and sends timestamped acknowledgment to Pi
    pub fn receive_request(&mut self, message: &Message) -> Message {
        self.clock.receive_message(message);
        
        // Extract timestamp and process from message content
        let timestamp = message.timestamp;
        let requesting_process = message.from;
        
        // Add to request queue
        self.request_queue.insert((timestamp, requesting_process), RequestMessage {
            timestamp,
            process_id: requesting_process,
            message_type: MutexMessageType::Request,
        });

        // Send acknowledgment
        self.clock.increment();
        Message {
            id: self.clock.current_time(),
            from: self.process_id,
            to: message.from,
            timestamp: self.clock.current_time(),
            physical_send_time: None,
            content: format!("ACK from {}", self.process_id),
        }
    }

    /// Rule 3: To release the resource, process Pi removes any "Tm:Pi requests resource"
    /// from its request queue and sends timestamped "Pi releases resource" to every other process
    pub fn release_resource(&mut self) -> Vec<Message> {
        // Remove own request from queue
        let keys_to_remove: Vec<_> = self.request_queue.keys()
            .filter(|(_, pid)| *pid == self.process_id)
            .cloned()
            .collect();
        
        for key in keys_to_remove {
            self.request_queue.remove(&key);
        }

        self.has_resource = false;
        self.clock.increment();
        let timestamp = self.clock.current_time();

        // Send release message to all other processes
        let mut messages = Vec::new();
        for &other_process in &self.all_processes {
            if other_process != self.process_id {
                let message = Message {
                    id: timestamp,
                    from: self.process_id,
                    to: other_process,
                    timestamp,
                    physical_send_time: None,
                    content: format!("{} releases resource", self.process_id),
                };
                messages.push(message);
            }
        }
        messages
    }

    /// Rule 4: When process Pj receives "Pi releases resource",
    /// it removes any "Tm:Pi requests resource" from its request queue
    pub fn receive_release(&mut self, message: &Message) {
        self.clock.receive_message(message);
        
        // Remove any requests from the releasing process
        let keys_to_remove: Vec<_> = self.request_queue.keys()
            .filter(|(_, pid)| *pid == message.from)
            .cloned()
            .collect();
        
        for key in keys_to_remove {
            self.request_queue.remove(&key);
        }
    }

    /// Receive acknowledgment message
    pub fn receive_acknowledgment(&mut self, message: &Message) {
        self.clock.receive_message(message);
        self.received_messages.insert(message.from, message.timestamp);
    }

    /// Rule 5: Process Pi is granted the resource when:
    /// (i) There is a "Tm:Pi requests resource" in its request queue which is ordered
    ///     before any other request in its queue by relation ⇒
    /// (ii) Pi has received a message from every other process timestamped later than Tm
    pub fn is_granted_resource(&self) -> bool {
        // Find our earliest request
        let our_request = self.request_queue.iter()
            .find(|((_, pid), req)| *pid == self.process_id && matches!(req.message_type, MutexMessageType::Request));

        if let Some(((our_timestamp, _), _)) = our_request {
            // Condition (i): Our request is first in queue
            if let Some(((first_timestamp, first_pid), _)) = self.request_queue.iter().next() {
                if *first_timestamp != *our_timestamp || *first_pid != self.process_id {
                    return false;
                }
            } else {
                return false;
            }

            // Condition (ii): Received message from every other process timestamped later than Tm
            for &other_process in &self.all_processes {
                if other_process != self.process_id {
                    match self.received_messages.get(&other_process) {
                        Some(&received_timestamp) if received_timestamp > *our_timestamp => continue,
                        _ => return false,
                    }
                }
            }
            
            true
        } else {
            false
        }
    }

    pub fn get_queue_status(&self) -> String {
        format!("Process {} queue: {:?}", self.process_id, 
                self.request_queue.keys().collect::<Vec<_>>())
    }

    /// Check if this process has any pending requests
    pub fn has_pending_request(&self) -> bool {
        self.request_queue.iter()
            .any(|((_, pid), req)| *pid == self.process_id && matches!(req.message_type, MutexMessageType::Request))
    }

    /// Get the current logical time
    pub fn current_time(&self) -> LogicalTime {
        self.clock.current_time()
    }

    /// Get all processes in the system
    pub fn get_all_processes(&self) -> &[ProcessId] {
        &self.all_processes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mutex_creation() {
        let processes = vec![0, 1, 2];
        let mutex = DistributedMutualExclusion::new(1, processes);
        
        assert_eq!(mutex.process_id, 1);
        assert!(!mutex.has_resource); // Only process 0 starts with resource
        assert_eq!(mutex.all_processes, vec![0, 1, 2]);
    }

    #[test]
    fn test_request_resource() {
        let processes = vec![0, 1, 2];
        let mut mutex = DistributedMutualExclusion::new(1, processes);
        
        let messages = mutex.request_resource();
        assert_eq!(messages.len(), 2); // Send to processes 0 and 2
        assert!(mutex.has_pending_request());
    }

    #[test]
    fn test_receive_request() {
        let processes = vec![0, 1, 2];
        let mut mutex = DistributedMutualExclusion::new(0, processes);
        
        let request_msg = Message::new(1, 1, 0, 5, "1:1 requests resource".to_string());
        let ack = mutex.receive_request(&request_msg);
        
        assert_eq!(ack.from, 0);
        assert_eq!(ack.to, 1);
        assert!(ack.content.contains("ACK"));
    }

    #[test]
    fn test_release_resource() {
        let processes = vec![0, 1];
        let mut mutex = DistributedMutualExclusion::new(0, processes);
        
        // Initially has resource
        assert!(mutex.has_resource);
        
        let messages = mutex.release_resource();
        assert_eq!(messages.len(), 1); // Send to process 1
        assert!(!mutex.has_resource);
    }
}
