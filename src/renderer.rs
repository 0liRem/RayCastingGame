// renderer.rs - Sistema de renderizado completo con sprites

use piston_window::*;
use crate::*;
use crate::texture::TextureManager;
use crate::sprite::{Sprite, SpriteManager, NPCState};
// Colores del tema
pub struct ColorTheme {
    pub background: [f32; 4],
    pub wall: [f32; 4],
    pub wall_dark: [f32; 4],
    pub floor: [f32; 4],
    pub ceiling: [f32; 4],
    pub player: [f32; 4],
    pub minimap_wall: [f32; 4],
    pub minimap_floor: [f32; 4],
    pub ui_primary: [f32; 4],
    pub ui_secondary: [f32; 4],
    pub ui_selected: [f32; 4],
    pub text_primary: [f32; 4],
    pub text_secondary: [f32; 4],
    pub text_selected: [f32; 4],
    pub volume_bar: [f32; 4],
    pub volume_bg: [f32; 4],
}

impl ColorTheme {
    pub fn default() -> Self {
        ColorTheme {
            background: [0.1, 0.1, 0.2, 1.0],
            wall: [0.8, 0.8, 0.8, 1.0],
            wall_dark: [0.6, 0.6, 0.6, 1.0],
            floor: [0.3, 0.3, 0.3, 1.0],
            ceiling: [0.2, 0.2, 0.3, 1.0],
            player: [1.0, 0.0, 0.0, 1.0],
            minimap_wall: [1.0, 1.0, 1.0, 1.0],
            minimap_floor: [0.2, 0.2, 0.2, 1.0],
            ui_primary: [0.2, 0.8, 1.0, 1.0],
            ui_secondary: [0.2, 0.2, 0.3, 0.6],
            ui_selected: [0.3, 0.7, 1.0, 0.8],
            text_primary: [1.0, 1.0, 1.0, 1.0],
            text_secondary: [0.7, 0.7, 0.7, 1.0],
            text_selected: [1.0, 1.0, 0.0, 1.0],
            volume_bar: [0.0, 1.0, 0.5, 1.0],
            volume_bg: [0.3, 0.3, 0.3, 0.8],
        }
    }
}

pub struct Renderer {
    pub theme: ColorTheme,
    pub show_minimap: bool,
    pub minimap_size: f64,
    pub show_fps: bool,
}

impl Renderer {
    pub fn new() -> Self {
        Renderer {
            theme: ColorTheme::default(),
            show_minimap: true,
            minimap_size: 200.0,
            show_fps: false,
        }
    }

    pub fn draw_menu(&self, c: Context, g: &mut G2d, config: &GameConfig, 
                 menu: &crate::menu::Menu, state: GameState, glyphs: &mut Glyphs) {
        clear(self.theme.background, g);
        
        let options = menu.get_options(state);
        let center_x = config.width as f64 / 2.0;
        let center_y = config.height as f64 / 2.0;
        
        // Título
        let title = menu.get_title(state);
        let title_width = title.len() as f64 * 16.0;
        let title_transform = c.transform.trans(center_x - title_width / 2.0, center_y * 0.3);
        
        text::Text::new_color(self.theme.ui_primary, (config.height as f32 * 0.05) as u32)
            .draw(title, glyphs, &c.draw_state, title_transform, g)
            .unwrap_or_else(|e| println!("Error dibujando título: {:?}", e));
        
        // Opciones del menú
        for (i, option) in options.iter().enumerate() {
            let y_offset = center_y * 0.5 + (i as f64 * config.height as f64 * 0.1);
            self.draw_menu_option(c, g, glyphs, config, menu, state, i, &option.text, center_x, y_offset);
        }
        
        // Instrucciones
        let instructions = "↑↓ Navegar | ENTER Seleccionar | ESC Volver";
        let instr_transform = c.transform.trans(
            center_x - (instructions.len() as f64 * 6.0), 
            config.height as f64 * 0.9
        );
        
        text::Text::new_color(self.theme.text_secondary, (config.height as f32 * 0.02) as u32)
            .draw(instructions, glyphs, &c.draw_state, instr_transform, g)
            .unwrap_or_else(|e| println!("Error dibujando instrucciones: {:?}", e));
            
        // Mostrar indicador de volumen en configuración
        if let GameState::Settings = state {
            self.draw_volume_indicator(c, g, config);
        }
    }

