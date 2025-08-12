# Logical Clocks Implementation

A Rust implementation of Leslie Lamport's seminal paper "Time, Clocks, and the Ordering of Events in a Distributed System" (1978).

## Overview

This project implements the fundamental concepts from Lamport's paper:
- Logical clocks and happens-before relation (→)
- Total ordering extending partial ordering (⇒)
- Distributed mutual exclusion algorithm
- Physical clock synchronization
- State machines for distributed coordination

## Architecture

The project is organized as a Rust workspace with three main crates:

- **`lamport-core`** - Core algorithms and data structures
- **`lamport-sim`** - Async distributed system simulator using Tokio
- **`lamport-cli`** - Command-line interface for running simulations

## Paper Reference

📄 [Time, Clocks, and the Ordering of Events in a Distributed System](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/12/Time-Clocks-and-the-Ordering-of-Events-in-a-Distributed-System.pdf) - Leslie Lamport (1978)

## Workspace Structure

```
lamportlab/                    # Git root
├── Cargo.toml                 # workspace configuration
├── README.md                  # this file
├── crates/
│   ├── lamport-core/          # 📚 Core library: Events, Clocks, Ordering, Mutex algorithms
│   ├── lamport-sim/           # 🔄 Async simulator using tokio
│   ├── lamport-cli/           # 💻 CLI frontend for running simulations
│   └── lamport-web/           # 🌐 WASM web UI for interactive visualization
├── examples/                  # 📋 Scenario configs and example runs
├── benches/                   # ⚡ Criterion benchmarks
└── .github/workflows/         # 🔧 CI: tests, clippy, fmt, build, bench
```

## Quick Start

### Prerequisites

- Rust 1.70+ (2021 edition)
- For web UI: `wasm-pack` for building WebAssembly

### Building the Workspace

```bash
# Build all crates
cargo build --workspace

# Run tests
cargo test --workspace

# Run benchmarks
cargo bench --workspace
```

### Running Examples

```bash
# Basic logical clocks demonstration
cargo run --example basic_logical_clocks

# Mutual exclusion algorithm
cargo run --example mutual_exclusion

# Physical clock synchronization
cargo run --example physical_clocks

# Analyze a scenario file
cargo run -p lamport-cli -- analyze examples/scenario_config.json
```

### Using the CLI

```bash
# Run comprehensive simulation
cargo run -p lamport-cli -- comprehensive

# Logical clock simulation with 5 processes
cargo run -p lamport-cli -- logical-clock -p 5 -e 10

# Mutual exclusion with 4 processes
cargo run -p lamport-cli -- mutual-exclusion -p 4 -r 8

# Physical clock synchronization
cargo run -p lamport-cli -- physical-clock -p 3 -r 10 -d 0.000001
```

### Running the Simulator

```bash
# Run the async simulator
cargo run -p lamport-sim
```

## Core Concepts Implemented

### 1. Logical Clocks and Happens-Before Relation

```rust
use lamport_core::*;

let mut system = LogicalClockSystem::new();
system.add_process(1);
system.add_process(2);

// Events demonstrate causality and concurrency
let event1 = Event::new_internal(1, 1, 1, "p1".to_string());
let event2 = Event::new_message_send(2, 1, 2, 1, 2, "send to P2".to_string());

if system.happens_before(&event1, &event2) {
    println!("event1 → event2");
}
```

### 2. Total Ordering (⇒)

```rust
let mut events = vec![/* ... */];
TotalOrdering::sort_events(&mut events);
// Events now ordered by ⇒ relation
```

### 3. Distributed Mutual Exclusion

```rust
let processes = vec![0, 1, 2];
let mut mutex = DistributedMutualExclusion::new(1, processes);

// Request resource
let messages = mutex.request_resource();

// Check if granted
if mutex.is_granted_resource() {
    println!("Resource granted!");
}
```

### 4. Physical Clock Synchronization

```rust
let mut system = CompletePhysicalClockSystem::new(1e-6, 1.0, 0.01, 0.001);
system.add_process(1, 1000.0);
system.add_process(2, 1000.1);

let bound = system.calculate_synchronization_bound();
println!("Synchronization bound: {:.6} seconds", bound);
```

## Features

- ✅ **Complete Paper Implementation**: All algorithms from the original paper
- ✅ **Type Safety**: Leverages Rust's type system for correctness
- ✅ **Async Simulation**: Tokio-based simulator for realistic timing
- ✅ **Interactive CLI**: Command-line interface for experimentation
- ✅ **Web Visualization**: WASM-based web UI for educational purposes
- ✅ **Comprehensive Testing**: Unit tests and integration tests
- ✅ **Benchmarks**: Performance analysis with Criterion
- ✅ **Documentation**: Extensive docs with examples

## License

This project is licensed under either of:

- Apache License, Version 2.0
- MIT License

at your option.

## Acknowledgments

- Leslie Lamport for the foundational paper
- The Rust community for excellent async and WASM tooling