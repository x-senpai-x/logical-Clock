use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use lamport_core::*;

fn bench_logical_clock_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("logical_clock_operations");
    
    // Benchmark clock increment
    group.bench_function("clock_increment", |b| {
        let mut clock = LogicalClock::new(1);
        b.iter(|| {
            clock.increment();
            black_box(clock.current_time());
        });
    });
    
    // Benchmark message creation
    group.bench_function("create_message", |b| {
        let mut clock = LogicalClock::new(1);
        b.iter(|| {
            let msg = clock.create_timestamped_message(
                black_box(1), 
                black_box(2), 
                black_box("test".to_string())
            );
            black_box(msg);
        });
    });
    
    // Benchmark message receive
    group.bench_function("receive_message", |b| {
        let mut clock = LogicalClock::new(2);
        let message = Message::new(1, 1, 2, 10, "test".to_string());
        b.iter(|| {
            clock.receive_message(black_box(&message));
        });
    });
    
    group.finish();
}

fn bench_happens_before_relation(c: &mut Criterion) {
    let mut group = c.benchmark_group("happens_before");
    
    for num_events in [10, 50, 100, 500].iter() {
        group.bench_with_input(
            BenchmarkId::new("happens_before_check", num_events),
            num_events,
            |b, &num_events| {
                let mut system = LogicalClockSystem::new();
                system.add_process(1);
                system.add_process(2);
                
                // Create events
                let mut events = Vec::new();
                for i in 0..num_events {
                    let process_id = if i % 2 == 0 { 1 } else { 2 };
                    events.push(Event::new_internal(
                        i as u64, 
                        process_id, 
                        (i / 2 + 1) as u64, 
                        format!("event_{}", i)
                    ));
                }
                system.events = events.clone();
                
                b.iter(|| {
                    let a = &events[0];
                    let b = &events[num_events - 1];
                    black_box(system.happens_before(a, b));
                });
            },
        );
    }
    
    group.finish();
}

fn bench_total_ordering(c: &mut Criterion) {
    let mut group = c.benchmark_group("total_ordering");
    
    for num_events in [10, 50, 100, 500].iter() {
        group.bench_with_input(
            BenchmarkId::new("sort_events", num_events),
            num_events,
            |b, &num_events| {
                let mut events = Vec::new();
                for i in 0..num_events {
                    let process_id = (i % 3) as u64;
                    let timestamp = (num_events - i) as u64; // Reverse order
                    events.push(Event::new_internal(
                        i as u64,
                        process_id,
                        timestamp,
                        format!("event_{}", i)
                    ));
                }
                
                b.iter(|| {
                    let mut events_copy = events.clone();
                    TotalOrdering::sort_events(black_box(&mut events_copy));
                    black_box(events_copy);
                });
            },
        );
    }
    
    group.finish();
}

fn bench_mutual_exclusion(c: &mut Criterion) {
    let mut group = c.benchmark_group("mutual_exclusion");
    
    for num_processes in [3, 5, 10, 20].iter() {
        group.bench_with_input(
            BenchmarkId::new("request_resource", num_processes),
            num_processes,
            |b, &num_processes| {
                let processes: Vec<ProcessId> = (0..num_processes).collect();
                let mut mutex = DistributedMutualExclusion::new(1, processes);
                
                b.iter(|| {
                    let messages = mutex.request_resource();
                    black_box(messages);
                });
            },
        );
    }
    
    // Benchmark resource granting check
    group.bench_function("is_granted_resource", |b| {
        let processes = vec![0, 1, 2];
        let mut mutex = DistributedMutualExclusion::new(1, processes);
        let _ = mutex.request_resource();
        
        b.iter(|| {
            black_box(mutex.is_granted_resource());
        });
    });
    
    group.finish();
}

fn bench_physical_clocks(c: &mut Criterion) {
    let mut group = c.benchmark_group("physical_clocks");
    
    // Benchmark clock reading
    group.bench_function("read_time", |b| {
        let clock = PhysicalClock::new(1, 1000.0, 1e-6);
        let physical_time = 1001.0;
        
        b.iter(|| {
            black_box(clock.read_time(black_box(physical_time)));
        });
    });
    
    // Benchmark clock adjustment
    group.bench_function("adjust_clock", |b| {
        let mut clock = PhysicalClock::new(1, 1000.0, 1e-6);
        
        b.iter(|| {
            clock.adjust_clock(black_box(1001.0), black_box(1000.5));
        });
    });
    
    // Benchmark synchronization bound calculation
    group.bench_function("calculate_sync_bound", |b| {
        let theorem = ClockSynchronizationTheorem::new(3, 1e-6, 1.0, 0.01, 0.001);
        
        b.iter(|| {
            black_box(theorem.calculate_epsilon_bound());
        });
    });
    
    group.finish();
}

fn bench_network_topology(c: &mut Criterion) {
    let mut group = c.benchmark_group("network_topology");
    
    for num_nodes in [5, 10, 20, 50].iter() {
        group.bench_with_input(
            BenchmarkId::new("calculate_diameter", num_nodes),
            num_nodes,
            |b, &num_nodes| {
                let mut topology = NetworkTopology::new();
                
                // Create ring topology
                for i in 0..num_nodes {
                    topology.add_process(i as u64);
                }
                for i in 0..num_nodes {
                    topology.add_arc(i as u64, ((i + 1) % num_nodes) as u64);
                }
                
                b.iter(|| {
                    black_box(topology.calculate_diameter());
                });
            },
        );
    }
    
    group.finish();
}

criterion_group!(
    benches,
    bench_logical_clock_operations,
    bench_happens_before_relation,
    bench_total_ordering,
    bench_mutual_exclusion,
    bench_physical_clocks,
    bench_network_topology
);

criterion_main!(benches);
