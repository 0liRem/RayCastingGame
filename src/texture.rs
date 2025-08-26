// texture.rs - Sistema de texturas para el juego

use piston_window::*;
use std::collections::HashMap;

pub struct Texture {
    pub data: Vec<Vec<[f32; 4]>>, // RGBA
    pub width: usize,
    pub height: usize,
}

impl Texture {
    pub fn new_solid_color(width: usize, height: usize, color: [f32; 4]) -> Self {
        let data = vec![vec![color; width]; height];
        Texture { data, width, height }
    }

    pub fn new_checker(width: usize, height: usize, color1: [f32; 4], color2: [f32; 4], checker_size: usize) -> Self {
        let mut data = vec![vec![[0.0, 0.0, 0.0, 1.0]; width]; height];
        
        for y in 0..height {
            for x in 0..width {
                let checker_x = x / checker_size;
                let checker_y = y / checker_size;
                let color = if (checker_x + checker_y) % 2 == 0 { color1 } else { color2 };
                data[y][x] = color;
            }
        }
        
        Texture { data, width, height }
    }

    pub fn new_brick(width: usize, height: usize) -> Self {
        let mut data = vec![vec![[0.6, 0.3, 0.1, 1.0]; width]; height]; // Color ladrillo base
        let brick_width = width / 4;
        let brick_height = height / 8;
        
        for y in 0..height {
            for x in 0..width {
                let brick_x = x / brick_width;
                let brick_y = y / brick_height;
                let mortar_color = [0.8, 0.8, 0.8, 1.0]; // Color del cemento
                
                // Líneas horizontales de cemento
                if y % brick_height == 0 || y % brick_height == brick_height - 1 {
                    data[y][x] = mortar_color;
                }
                // Líneas verticales de cemento (alternando cada fila)
                else if brick_y % 2 == 0 {
                    if x % brick_width == 0 || x % brick_width == brick_width - 1 {
                        data[y][x] = mortar_color;
                    }
                } else {
                    if (x + brick_width / 2) % brick_width == 0 || (x + brick_width / 2) % brick_width == brick_width - 1 {
                        data[y][x] = mortar_color;
                    }
                }
                
                // Variación en el color del ladrillo
                if data[y][x][0] == 0.6 { // Si es color ladrillo base
                    let variation = ((x + y) % 7) as f32 * 0.05;
                    data[y][x] = [0.6 + variation, 0.3 + variation * 0.5, 0.1, 1.0];
                }
            }
        }
        
        Texture { data, width, height }
    }

    pub fn new_stone(width: usize, height: usize) -> Self {
        let mut data = vec![vec![[0.5, 0.5, 0.5, 1.0]; width]; height];
        
        for y in 0..height {
            for x in 0..width {
                // Crear patrón de piedra con variación
                let noise = ((x as f32 * 0.1).sin() * (y as f32 * 0.1).cos() + 
                           (x as f32 * 0.2).cos() * (y as f32 * 0.15).sin()) * 0.2;
                let base_color = 0.5 + noise;
                data[y][x] = [base_color, base_color, base_color + 0.1, 1.0];
            }
        }
        
        Texture { data, width, height }
    }

    pub fn new_wood(width: usize, height: usize) -> Self {
        let mut data = vec![vec![[0.4, 0.2, 0.1, 1.0]; width]; height];
        
        for y in 0..height {
            for x in 0..width {
                // Líneas verticales de madera
                let grain = (x as f32 * 0.3).sin() * 0.1;
                let ring = ((y as f32 * 0.05).sin() * 5.0).abs() % 1.0 * 0.1;
                
                let brown = 0.4 + grain + ring;
                data[y][x] = [brown, brown * 0.5, brown * 0.25, 1.0];
            }
        }
        
        Texture { data, width, height }
    }

