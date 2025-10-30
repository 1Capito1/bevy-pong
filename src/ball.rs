use avian2d::prelude::{Collider, CollisionEventsEnabled};
use bevy::{
    app::{Plugin, Startup, Update},
    asset::{AssetServer, Assets},
    camera::Camera2d,
    ecs::{
        component::Component,
        query::With,
        system::{Commands, Res, ResMut, Single},
    },
    math::{Vec2, Vec3, primitives::Circle},
    mesh::{Mesh, Mesh2d},
    sprite_render::{ColorMaterial, MeshMaterial2d},
    time::Time,
    transform::components::Transform,
};

use crate::{WindowLimits, components::shared::Speed, events::handle_collision};

#[derive(Component)]
pub struct Ball;

impl Ball {
    const RADIUS: f32 = 15.0;
}

#[derive(Component)]
pub struct Direction(pub(crate) Vec3);

pub struct BallPlugin;

impl Plugin for BallPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, spawn)
            .add_systems(Update, move_ball);
    }
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    asset_server: Res<AssetServer>,
    _limits: Res<WindowLimits>,
) {
    commands.spawn(Camera2d::default());

    let start_pos = Vec3::ZERO;
    commands
        .spawn((
            Ball,
            Direction(Vec3::NEG_X),
            Speed(250.0),
            Mesh2d(meshes.add(Circle::new(Ball::RADIUS))),
            MeshMaterial2d(materials.add(asset_server.load("Ball.png"))),
            Collider::circle(Ball::RADIUS),
            Transform {
                translation: start_pos,
                ..Default::default()
            },
            CollisionEventsEnabled,
        ))
        .observe(handle_collision);
}

fn move_ball(ball: Single<(&mut Transform, &Direction, &Speed), With<Ball>>, time: Res<Time>) {
    let (mut pos, direction, speed) = ball.into_inner();

    let dt = time.into_inner().delta_secs();

    pos.translation += direction.0 * speed.0 * dt;
}