    fn draw_menu_option(&self, c: Context, g: &mut G2d, glyphs: &mut Glyphs, 
                        config: &GameConfig, menu: &crate::menu::Menu, state: GameState,
                        index: usize, text: &str, center_x: f64, y_offset: f64) {
        let is_selected = index == menu.get_selected_index();
        
        // Fondo de la opción
        let bg_width = config.width as f64 * 0.4;
        let bg_height = config.height as f64 * 0.07;
        let bg_color = if is_selected { self.theme.ui_selected } else { self.theme.ui_secondary };
        let bg_rect = [center_x - bg_width/2.0, y_offset - bg_height/2.0, bg_width, bg_height];
        rectangle(bg_color, bg_rect, c.transform, g);
        
        // Texto de la opción
        let text_color = if is_selected { self.theme.text_selected } else { self.theme.text_primary };
        let font_size = if is_selected { 
            (config.height as f32 * 0.045) as u32 
        } else { 
            (config.height as f32 * 0.04) as u32 
        };
        let text_width = text.len() as f64 * (font_size as f64 * 0.6);
        let text_transform = c.transform.trans(center_x - text_width/2.0, y_offset + font_size as f64 * 0.3);
        
        text::Text::new_color(text_color, font_size)
            .draw(text, glyphs, &c.draw_state, text_transform, g)
            .unwrap_or_else(|e| println!("Error dibujando opción: {:?}", e));
        
        // Información adicional para configuración y selección de nivel
        if let GameState::Settings = state {
            self.draw_setting_value(c, g, glyphs, config, index, center_x, y_offset);
        } else if let GameState::LevelSelect = state {
            self.draw_level_info(c, g, glyphs, config, index, center_x, y_offset);
        }
    }
    fn draw_level_info(&self, c: Context, g: &mut G2d, glyphs: &mut Glyphs,
                       config: &GameConfig, level_index: usize, center_x: f64, y_offset: f64) {
        let info_transform = c.transform.trans(center_x + 120.0, y_offset + 5.0);
        
        // Mostrar información del nivel (podrías expandir esto con más detalles)
        let level_info = match level_index {
            0 => "Laberinto Simple",
            1 => "Laberinto Complejo",
            _ => "Nivel Personalizado",
        };
        
        text::Text::new_color([0.8, 0.8, 0.2, 1.0], 16)
            .draw(level_info, glyphs, &c.draw_state, info_transform, g)
            .unwrap_or_else(|e| println!("Error dibujando info de nivel: {:?}", e));
    }

