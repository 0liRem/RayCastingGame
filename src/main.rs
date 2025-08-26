use piston_window::*;

// Importar todos los mÃ³dulos del juego
mod config;
mod player;
mod map;
mod menu;
mod renderer;
mod input;
mod game_state;
mod raycasting;
mod audio; 
mod sprite; 
mod sprite_loader;
mod texture; 
// Re-exportar tipos principales
use config::GameConfig;
use player::Player;
use map::Map;
use menu::{Menu, MenuAction};
use renderer::Renderer;
use input::InputHandler;
use game_state::GameState;
use raycasting::RaycastEngine;
use audio::AudioSystem;
use sprite::SpriteManager;
use sprite_loader::load_sprites_into_manager;

// Constantes globales
const FOV: f64 = std::f64::consts::PI / 3.0; // 60 grados
const HALF_FOV: f64 = FOV / 2.0;
const NUM_RAYS: usize = 120;
const MAX_DEPTH: f64 = 16.0;

struct GameContext {
    config: GameConfig,
    player: Player,
    map_manager: map::MapManager, // Cambiado de Map a MapManager
    menu: Menu,
    renderer: Renderer,
    input_handler: InputHandler,
    raycast_engine: RaycastEngine,
    audio_system: Option<AudioSystem>,
    game_state: GameState,
    need_window_recreate: bool,
    last_footstep_time: std::time::Instant,
    footstep_interval: std::time::Duration,
    sprite_manager: SpriteManager,
    last_update_time: std::time::Instant,
    selected_level: usize,
    texture_manager: texture::TextureManager,
}

impl GameContext {
    fn new() -> Self {
        let config = GameConfig::new();
        let map_manager = map::MapManager::new(); // Usar MapManager
        let player_start = map_manager.get_current_map().spawn_point;
        let player = Player::new(player_start.0, player_start.1);
        
        let mut menu = Menu::new();
        menu.set_available_levels(map_manager.maps.len());
        let renderer = Renderer::new();
        let input_handler = InputHandler::new();
        let raycast_engine = RaycastEngine::new(MAX_DEPTH);
        let mut sprite_manager = SpriteManager::new();
        let texture_manager = texture::TextureManager::new();
        // Configurar el nivel inicial
        sprite_manager.setup_level1();

        let audio_system = match AudioSystem::new() {
            Ok(mut audio) => {
                audio.set_volume(config.volume);
                Some(audio)
            },
            Err(e) => {
                println!("⚠️ No se pudo inicializar el sistema de audio: {}", e);
                None
            }
        };
        
        GameContext {
            config,
            player,
            map_manager, // Usar map_manager en lugar de map
            menu,
            renderer,
            input_handler,
            raycast_engine,
            audio_system,
            game_state: GameState::MainMenu,
            need_window_recreate: false,
            last_footstep_time: std::time::Instant::now(),
            footstep_interval: std::time::Duration::from_millis(400),
            sprite_manager,
            last_update_time: std::time::Instant::now(),
            selected_level: 0,
            texture_manager,
        }
    }

    fn load_audio_assets(&mut self, assets_path: &std::path::Path) {
        if let Some(ref mut audio) = self.audio_system {
            let sounds_path = assets_path.join("Sound");
            let music_path = sounds_path.join("Music");
            let effects_path = sounds_path.join("Effects");
            
            // Cargar mÃºsica
            let op_music = music_path.join("OP.ogg");
            if op_music.exists() {
                if let Err(e) = audio.load_sound("background_music", op_music.to_str().unwrap()) {
                    println!("Error cargando mÃºsica de fondo: {}", e);
                }
            }
            
            // Cargar efectos de sonido
            let sound_files = [
                ("menu_back", "back_001.ogg"),
                ("menu_click", "click_002.ogg"),
                ("menu_confirm", "confirmation_001.ogg"),
                ("footstep", "footstep01.ogg"),
            ];
            
            for (name, file) in sound_files.iter() {
                let sound_path = effects_path.join(file);
                if sound_path.exists() {
                    if let Err(e) = audio.load_sound(name, sound_path.to_str().unwrap()) {
                        println!("Error cargando sonido {}: {}", name, e);
                    }
                }
            }
            
            
        }
    }

