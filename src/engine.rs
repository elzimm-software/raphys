use std::collections::HashMap;
use crate::physics_object::{PhysicsObject, PhysicsObjectID};
use crate::view::View;

pub struct World {
    pub gravity: f64,
}

pub struct Engine {
    next_id: PhysicsObjectID,
    world: World,
    tracked_objects: HashMap<PhysicsObjectID, Box<dyn PhysicsObject>>
}

impl Engine {
    pub fn new() -> Self {
        Self {
            next_id: 0,
            world: World {
                gravity: 9.81,
            },
            tracked_objects: HashMap::new(),
        }
    }

    pub fn get_world(&mut self) -> &mut World {
        &mut self.world
    }

    pub fn track_object(&mut self, object: impl PhysicsObject + 'static) -> PhysicsObjectID {
        self.next_id += 1;
        self.tracked_objects.insert(self.next_id, Box::new(object));
        self.next_id
    }

    pub fn get_object(&self, id: PhysicsObjectID) -> Option<&dyn PhysicsObject> {
        self.tracked_objects.get(&id).map(|v| &**v)
    }

}

impl View for Engine {
    fn render(&self) {
        todo!()
    }
}