    pub fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        let x = ((u * self.width as f32) as usize).min(self.width - 1);
        let y = ((v * self.height as f32) as usize).min(self.height - 1);
        self.data[y][x]
    }

    pub fn sample_smooth(&self, u: f32, v: f32) -> [f32; 4] {
        let fx = u * self.width as f32;
        let fy = v * self.height as f32;
        
        let x1 = fx.floor() as usize;
        let y1 = fy.floor() as usize;
        let x2 = (x1 + 1).min(self.width - 1);
        let y2 = (y1 + 1).min(self.height - 1);
        
        let wx = fx - fx.floor();
        let wy = fy - fy.floor();
        
        // Interpolación bilineal
        let c1 = self.data[y1][x1];
        let c2 = self.data[y1][x2];
        let c3 = self.data[y2][x1];
        let c4 = self.data[y2][x2];
        
        let mut result = [0.0; 4];
        for i in 0..4 {
            let top = c1[i] * (1.0 - wx) + c2[i] * wx;
            let bottom = c3[i] * (1.0 - wx) + c4[i] * wx;
            result[i] = top * (1.0 - wy) + bottom * wy;
        }
        
        result
    }
      pub fn new_mossy_stone(width: usize, height: usize) -> Self {
        let mut data = vec![vec![[0.4, 0.4, 0.35, 1.0]; width]; height];
        
        for y in 0..height {
            for x in 0..width {
                // Patrón de piedra con variación
                let noise_x = (x as f32 * 0.1).sin() * (y as f32 * 0.05).cos();
                let noise_y = (x as f32 * 0.15).cos() * (y as f32 * 0.1).sin();
                let noise = (noise_x + noise_y) * 0.15;
                
                // Añadir musgo (variación verde)
                let moss = ((x as f32 * 0.3).sin() * (y as f32 * 0.2).cos() * 0.1).max(0.0);
                
                let base_color = 0.4 + noise;
                data[y][x] = [
                    base_color * 0.9,
                    base_color * 0.8 + moss * 0.4,
                    base_color * 0.7 + moss * 0.2,
                    1.0
                ];
                
                // Añadir manchas de musgo más intensas
                if (x + y * 3) % 17 == 0 {
                    data[y][x] = [0.2, 0.4, 0.1, 1.0];
                }
            }
        }
        
        Texture { data, width, height }
    }

    // Textura de metal oxidado
    pub fn new_rusty_metal(width: usize, height: usize) -> Self {
        let mut data = vec![vec![[0.5, 0.3, 0.1, 1.0]; width]; height];
        
        for y in 0..height {
            for x in 0..width {
                // Patrón de metal con oxidación
                let metal = ((x as f32 * 0.2).sin() * (y as f32 * 0.1).cos() * 0.1) + 0.5;
                let rust = ((x as f32 * 0.4).cos() * (y as f32 * 0.3).sin() * 0.2).max(0.0);
                
                data[y][x] = [
                    metal * 0.8 - rust * 0.3,
                    metal * 0.5 - rust * 0.2,
                    metal * 0.3 - rust * 0.1,
                    1.0
                ];
                
                // Añadir detalles de oxidación
                if (x * y) % 23 == 0 {
                    data[y][x] = [0.6, 0.3, 0.1, 1.0];
                }
            }
        }
        
        Texture { data, width, height }
    }

    // Textura de suelo de piedra
    pub fn new_stone_floor(width: usize, height: usize) -> Self {
        let mut data = vec![vec![[0.5, 0.5, 0.5, 1.0]; width]; height];
        
        for y in 0..height {
            for x in 0..width {
                // Crear patrón de losas de piedra
                let cell_x = x / (width / 8);
                let cell_y = y / (height / 8);
                
                let mut color = if (cell_x + cell_y) % 2 == 0 {
                    [0.55, 0.55, 0.55, 1.0] // Losas claras
                } else {
                    [0.45, 0.45, 0.45, 1.0] // Losas oscuras
                };
                
                // Añadir textura y variación
                let variation = ((x as f32 * 0.5).sin() * (y as f32 * 0.3).cos() * 0.05);
                for i in 0..3 {
                    color[i] += variation;
                }
                
                // Bordes entre losas
                if x % (width / 8) < 2 || y % (height / 8) < 2 {
                    color = [0.3, 0.3, 0.3, 1.0];
                }
                
                data[y][x] = color;
            }
        }
        
        Texture { data, width, height }
    }

    // Textura de techo abovedado
    pub fn new_vaulted_ceiling(width: usize, height: usize) -> Self {
        let mut data = vec![vec![[0.2, 0.2, 0.25, 1.0]; width]; height];
        
        let center_x = width as f32 / 2.0;
        let center_y = height as f32 / 2.0;
        
        for y in 0..height {
            for x in 0..width {
                // Crear efecto de bóveda con anillos concéntricos
                let dx = x as f32 - center_x;
                let dy = y as f32 - center_y;
                let distance = (dx * dx + dy * dy).sqrt();
                
                // Anillos oscuros
                if (distance as usize / 8) % 2 == 0 {
                    data[y][x] = [0.15, 0.15, 0.2, 1.0];
                } else {
                    data[y][x] = [0.25, 0.25, 0.3, 1.0];
                }
                
                // Reflejos en el centro
                if distance < 10.0 {
                    let intensity = 1.0 - distance / 10.0;
                    data[y][x] = [
                        0.25 + intensity * 0.1,
                        0.25 + intensity * 0.1,
                        0.3 + intensity * 0.2,
                        1.0
                    ];
                }
            }
        }
        
        Texture { data, width, height }
    }
    pub fn new_victory_texture(width: usize, height: usize) -> Self {
    let mut data = vec![vec![[0.0, 1.0, 0.0, 1.0]; width]; height]; // Verde base
    
    for y in 0..height {
        for x in 0..width {
            // Crear un patrón de diamante o estrella
            let center_x = width as f32 / 2.0;
            let center_y = height as f32 / 2.0;
            let distance = ((x as f32 - center_x).powi(2) + (y as f32 - center_y).powi(2)).sqrt();
            
            if distance < width as f32 * 0.3 {
                // Centro dorado brillante
                let pulse = ((x + y) as f32 * 0.3).sin() * 0.3 + 0.7;
                data[y][x] = [1.0 * pulse, 0.8 * pulse, 0.0, 1.0];
            }
            
            // Añadir borde resplandeciente
            if distance > width as f32 * 0.4 && distance < width as f32 * 0.45 {
                data[y][x] = [1.0, 1.0, 1.0, 1.0]; // Blanco brillante
            }
        }
    }
    
    Texture { data, width, height }
}
}

