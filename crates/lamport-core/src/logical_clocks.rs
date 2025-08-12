use crate::{ProcessId, LogicalTime, Event, EventType, Message};
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Implementation of Lamport's Logical Clock
/// Satisfies Clock Condition: if a → b then C(a) < C(b)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogicalClock {
    pub process_id: ProcessId,
    /// Ci - the logical clock value for process Pi
    pub time: LogicalTime,
}

impl LogicalClock {
    pub fn new(process_id: ProcessId) -> Self {
        Self {
            process_id,
            time: 0,
        }
    }

    /// Implementation Rule IR1: Each process Pi increments Ci between any two successive events
    pub fn increment(&mut self) {
        self.time += 1;
    }

    /// Implementation Rule IR2(a): If event a is the sending of message m by process Pi,
    /// then message m contains timestamp Tm = Ci(a)
    pub fn create_timestamped_message(&mut self, message_id: u64, to: ProcessId, content: String) -> Message {
        self.increment();
        Message {
            id: message_id,
            from: self.process_id,
            to,
            timestamp: self.time,
            physical_send_time: None,
            content,
        }
    }

    /// Implementation Rule IR2(b): Upon receiving message m, process Pj sets Cj 
    /// greater than or equal to its present value and greater than Tm
    pub fn receive_message(&mut self, message: &Message) {
        // Cj := max(Cj, Tm) + 1
        self.time = self.time.max(message.timestamp) + 1;
    }

    /// Get current logical time
    pub fn current_time(&self) -> LogicalTime {
        self.time
    }

    /// Set the logical time (used for initialization)
    pub fn set_time(&mut self, time: LogicalTime) {
        self.time = time;
    }
}

/// System of logical clocks C
/// C(b) = Cj(b) if b is an event in process Pj
#[derive(Debug, Serialize, Deserialize)]
pub struct LogicalClockSystem {
    pub clocks: HashMap<ProcessId, LogicalClock>,
    pub events: Vec<Event>,
    pub messages: Vec<Message>,
}

impl LogicalClockSystem {
    pub fn new() -> Self {
        Self {
            clocks: HashMap::new(),
            events: Vec::new(),
            messages: Vec::new(),
        }
    }

    pub fn add_process(&mut self, process_id: ProcessId) {
        self.clocks.insert(process_id, LogicalClock::new(process_id));
    }

    pub fn add_event(&mut self, event: Event) {
        self.events.push(event);
    }

    pub fn add_message(&mut self, message: Message) {
        self.messages.push(message);
    }

    /// Get the clock time C(event)
    pub fn clock_time(&self, event: &Event) -> LogicalTime {
        event.logical_timestamp
    }

    /// Check if Clock Condition is satisfied: if a → b then C(a) < C(b)
    pub fn satisfies_clock_condition(&self, a: &Event, b: &Event) -> bool {
        if self.happens_before(a, b) {
            self.clock_time(a) < self.clock_time(b)
        } else {
            true // Condition only applies when a → b
        }
    }

    /// Implementation of the "happened before" relation (→)
    /// Definition: The relation "→" on the set of events is the smallest relation satisfying:
    /// (1) If a and b are events in the same process, and a comes before b, then a → b
    /// (2) If a is sending of message and b is receipt of same message, then a → b  
    /// (3) If a → b and b → c then a → c
    pub fn happens_before(&self, a: &Event, b: &Event) -> bool {
        // Rule 1: Same process ordering
        if a.process_id == b.process_id {
            return a.logical_timestamp < b.logical_timestamp;
        }

        // Rule 2: Message causality
        if let (EventType::MessageSend { message_id: send_id, to }, 
                EventType::MessageReceive { message_id: recv_id, from }) = 
               (&a.event_type, &b.event_type) {
            if send_id == recv_id && *to == b.process_id && *from == a.process_id {
                return true;
            }
        }

        // Rule 3: Transitivity (simplified check - full implementation would require graph traversal)
        self.transitive_happens_before(a, b)
    }

    /// Check transitivity through intermediate events
    fn transitive_happens_before(&self, a: &Event, b: &Event) -> bool {
        // Simple transitivity check through messages
        if let EventType::MessageSend { to, .. } = &a.event_type {
            for event in &self.events {
                if event.process_id == *to && 
                   event.logical_timestamp > a.logical_timestamp &&
                   self.happens_before(event, b) {
                    return true;
                }
            }
        }
        false
    }

    /// Two distinct events a and b are concurrent if a ↛ b and b ↛ a
    pub fn are_concurrent(&self, a: &Event, b: &Event) -> bool {
        a != b && !self.happens_before(a, b) && !self.happens_before(b, a)
    }

    /// Get all events for a specific process
    pub fn events_for_process(&self, process_id: ProcessId) -> Vec<&Event> {
        self.events.iter()
            .filter(|event| event.process_id == process_id)
            .collect()
    }

    /// Get clock for a specific process
    pub fn get_clock(&self, process_id: ProcessId) -> Option<&LogicalClock> {
        self.clocks.get(&process_id)
    }

    /// Get mutable clock for a specific process
    pub fn get_clock_mut(&mut self, process_id: ProcessId) -> Option<&mut LogicalClock> {
        self.clocks.get_mut(&process_id)
    }
}

impl Default for LogicalClockSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn test_logical_clock_increment() {
        let mut clock = LogicalClock::new(1);
        assert_eq!(clock.current_time(), 0);
        
        clock.increment();
        assert_eq!(clock.current_time(), 1);
    }

    #[test]
    fn test_message_creation() {
        let mut clock = LogicalClock::new(1);
        let message = clock.create_timestamped_message(1, 2, "test".to_string());
        
        assert_eq!(message.from, 1);
        assert_eq!(message.to, 2);
        assert_eq!(message.timestamp, 1);
        assert_eq!(clock.current_time(), 1);
    }

    #[test]
    fn test_message_receive() {
        let mut clock = LogicalClock::new(2);
        clock.set_time(5);
        
        let message = Message::new(1, 1, 2, 10, "test".to_string());
        clock.receive_message(&message);
        
        // Should be max(5, 10) + 1 = 11
        assert_eq!(clock.current_time(), 11);
    }

    #[test]
    fn test_happens_before_same_process() {
        let mut system = LogicalClockSystem::new();
        system.add_process(1);
        
        let event1 = Event::new_internal(1, 1, 1, "first".to_string());
        let event2 = Event::new_internal(2, 1, 2, "second".to_string());
        
        assert!(system.happens_before(&event1, &event2));
        assert!(!system.happens_before(&event2, &event1));
    }

    #[test]
    fn test_concurrent_events() {
        let system = LogicalClockSystem::new();
        
        let event1 = Event::new_internal(1, 1, 1, "p1".to_string());
        let event2 = Event::new_internal(2, 2, 1, "p2".to_string());
        
        assert!(system.are_concurrent(&event1, &event2));
    }
}
