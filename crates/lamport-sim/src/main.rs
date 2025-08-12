use lamport_core::*;
use std::collections::HashMap;
use std::time::Duration;
use tokio::time::sleep;
use tracing::{info, warn};

/// Async simulator for distributed processes
#[derive(Debug)]
pub struct DistributedSimulator {
    processes: HashMap<ProcessId, ProcessSimulator>,
    network: NetworkSimulator,
    #[allow(dead_code)]
    current_time: PhysicalTime,
}

/// Individual process simulator
#[derive(Debug)]
pub struct ProcessSimulator {
    id: ProcessId,
    #[allow(dead_code)]
    logical_clock: LogicalClock,
    #[allow(dead_code)]
    physical_clock: PhysicalClock,
    mutex: Option<DistributedMutualExclusion>,
    #[allow(dead_code)]
    event_queue: Vec<Event>,
}

/// Network simulator for message passing
#[derive(Debug)]
pub struct NetworkSimulator {
    pending_messages: Vec<MessageTransmission>,
    delivered_messages: Vec<MessageTransmission>,
    topology: NetworkTopology,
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
        }
    }

    pub fn add_process(&mut self, process_id: ProcessId, initial_time: PhysicalTime) {
        let process = ProcessSimulator::new(process_id, initial_time);
        self.processes.insert(process_id, process);
        self.network.topology.add_process(process_id);
    }

    pub fn add_communication_link(&mut self, from: ProcessId, to: ProcessId) {
        self.network.topology.add_arc(from, to);
    }

    /// Run the comprehensive simulation from the paper
    pub async fn run_comprehensive_simulation(&mut self) {
        info!("=== Starting Comprehensive Lamport Paper Simulation ===");
        
        // Setup processes
        self.add_process(1, 1000.0);
        self.add_process(2, 1000.1);
        self.add_process(3, 999.9);

        // Setup communication topology
        self.add_communication_link(1, 2);
        self.add_communication_link(2, 3);
        self.add_communication_link(3, 1);
        self.add_communication_link(2, 1);
        self.add_communication_link(3, 2);
        self.add_communication_link(1, 3);

        // Run logical clock simulation
        self.simulate_logical_clocks().await;
        
        // Run mutual exclusion simulation
        self.simulate_mutual_exclusion().await;
        
        // Run physical clock synchronization
        self.simulate_physical_clocks().await;

        info!("=== Simulation Complete ===");
    }

    async fn simulate_logical_clocks(&mut self) {
        info!("1. LOGICAL CLOCKS AND HAPPENS-BEFORE RELATION");
        
        // Simulate events according to space-time diagram
        let mut system = LogicalClockSystem::new();
        system.add_process(1);
        system.add_process(2);
        system.add_process(3);
        
        // Create events
        let mut events = vec![
            Event::new_internal(1, 1, 1, "p1".to_string()),
            Event::new_message_send(2, 1, 2, 1, 2, "p2 (send to P2)".to_string()),
            Event::new_internal(3, 1, 3, "p3".to_string()),
            Event::new_internal(4, 2, 1, "q1".to_string()),
            Event::new_message_receive(5, 2, 3, 1, 1, "q2 (receive from P1)".to_string()),
        ];

        system.events = events.clone();

        // Demonstrate happens-before relationships
        for i in 0..events.len() {
            for j in i+1..events.len() {
                let a = &events[i];
                let b = &events[j];
                if system.happens_before(a, b) {
                    info!("{} → {} (happens-before)", a.description, b.description);
                } else if system.are_concurrent(a, b) {
                    info!("{} || {} (concurrent)", a.description, b.description);
                }
            }
        }

        // Test total ordering
        TotalOrdering::sort_events(&mut events);
        info!("Events in total order ⇒:");
        for event in &events {
            info!("  {} (P{}, T{})", event.description, event.process_id, event.logical_timestamp);
        }

        sleep(Duration::from_millis(1000)).await;
    }

    async fn simulate_mutual_exclusion(&mut self) {
        info!("2. DISTRIBUTED MUTUAL EXCLUSION ALGORITHM");
        
        let processes = vec![0, 1, 2];
        let mut process0 = DistributedMutualExclusion::new(0, processes.clone());
        let mut process1 = DistributedMutualExclusion::new(1, processes.clone());
        let mut process2 = DistributedMutualExclusion::new(2, processes.clone());
        
        info!("Initial state (P0 has resource):");
        info!("  {}", process0.get_queue_status());
        info!("  P0 has resource: {}", process0.is_granted_resource());
        
        sleep(Duration::from_millis(500)).await;
        
        // Process 1 requests resource
        info!("Process 1 requests resource:");
        let requests = process1.request_resource();
        
        // Simulate message delivery
        for request in &requests {
            if request.to == 0 {
                let ack = process0.receive_request(request);
                process1.receive_acknowledgment(&ack);
            } else if request.to == 2 {
                let ack = process2.receive_request(request);  
                process1.receive_acknowledgment(&ack);
            }
        }
        
        info!("After P1's request:");
        info!("  {}", process1.get_queue_status());
        info!("  P1 can be granted resource: {}", process1.is_granted_resource());

        sleep(Duration::from_millis(1000)).await;
    }

    async fn simulate_physical_clocks(&mut self) {
        info!("3. PHYSICAL CLOCK SYNCHRONIZATION");
        
        let mut phys_system = CompletePhysicalClockSystem::new(1e-6, 1.0, 0.01, 0.001);
        
        // Add physical clocks with small drift
        phys_system.add_process(1, 1000.0);
        phys_system.add_process(2, 1000.1); // slightly ahead
        phys_system.add_process(3, 999.9);  // slightly behind
        
        // Setup communication topology
        phys_system.add_communication_arc(1, 2);
        phys_system.add_communication_arc(2, 3);
        phys_system.add_communication_arc(3, 1);
        phys_system.add_communication_arc(2, 1);
        phys_system.add_communication_arc(3, 2);
        phys_system.add_communication_arc(1, 3);
        
        let current_time = 1001.0;
        let (conditions_met, report) = phys_system.verify_theorem_conditions();
        info!("Synchronization theorem conditions:");
        info!("{}", report);
        info!("All conditions satisfied: {}", conditions_met);
        
        let theoretical_bound = phys_system.calculate_synchronization_bound();
        info!("Theoretical synchronization bound ε: {:.6} seconds", theoretical_bound);
        
        // Simulate synchronization rounds
        let mut sim_time = current_time;
        for round in 0..5 {
            info!("Synchronization Round {}: t = {:.1}s", round + 1, sim_time);
            
            // Each process sends to neighbors
            let transmissions = vec![
                phys_system.send_message(1, 2, "sync".to_string(), sim_time, round * 6 + 1).unwrap(),
                phys_system.send_message(1, 3, "sync".to_string(), sim_time, round * 6 + 2).unwrap(),
                phys_system.send_message(2, 1, "sync".to_string(), sim_time, round * 6 + 3).unwrap(),
                phys_system.send_message(2, 3, "sync".to_string(), sim_time, round * 6 + 4).unwrap(),
                phys_system.send_message(3, 1, "sync".to_string(), sim_time, round * 6 + 5).unwrap(),
                phys_system.send_message(3, 2, "sync".to_string(), sim_time, round * 6 + 6).unwrap(),
            ];
            
            // Process received messages
            for transmission in &transmissions {
                if let Err(e) = phys_system.receive_message(transmission) {
                    warn!("Error receiving message: {}", e);
                }
            }
            
            // Measure synchronization
            let actual_sync = phys_system.measure_actual_synchronization(sim_time + 0.1);
            info!("  Actual synchronization error: {:.6} seconds", actual_sync);
            info!("  Within theoretical bound: {}", actual_sync <= theoretical_bound);
            
            sim_time += phys_system.tau;
            sleep(Duration::from_millis(800)).await;
        }
    }
}

