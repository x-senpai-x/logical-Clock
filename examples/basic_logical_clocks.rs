use lamport_core::*;

/// Basic example demonstrating logical clocks and happens-before relation
/// This recreates the space-time diagram from Figure 1 in Lamport's paper
fn main() {
    println!("=== Basic Logical Clocks Example ===");
    println!("Recreating the space-time diagram from Lamport's paper\n");

    let mut system = LogicalClockSystem::new();
    
    // Add three processes
    system.add_process(1);
    system.add_process(2);
    system.add_process(3);

    // Create events following the paper's example
    let events = vec![
        // Process 1 events
        Event::new_internal(1, 1, 1, "p1".to_string()),
        Event::new_message_send(2, 1, 2, 1, 2, "p2 (send to P2)".to_string()),
        Event::new_internal(3, 1, 3, "p3".to_string()),
        Event::new_message_send(4, 1, 4, 2, 3, "p4 (send to P3)".to_string()),
        
        // Process 2 events
        Event::new_internal(5, 2, 1, "q1".to_string()),
        Event::new_message_receive(6, 2, 3, 1, 1, "q2 (receive from P1)".to_string()),
        Event::new_message_send(7, 2, 4, 3, 3, "q3 (send to P3)".to_string()),
        Event::new_internal(8, 2, 5, "q4".to_string()),
        
        // Process 3 events
        Event::new_internal(9, 3, 1, "r1".to_string()),
        Event::new_internal(10, 3, 2, "r2".to_string()),
        Event::new_message_receive(11, 3, 5, 2, 1, "r3 (receive from P1)".to_string()),
        Event::new_message_receive(12, 3, 6, 3, 2, "r4 (receive from P2)".to_string()),
    ];

    system.events = events.clone();

    // Demonstrate happens-before relationships
    println!("Happens-before relationships (→):");
    let mut causal_pairs = Vec::new();
    let mut concurrent_pairs = Vec::new();

    for i in 0..events.len() {
        for j in i+1..events.len() {
            let a = &events[i];
            let b = &events[j];
            
            if system.happens_before(a, b) {
                causal_pairs.push((a.description.clone(), b.description.clone()));
                println!("  {} → {}", a.description, b.description);
            } else if system.are_concurrent(a, b) {
                concurrent_pairs.push((a.description.clone(), b.description.clone()));
            }
        }
    }

    println!("\nConcurrent events (||):");
    for (a, b) in &concurrent_pairs {
        println!("  {} || {}", a, b);
    }

    // Demonstrate total ordering
    println!("\nTotal ordering (⇒):");
    let mut sorted_events = events.clone();
    TotalOrdering::sort_events(&mut sorted_events);
    
    for (i, event) in sorted_events.iter().enumerate() {
        println!("  {}. {} (P{}, T{})", 
                 i + 1, event.description, event.process_id, event.logical_timestamp);
    }

    // Verify clock condition
    println!("\nClock Condition Verification:");
    let mut violations = 0;
    for i in 0..events.len() {
        for j in i+1..events.len() {
            let a = &events[i];
            let b = &events[j];
            if !system.satisfies_clock_condition(a, b) {
                violations += 1;
                println!("  VIOLATION: {} and {}", a.description, b.description);
            }
        }
    }
    
    if violations == 0 {
        println!("  ✓ Clock condition satisfied for all event pairs");
    } else {
        println!("  ✗ Found {} clock condition violations", violations);
    }

    // Verify total ordering extends happens-before
    println!("\nTotal Ordering Verification:");
    if TotalOrdering::extends_happens_before(&system, &sorted_events) {
        println!("  ✓ Total ordering ⇒ extends happens-before relation →");
    } else {
        println!("  ✗ Total ordering does not extend happens-before relation");
    }

    println!("\nSummary:");
    println!("  - {} causal relationships found", causal_pairs.len());
    println!("  - {} concurrent event pairs found", concurrent_pairs.len());
    println!("  - Events properly ordered by logical timestamps");
}
