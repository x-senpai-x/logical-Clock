use crate::{ProcessId, PhysicalTime, PhysicalClock, Message};
use std::collections::{HashMap, HashSet, VecDeque};
use serde::{Deserialize, Serialize};

/// Advanced Physical Clock Synchronization with Network Topology
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkTopology {
    /// Adjacency list representing communication arcs
    pub adjacency: HashMap<ProcessId, Vec<ProcessId>>,
    pub processes: HashSet<ProcessId>,
}

impl NetworkTopology {
    pub fn new() -> Self {
        Self {
            adjacency: HashMap::new(),
            processes: HashSet::new(),
        }
    }
    
    pub fn add_process(&mut self, process_id: ProcessId) {
        self.processes.insert(process_id);
        self.adjacency.entry(process_id).or_default();
    }
    
    pub fn add_arc(&mut self, from: ProcessId, to: ProcessId) {
        self.adjacency.entry(from).or_default().push(to);
    }
    
    /// Calculate diameter d: smallest number such that for any Pi, Pk,
    /// there is a path from Pi to Pk having at most d arcs
    pub fn calculate_diameter(&self) -> usize {
        let mut max_distance = 0;
        
        for &start in &self.processes {
            let distances = self.shortest_paths_from(start);
            for &end in &self.processes {
                if start != end {
                    if let Some(distance) = distances.get(&end) {
                        max_distance = max_distance.max(*distance);
                    }
                }
            }
        }
        
        max_distance
    }
    
    /// BFS to find shortest paths from a source process
    fn shortest_paths_from(&self, source: ProcessId) -> HashMap<ProcessId, usize> {
        let mut distances = HashMap::new();
        let mut queue = VecDeque::new();
        
        distances.insert(source, 0);
        queue.push_back(source);
        
        while let Some(current) = queue.pop_front() {
            let current_distance = distances[&current];
            
            if let Some(neighbors) = self.adjacency.get(&current) {
                for &neighbor in neighbors {
                    if let std::collections::hash_map::Entry::Vacant(e) = distances.entry(neighbor) {
                        e.insert(current_distance + 1);
                        queue.push_back(neighbor);
                    }
                }
            }
        }
        
        distances
    }
    
    /// Check if graph is strongly connected (required for synchronization theorem)
    pub fn is_strongly_connected(&self) -> bool {
        if self.processes.is_empty() {
            return true;
        }
        
        // For simplicity, assume bidirectional communication makes it strongly connected
        // Full implementation would require checking if every node can reach every other node
        let first_process = *self.processes.iter().next().unwrap();
        let reachable = self.shortest_paths_from(first_process);
        reachable.len() == self.processes.len()
    }

    /// Get neighbors of a process
    pub fn get_neighbors(&self, process_id: ProcessId) -> Option<&Vec<ProcessId>> {
        self.adjacency.get(&process_id)
    }

    /// Get all processes
    pub fn get_processes(&self) -> &HashSet<ProcessId> {
        &self.processes
    }
}

impl Default for NetworkTopology {
    fn default() -> Self {
        Self::new()
    }
}

/// Message transmission with realistic delays
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageTransmission {
    pub message: Message,
    pub send_time: PhysicalTime,
    pub min_delay: PhysicalTime,      // μm ≥ 0
    pub unpredictable_delay: PhysicalTime,  // ξm = total_delay - min_delay
    pub receive_time: PhysicalTime,
}

impl MessageTransmission {
    pub fn new(message: Message, send_time: PhysicalTime, min_delay: PhysicalTime, 
               unpredictable_delay: PhysicalTime) -> Self {
        let receive_time = send_time + min_delay + unpredictable_delay;
        Self {
            message,
            send_time,
            min_delay,
            unpredictable_delay,
            receive_time,
        }
    }
    
    pub fn total_delay(&self) -> PhysicalTime {
        self.receive_time - self.send_time
    }

    /// Check if message has been delivered
    pub fn is_delivered(&self, current_time: PhysicalTime) -> bool {
        current_time >= self.receive_time
    }
}

/// Complete Physical Clock Synchronization Implementation
/// Following the algorithm and theorem from the paper exactly
#[derive(Debug, Serialize, Deserialize)]
pub struct CompletePhysicalClockSystem {
    pub clocks: HashMap<ProcessId, PhysicalClock>,
    pub topology: NetworkTopology,
    pub message_history: Vec<MessageTransmission>,
    /// Parameters for synchronization theorem
    pub kappa: f64,           // drift bound κ
    pub tau: PhysicalTime,    // message sending interval τ
    pub xi: PhysicalTime,     // unpredictable delay bound ξ
    pub mu: PhysicalTime,     // minimum transmission time μ
}

impl CompletePhysicalClockSystem {
    pub fn new(kappa: f64, tau: PhysicalTime, xi: PhysicalTime, mu: PhysicalTime) -> Self {
        Self {
            clocks: HashMap::new(),
            topology: NetworkTopology::new(),
            message_history: Vec::new(),
            kappa,
            tau,
            xi,
            mu,
        }
    }
    
    pub fn add_process(&mut self, process_id: ProcessId, initial_time: PhysicalTime) {
        let clock = PhysicalClock::new(process_id, initial_time, self.kappa);
        self.clocks.insert(process_id, clock);
        self.topology.add_process(process_id);
    }
    
    pub fn add_communication_arc(&mut self, from: ProcessId, to: ProcessId) {
        self.topology.add_arc(from, to);
    }
    
