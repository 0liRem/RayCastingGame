#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GameState {
    MainMenu,
    LevelSelect, 
    Settings,
    Playing,
    Paused,
    GameOver,
    Victory,
}

impl GameState {
    pub fn is_menu_state(&self) -> bool {
        matches!(self, GameState::MainMenu | GameState::Settings | GameState::LevelSelect)
    }

    pub fn is_playing(&self) -> bool {
        matches!(self, GameState::Playing)
    }

    pub fn can_pause(&self) -> bool {
        matches!(self, GameState::Playing)
    }
}