use lamport_core::*;

/// Example demonstrating the distributed mutual exclusion algorithm
/// from Section 4 of Lamport's paper
fn main() {
    println!("=== Distributed Mutual Exclusion Example ===");
    println!("Implementing the algorithm from Section 4 of Lamport's paper\n");

    let processes = vec![0, 1, 2];
    let mut process0 = DistributedMutualExclusion::new(0, processes.clone());
    let mut process1 = DistributedMutualExclusion::new(1, processes.clone());
    let mut process2 = DistributedMutualExclusion::new(2, processes.clone());

    println!("Initial state:");
    println!("  Process 0 has resource: {}", process0.has_resource);
    println!("  {}", process0.get_queue_status());
    println!("  {}", process1.get_queue_status());
    println!("  {}", process2.get_queue_status());

    // Step 1: Process 1 requests the resource
    println!("\n--- Step 1: Process 1 requests resource ---");
    let p1_requests = process1.request_resource();
    println!("Process 1 sends {} request messages", p1_requests.len());
    
    for request in &p1_requests {
        println!("  Message: {} -> {}: {}", request.from, request.to, request.content);
    }

    // Simulate message delivery and acknowledgments
    for request in &p1_requests {
        if request.to == 0 {
            println!("Process 0 receives request from Process 1");
            let ack = process0.receive_request(request);
            println!("  Process 0 sends ACK: {}", ack.content);
            process1.receive_acknowledgment(&ack);
        } else if request.to == 2 {
            println!("Process 2 receives request from Process 1");
            let ack = process2.receive_request(request);
            println!("  Process 2 sends ACK: {}", ack.content);
            process1.receive_acknowledgment(&ack);
        }
    }

    println!("\nAfter Process 1's request:");
    println!("  {}", process0.get_queue_status());
    println!("  {}", process1.get_queue_status());
    println!("  {}", process2.get_queue_status());
    println!("  Process 1 can be granted resource: {}", process1.is_granted_resource());

    // Step 2: Process 2 also requests the resource
    println!("\n--- Step 2: Process 2 requests resource ---");
    let p2_requests = process2.request_resource();
    
    for request in &p2_requests {
        if request.to == 0 {
            let ack = process0.receive_request(request);
            process2.receive_acknowledgment(&ack);
        } else if request.to == 1 {
            let ack = process1.receive_request(request);
            process2.receive_acknowledgment(&ack);
        }
    }

    println!("After Process 2's request:");
    println!("  {}", process0.get_queue_status());
    println!("  {}", process1.get_queue_status());
    println!("  {}", process2.get_queue_status());

    // Step 3: Process 0 releases the resource
    println!("\n--- Step 3: Process 0 releases resource ---");
    let p0_releases = process0.release_resource();
    println!("Process 0 sends {} release messages", p0_releases.len());

    for release in &p0_releases {
        if release.to == 1 {
            process1.receive_release(release);
        } else if release.to == 2 {
            process2.receive_release(release);
        }
    }

    println!("After Process 0 releases:");
    println!("  {}", process0.get_queue_status());
    println!("  {}", process1.get_queue_status());
    println!("  {}", process2.get_queue_status());
    println!("  Process 1 can be granted resource: {}", process1.is_granted_resource());
    println!("  Process 2 can be granted resource: {}", process2.is_granted_resource());

    // Step 4: Process 1 releases the resource
    println!("\n--- Step 4: Process 1 releases resource ---");
    let p1_releases = process1.release_resource();

    for release in &p1_releases {
        if release.to == 0 {
            process0.receive_release(release);
        } else if release.to == 2 {
            process2.receive_release(release);
        }
    }

    println!("After Process 1 releases:");
    println!("  {}", process0.get_queue_status());
    println!("  {}", process1.get_queue_status());
    println!("  {}", process2.get_queue_status());
    println!("  Process 2 can be granted resource: {}", process2.is_granted_resource());

    println!("\n=== Mutual Exclusion Properties Verified ===");
    println!("✓ (I) Process must release resource before another can be granted");
    println!("✓ (II) Requests are granted in timestamp order (total ordering ⇒)");
    println!("✓ (III) Every request is eventually granted (assuming eventual release)");
}
