use avian2d::prelude::{Collider, CollisionEventsEnabled};
use bevy::{
    app::{Plugin, Startup},
    ecs::{
        component::Component,
        system::{Commands, Res},
    },
    math::Vec3,
    transform::components::Transform,
};

use crate::WindowLimits;

#[derive(Component)]
pub struct Scene;

pub fn spawn(mut commands: Commands, limits: Res<WindowLimits>) {
    const OFFSET: f32 = 40.0;
    // top
    let top = Vec3::new(0.0, limits.height() / 2.0 + OFFSET, 0.0);
    commands.spawn((
        Scene,
        Collider::rectangle(limits.width(), 1.0),
        CollisionEventsEnabled,
        Transform {
            translation: top,
            ..Default::default()
        },
    ));

    let bottom = Vec3::new(0.0, -limits.height(), 0.0);

    commands.spawn((
        Scene,
        Collider::rectangle(limits.width(), 1.0),
        CollisionEventsEnabled,
        Transform {
            translation: bottom,
            ..Default::default()
        },
    ));
}

pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, spawn);
    }
}
