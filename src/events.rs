use std::f32::consts::{FRAC_PI_3, FRAC_PI_4};

use crate::ball::{Ball, Direction};
use avian2d::prelude::CollisionStart;
use bevy::{
    ecs::{
        observer::On,
        query::With,
        system::{Query, Single},
    },
    math::Vec3,
    transform::components::Transform,
};

use crate::player::Player;

pub fn handle_collision(
    collisions: On<CollisionStart>,
    mut player_query: Query<&Transform, With<Player>>,
    ball_query: Single<(&Transform, &mut Direction), With<Ball>>,
) {
    let ball_collider = collisions.collider1;
    let other_collider = collisions.collider2;

    if player_query.contains(other_collider) {
        const MAX_ANGLE: f32 = FRAC_PI_4;
        let mut ball = ball_query.into_inner();

        let ball_center = ball.0.translation;
        let player_center = player_query
            .single_mut()
            .expect("Only one player exists")
            .translation;

        let mut dir = ball_center - player_center;
        dir = dir.normalize();

        let mut angle = dir.y.atan2(dir.x);
        angle = angle.clamp(-MAX_ANGLE, MAX_ANGLE);
        ball.1.0 = Vec3::new(angle.cos(), angle.sin(), 0.0);
    }
}
