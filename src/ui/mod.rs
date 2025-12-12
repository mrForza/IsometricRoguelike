// src/ui/mod.rs
use bevy::prelude::*;

mod splash;
mod menu;

pub use splash::SplashPlugin;
pub use menu::MenuPlugin;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        use crate::state::MenuState;

        app.init_state::<MenuState>()
           .add_plugins((
               SplashPlugin,
               MenuPlugin,
           ));
    }
}