    fn play_sound(&mut self, name: &str, looped: bool) {
        if let Some(ref mut audio) = self.audio_system {
            let assets_path = find_folder::Search::ParentsThenKids(3, 3)
                .for_folder("assets")
                .ok();
            
            if let Some(assets) = assets_path {
                let file_path = match name {
                    "background_music" => assets.join("Sound/Music/OP.ogg"),
                    "menu_back" => assets.join("Sound/Effects/back_001.ogg"),
                    "menu_click" => assets.join("Sound/Effects/click_002.ogg"),
                    "menu_confirm" => assets.join("Sound/Effects/confirmation_001.ogg"),
                    "footstep" => assets.join("Sound/Effects/footstep01.ogg"),
                    _ => return,
                };
                
                if let Some(path_str) = file_path.to_str() {
                    audio.play(name, path_str, looped);
                }
            }
        }
    }
    fn start_level(&mut self, level_index: usize) {
        // Cambiar al nivel seleccionado
        self.map_manager.current_map = level_index;
        let current_map = self.map_manager.get_current_map();
        
        // Reiniciar jugador en la posición de spawn del nivel
        let spawn_point = current_map.spawn_point;
        self.player.set_position(spawn_point.0, spawn_point.1);
        self.player.angle = 0.0;
        self.input_handler = InputHandler::new();
    
        // Configurar sprites según el nivel
        match level_index {
            0 => self.sprite_manager.setup_level1(),
            1 => self.sprite_manager.setup_level2(),
            _ => self.sprite_manager.setup_level1(), // Por defecto nivel 1
        }
        
        self.game_state = GameState::Playing;
        
    }

    fn stop_sound(&mut self, name: &str) {
        if let Some(ref mut audio) = self.audio_system {
            audio.stop(name);
        }
    }

    fn update_audio_volume(&mut self) {
        if let Some(ref mut audio) = self.audio_system {
            audio.set_volume(self.config.volume);
        }
    }

    fn handle_menu_action(&mut self, action: MenuAction, window: &mut PistonWindow) {
        match action {
            MenuAction::StartGame => {
                self.play_sound("menu_confirm", false);
                self.stop_sound("background_music");
                self.start_level(self.selected_level);
                window.set_capture_cursor(true);
            },
            MenuAction::OpenLevelSelect => {
                self.play_sound("menu_click", false);
                self.game_state = GameState::LevelSelect;
                self.menu.reset_selection();
            },
            MenuAction::SelectLevel(level_index) => {
                self.play_sound("menu_confirm", false);
                self.selected_level = level_index;
                self.game_state = GameState::MainMenu;
                self.menu.reset_selection();
                
                // Mostrar confirmación del nivel seleccionado
                println!("✅ Nivel {} seleccionado", level_index + 1);
            },
            MenuAction::OpenSettings => {
                self.play_sound("menu_click", false);
                self.game_state = GameState::Settings;
                self.menu.reset_selection();
            },
            MenuAction::Exit => {
                self.play_sound("menu_back", false);
                std::process::exit(0);
            },
            MenuAction::ChangeResolution => {
                self.play_sound("menu_click", false);
                self.config.cycle_resolution();
                self.need_window_recreate = true;
            },
            MenuAction::ToggleFullscreen => {
                self.play_sound("menu_click", false);
                self.config.toggle_fullscreen();
                self.need_window_recreate = true;
            },
            MenuAction::ChangeVolume => {
                self.play_sound("menu_click", false);
                self.config.cycle_volume();
                self.update_audio_volume();
            },
            MenuAction::BackToMain => {
                self.play_sound("menu_back", false);
                if self.game_state == GameState::Settings {
                    // Si venimos de configuraciÃ³n, iniciar mÃºsica de fondo
                    self.play_sound("background_music", true);
                }
                self.game_state = GameState::MainMenu;
                self.menu.reset_selection();
                window.set_capture_cursor(false);
            },
            MenuAction::Pause => {
                if self.game_state == GameState::Playing {
                    self.play_sound("menu_click", false);
                    self.game_state = GameState::Paused;
                    window.set_capture_cursor(false);
                }
            },
            MenuAction::Resume => {
                if self.game_state == GameState::Paused {
                    self.play_sound("menu_confirm", false);
                    self.game_state = GameState::Playing;
                    window.set_capture_cursor(true);
                }
            },
        }
    }

