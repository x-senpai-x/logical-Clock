//! # Lamport Simulator Library
//! 
//! This library provides async simulation capabilities for Lamport's logical clocks
//! and distributed algorithms.

use lamport_core::*;
use std::collections::HashMap;
use std::time::Duration;
use tokio::time::sleep;
use tracing::info;

/// Async simulator for distributed processes
#[derive(Debug)]
pub struct DistributedSimulator {
    processes: HashMap<ProcessId, ProcessSimulator>,
    network: NetworkSimulator,
    #[allow(dead_code)]
    current_time: PhysicalTime,
    topology: NetworkTopology,
}

/// Individual process simulator
#[derive(Debug)]
pub struct ProcessSimulator {
    id: ProcessId,
    #[allow(dead_code)]
    logical_clock: LogicalClock,
    #[allow(dead_code)]
    physical_clock: PhysicalClock,
    #[allow(dead_code)]
    mutex: Option<DistributedMutualExclusion>,
    #[allow(dead_code)]
    event_queue: Vec<Event>,
}

/// Network simulator for message passing
#[derive(Debug)]
pub struct NetworkSimulator {
    pending_messages: Vec<Message>,
    delivered_messages: Vec<Message>,
    network_delay: Duration,
}

impl Default for DistributedSimulator {
    fn default() -> Self {
        Self::new()
    }
}

impl DistributedSimulator {
    pub fn new() -> Self {
        Self {
            processes: HashMap::new(),
            network: NetworkSimulator::new(),
            current_time: 0.0,
            topology: NetworkTopology::new(),
        }
    }

    pub fn add_process(&mut self, process_id: ProcessId) {
        let process = ProcessSimulator::new(process_id);
        self.processes.insert(process_id, process);
        self.topology.add_process(process_id);
    }

    pub async fn run_simulation(&mut self, steps: usize) -> Result<(), Box<dyn std::error::Error>> {
        info!("Starting distributed simulation with {} steps", steps);
        
        for step in 0..steps {
            info!("Simulation step {}", step + 1);
            
            // Simulate process events
            for (process_id, process) in &mut self.processes {
                process.simulate_step(*process_id).await?;
            }
            
            // Simulate network message delivery
            self.network.deliver_messages().await?;
            
            // Add delay between steps
            sleep(Duration::from_millis(100)).await;
        }
        
        info!("Simulation completed successfully");
        Ok(())
    }
}

impl ProcessSimulator {
    pub fn new(id: ProcessId) -> Self {
        Self {
            id,
            logical_clock: LogicalClock::new(id),
            physical_clock: PhysicalClock::new(id, 0.0, 0.01),
            mutex: Some(DistributedMutualExclusion::new(id, vec![id])),
            event_queue: Vec::new(),
        }
    }

    pub async fn simulate_step(&mut self, _process_id: ProcessId) -> Result<(), Box<dyn std::error::Error>> {
        // Simulate internal event
        self.logical_clock.increment();
        
        // Simulate random delay
        let delay = Duration::from_millis(10 + (self.id * 5) % 50);
        sleep(delay).await;
        
        Ok(())
    }
}

impl Default for NetworkSimulator {
    fn default() -> Self {
        Self::new()
    }
}

impl NetworkSimulator {
    pub fn new() -> Self {
        Self {
            pending_messages: Vec::new(),
            delivered_messages: Vec::new(),
            network_delay: Duration::from_millis(10),
        }
    }

    pub async fn deliver_messages(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // Simulate network delay
        sleep(self.network_delay).await;
        
        // Move pending messages to delivered
        self.delivered_messages.extend(self.pending_messages.drain(..));
        
        Ok(())
    }

    pub fn send_message(&mut self, message: Message) {
        self.pending_messages.push(message);
    }
}
