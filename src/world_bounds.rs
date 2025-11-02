use bevy::{ecs::component::Component, math::primitives::Rectangle};

#[derive(Component)]
pub struct WorldBounds(pub Rectangle);
