// lib.rs - Módulo principal que exporta todos los componentes

pub mod config;
pub mod player;
pub mod map;
pub mod menu;
pub mod renderer;
pub mod input;
pub mod game_state;
pub mod raycasting;
pub mod audio;
pub mod sprite; // Nuevo módulo de sprites
pub mod texture; // Ya existente

// Re-exportar los tipos más importantes para fácil acceso
pub use config::GameConfig;
pub use player::Player;
pub use map::Map;
pub use menu::Menu;
pub use game_state::GameState;
pub use input::KeyState;
pub use audio::AudioSystem;
pub use sprite::{Sprite, NPC, SpriteManager}; // Exportar tipos de sprites

// Constantes globales del juego
pub const FOV: f64 = std::f64::consts::PI / 3.0; // 60 grados
pub const HALF_FOV: f64 = FOV / 2.0;
pub const NUM_RAYS: usize = 120;
pub const MAX_DEPTH: f64 = 16.0;