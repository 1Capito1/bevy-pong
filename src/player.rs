use avian2d::prelude::{Collider, CollisionEventsEnabled};
use bevy::{
    app::{AppExit, Plugin, Startup, Update},
    asset::{AssetServer, Assets},
    camera::Camera2d,
    ecs::{
        component::Component,
        query::With,
        system::{Commands, Res, ResMut, Single},
    },
    input::{ButtonInput, keyboard::KeyCode},
    math::{Vec2, Vec3, primitives::Rectangle},
    mesh::{Mesh, Mesh2d},
    sprite_render::{ColorMaterial, MeshMaterial2d},
    time::Time,
    transform::components::Transform,
};

use crate::{WindowLimits, components::shared::Speed};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, spawn)
            .add_systems(Update, handle_input);
    }
}

#[derive(Component)]
pub struct Player;

impl Player {
    pub const PADDLE_WIDTH: f32 = 17.0;
    pub const PADDLE_HEIGHT: f32 = 120.0;
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    asset_server: Res<AssetServer>,
    limits: Res<WindowLimits>,
) {
    commands.spawn(Camera2d::default());

    let start_pos = Vec3::new(-limits.width() / 2.0 + 50.0, 0.0, 0.0);

    commands.spawn((
        Player,
        Speed(250.0),
        Mesh2d(meshes.add(Rectangle::new(Player::PADDLE_WIDTH, Player::PADDLE_HEIGHT))),
        MeshMaterial2d(materials.add(asset_server.load("Player.png"))),
        Collider::rectangle(Player::PADDLE_WIDTH, Player::PADDLE_HEIGHT),
        Transform {
            translation: start_pos,
            scale: Vec3::new(-1.0, 1.0, 1.0),
            ..Default::default()
        },
        CollisionEventsEnabled,
    ));
}

fn handle_input(
    mut commands: Commands,
    query: Single<(&mut Transform, &Speed), With<Player>>,
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    limits: Res<WindowLimits>,
) {
    let (mut pos, speed) = query.into_inner();

    let dt = time.delta_secs();

    let mut dir = Vec3::ZERO;

    if input.pressed(KeyCode::KeyW) {
        dir.y += 1.0
    }
    if input.pressed(KeyCode::KeyS) {
        dir.y -= 1.0
    }
    if input.pressed(KeyCode::Escape) {
        commands.write_message(AppExit::Success);
    }

    if dir != Vec3::ZERO {
        pos.translation += dir.normalize() * speed.0 * dt;
    }

    let min = -limits.height() / 2.0 + (Player::PADDLE_HEIGHT / 2.0);
    let max = limits.height() / 2.0 - (Player::PADDLE_HEIGHT / 2.0);

    pos.translation.y = pos.translation.y.clamp(min, max);
    TcpListener
}