pub struct TextureManager {
    pub textures: HashMap<String, Texture>,
}

impl TextureManager {
    pub fn new() -> Self {
        let mut manager = TextureManager {
            textures: HashMap::new(),
        };
        
        // Crear texturas predeterminadas
        manager.load_default_textures();
        manager
    }

    pub fn load_default_textures(&mut self) {
        let texture_size = 64;
        
        // Texturas de paredes
        self.textures.insert(
            "brick".to_string(),
            Texture::new_brick(texture_size, texture_size)
        );
        
        self.textures.insert(
            "stone".to_string(),
            Texture::new_stone(texture_size, texture_size)
        );
        
        self.textures.insert(
            "mossy_stone".to_string(),
            Texture::new_mossy_stone(texture_size, texture_size)
        );
        
        self.textures.insert(
            "rusty_metal".to_string(),
            Texture::new_rusty_metal(texture_size, texture_size)
        );
        
        self.textures.insert(
            "wood".to_string(),
            Texture::new_wood(texture_size, texture_size)
        );
        
        // Texturas de suelo
        self.textures.insert(
            "stone_floor".to_string(),
            Texture::new_stone_floor(texture_size, texture_size)
        );
        
        self.textures.insert(
            "checker_floor".to_string(),
            Texture::new_checker(texture_size, texture_size, [0.7, 0.7, 0.7, 1.0], [0.4, 0.4, 0.4, 1.0], 8)
        );
        
        // Texturas de techo
        self.textures.insert(
            "vaulted_ceiling".to_string(),
            Texture::new_vaulted_ceiling(texture_size, texture_size)
        );
        
        self.textures.insert(
            "dark_ceiling".to_string(),
            Texture::new_solid_color(texture_size, texture_size, [0.1, 0.1, 0.15, 1.0])
        );
        
        // Texturas especiales
        self.textures.insert(
            "red_wall".to_string(),
            Texture::new_solid_color(texture_size, texture_size, [0.8, 0.2, 0.2, 1.0])
        );
        
        self.textures.insert(
            "blue_wall".to_string(),
            Texture::new_solid_color(texture_size, texture_size, [0.2, 0.2, 0.8, 1.0])
        );
        
        self.textures.insert(
            "victory".to_string(),
            Texture:: new_victory_texture(texture_size,texture_size)
        );
        
    
    }

    pub fn get_texture(&self, name: &str) -> Option<&Texture> {
        self.textures.get(name)
    }

    pub fn add_texture(&mut self, name: String, texture: Texture) {
        self.textures.insert(name, texture);
    }

    pub fn list_textures(&self) -> Vec<String> {
        self.textures.keys().cloned().collect()
    }
}