// sprite_loader.rs - Cargador de texturas de sprites desde archivos

use std::path::Path;
use std::collections::HashMap;

pub struct SpriteTextureLoader {
    pub loaded_textures: HashMap<String, Vec<Vec<[f32; 4]>>>,
}

impl SpriteTextureLoader {
    pub fn new() -> Self {
        SpriteTextureLoader {
            loaded_textures: HashMap::new(),
        }
    }

    // Cargar texturas desde la carpeta assets/Sprites
    pub fn load_sprite_textures(&mut self, assets_path: &Path) {
        let sprites_path = assets_path.join("Sprites");
        
        if !sprites_path.exists() {
            println!("Advertencia: Carpeta de sprites no encontrada: {:?}", sprites_path);
            self.create_default_sprite_textures();
            return;
        }

        // Intentar cargar sprites específicos
        let sprite_files = vec![
            ("guard", "guard.png"),
            ("enemy", "enemy.png"),
            ("item", "item.png"),
            ("pickup", "pickup.png"),
        ];

        let mut loaded_any = false;
        for (name, filename) in sprite_files {
            let sprite_path = sprites_path.join(filename);
            if sprite_path.exists() {
                match self.load_png_texture(&sprite_path) {
                    Ok(texture) => {
                        self.loaded_textures.insert(name.to_string(), texture);
                        println!("Textura de sprite cargada: {}", name);
                        loaded_any = true;
                    },
                    Err(e) => {
                        println!("Error cargando textura {}: {}", name, e);
                    }
                }
            }
        }

        if !loaded_any {
            println!("No se pudieron cargar texturas de archivos, usando texturas por defecto");
            self.create_default_sprite_textures();
        }
    }

    // Método simplificado para crear texturas por defecto sin dependencias externas
    fn create_default_sprite_textures(&mut self) {
        // Crear texturas simples de 32x32 píxeles
        let size = 32;

        // Guardia (verde con casco)
        let guard_texture = self.create_guard_texture(size);
        self.loaded_textures.insert("guard".to_string(), guard_texture);

        // Item (dorado)
        let item_texture = self.create_item_texture(size);
        self.loaded_textures.insert("item".to_string(), item_texture);

        // Enemigo (rojo)
        let enemy_texture = self.create_enemy_texture(size);
        self.loaded_textures.insert("enemy".to_string(), enemy_texture);

        // Pickup (azul brillante)
        let pickup_texture = self.create_pickup_texture(size);
        self.loaded_textures.insert("pickup".to_string(), pickup_texture);

        println!("Texturas de sprites por defecto creadas");
    }

    fn create_guard_texture(&self, size: usize) -> Vec<Vec<[f32; 4]>> {
        let mut texture = vec![vec![[0.0, 0.0, 0.0, 0.0]; size]; size]; // Transparente

        for y in 0..size {
            for x in 0..size {
                let center_x = size as f32 / 2.0;
                let center_y = size as f32 / 2.0;
                let distance = ((x as f32 - center_x).powi(2) + (y as f32 - center_y).powi(2)).sqrt();
                
                if distance < size as f32 * 0.4 {
                    // Cuerpo verde
                    texture[y][x] = [0.2, 0.8, 0.2, 1.0];
                    
                    // Casco en la parte superior
                    if y < size / 3 {
                        texture[y][x] = [0.6, 0.6, 0.6, 1.0]; // Gris
                    }
                    
                    // Cara en el medio
                    if y >= size / 3 && y < size * 2 / 3 && x >= size / 3 && x < size * 2 / 3 {
                        texture[y][x] = [0.9, 0.7, 0.5, 1.0]; // Color piel
                    }
                }
            }
        }
        texture
    }

    fn create_item_texture(&self, size: usize) -> Vec<Vec<[f32; 4]>> {
        let mut texture = vec![vec![[0.0, 0.0, 0.0, 0.0]; size]; size];

        for y in 0..size {
            for x in 0..size {
                let center_x = size as f32 / 2.0;
                let center_y = size as f32 / 2.0;
                let distance = ((x as f32 - center_x).powi(2) + (y as f32 - center_y).powi(2)).sqrt();
                
                if distance < size as f32 * 0.3 {
                    // Objeto dorado brillante
                    let brightness = 1.0 - (distance / (size as f32 * 0.3)) * 0.3;
                    texture[y][x] = [1.0 * brightness, 0.8 * brightness, 0.0, 1.0];
                }
            }
        }
        texture
    }

    fn create_enemy_texture(&self, size: usize) -> Vec<Vec<[f32; 4]>> {
        let mut texture = vec![vec![[0.0, 0.0, 0.0, 0.0]; size]; size];

        for y in 0..size {
            for x in 0..size {
                let center_x = size as f32 / 2.0;
                let center_y = size as f32 / 2.0;
                let distance = ((x as f32 - center_x).powi(2) + (y as f32 - center_y).powi(2)).sqrt();
                
                if distance < size as f32 * 0.4 {
                    // Enemigo rojo con detalles oscuros
                    texture[y][x] = [0.8, 0.1, 0.1, 1.0];
                    
                    // Ojos brillantes
                    if y >= size / 4 && y < size / 2 {
                        if (x >= size / 4 && x < size / 3) || (x >= size * 2 / 3 && x < size * 3 / 4) {
                            texture[y][x] = [1.0, 0.0, 0.0, 1.0]; // Rojo brillante
                        }
                    }
                }
            }
        }
        texture
    }

    fn create_pickup_texture(&self, size: usize) -> Vec<Vec<[f32; 4]>> {
        let mut texture = vec![vec![[0.0, 0.0, 0.0, 0.0]; size]; size];

        for y in 0..size {
            for x in 0..size {
                let center_x = size as f32 / 2.0;
                let center_y = size as f32 / 2.0;
                let distance = ((x as f32 - center_x).powi(2) + (y as f32 - center_y).powi(2)).sqrt();
                
                if distance < size as f32 * 0.35 {
                    // Cristal azul brillante
                    let pulse = ((y + x) as f32 * 0.2).sin() * 0.2 + 0.8;
                    texture[y][x] = [0.2 * pulse, 0.6 * pulse, 1.0 * pulse, 1.0];
                }
            }
        }
        texture
    }

    // Método stub para cargar PNG (requeriría una librería como image)
    fn load_png_texture(&self, _path: &Path) -> Result<Vec<Vec<[f32; 4]>>, String> {
        // Esta función requeriría la crate `image` para implementar completamente
        // Por ahora devuelve error para usar las texturas por defecto
        Err("Carga de PNG no implementada - usando texturas por defecto".to_string())
    }

    pub fn get_texture(&self, name: &str) -> Option<&Vec<Vec<[f32; 4]>>> {
        self.loaded_textures.get(name)
    }

    pub fn has_texture(&self, name: &str) -> bool {
        self.loaded_textures.contains_key(name)
    }
}

// Función de utilidad para integrar con SpriteManager
pub fn load_sprites_into_manager(
    sprite_manager: &mut crate::sprite::SpriteManager, 
    assets_path: &Path
) {
    let mut loader = SpriteTextureLoader::new();
    loader.load_sprite_textures(assets_path);
    
    // Transferir texturas cargadas al sprite manager
    for (name, texture) in loader.loaded_textures {
        sprite_manager.load_sprite_texture(&name, texture);
    }
}