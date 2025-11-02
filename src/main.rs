mod ball;
mod components;
mod events;
mod player;
mod scene;
mod world_bounds;

use avian2d::{PhysicsPlugins, prelude::PhysicsDebugPlugin};
use bevy::{
    log::{Level, LogPlugin},
    prelude::*,
};

use crate::{ball::BallPlugin, player::PlayerPlugin, scene::ScenePlugin};

#[derive(Resource)]
struct WindowLimits(f32, f32);

impl WindowLimits {
    fn new() -> Self {
        let window = Window {
            ..Default::default()
        };

        let height = window.resolution.height();
        let width = window.resolution.width();

        WindowLimits::from((width, height))
    }

    pub(crate) fn update_window_limits(mut limits: ResMut<Self>) {
        let window = Window {
            ..Default::default()
        };
        limits.0 = window.resolution.width();
        limits.1 = window.resolution.height();
    }

    fn height(&self) -> f32 {
        self.1
    }

    fn set_height(&mut self, height: f32) {
        self.1 = height;
    }

    fn width(&self) -> f32 {
        self.0
    }

    fn set_width(&mut self, width: f32) {
        self.0 = width;
    }
}

impl From<(f32, f32)> for WindowLimits {
    fn from(value: (f32, f32)) -> Self {
        Self {
            0: value.0,
            1: value.1,
        }
    }
}

struct SetupPlugin;

impl Plugin for SetupPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(WindowLimits::new());
        app.add_systems(Update, WindowLimits::update_window_limits);
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(LogPlugin {
            level: Level::INFO,
            filter: "info,bevy=error,wgpu_core=error,wgpu_hal=error".into(),
            ..Default::default()
        }))
        .add_plugins(PhysicsPlugins::default())
        .add_plugins(SetupPlugin)
        .add_plugins(PhysicsDebugPlugin)
        .add_plugins(ScenePlugin)
        .add_plugins(PlayerPlugin)
        .add_plugins(BallPlugin)
        .run();
}