    fn draw_setting_value(&self, c: Context, g: &mut G2d, glyphs: &mut Glyphs,
                          config: &GameConfig, setting_index: usize, center_x: f64, y_offset: f64) {
        let value_transform = c.transform.trans(center_x + 120.0, y_offset + 5.0);
        
        match setting_index {
            0 => { // Resolución
                let (w, h) = config.get_current_resolution();
                let res_text = format!("{}x{}", w, h);
                text::Text::new_color([0.0, 1.0, 0.5, 1.0], 20)
                    .draw(&res_text, glyphs, &c.draw_state, value_transform, g)
                    .unwrap_or_else(|e| println!("Error dibujando resolución: {:?}", e));
            },
            1 => { // Pantalla completa
                let status = if config.fullscreen { "SI" } else { "NO" };
                let status_color = if config.fullscreen { [0.0, 1.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0, 1.0] };
                text::Text::new_color(status_color, 20)
                    .draw(status, glyphs, &c.draw_state, value_transform, g)
                    .unwrap_or_else(|e| println!("Error dibujando pantalla completa: {:?}", e));
            },
            2 => { // Volumen
                let volume_text = format!("{}%", (config.volume * 100.0) as u8);
                text::Text::new_color([0.0, 1.0, 0.5, 1.0], 20)
                    .draw(&volume_text, glyphs, &c.draw_state, value_transform, g)
                    .unwrap_or_else(|e| println!("Error dibujando volumen: {:?}", e));
                
                // Barra de volumen visual
                let bar_x = center_x + 180.0;
                let bar_y = y_offset - 8.0;
                let bar_width = 100.0;
                let bar_height = 16.0;
                
                // Fondo de la barra
                rectangle(self.theme.volume_bg, 
                         [bar_x, bar_y, bar_width, bar_height], 
                         c.transform, g);
                
                // Barra de volumen llena
                let fill_width = bar_width * config.volume as f64;
                rectangle(self.theme.volume_bar, 
                         [bar_x, bar_y, fill_width, bar_height], 
                         c.transform, g);
            },
            _ => {}
        }
    }

    fn draw_volume_indicator(&self, c: Context, g: &mut G2d, config: &GameConfig) {
        // Indicador de volumen en la esquina superior derecha
        let indicator_x = config.width as f64 - 150.0;
        let indicator_y = 30.0;
        let indicator_width = 100.0;
        let indicator_height = 6.0;
        
        // Fondo
        rectangle(self.theme.volume_bg,
                 [indicator_x, indicator_y, indicator_width, indicator_height],
                 c.transform, g);
        
        // Nivel actual
        let fill_width = indicator_width * config.volume as f64;
        rectangle(self.theme.volume_bar,
                 [indicator_x, indicator_y, fill_width, indicator_height],
                 c.transform, g);
    }

     pub fn draw_game(&self, c: Context, g: &mut G2d, config: &GameConfig, 
                     player: &Player, map: &Map, raycast_engine: &raycasting::RaycastEngine,
                     sprite_manager: &SpriteManager, texture_manager: &TextureManager) {
        clear(self.theme.background, g);

        // Dibujar el mundo 3D con texturas
        let hits = self.draw_3d_world(c, g, config, player, map, raycast_engine, texture_manager);
        // Dibujar sprites (NPCs y objetos)
        self.draw_sprites(c, g, config, player, sprite_manager, &hits);

        // Dibujar el minimapa si está habilitado
        if self.show_minimap {
            self.draw_minimap_with_sprites(c, g, config, player, map, sprite_manager);
        }

        // Dibujar UI del juego
        self.draw_game_ui(c, g, config, player);
    }

