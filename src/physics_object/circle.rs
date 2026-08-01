use crate::physics_object::PhysicsObject;
use crate::view::View;

#[derive(Debug)]
pub struct Circle {
    
}

impl Circle {
    pub fn new() -> Self {
        Self {
            
        }
    }
}

impl View for Circle {
    fn render(&self) {
        todo!()
    }
}

impl PhysicsObject for Circle {
    
}