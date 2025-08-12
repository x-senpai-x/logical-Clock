use std::fmt;
use serde::{Deserialize, Serialize};

/// State Machine for general distributed synchronization
/// As described in the paper: set C of commands, set S of states, function e: C × S → S
#[derive(Debug, Clone)]
pub struct StateMachine<C, S> 
where 
    C: Clone + fmt::Debug,
    S: Clone + fmt::Debug,
{
    pub commands: Vec<C>,
    pub states: Vec<S>,
    pub current_state: S,
    /// We store the transition function as a function pointer for simplicity
    /// In a real implementation, this might be a trait object or enum
    pub transition_fn: Option<fn(&C, &S) -> S>,
}

impl<C, S> StateMachine<C, S> 
where 
    C: Clone + fmt::Debug,
    S: Clone + fmt::Debug,
{
    pub fn new(initial_state: S, transition_fn: fn(&C, &S) -> S) -> Self {
        Self {
            commands: Vec::new(),
            states: vec![initial_state.clone()],
            current_state: initial_state,
            transition_fn: Some(transition_fn),
        }
    }

    /// Execute a command and transition to new state
    pub fn execute_command(&mut self, command: C) -> Result<(), &'static str> {
        if let Some(transition_fn) = self.transition_fn {
            let new_state = transition_fn(&command, &self.current_state);
            self.commands.push(command);
            self.states.push(new_state.clone());
            self.current_state = new_state;
            Ok(())
        } else {
            Err("No transition function available")
        }
    }

    /// Get the current state
    pub fn get_current_state(&self) -> &S {
        &self.current_state
    }

    /// Get all executed commands
    pub fn get_commands(&self) -> &[C] {
        &self.commands
    }

    /// Get all states (including initial state)
    pub fn get_states(&self) -> &[S] {
        &self.states
    }

    /// Get the number of commands executed
    pub fn command_count(&self) -> usize {
        self.commands.len()
    }

    /// Reset the state machine to initial state
    pub fn reset(&mut self) {
        if let Some(initial_state) = self.states.first() {
            self.current_state = initial_state.clone();
            self.commands.clear();
            self.states.truncate(1);
        }
    }

    /// Set a new transition function
    pub fn set_transition_function(&mut self, transition_fn: fn(&C, &S) -> S) {
        self.transition_fn = Some(transition_fn);
    }
}

/// Example mutex state and commands for demonstration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MutexCommand {
    Request(u64), // Process ID
    Release(u64), // Process ID
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MutexState {
    pub queue: Vec<u64>,
    pub current_holder: Option<u64>,
}

impl MutexState {
    pub fn new() -> Self {
        Self {
            queue: Vec::new(),
            current_holder: None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty() && self.current_holder.is_none()
    }

    pub fn queue_length(&self) -> usize {
        self.queue.len()
    }
}

impl Default for MutexState {
    fn default() -> Self {
        Self::new()
    }
}

/// Transition function for mutex state machine
pub fn mutex_transition(command: &MutexCommand, state: &MutexState) -> MutexState {
    let mut new_state = state.clone();
    match command {
        MutexCommand::Request(pid) => {
            new_state.queue.push(*pid);
            if new_state.current_holder.is_none() {
                new_state.current_holder = new_state.queue.first().copied();
                if new_state.current_holder.is_some() {
                    new_state.queue.remove(0);
                }
            }
        },
        MutexCommand::Release(pid) => {
            if new_state.current_holder == Some(*pid) {
                new_state.current_holder = if new_state.queue.is_empty() {
                    None
                } else {
                    Some(new_state.queue.remove(0))
                };
            }
        },
    }
    new_state
}

/// Create a mutex state machine
pub fn create_mutex_state_machine() -> StateMachine<MutexCommand, MutexState> {
    StateMachine::new(MutexState::new(), mutex_transition)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_machine_creation() {
        let sm = create_mutex_state_machine();
        assert!(sm.get_current_state().is_empty());
        assert_eq!(sm.command_count(), 0);
    }

    #[test]
    fn test_mutex_request() {
        let mut sm = create_mutex_state_machine();
        
        sm.execute_command(MutexCommand::Request(1)).unwrap();
        assert_eq!(sm.get_current_state().current_holder, Some(1));
        assert_eq!(sm.get_current_state().queue_length(), 0);
    }

    #[test]
    fn test_mutex_queue() {
        let mut sm = create_mutex_state_machine();
        
        sm.execute_command(MutexCommand::Request(1)).unwrap();
        sm.execute_command(MutexCommand::Request(2)).unwrap();
        
        assert_eq!(sm.get_current_state().current_holder, Some(1));
        assert_eq!(sm.get_current_state().queue, vec![2]);
    }

    #[test]
    fn test_mutex_release() {
        let mut sm = create_mutex_state_machine();
        
        sm.execute_command(MutexCommand::Request(1)).unwrap();
        sm.execute_command(MutexCommand::Request(2)).unwrap();
        sm.execute_command(MutexCommand::Release(1)).unwrap();
        
        assert_eq!(sm.get_current_state().current_holder, Some(2));
        assert_eq!(sm.get_current_state().queue_length(), 0);
    }

    #[test]
    fn test_state_machine_reset() {
        let mut sm = create_mutex_state_machine();
        
        sm.execute_command(MutexCommand::Request(1)).unwrap();
        assert_eq!(sm.command_count(), 1);
        
        sm.reset();
        assert_eq!(sm.command_count(), 0);
        assert!(sm.get_current_state().is_empty());
    }
}