    fn draw_3d_world(&self, c: Context, g: &mut G2d, config: &GameConfig,
                 player: &Player, map: &Map, raycast_engine: &raycasting::RaycastEngine,
                 texture_manager: &TextureManager) -> Vec<crate::raycasting::RaycastHit> {
    let hits = raycast_engine.cast_rays(map, player.x, player.y, player.angle, FOV, NUM_RAYS);
    
    for (i, hit) in hits.iter().enumerate() {
        if hit.hit_wall {
            // Corregir distancia para evitar efecto ojo de pez
            let corrected_dist = hit.distance * (player.angle - hit.ray_angle).cos();
            let wall_height = (config.height as f64 / corrected_dist).min(config.height as f64);
            
            // Calcular posición en pantalla
            let x_pos = i as f64 * (config.width as f64 / NUM_RAYS as f64);
            let strip_width = config.width as f64 / NUM_RAYS as f64;
            
            // CAMBIO IMPORTANTE: Obtener la textura basada en las coordenadas del hit
            let wall_x = (player.x + hit.ray_angle.cos() * hit.distance) as usize;
            let wall_y = (player.y + hit.ray_angle.sin() * hit.distance) as usize;
            let texture_name = map.get_wall_texture(wall_x, wall_y);
            
            // Obtener textura de la pared
            if let Some(texture) = texture_manager.get_texture(texture_name) {
                // Calcular coordenada de textura
                let tex_x = (hit.wall_x * texture.width as f64) as usize;
                
                // Dibujar strip texturizado
                for y in 0..wall_height as usize {
                    let y_pos = (config.height as f64 - wall_height) / 2.0 + y as f64;
                    let tex_y = (y as f64 / wall_height * texture.height as f64) as usize;
                    
                    // Muestrear textura
                    let color = texture.data[tex_y.min(texture.height - 1)][tex_x.min(texture.width - 1)];
                    
                    // Aplicar efectos especiales para la pared de victoria
                    let mut final_color = color;
                    if texture_name == "victory" {
                        // Hacerla brillante y pulsante
                        let time = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_millis() as f32 / 500.0;
                        let pulse = (time.sin() * 0.5 + 0.5).max(0.3); // Pulsación entre 0.3 y 1.0
                        
                        // Intensificar los colores
                        final_color[0] = (color[0] * pulse).min(1.0);
                        final_color[1] = (color[1] * pulse).min(1.0);
                        final_color[2] = (color[2] * pulse).min(1.0);
                        
                        // Añadir resplandor dorado
                        if color[0] > 0.5 { // Solo en partes doradas
                            final_color[0] = 1.0;
                            final_color[1] = 1.0 * pulse;
                            final_color[2] = 0.0;
                        }
                    } else {
                        // Oscurecer lados horizontales para efecto 3D normal
                        if hit.wall_side == 1 {
                            for i in 0..3 {
                                final_color[i] *= 0.7;
                            }
                        }
                    }
                    
                    // Dibujar pixel
                    rectangle(
                        final_color,
                        [x_pos, y_pos, strip_width, 1.0],
                        c.transform,
                        g,
                    );
                }
            } else {
                // Fallback para pared de victoria si no hay textura
                let wall_color = if texture_name == "victory" {
                    // Color dorado brillante como fallback
                    let time = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_millis() as f32 / 300.0;
                    let pulse = time.sin().abs();
                    [1.0, 0.8 * pulse + 0.2, 0.0, 1.0] // Dorado pulsante
                } else if hit.wall_side == 0 { 
                    self.theme.wall 
                } else { 
                    self.theme.wall_dark 
                };
                
                rectangle(
                    wall_color,
                    [x_pos, (config.height as f64 - wall_height) / 2.0, strip_width, wall_height],
                    c.transform,
                    g,
                );
            }
        } else {
            // Dibujar suelo y techo con texturas
            self.draw_floor_and_ceiling(c, g, config, map, texture_manager, player, i, hit);
        }
    }
    
    hits
}
fn draw_floor_and_ceiling(&self, c: Context, g: &mut G2d, config: &GameConfig,
                         map: &Map, texture_manager: &TextureManager, player: &Player,
                         ray_index: usize, hit: &crate::raycasting::RaycastHit) {
        let x_pos = ray_index as f64 * (config.width as f64 / NUM_RAYS as f64);
        let strip_width = config.width as f64 / NUM_RAYS as f64;
        
        // Solo dibujar suelo y techo si no hay pared
        if !hit.hit_wall {
            let floor_texture_name = map.get_floor_texture(
                (player.x + hit.ray_angle.cos() * hit.distance) as usize,
                (player.y + hit.ray_angle.sin() * hit.distance) as usize
            );
            
            let ceiling_texture_name = map.get_ceiling_texture();
            
            // Dibujar techo
            if let Some(texture) = texture_manager.get_texture(ceiling_texture_name) {
                for y in 0..(config.height as f64 / 2.0) as usize {
                    let y_pos = y as f64;
                    let distance = (0.5 * config.height as f64) / (0.5 * config.height as f64 - y as f64);
                    
                    let current_floor_x = player.x + hit.ray_angle.cos() * distance;
                    let current_floor_y = player.y + hit.ray_angle.sin() * distance;
                    
                    let tex_x = (current_floor_x * texture.width as f64) as usize % texture.width;
                    let tex_y = (current_floor_y * texture.height as f64) as usize % texture.height;
                    
                    let color = texture.data[tex_y][tex_x];
                    rectangle(
                        color,
                        [x_pos, y_pos, strip_width, 1.0],
                        c.transform,
                        g,
                    );
                }
            }
            
            // Dibujar suelo
            if let Some(texture) = texture_manager.get_texture(floor_texture_name) {
                for y in (config.height as f64 / 2.0) as usize..config.height as usize {
                    let y_pos = y as f64;
                    let distance = (0.5 * config.height as f64) / (y as f64 - 0.5 * config.height as f64);
                    
                    let current_floor_x = player.x + hit.ray_angle.cos() * distance;
                    let current_floor_y = player.y + hit.ray_angle.sin() * distance;
                    
                    let tex_x = (current_floor_x * texture.width as f64) as usize % texture.width;
                    let tex_y = (current_floor_y * texture.height as f64) as usize % texture.height;
                    
                    // Oscurecer según la distancia
                    let darkness = (1.0 - (distance / MAX_DEPTH).min(1.0)) as f32;
                    let mut color = texture.data[tex_y][tex_x];
                    for i in 0..3 {
                        color[i] *= darkness;
                    }
                    
                    rectangle(
                        color,
                        [x_pos, y_pos, strip_width, 1.0],
                        c.transform,
                        g,
                    );
                }
            }
        }
    }
    fn draw_sprites(&self, c: Context, g: &mut G2d, config: &GameConfig,
                    player: &Player, sprite_manager: &SpriteManager,
                    wall_hits: &[crate::raycasting::RaycastHit]) {
        
        // Obtener sprites visibles ordenados por distancia
        let sprites_by_distance = sprite_manager.get_visible_sprites_by_distance(player);
        
        // Filtrar sprites que están demasiado lejos
        let max_render_distance = MAX_DEPTH * 0.8; // 80% de la distancia máxima
        
        for (distance, sprite) in sprites_by_distance {
            // No renderizar sprites demasiado lejanos
            if distance > max_render_distance {
                continue;
            }
            
            // Verificación adicional de visibilidad
            let dx = sprite.x - player.x;
            let dy = sprite.y - player.y;
            let angle_to_sprite = dy.atan2(dx);
            let angle_diff = (angle_to_sprite - player.angle).abs();
            
            // Solo renderizar sprites dentro del campo de visión
            if angle_diff > FOV / 2.0 {
                continue;
            }
            
            self.draw_sprite(c, g, config, player, sprite, wall_hits);
        }
    }

    
    fn draw_sprite(&self, c: Context, g: &mut G2d, config: &GameConfig,
                   player: &Player, sprite: &Sprite, wall_hits: &[crate::raycasting::RaycastHit]) {
        
        // Calcular posición relativa del sprite respecto al jugador
        let sprite_x = sprite.x - player.x;
        let sprite_y = sprite.y - player.y;
        
        // Transformar a coordenadas de cámara
        let cos_angle = player.angle.cos();
        let sin_angle = player.angle.sin();
        
        let transform_x = sin_angle * sprite_x - cos_angle * sprite_y;
        let transform_y = cos_angle * sprite_x + sin_angle * sprite_y;
        
        // El sprite está detrás del jugador
        if transform_y <= 0.01 {
            return;
        }
        
        // Calcular posición en pantalla
        let sprite_screen_x = (config.width as f64 / 2.0) * (1.0 + transform_x / transform_y);
        
        // Calcular altura del sprite
        let sprite_height = (config.height as f64 / transform_y).abs() * sprite.scale;
        let sprite_width = sprite_height; // Sprites cuadrados
        
        // Calcular posición de dibujo
        let draw_start_y = (config.height as f64 - sprite_height) / 2.0;
        let draw_start_x = sprite_screen_x - sprite_width / 2.0;
        let draw_end_x = sprite_screen_x + sprite_width / 2.0;
        
        // Verificar si el sprite está en pantalla
        if draw_end_x < 0.0 || draw_start_x >= config.width as f64 {
            return;
        }
        
        // Calcular los límites del sprite en términos de rayos
        let sprite_screen_start = (draw_start_x.max(0.0)) as usize;
        let sprite_screen_end = (draw_end_x.min(config.width as f64)) as usize;
        
        // Dibujar el sprite strip por strip con verificación de oclusión mejorada
        for stripe in sprite_screen_start..sprite_screen_end {
            // Calcular la posición del rayo correspondiente a este strip
            let ray_index = (stripe as f64 * NUM_RAYS as f64 / config.width as f64) as usize;
            
            // Asegurarse de que el índice del rayo esté dentro de los límites
            if ray_index >= wall_hits.len() {
                continue;
            }
            
            let wall_hit = &wall_hits[ray_index];
            
            // Verificar oclusión: solo dibujar si el sprite está más cerca que la pared
            if wall_hit.hit_wall && wall_hit.distance < transform_y {
                continue; // El sprite está detrás de una pared
            }
            if wall_hit.hit_wall && wall_hit.is_corner {
                // Para esquinas, permitir un pequeño margen para evitar clipping
                if wall_hit.distance < transform_y * 0.95 {
                    continue;
                            }
                }
            // También verificar si hay paredes en los rayos adyacentes para evitar fugas
            let check_adjacent = true;
            if check_adjacent {
                let mut is_occluded = false;
                
                // Verificar rayos adyacentes para detectar mejor las esquinas
                for offset in [-2, -1, 1, 2].iter() {
                    let adjacent_index = (ray_index as isize + offset) as usize;
                    if adjacent_index < wall_hits.len() {
                        let adjacent_hit = &wall_hits[adjacent_index];
                        if adjacent_hit.hit_wall && adjacent_hit.distance < transform_y * 0.9 {
                            is_occluded = true;
                            break;
                        }
                    }
                }
                
                if is_occluded {
                    continue;
                }
            }
            
            // Calcular la altura vertical del strip
            let strip_height = sprite_height;
            let strip_top = (config.height as f64 - strip_height) / 2.0;
            
            // Color simple del sprite
            let sprite_color = match sprite.texture_name.as_str() {
                "guard" => [0.2, 0.8, 0.2, 1.0],
                "item" => [1.0, 1.0, 0.0, 1.0],
                "enemy" => [0.8, 0.1, 0.1, 1.0],
                "pickup" => [0.2, 0.6, 1.0, 1.0],
                _ => [1.0, 0.0, 1.0, 1.0],
            };
            
            // Dibujar strip vertical del sprite con transparencia en los bordes
            let strip_width = 1.0;
            
            // Añadir efecto de transparencia en los bordes para suavizar
            let edge_fade = 0.2;
            let is_left_edge = stripe == sprite_screen_start;
            let is_right_edge = stripe == sprite_screen_end - 1;
            
            let mut alpha = 1.0;
            if is_left_edge || is_right_edge {
                alpha = 0.7; // Transparencia en los bordes
            }
            
            let final_color = [
                sprite_color[0],
                sprite_color[1],
                sprite_color[2],
                sprite_color[3] * alpha,
            ];
            
            rectangle(
                final_color,
                [stripe as f64, strip_top, strip_width, strip_height],
                c.transform,
                g,
            );
        }
    }

