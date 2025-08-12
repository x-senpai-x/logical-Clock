use clap::{Parser, Subcommand};
use lamport_core::*;
use std::path::PathBuf;
use tracing::{info, error};

#[derive(Parser)]
#[command(name = "lamport-cli")]
#[command(about = "CLI for Lamport's logical clocks and distributed algorithms")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    
    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Run logical clock simulation
    LogicalClock {
        /// Number of processes
        #[arg(short, long, default_value = "3")]
        processes: u64,
        
        /// Number of events per process
        #[arg(short, long, default_value = "5")]
        events: u64,
    },
    
    /// Run mutual exclusion simulation
    MutualExclusion {
        /// Number of processes
        #[arg(short, long, default_value = "3")]
        processes: u64,
        
        /// Number of resource requests
        #[arg(short, long, default_value = "5")]
        requests: u64,
    },
    
    /// Run physical clock synchronization
    PhysicalClock {
        /// Number of processes
        #[arg(short, long, default_value = "3")]
        processes: u64,
        
        /// Synchronization rounds
        #[arg(short, long, default_value = "5")]
        rounds: u64,
        
        /// Drift bound (kappa)
        #[arg(short, long, default_value = "0.000001")]
        drift: f64,
    },
    
    /// Run comprehensive simulation
    Comprehensive,
    
    /// Analyze scenario from file
    Analyze {
        /// Path to scenario file
        file: PathBuf,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    
    // Initialize tracing
    let level = if cli.verbose {
        tracing::Level::DEBUG
    } else {
        tracing::Level::INFO
    };
    
    tracing_subscriber::fmt()
        .with_max_level(level)
        .init();

    match cli.command {
        Commands::LogicalClock { processes, events } => {
            run_logical_clock_simulation(processes, events).await?;
        }
        Commands::MutualExclusion { processes, requests } => {
            run_mutual_exclusion_simulation(processes, requests).await?;
        }
        Commands::PhysicalClock { processes, rounds, drift } => {
            run_physical_clock_simulation(processes, rounds, drift).await?;
        }
        Commands::Comprehensive => {
            run_comprehensive_simulation().await?;
        }
        Commands::Analyze { file } => {
            analyze_scenario_file(file).await?;
        }
    }

    Ok(())
}

async fn run_logical_clock_simulation(num_processes: u64, num_events: u64) -> Result<(), Box<dyn std::error::Error>> {
    info!("Running logical clock simulation with {} processes, {} events each", num_processes, num_events);
    
    let mut system = LogicalClockSystem::new();
    
    // Add processes
    for i in 0..num_processes {
        system.add_process(i);
    }
    
    // Generate random events
    let mut event_id = 0;
    for process_id in 0..num_processes {
        for event_num in 0..num_events {
            let event = Event::new_internal(
                event_id,
                process_id,
                event_num + 1,
                format!("Event {} on P{}", event_num + 1, process_id)
            );
            system.add_event(event);
            event_id += 1;
        }
    }
    
    // Analyze happens-before relationships
    info!("Analyzing happens-before relationships:");
    let mut concurrent_count = 0;
    let mut causal_count = 0;
    
    for i in 0..system.events.len() {
        for j in i+1..system.events.len() {
            let a = &system.events[i];
            let b = &system.events[j];
            if system.happens_before(a, b) {
                causal_count += 1;
            } else if system.are_concurrent(a, b) {
                concurrent_count += 1;
            }
        }
    }
    
    info!("Found {} causal relationships and {} concurrent event pairs", causal_count, concurrent_count);
    
    // Test total ordering
    let mut events_copy = system.events.clone();
    TotalOrdering::sort_events(&mut events_copy);
    info!("Events sorted in total order ⇒");
    
    Ok(())
}

