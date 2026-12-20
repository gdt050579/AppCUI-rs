use appcui::prelude::*;

#[derive(SceneType, Copy, Clone)]
pub enum Screens {
    Menu,
    Play,
    End,
}

/// Values that more than one scene needs. The board itself lives in the play scene.
#[derive(SharedData)]
pub struct GameData {
    pub score: u32,
    pub lives: u8,
    pub level: u8,
    pub high_score: u32,
    pub won: bool,
}

impl GameData {
    pub fn new() -> Self {
        Self {
            score: 0,
            lives: 0,
            level: 1,
            high_score: 0,
            won: false,
        }
    }
}

pub type Ctx = appcui::scene::Context<GameData, Screens>;
