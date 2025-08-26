// config.rs - Manejo de configuración del juego

use piston_window::*;

#[derive(Clone, Debug)]
pub struct GameConfig {
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub volume: f32,
    pub selected_resolution: usize,
    pub resolutions: Vec<(u32, u32)>,
}

impl GameConfig {
    pub fn new() -> Self {
        GameConfig {
            width: 800,
            height: 600,
            fullscreen: false,
            volume: 1.0,
            selected_resolution: 0,
            resolutions: vec![
                (800, 600),
                (1024, 768),
                (1280, 720),
                (1920, 1080),
            ],
        }
    }

    pub fn get_current_resolution(&self) -> (u32, u32) {
        self.resolutions[self.selected_resolution]
    }

    pub fn apply_resolution(&mut self) {
        let (w, h) = self.get_current_resolution();
        self.width = w;
        self.height = h;
    }

    pub fn create_window(&self) -> PistonWindow {
        let mut settings = WindowSettings::new(
            "Raycasting Game - Rust",
            [self.width, self.height],
        ).exit_on_esc(true)
         .resizable(false);

        if self.fullscreen {
            settings = settings.fullscreen(true);
        }

        settings.build().unwrap()
    }

    pub fn cycle_resolution(&mut self) {
        self.selected_resolution = (self.selected_resolution + 1) % self.resolutions.len();
        self.apply_resolution();
    }

    pub fn toggle_fullscreen(&mut self) {
        self.fullscreen = !self.fullscreen;
    }

    pub fn adjust_volume(&mut self, delta: f32) {
        self.volume = (self.volume + delta).clamp(0.0, 1.0);
    }

    pub fn cycle_volume(&mut self) {
        self.volume = if self.volume >= 1.0 { 0.0 } else { self.volume + 0.25 };
    }
}