    fn draw_minimap(&self, c: Context, g: &mut G2d, config: &GameConfig, player: &Player, map: &Map) {
        let minimap_x = 20.0;
        let minimap_y = 20.0;
        let cell_size = self.minimap_size / map.height.max(map.width) as f64;
        
        // Fondo del minimapa
        rectangle(
            [0.0, 0.0, 0.0, 0.7],
            [minimap_x - 5.0, minimap_y - 5.0, self.minimap_size + 10.0, self.minimap_size + 10.0],
            c.transform,
            g,
        );
        
        // Dibujar celdas del mapa
        for (i, row) in map.grid.iter().enumerate() {
            for (j, &cell) in row.iter().enumerate() {
                let color = if cell == 1 { self.theme.minimap_wall } else { self.theme.minimap_floor };
                rectangle(
                    color,
                    [minimap_x + j as f64 * cell_size, 
                     minimap_y + i as f64 * cell_size, 
                     cell_size, cell_size],
                    c.transform,
                    g,
                );
            }
        }

        // Dibujar al jugador
        let player_size = 4.0;
        rectangle(
            self.theme.player,
            [minimap_x + player.y * cell_size - player_size / 2.0, 
             minimap_y + player.x * cell_size - player_size / 2.0, 
             player_size, player_size],
            c.transform,
            g,
        );
        
        // Dibujar dirección del jugador
        let dir_length = 15.0;
        let end_x = minimap_x + player.y * cell_size + player.angle.cos() * dir_length;
        let end_y = minimap_y + player.x * cell_size + player.angle.sin() * dir_length;
        
        line(
            self.theme.player,
            2.0,
            [minimap_x + player.y * cell_size, minimap_y + player.x * cell_size, end_x, end_y],
            c.transform,
            g,
        );
    }