impl ProcessSimulator {
    pub fn new(id: ProcessId, initial_time: PhysicalTime) -> Self {
        Self {
            id,
            logical_clock: LogicalClock::new(id),
            physical_clock: PhysicalClock::new(id, initial_time, 1e-6),
            mutex: None,
            event_queue: Vec::new(),
        }
    }

    pub fn enable_mutex(&mut self, all_processes: Vec<ProcessId>) {
        self.mutex = Some(DistributedMutualExclusion::new(self.id, all_processes));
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
            topology: NetworkTopology::new(),
        }
    }

    pub fn send_message(&mut self, transmission: MessageTransmission) {
        self.pending_messages.push(transmission);
    }

    pub fn process_messages(&mut self, current_time: PhysicalTime) -> Vec<MessageTransmission> {
        let mut delivered = Vec::new();
        
        self.pending_messages.retain(|transmission| {
            if transmission.is_delivered(current_time) {
                delivered.push(transmission.clone());
                self.delivered_messages.push(transmission.clone());
                false
            } else {
                true
            }
        });
        
        delivered
    }
}

#[tokio::main]
#[allow(dead_code)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    info!("Starting Lamport Logical Clocks Simulator");

    let mut simulator = DistributedSimulator::new();
    simulator.run_comprehensive_simulation().await;

    Ok(())
}
