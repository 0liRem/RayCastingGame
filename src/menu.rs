// menu.rs - Sistema de menús

use crate::GameState;
#[derive(Debug, Clone)]
pub struct MenuOption {
    pub text: String,
    pub action: MenuAction,
}

#[derive(Debug, Clone)]
pub enum MenuAction {
    StartGame,
    OpenLevelSelect,
    OpenSettings,
    Exit,
    ChangeResolution,
    ToggleFullscreen,
    ChangeVolume,
    BackToMain,
    Pause,
    Resume,
    SelectLevel(usize), // Nueva acción para seleccionar nivel
}

#[derive(Debug, Clone)]
pub struct Menu {
    pub main_options: Vec<MenuOption>,
    pub level_select_options: Vec<MenuOption>, // Nuevo: opciones de selección de nivel
    pub settings_options: Vec<MenuOption>,
    pub pause_options: Vec<MenuOption>,
    pub selected: usize,
    pub available_levels: usize, // Número de niveles disponibles
}

impl Menu {
    pub fn new() -> Self {
        let mut menu = Menu {
            main_options: vec![
                MenuOption {
                    text: "Jugar".to_string(),
                    action: MenuAction::StartGame,
                },
                MenuOption {
                    text: "Seleccionar Nivel".to_string(),
                    action: MenuAction::OpenLevelSelect,
                },
                MenuOption {
                    text: "Configuración".to_string(),
                    action: MenuAction::OpenSettings,
                },
                MenuOption {
                    text: "Salir".to_string(),
                    action: MenuAction::Exit,
                },
            ],
            level_select_options: Vec::new(),
            settings_options: vec![
                MenuOption {
                    text: "Resolución".to_string(),
                    action: MenuAction::ChangeResolution,
                },
                MenuOption {
                    text: "Pantalla completa".to_string(),
                    action: MenuAction::ToggleFullscreen,
                },
                MenuOption {
                    text: "Volumen".to_string(),
                    action: MenuAction::ChangeVolume,
                },
                MenuOption {
                    text: "Volver".to_string(),
                    action: MenuAction::BackToMain,
                },
            ],
            pause_options: vec![
                MenuOption {
                    text: "Reanudar".to_string(),
                    action: MenuAction::Resume,
                },
                MenuOption {
                    text: "Configuración".to_string(),
                    action: MenuAction::OpenSettings,
                },
                MenuOption {
                    text: "Menú Principal".to_string(),
                    action: MenuAction::BackToMain,
                },
            ],
            selected: 0,
            available_levels: 2, // Por defecto 2 niveles
        };
        
        // Inicializar opciones de selección de nivel
        menu.update_level_options();
        
        menu
    }

    
    pub fn next_option(&mut self, state: GameState) {
        let options = self.get_options(state);
        self.selected = (self.selected + 1) % options.len();
    }

    pub fn prev_option(&mut self, state: GameState) {
        let options = self.get_options(state);
        self.selected = (self.selected + options.len() - 1) % options.len();
    }
    pub fn reset_selection(&mut self) {
        self.selected = 0;
    }

    pub fn get_selected_index(&self) -> usize {
        self.selected
    }
    pub fn get_current_action(&self, state: GameState) -> Option<MenuAction> {
        let options = self.get_options(state);
        if self.selected < options.len() {
            Some(options[self.selected].action.clone())
        } else {
            None
        }
    }
    pub fn update_level_options(&mut self) {
        self.level_select_options.clear();
        
        // Añadir opciones para cada nivel disponible
        for i in 1..=self.available_levels {
            self.level_select_options.push(MenuOption {
                text: format!("Nivel {}", i),
                action: MenuAction::SelectLevel(i - 1), // Índice base 0
            });
        }
        
        // Añadir opción para volver
        self.level_select_options.push(MenuOption {
            text: "Volver".to_string(),
            action: MenuAction::BackToMain,
        });
    }

    pub fn set_available_levels(&mut self, count: usize) {
        self.available_levels = count;
        self.update_level_options();
    }

    pub fn get_options(&self, state: GameState) -> &Vec<MenuOption> {
        match state {
            GameState::MainMenu => &self.main_options,
            GameState::LevelSelect => &self.level_select_options,
            GameState::Settings => &self.settings_options,
            GameState::Paused => &self.pause_options,
            _ => &self.main_options,
        }
    }

    pub fn get_title(&self, state: GameState) -> &'static str {
        match state {
            GameState::MainMenu => "MENÚ PRINCIPAL",
            GameState::LevelSelect => "SELECCIONAR NIVEL",
            GameState::Settings => "CONFIGURACIÓN",
            GameState::Paused => "PAUSA",
            _ => "JUEGO",
        }
    }
}