    fn draw_minimap_with_sprites(&self, c: Context, g: &mut G2d, config: &GameConfig, 
                                player: &Player, map: &Map, sprite_manager: &SpriteManager) {
        // Dibujar el mapa base
        self.draw_minimap(c, g, config, player, map);
        
        let minimap_x = 20.0;
        let minimap_y = 20.0;
        let cell_size = self.minimap_size / map.height.max(map.width) as f64;
        
        // Dibujar sprites en el minimapa
        for sprite in &sprite_manager.sprites {
            if sprite.visible {
                let sprite_size = 3.0;
                rectangle(
                    [1.0, 1.0, 0.0, 1.0], // Amarillo para sprites
                    [minimap_x + sprite.y * cell_size - sprite_size / 2.0, 
                     minimap_y + sprite.x * cell_size - sprite_size / 2.0, 
                     sprite_size, sprite_size],
                    c.transform,
                    g,
                );
            }
        }
        
        // Dibujar NPCs en el minimapa
        for npc in &sprite_manager.npcs {
            if npc.sprite.visible {
                let npc_size = 3.0;
                let npc_color = match npc.state {
                    NPCState::Idle => [0.0, 1.0, 0.0, 1.0],      // Verde
                    NPCState::Patrolling => [0.0, 0.0, 1.0, 1.0], // Azul
                    NPCState::Chasing => [1.0, 0.0, 0.0, 1.0],    // Rojo
                    NPCState::Returning => [1.0, 0.5, 0.0, 1.0],  // Naranja
                };
                
                rectangle(
                    npc_color,
                    [minimap_x + npc.sprite.y * cell_size - npc_size / 2.0, 
                     minimap_y + npc.sprite.x * cell_size - npc_size / 2.0, 
                     npc_size, npc_size],
                    c.transform,
                    g,
                );
                
                // Dibujar dirección del NPC
                let dir_length = 8.0;
                let end_x = minimap_x + npc.sprite.y * cell_size + npc.direction.cos() * dir_length;
                let end_y = minimap_y + npc.sprite.x * cell_size + npc.direction.sin() * dir_length;
                
                line(
                    npc_color,
                    1.0,
                    [minimap_x + npc.sprite.y * cell_size, 
                     minimap_y + npc.sprite.x * cell_size, 
                     end_x, end_y],
                    c.transform,
                    g,
                );
            }
        }
    }

