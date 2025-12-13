mod state;
mod ui;
mod game;

use bevy::prelude::*;
use state::GameState;
use ui::UiPlugin;
use game::GamePlugin;

// Your settings/resources can go in their own module too if you like
#[derive(Resource, Debug, Component, PartialEq, Eq, Clone, Copy)]
pub enum DisplayQuality {
    Low,
    Medium,
    High,
}

#[derive(Resource, Debug, Component, PartialEq, Eq, Clone, Copy)]
pub struct Volume(pub u32);

pub const TEXT_COLOR: Color = Color::srgb(0.9, 0.9, 0.9);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(DisplayQuality::Medium)
        .insert_resource(Volume(7))
        .init_state::<GameState>()
        .add_systems(Startup, setup_camera)
        .add_plugins((
            UiPlugin,
            GamePlugin,
        ))
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(GameState::Menu),
        Camera3d::default(),
    ));
}