    fn update_game_logic(&mut self, e: &Event) {
    if !self.game_state.is_playing() {
        return;
    }

    // Calcular delta time
    let now = std::time::Instant::now();
    let delta_time = now.duration_since(self.last_update_time).as_secs_f64();
    self.last_update_time = now;

    let player_was_moving = self.input_handler.keys.has_movement_input();

    // Verificar victoria - usar referencia
   let victory_check_coords = {
        let current_map = self.map_manager.get_current_map_ref();
        let player_x = self.player.x as usize;
        let player_y = self.player.y as usize;
        
        // Verificar las celdas adyacentes al jugador
        let directions = [
            (0, 1), (1, 0), (0, -1), (-1, 0),  // Cardinales
            (1, 1), (1, -1), (-1, 1), (-1, -1) // Diagonales
        ];

        let mut victory_found = false;
        for (dx, dy) in directions.iter() {
            let check_x = (player_x as isize + dx) as usize;
            let check_y = (player_y as isize + dy) as usize;

            if check_x < current_map.height && check_y < current_map.width {
                if current_map.is_victory_wall(check_x, check_y) {
                    victory_found = true;
                    break;
                }
            }
        }
        victory_found
    };

    // Si se encontró victoria, activarla (esto muta self)
    if victory_check_coords {
        self.trigger_victory();
    }

    // Resto del código sin cambios...
    let (forward, strafe) = self.input_handler.get_movement_vector();

    let (forward, strafe) = self.input_handler.get_movement_vector();
    let rotation_input = self.input_handler.get_rotation();
    
    let speed_multiplier = if self.input_handler.is_running() { 2.0 } else { 1.0 };
    
    let mut player_moved = false;
    
    if forward != 0.0 {
        let steps = (forward.abs() * speed_multiplier) as usize + 1;
        for _ in 0..steps {
            let current_map = self.map_manager.get_current_map_ref();
            if forward > 0.0 {
                self.player.move_forward(current_map);
            } else {
                self.player.move_backward(current_map);
            }
        }
        player_moved = true;
    }
    
    if strafe != 0.0 {
        let steps = (strafe.abs() * speed_multiplier) as usize + 1;
        for _ in 0..steps {
            let current_map = self.map_manager.get_current_map_ref();
            if strafe > 0.0 {
                self.player.strafe_right(current_map);
            } else {
                self.player.strafe_left(current_map);
            }
        }
        player_moved = true;
    }
    
    // Aplicar rotación con teclado
    if rotation_input != 0.0 {
        self.player.rotate(rotation_input);
    }
    
    // Rotación con mouse
    if let Some(args) = e.mouse_relative_args() {
        self.player.angle += args[0] * self.input_handler.mouse_sensitivity;
    }
    
    // Actualizar sprites - obtener el mapa en un scope separado
    {
        let current_map = self.map_manager.get_current_map_ref();
        self.sprite_manager.update(current_map, &self.player, delta_time, &self.raycast_engine);
    }
    
    // Reproducir sonido de pasos
    if player_moved && player_was_moving {
        let now = std::time::Instant::now();
        if now.duration_since(self.last_footstep_time) >= self.footstep_interval {
            self.play_sound("footstep", false);
            self.last_footstep_time = now;
        }
    }

    // Limpiar sonidos terminados
    if let Some(ref mut audio) = self.audio_system {
        audio.cleanup_finished();
    }
}

