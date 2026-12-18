use bevy::{prelude::*};
pub struct RunPlugin;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
enum GameState {
    #[default]
    Setup,
    Playing,
    GameOver,
}

// helper to change game state
fn transition_to_playing(mut app_state: ResMut<NextState<GameState>>) {
    app_state.set(GameState::Playing);
}

impl Plugin for RunPlugin {
    fn build(&self, app: &mut App) {
      // --- SETUP ---
      app.insert_resource(GameData::default());
        // .add_systems(PreStartup, setup_screen)
        // .init_state::<GameState>()
      // --- SETUP ---
        /* .init_state::<GameState>()
        .add_systems(OnEnter(GameState::Setup), setup)
        .add_systems(
            Update,
            transition_to_playing.run_if(in_state(GameState::Setup)),
        ) */
      
      // --- PLAYING ---
      /*.add_systems(OnEnter(GameState::Playing), run_game)
      .add_systems(Update,(
              // running game systems
              )
              .run_if(in_state(GameState::Playing)),) */
      
      // --- GAMEOVER ---
      /* .add_systems(OnEnter(GameState::GameOver), gameover_setup)
      .add_systems(
          Update,
          gameover_system.run_if(in_state(GameState::GameOver)),
      ) */
    }
}
fn setup(){

}
fn run_game(){

}

#[derive(Resource)]
pub struct GameData {
    //board: Board,
    //moving_brick: BrickShape,
    //moving_orig: Dot,
    //next_brick: BrickShape,
    freeze: bool,
    deleted_lines: u32,
    score: u32,
    lines: u32,
    level: u32,
    //keyboard_timer: Timer,
    //falling_timer: Timer,
}
impl GameData {
    fn reset(&mut self) {
        //self.board.clear();
        self.freeze = false;
        self.deleted_lines = 0;
        self.score = 0;
        self.lines = 0;
        self.level = 0;
        //self.keyboard_timer = Timer::from_seconds(consts::TIMER_KEY_SECS, TimerMode::Repeating);
        //self.falling_timer = Timer::from_seconds(consts::TIMER_FALLING_SECS, TimerMode::Repeating);
    }
}
impl Default for GameData {
    fn default() -> Self {
        Self {
            //board: Board::default(),
            //moving_brick: BrickShape::rand(),
            //moving_orig: consts::BRICK_START_DOT,
            //next_brick: BrickShape::rand(),
            freeze: false,
            //keyboard_timer: Timer::from_seconds(consts::TIMER_KEY_SECS, TimerMode::Repeating),
            //falling_timer: Timer::from_seconds(consts::TIMER_FALLING_SECS, TimerMode::Repeating),
            deleted_lines: 0,
            score: 0,
            lines: 0,
            level: 0,
        }
    }
}