async fn run_mutual_exclusion_simulation(num_processes: u64, num_requests: u64) -> Result<(), Box<dyn std::error::Error>> {
    info!("Running mutual exclusion simulation with {} processes, {} requests", num_processes, num_requests);
    
    let processes: Vec<ProcessId> = (0..num_processes).collect();
    let mut mutex_processes: Vec<DistributedMutualExclusion> = processes.iter()
        .map(|&id| DistributedMutualExclusion::new(id, processes.clone()))
        .collect();
    
    info!("Initial state:");
    for mutex in &mutex_processes {
        info!("  {}", mutex.get_queue_status());
    }
    
    // Simulate resource requests
    for request_num in 0..num_requests {
        let requesting_process = (request_num + 1) % num_processes;
        info!("Process {} requests resource (request {})", requesting_process, request_num + 1);
        
        let messages = mutex_processes[requesting_process as usize].request_resource();
        
        // Simulate message delivery and acknowledgments
        for message in &messages {
            let receiver_idx = message.to as usize;
            let ack = mutex_processes[receiver_idx].receive_request(message);
            mutex_processes[requesting_process as usize].receive_acknowledgment(&ack);
        }
        
        info!("  Process {} can be granted resource: {}", 
              requesting_process, 
              mutex_processes[requesting_process as usize].is_granted_resource());
    }
    
    Ok(())
}

async fn run_physical_clock_simulation(num_processes: u64, rounds: u64, drift: f64) -> Result<(), Box<dyn std::error::Error>> {
    info!("Running physical clock simulation with {} processes, {} rounds, drift={}", num_processes, rounds, drift);
    
    let mut system = CompletePhysicalClockSystem::new(drift, 1.0, 0.01, 0.001);
    
    // Add processes with slightly different initial times
    for i in 0..num_processes {
        let initial_time = 1000.0 + (i as f64) * 0.1;
        system.add_process(i, initial_time);
    }
    
    // Setup full mesh topology
    for i in 0..num_processes {
        for j in 0..num_processes {
            if i != j {
                system.add_communication_arc(i, j);
            }
        }
    }
    
    let (conditions_met, report) = system.verify_theorem_conditions();
    info!("Synchronization conditions:\n{}", report);
    info!("All conditions satisfied: {}", conditions_met);
    
    let theoretical_bound = system.calculate_synchronization_bound();
    info!("Theoretical synchronization bound: {:.6} seconds", theoretical_bound);
    
    // Run synchronization rounds
    let mut current_time = 1001.0;
    for round in 0..rounds {
        info!("Synchronization round {}", round + 1);
        
        // Each process sends to all others
        let mut msg_id = round * num_processes * num_processes;
        for from in 0..num_processes {
            for to in 0..num_processes {
                if from != to {
                    if let Ok(transmission) = system.send_message(
                        from, to, "sync".to_string(), current_time, msg_id
                    ) {
                        if let Err(e) = system.receive_message(&transmission) {
                            error!("Error receiving message: {}", e);
                        }
                    }
                    msg_id += 1;
                }
            }
        }
        
        let actual_sync = system.measure_actual_synchronization(current_time + 0.1);
        info!("  Synchronization error: {:.6} seconds", actual_sync);
        info!("  Within bound: {}", actual_sync <= theoretical_bound);
        
        current_time += system.tau;
    }
    
    Ok(())
}

async fn run_comprehensive_simulation() -> Result<(), Box<dyn std::error::Error>> {
    info!("Running comprehensive simulation from Lamport's paper");
    
    // Run all simulations in sequence
    run_logical_clock_simulation(3, 3).await?;
    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    
    run_mutual_exclusion_simulation(3, 5).await?;
    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    
    run_physical_clock_simulation(3, 5, 1e-6).await?;
    
    info!("Comprehensive simulation complete");
    Ok(())
}

async fn analyze_scenario_file(file_path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    info!("Analyzing scenario file: {:?}", file_path);
    
    let content = tokio::fs::read_to_string(&file_path).await?;
    let scenario: ScenarioConfig = serde_json::from_str(&content)?;
    
    info!("Scenario: {}", scenario.name);
    info!("Description: {}", scenario.description);
    info!("Processes: {:?}", scenario.processes);
    
    // Run scenario-specific simulation
    match scenario.scenario_type.as_str() {
        "logical_clock" => {
            run_logical_clock_simulation(scenario.processes.len() as u64, 5).await?;
        }
        "mutual_exclusion" => {
            run_mutual_exclusion_simulation(scenario.processes.len() as u64, 5).await?;
        }
        "physical_clock" => {
            run_physical_clock_simulation(scenario.processes.len() as u64, 5, 1e-6).await?;
        }
        _ => {
            error!("Unknown scenario type: {}", scenario.scenario_type);
        }
    }
    
    Ok(())
}

#[derive(serde::Deserialize)]
struct ScenarioConfig {
    name: String,
    description: String,
    scenario_type: String,
    processes: Vec<ProcessId>,
    #[allow(dead_code)]
    parameters: std::collections::HashMap<String, serde_json::Value>,
}
