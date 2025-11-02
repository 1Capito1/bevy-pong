use std::f32::consts::{FRAC_PI_3, FRAC_PI_4};

use crate::{
    ball::{Ball, Direction},
    scene::Scene,
};
use avian2d::prelude::CollisionStart;
use bevy::{
    ecs::{
        observer::On,
        query::With,
        system::{Query, Single},
        world::Mut,
    },
    log::info,
    math::Vec3,
    transform::components::Transform,
};

use crate::player::Player;

pub fn handle_collision(
    collisions: On<CollisionStart>,
    mut player_query: Query<&Transform, With<Player>>,
    bounds_query: Query<(), With<Scene>>,
    ball_query: Single<(&Transform, &mut Direction), With<Ball>>,
) {
    info!("Collision occured");
    let ball_collider = collisions.collider1;
    let other_collider = collisions.collider2;

    let mut ball = ball_query.into_inner();
    if player_query.contains(other_collider) {
        player_collision(&mut ball.1, ball.0, player_query);
    }
    if bounds_query.contains(other_collider) {
        let dir = &mut ball.1.0;
        *dir = dir.reflect(Vec3::new(0.0, 1.0, 0.0));
    }
}

fn player_collision(
    direction: &mut Mut<'_, Direction>,
    position: &Transform,
    mut player: Query<&Transform, With<Player>>,
) {
    const MAX_ANGLE: f32 = FRAC_PI_4;

    let ball_center = position.translation;
    let player_center = player
        .single_mut()
        .expect("Only one player exists")
        .translation;

    let mut dir = ball_center - player_center;
    dir = dir.normalize();

    let mut angle = dir.y.atan2(dir.x);
    angle = angle.clamp(-MAX_ANGLE, MAX_ANGLE);
    direction.0 = Vec3::new(angle.cos(), angle.sin(), 0.0);
}
