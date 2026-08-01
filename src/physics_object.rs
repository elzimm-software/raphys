use std::fmt::Debug;
use crate::view::View;

mod line;
mod circle;
mod rectangle;
mod normal;
mod polygon;
mod composition;

pub type PhysicsObjectID = u64;

pub trait PhysicsObject: View + Debug {

}