    fn draw_game_ui(&self, c: Context, g: &mut G2d, config: &GameConfig, player: &Player) {
        // Crosshair en el centro de la pantalla
        let center_x = config.width as f64 / 2.0;
        let center_y = config.height as f64 / 2.0;
        let crosshair_size = 10.0;
        
        // Línea horizontal del crosshair
        line(
            [1.0, 1.0, 1.0, 0.8],
            2.0,
            [center_x - crosshair_size, center_y, center_x + crosshair_size, center_y],
            c.transform,
            g,
        );
        
        // Línea vertical del crosshair
        line(
            [1.0, 1.0, 1.0, 0.8],
            2.0,
            [center_x, center_y - crosshair_size, center_x, center_y + crosshair_size],
            c.transform,
            g,
        );
        
        // Información adicional en la esquina superior izquierda
        let info_x = 10.0;
        let info_y = config.height as f64 - 30.0;
        
        // Mostrar posición del jugador (debug)
        let pos_text = format!("Pos: ({:.1}, {:.1})", player.x, player.y);
        rectangle(
            [0.0, 0.0, 0.0, 0.5],
            [info_x - 5.0, info_y - 20.0, 150.0, 25.0],
            c.transform,
            g,
        );
    }

    pub fn toggle_minimap(&mut self) {
        self.show_minimap = !self.show_minimap;
    }