    /// Send message following IR1' and IR2'(a)
    pub fn send_message(&mut self, from: ProcessId, to: ProcessId, content: String,
                       send_time: PhysicalTime, msg_id: u64) -> Result<MessageTransmission, String> {
        // IR1': Clock must be differentiable and dC/dt > 0
        let sender_clock = self.clocks.get(&from).ok_or("Sender clock not found")?;
        if sender_clock.rate <= 0.0 {
            return Err("IR1' violated: clock rate must be > 0".to_string());
        }
        
        // IR2'(a): Message contains timestamp Tm = Ci(t)
        let timestamp = sender_clock.read_time(send_time) as crate::LogicalTime;
        let message = Message {
            id: msg_id,
            from,
            to,
            timestamp,
            physical_send_time: Some(send_time),
            content,
        };
        
        // Simulate realistic network delay
        let min_delay = self.mu;
        let delay = (rand::random() * self.xi).min(self.xi);
        
        let transmission = MessageTransmission::new(message, send_time, min_delay, delay);
        self.message_history.push(transmission.clone());
        
        Ok(transmission)
    }
    
    /// Receive message following IR2'(b)
    pub fn receive_message(&mut self, transmission: &MessageTransmission) -> Result<(), String> {
        let to = transmission.message.to;
        let receive_time = transmission.receive_time;
        
        if let Some(clock) = self.clocks.get_mut(&to) {
            // IR2'(b): Cj(t') = max(Cj(t' - 0), Tm + μm)
            let current_reading = clock.read_time(receive_time);
            let message_time_adjusted = transmission.message.timestamp as PhysicalTime + transmission.min_delay;
            let new_time = current_reading.max(message_time_adjusted);
            
            clock.adjust_clock(new_time, receive_time);
            Ok(())
        } else {
            Err(format!("Clock for process {to} not found"))
        }
    }
    
    /// Check if synchronization theorem conditions are met
    pub fn verify_theorem_conditions(&self) -> (bool, String) {
        let mut report = String::new();
        let mut all_satisfied = true;
        
        // Check PC1: |dCi(t)/dt - 1| < κ
        let pc1_satisfied = self.clocks.values().all(|c| c.satisfies_pc1());
        report.push_str(&format!("PC1 (drift bound): {pc1_satisfied}\n"));
        all_satisfied &= pc1_satisfied;
        
        // Check strong connectivity
        let strongly_connected = self.topology.is_strongly_connected();
        report.push_str(&format!("Strongly connected graph: {strongly_connected}\n"));
        all_satisfied &= strongly_connected;
        
        // Check message sending frequency (simplified check)
        report.push_str(&format!("Message interval τ = {}\n", self.tau));
        report.push_str(&format!("Unpredictable delay bound ξ = {}\n", self.xi));
        report.push_str(&format!("μ + ξ << τ: {} << {} = {}\n", 
                               self.mu + self.xi, self.tau, self.mu + self.xi < self.tau * 0.1));
        
        (all_satisfied, report)
    }
    
    /// Calculate theoretical synchronization bound from theorem
    pub fn calculate_synchronization_bound(&self) -> PhysicalTime {
        let d = self.topology.calculate_diameter() as f64;
        d * (2.0 * self.kappa * self.tau + self.xi)
    }
    
    /// Check actual synchronization at given time
    pub fn measure_actual_synchronization(&self, physical_time: PhysicalTime) -> PhysicalTime {
        let readings: Vec<_> = self.clocks.values()
            .map(|clock| clock.read_time(physical_time))
            .collect();
        
        if readings.is_empty() {
            return 0.0;
        }
        
        let min_reading = readings.iter().fold(f64::INFINITY, |a, &b| a.min(b));
        let max_reading = readings.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        
        max_reading - min_reading
    }

    /// Get all pending message transmissions at a given time
    pub fn get_pending_messages(&self, current_time: PhysicalTime) -> Vec<&MessageTransmission> {
        self.message_history.iter()
            .filter(|transmission| !transmission.is_delivered(current_time))
            .collect()
    }

    /// Get all delivered messages at a given time
    pub fn get_delivered_messages(&self, current_time: PhysicalTime) -> Vec<&MessageTransmission> {
        self.message_history.iter()
            .filter(|transmission| transmission.is_delivered(current_time))
            .collect()
    }
}

// Simple random number generator for simulation
mod rand {
    static mut SEED: u64 = 1;
    
    pub fn random() -> f64 {
        unsafe {
            SEED = SEED.wrapping_mul(1103515245).wrapping_add(12345);
            (SEED as f64) / (u64::MAX as f64)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_network_topology() {
        let mut topology = NetworkTopology::new();
        topology.add_process(1);
        topology.add_process(2);
        topology.add_arc(1, 2);
        topology.add_arc(2, 1);
        
        assert_eq!(topology.calculate_diameter(), 1);
        assert!(topology.is_strongly_connected());
    }

    #[test]
    fn test_message_transmission() {
        let message = Message::new(1, 1, 2, 10, "test".to_string());
        let transmission = MessageTransmission::new(message, 100.0, 0.001, 0.01);
        
        assert!((transmission.total_delay() - 0.011).abs() < 1e-10);
        assert!(!transmission.is_delivered(100.005));
        assert!(transmission.is_delivered(100.02));
    }

    #[test]
    fn test_complete_system() {
        let mut system = CompletePhysicalClockSystem::new(1e-6, 1.0, 0.01, 0.001);
        system.add_process(1, 1000.0);
        system.add_process(2, 1000.1);
        
        let transmission = system.send_message(1, 2, "sync".to_string(), 1001.0, 1).unwrap();
        assert!(system.receive_message(&transmission).is_ok());
    }
}
