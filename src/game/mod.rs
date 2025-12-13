use bevy::{
    color::palettes::basic::{BLUE, LIME},
    prelude::*,
};

use rand::Rng;

use super::{DisplayQuality, GameState, Volume, TEXT_COLOR};

fn generate_board(game: &mut Game, width: usize, height: usize) {
    let mut rng = rand::thread_rng();
    game.board.clear();
    game.board.reserve(height);

    for _y in 0..height {
        let mut row = Vec::with_capacity(width);
        for _x in 0..width {
            // 30% chance of wall, 70% floor
            let kind = if rng.r#gen::<f32>() < 0.3 {
                CellKind::Wall
            } else {
                CellKind::Floor
            };
            row.push(Cell { kind });
        }
        game.board.push(row);
    }
}

// This plugin will contain the game. In this case, it's just be a screen that will
// display the current settings for 5 seconds before returning to the menu
pub struct GamePlugin;
impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Game>()
           .add_systems(OnEnter(GameState::Game), game_setup)
           .add_systems(Update, game.run_if(in_state(GameState::Game)));
    }
}

// Tag component used to tag entities added on the game screen
#[derive(Component)]
struct OnGameScreen;

#[derive(Default)]
struct Player {
    entity: Option<Entity>,
    x: f64,
    y: f64,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum CellKind {
    Wall,
    Floor,
    Lava,
}

struct Cell {
    kind: CellKind,
}

#[derive(Resource, Default)]
struct Game {
    board: Vec<Vec<Cell>>,
    player: Player,
}

fn game_setup(
    mut commands: Commands,
    mut game: ResMut<Game>,
    asset_server: Res<AssetServer>,
) {
    game.player.x = 0.0;
    game.player.y = 0.0;

    let width = 16;
    let height = 16;
    generate_board(&mut game, width, height);

    commands.spawn((
        DespawnOnExit(GameState::Game),
        Camera3d::default(),
        Transform::from_xyz(width as f32 / 2.0, 15.0, -15.0)
            .looking_at(
                Vec3::new(width as f32 / 2.0, 0.0, height as f32 / 2.0),
                Vec3::Y,
            ),
    ));

    commands.spawn((
        DespawnOnExit(GameState::Game),
        PointLight {
            intensity: 2000.0,
            shadows_enabled: true,
            range: 100.0,
            ..default()
        },
        Transform::from_xyz(width as f32 / 2.0, 10.0, height as f32 / 2.0),
    ));

    let wall_scene =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("wall.glb"));

    for (y, row) in game.board.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            let x = x as f32;
            let y = y as f32;

            if cell.kind == CellKind::Wall {
                commands.spawn((
                    DespawnOnExit(GameState::Game),
                    Transform::from_xyz(x, 0.5, y),
                    SceneRoot(wall_scene.clone()),
                ));
            }
        }
    }
}

fn game(
    mut game_state: ResMut<NextState<GameState>>,
    mut game: ResMut<Game>,
) {
    
}
