use crate::Event;
use std::cmp::Ordering;

/// Total ordering relation ⇒ that extends the partial ordering →
/// a ⇒ b if and only if either:
/// (i) Ci(a) < Cj(b) or 
/// (ii) Ci(a) = Cj(b) and Pi < Pj
/// where a is event in Pi and b is event in Pj
#[derive(Debug)]
pub struct TotalOrdering;

impl TotalOrdering {
    /// Compare events using the ⇒ relation
    pub fn compare(a: &Event, b: &Event) -> Ordering {
        match a.logical_timestamp.cmp(&b.logical_timestamp) {
            Ordering::Less => Ordering::Less,
            Ordering::Greater => Ordering::Greater,
            Ordering::Equal => a.process_id.cmp(&b.process_id),
        }
    }

    /// Sort events according to total ordering ⇒
    pub fn sort_events(events: &mut [Event]) {
        events.sort_by(Self::compare);
    }

    /// Check if the total ordering extends the happens-before relation
    /// If a → b then a ⇒ b must hold
    pub fn extends_happens_before(system: &crate::LogicalClockSystem, events: &[Event]) -> bool {
        for i in 0..events.len() {
            for j in i+1..events.len() {
                let a = &events[i];
                let b = &events[j];
                if system.happens_before(a, b)
                    && Self::compare(a, b) != Ordering::Less {
                        return false;
                    }
            }
        }
        true
    }

    /// Get events in total order
    pub fn get_total_order(mut events: Vec<Event>) -> Vec<Event> {
        Self::sort_events(&mut events);
        events
    }

    /// Check if event a precedes event b in total order
    pub fn precedes(a: &Event, b: &Event) -> bool {
        Self::compare(a, b) == Ordering::Less
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::Event;

    #[test]
    fn test_total_ordering_by_timestamp() {
        let event1 = Event::new_internal(1, 1, 1, "first".to_string());
        let event2 = Event::new_internal(2, 2, 2, "second".to_string());
        
        assert_eq!(TotalOrdering::compare(&event1, &event2), Ordering::Less);
        assert_eq!(TotalOrdering::compare(&event2, &event1), Ordering::Greater);
    }

    #[test]
    fn test_total_ordering_by_process_id() {
        let event1 = Event::new_internal(1, 1, 5, "p1".to_string());
        let event2 = Event::new_internal(2, 2, 5, "p2".to_string());
        
        assert_eq!(TotalOrdering::compare(&event1, &event2), Ordering::Less);
        assert_eq!(TotalOrdering::compare(&event2, &event1), Ordering::Greater);
    }

    #[test]
    fn test_sort_events() {
        let mut events = vec![
            Event::new_internal(3, 2, 5, "third".to_string()),
            Event::new_internal(1, 1, 3, "first".to_string()),
            Event::new_internal(2, 1, 5, "second".to_string()),
        ];
        
        TotalOrdering::sort_events(&mut events);
        
        assert_eq!(events[0].id, 1); // timestamp 3
        assert_eq!(events[1].id, 2); // timestamp 5, process 1
        assert_eq!(events[2].id, 3); // timestamp 5, process 2
    }
}