    pub fn set_minimap_size(&mut self, size: f64) {
        self.minimap_size = size.clamp(100.0, 400.0);
    }

 pub fn draw_victory_screen(&self, c: Context, g: &mut G2d, config: &GameConfig, 
                             level_name: &str, is_final: bool, glyphs: &mut Glyphs) {
        clear([0.1, 0.1, 0.3, 1.0], g); // Fondo azul oscuro
        
        let center_x = config.width as f64 / 2.0;
        let center_y = config.height as f64 / 2.0;

        // Título de victoria
        let title = if is_final {
            "¡VICTORIA FINAL!"
        } else {
            "¡NIVEL COMPLETADO!"
        };
        
        let title_width = title.len() as f64 * 20.0;
        let title_transform = c.transform.trans(center_x - title_width / 2.0, center_y * 0.3);
        
        text::Text::new_color([1.0, 1.0, 0.0, 1.0], 48) // Amarillo dorado
            .draw(title, glyphs, &c.draw_state, title_transform, g)
            .unwrap_or_else(|e| println!("Error dibujando título de victoria: {:?}", e));

        // Nombre del nivel
        let level_text = format!("Nivel: {}", level_name);
        let level_width = level_text.len() as f64 * 12.0;
        let level_transform = c.transform.trans(center_x - level_width / 2.0, center_y * 0.5);
        
        text::Text::new_color([1.0, 1.0, 1.0, 1.0], 24)
            .draw(&level_text, glyphs, &c.draw_state, level_transform, g)
            .unwrap_or_else(|e| println!("Error dibujando nombre de nivel: {:?}", e));

        // Mensaje de continuación
        let continue_text = if is_final {
            "Presiona ENTER para volver al menú principal"
        } else {
            "Presiona ENTER para continuar al siguiente nivel"
        };
        
        let continue_width = continue_text.len() as f64 * 8.0;
        let continue_transform = c.transform.trans(center_x - continue_width / 2.0, center_y * 0.7);
        
        text::Text::new_color([0.8, 0.8, 0.8, 1.0], 16)
            .draw(continue_text, glyphs, &c.draw_state, continue_transform, g)
            .unwrap_or_else(|e| println!("Error dibujando instrucciones: {:?}", e));

        // Mensaje alternativo
        let escape_text = "Presiona ESC para salir al menú principal";
        let escape_width = escape_text.len() as f64 * 6.0;
        let escape_transform = c.transform.trans(center_x - escape_width / 2.0, center_y * 0.8);
        
        text::Text::new_color([0.6, 0.6, 0.6, 1.0], 14)
            .draw(escape_text, glyphs, &c.draw_state, escape_transform, g)
            .unwrap_or_else(|e| println!("Error dibujando instrucciones alternativas: {:?}", e));
    }
}