        fn handle_input(&mut self, e: &Event, window: &mut PistonWindow) {
        if let Some(Button::Keyboard(key)) = e.press_args() {
            match self.game_state {
                GameState::Victory => {
                    // Manejar input durante la pantalla de victoria
                    match key {
                        Key::Return => {
                            if self.map_manager.current_map + 1 < self.map_manager.maps.len() {
                                // Ir al siguiente nivel
                                self.selected_level = self.map_manager.current_map + 1;
                                self.start_level(self.selected_level);
                            } else {
                                // Volver al menú principal
                                self.game_state = GameState::MainMenu;
                                self.play_sound("background_music", true);
                                window.set_capture_cursor(false);
                            }
                        },
                        Key::Escape => {
                            // Volver al menú principal
                            self.game_state = GameState::MainMenu;
                            self.play_sound("background_music", true);
                            window.set_capture_cursor(false);
                        },
                        _ => {}
                    }
                },
                GameState::MainMenu | GameState::LevelSelect | GameState::Settings | GameState::Paused => {
                    match key {
                        Key::Up => {
                            self.play_sound("menu_click", false);
                            self.menu.prev_option(self.game_state);
                        },
                        Key::Down => {
                            self.play_sound("menu_click", false);
                            self.menu.next_option(self.game_state);
                        },
                        Key::Return => {
                            if let Some(action) = self.menu.get_current_action(self.game_state) {
                                self.handle_menu_action(action, window);
                            }
                        },
                        Key::Escape => {
                            match self.game_state {
                                GameState::LevelSelect | GameState::Settings => {
                                    self.play_sound("menu_back", false);
                                    self.game_state = GameState::MainMenu;
                                    self.menu.reset_selection();
                                    self.play_sound("background_music", true);
                                },
                                GameState::Paused => {
                                    self.play_sound("menu_back", false);
                                    self.game_state = GameState::Playing;
                                    window.set_capture_cursor(true);
                                },
                                _ => {}
                            }
                        },
                        _ => {}
                    }
                },
                GameState::Playing => {
                    match key {
                        Key::Escape => {
                            self.play_sound("menu_click", false);
                            self.game_state = GameState::Paused;
                            window.set_capture_cursor(false);
                            self.menu.reset_selection();
                        },
                        Key::Tab => {
                            self.renderer.toggle_minimap();
                        },
                        _ => {
                            self.input_handler.handle_key_press(key);
                        }
                    }
                },
                _ => {}
            }
        }

        if let Some(Button::Keyboard(key)) = e.release_args() {
            if self.game_state.is_playing() {
                self.input_handler.handle_key_release(key);
            }
        }
    }

 fn check_victory(&mut self, map: &Map) {
        let player_x = self.player.x as usize;
        let player_y = self.player.y as usize;

        // Verificar las celdas adyacentes al jugador
        let directions = [
            (0, 1), (1, 0), (0, -1), (-1, 0),  // Cardinales
            (1, 1), (1, -1), (-1, 1), (-1, -1) // Diagonales
        ];

        for (dx, dy) in directions.iter() {
            let check_x = (player_x as isize + dx) as usize;
            let check_y = (player_y as isize + dy) as usize;

            if check_x < map.height && check_y < map.width {
                if map.is_victory_wall(check_x, check_y) {
                    self.trigger_victory();
                    return;
                }
            }
        }
    }

    fn trigger_victory(&mut self) {
        self.play_sound("menu_confirm", false);
        
        // Avanzar al siguiente nivel o mostrar pantalla de victoria final
        if self.map_manager.next_level() {
            self.game_state = GameState::Victory;
            println!("Preparando siguiente nivel...");
        } else {
            // No hay más niveles - victoria completa del juego
            self.game_state = GameState::Victory;
            println!("¡Has completado todos los niveles!");
        }
    }

