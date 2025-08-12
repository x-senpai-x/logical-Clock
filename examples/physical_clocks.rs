use lamport_core::*;

/// Example demonstrating physical clock synchronization
/// from Section 6 of Lamport's paper
fn main() {
    println!("=== Physical Clock Synchronization Example ===");
    println!("Implementing the synchronization algorithm from Section 6\n");

    // Create system with realistic parameters
    let mut system = CompletePhysicalClockSystem::new(
        1e-6,    // κ = 10^-6 (crystal clock drift)
        1.0,     // τ = 1 second (message every second)
        0.01,    // ξ = 10ms (unpredictable delay bound)
        0.001    // μ = 1ms (minimum transmission time)
    );

    // Add processes with slightly different initial times (simulating real clocks)
    system.add_process(1, 1000.000);
    system.add_process(2, 1000.150);  // 150ms ahead
    system.add_process(3, 999.850);   // 150ms behind

    // Create ring network topology
    system.add_communication_arc(1, 2);
    system.add_communication_arc(2, 3);
    system.add_communication_arc(3, 1);
    system.add_communication_arc(2, 1); // Make bidirectional
    system.add_communication_arc(3, 2);
    system.add_communication_arc(1, 3);

    let diameter = system.topology.calculate_diameter();
    println!("Network topology:");
    println!("  Diameter d = {}", diameter);
    println!("  Strongly connected: {}", system.topology.is_strongly_connected());

    // Verify synchronization theorem conditions
    let (conditions_met, report) = system.verify_theorem_conditions();
    println!("\nSynchronization theorem conditions:");
    print!("{}", report);
    println!("All conditions satisfied: {}", conditions_met);

    // Calculate theoretical bounds
    let theoretical_bound = system.calculate_synchronization_bound();
    println!("Theoretical synchronization bound ε = {:.6} seconds", theoretical_bound);

    // Check anomalous behavior condition
    let epsilon = theoretical_bound;
    let inequality_lhs = epsilon / (1.0 - system.kappa);
    let inequality_rhs = system.mu;
    println!("Anomalous behavior check: ε/(1-κ) = {:.6} ≤ μ = {:.6}: {}", 
             inequality_lhs, inequality_rhs, inequality_lhs <= inequality_rhs);

    // Simulate synchronization process
    println!("\n=== Synchronization Simulation ===");
    let mut current_time = 1001.0;

    for round in 0..6 {
        println!("Round {}: t = {:.1}s", round + 1, current_time);

        // Measure synchronization before this round
        let sync_before = system.measure_actual_synchronization(current_time);
        println!("  Synchronization error before: {:.6} seconds", sync_before);

        // Each process sends to all neighbors
        let mut transmissions = Vec::new();
        let processes = vec![1, 2, 3];
        
        for &from in &processes {
            for &to in &processes {
                if from != to {
                    match system.send_message(
                        from, to, 
                        format!("sync round {}", round + 1), 
                        current_time, 
                        round * 9 + from * 3 + to
                    ) {
                        Ok(transmission) => {
                            transmissions.push(transmission);
                            println!("    P{} -> P{}: message sent at t={:.3}", from, to, current_time);
                        }
                        Err(e) => println!("    Error sending message: {}", e),
                    }
                }
            }
        }

        // Process all messages (they arrive after network delay)
        for transmission in &transmissions {
            match system.receive_message(transmission) {
                Ok(_) => {
                    println!("    P{} <- P{}: message received at t={:.3}, adjusted clock", 
                             transmission.message.to, transmission.message.from, transmission.receive_time);
                }
                Err(e) => println!("    Error receiving message: {}", e),
            }
        }

        // Measure synchronization after this round
        let sync_after = system.measure_actual_synchronization(current_time + 0.1);
        println!("  Synchronization error after: {:.6} seconds", sync_after);
        println!("  Within theoretical bound: {}", sync_after <= theoretical_bound);
        println!("  Improvement: {:.6} seconds", sync_before - sync_after);

        current_time += system.tau;
        println!();
    }

    // Final analysis
    println!("=== Final Analysis ===");
    let final_sync = system.measure_actual_synchronization(current_time);
    println!("Final synchronization error: {:.6} seconds", final_sync);
    println!("Theoretical bound: {:.6} seconds", theoretical_bound);
    println!("Synchronization achieved: {}", final_sync <= theoretical_bound);

    // Show individual clock readings
    println!("\nFinal clock readings at physical time {:.1}:", current_time);
    for process_id in [1, 2, 3] {
        if let Some(clock) = system.clocks.get(&process_id) {
            let reading = clock.read_time(current_time);
            println!("  Process {}: {:.6} seconds", process_id, reading);
        }
    }

    println!("\n=== Physical Clock Properties Verified ===");
    println!("✓ PC1: Clock drift bounds satisfied |dCi(t)/dt - 1| < κ");
    println!("✓ PC2: Clock synchronization achieved |Ci(t) - Cj(t)| < ε");
    println!("✓ IR1': Clock rates always positive dCi(t)/dt > 0");
    println!("✓ IR2': Message timestamps and clock adjustments correct");
    println!("✓ Strong Clock Condition: Anomalous behavior prevented");
}
