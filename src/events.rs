use std::collections::VecDeque;

pub struct EventQueue {
    events: VecDeque<Event>,
}

impl Default for EventQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl EventQueue {
    pub fn new() -> Self {
        Self {
            events: VecDeque::new(),
        }
    }

    pub fn push(&mut self, event: Event) {
        self.events.push_back(event);
    }

    pub fn pop(&mut self) -> Option<Event> {
        self.events.pop_front()
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    EntityDied { entity_id: crate::entities::EntityId },
    Pollination {
        pollinator_id: crate::entities::EntityId,
        plant_id: crate::entities::EntityId,
    },
    Predation {
        predator_id: crate::entities::EntityId,
        prey_id: crate::entities::EntityId,
    },
    Reproduction {
        entity_id: crate::entities::EntityId,
        offspring: u32,
    },
    Rainfall { x: f64, y: f64, intensity: f64 },
}