    fn handle_victory_input(&mut self, window: &mut PistonWindow) {
        // Lógica para manejar input durante la pantalla de victoria
        if let Some(Button::Keyboard(Key::Return)) = window.next().and_then(|e| e.press_args()) {
            if self.map_manager.current_map + 1 < self.map_manager.maps.len() {
                // Ir al siguiente nivel
                self.selected_level = self.map_manager.current_map + 1;
                self.start_level(self.selected_level);
            } else {
                // Volver al menú principal después de completar todos los niveles
                self.game_state = GameState::MainMenu;
                self.play_sound("background_music", true);
                window.set_capture_cursor(false);
            }
        }
    }

}


fn main() {
    let mut game_ctx = GameContext::new();
    let mut window = game_ctx.config.create_window();
    
    // Cargar recursos
    let assets = find_folder::Search::ParentsThenKids(3, 3)
        .for_folder("assets")
        .expect("No se pudo encontrar la carpeta assets");
    let font_path = assets.join("Fonts").join("PistonBlack-Regular.ttf");
    let mut glyphs = window.load_font(&font_path)
        .expect("No se pudo cargar la fuente");

    // Cargar assets de audio
    game_ctx.load_audio_assets(&assets);
    
    // Iniciar mÃºsica de fondo en el menÃº principal
    game_ctx.play_sound("background_music", true);

    println!("   WASD - Movimiento");
    println!("   Mouse - Girar cÃ¡mara");
    println!("   Shift - Correr");
    println!("   Tab - Toggle minimapa");
    println!("   ESC - salir");

    // Game loop principal
    while let Some(e) = window.next() {
        // Manejo de entrada
        game_ctx.handle_input(&e, &mut window);
        game_ctx.update_game_logic(&e);

        // Recrear ventana si es necesario (preservando audio)
        if game_ctx.need_window_recreate {
            window = game_ctx.config.create_window();
            let font_path = assets.join("Fonts").join("PistonBlack-Regular.ttf");
            glyphs = window.load_font(&font_path)
                .expect("No se pudo cargar la fuente despuÃ©s de recrear ventana");
            game_ctx.need_window_recreate = false;
            println!("ðŸ”„ Ventana recreada con nueva configuraciÃ³n");
            
            // El audio continÃºa funcionando sin interrupciones
        }

        // Renderizado
        window.draw_2d(&e, |c, g, device| {
    match game_ctx.game_state {
                GameState::MainMenu | GameState::LevelSelect | GameState::Settings | GameState::Paused => {
                    game_ctx.renderer.draw_menu(
                        c, g, &game_ctx.config, &game_ctx.menu, 
                        game_ctx.game_state, &mut glyphs
                    );
                },
                GameState::Playing => {
            let current_map = game_ctx.map_manager.get_current_map_ref();
            game_ctx.renderer.draw_game(
                c, g, &game_ctx.config, 
                &game_ctx.player, 
                current_map, 
                &game_ctx.raycast_engine, 
                &game_ctx.sprite_manager,
                &game_ctx.texture_manager // Pasar texture_manager
            );
        },
                GameState::Victory => {
                    let current_map = game_ctx.map_manager.get_current_map();
                    let is_final = game_ctx.map_manager.current_map + 1 >= game_ctx.map_manager.maps.len();
                    game_ctx.renderer.draw_victory_screen(
                        c, g, &game_ctx.config, 
                        &current_map.name, 
                        is_final, 
                        &mut glyphs
                    );
                },
                GameState::GameOver => {
                    game_ctx.renderer.draw_menu(
                        c, g, &game_ctx.config, &game_ctx.menu, 
                        GameState::MainMenu, &mut glyphs
                    );
                },
            }
            
            glyphs.factory.encoder.flush(device);
        });

}
}