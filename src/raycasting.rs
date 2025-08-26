// raycasting.rs - Corrección para que funcione la pared de victoria

use crate::map::Map;

#[derive(Debug, Clone)]
pub struct RaycastHit {
    pub distance: f64,
    pub hit_wall: bool,
    pub wall_side: u8,
    pub wall_x: f64,
    pub ray_angle: f64,
    pub map_x: usize,
    pub map_y: usize,
    pub texture_name: String,
    pub is_corner: bool,
}

impl RaycastHit {
    pub fn new() -> Self {
        RaycastHit {
            distance: f64::MAX,
            hit_wall: false,
            wall_side: 0,
            wall_x: 0.0,
            ray_angle: 0.0,
            map_x: 0,
            map_y: 0,
            texture_name: "brick".to_string(),
            is_corner: false,
        }
    }
}

pub struct RaycastEngine {
    pub max_distance: f64,
}

impl RaycastEngine {
    pub fn new(max_distance: f64) -> Self {
        RaycastEngine { max_distance }
    }

    pub fn cast_ray(&self, map: &Map, start_x: f64, start_y: f64, angle: f64) -> RaycastHit {
        let mut hit = RaycastHit::new();
        hit.ray_angle = angle;
        
        let dir_x = angle.cos();
        let dir_y = angle.sin();

        // Prevenir división por cero
        let delta_dist_x = if dir_x == 0.0 { f64::MAX } else { (1.0 / dir_x).abs() };
        let delta_dist_y = if dir_y == 0.0 { f64::MAX } else { (1.0 / dir_y).abs() };

        let mut map_x = start_x.floor() as i32;
        let mut map_y = start_y.floor() as i32;

        let (step_x, mut side_dist_x) = if dir_x < 0.0 {
            (-1, (start_x - map_x as f64) * delta_dist_x)
        } else {
            (1, (map_x as f64 + 1.0 - start_x) * delta_dist_x)
        };

        let (step_y, mut side_dist_y) = if dir_y < 0.0 {
            (-1, (start_y - map_y as f64) * delta_dist_y)
        } else {
            (1, (map_y as f64 + 1.0 - start_y) * delta_dist_y)
        };

        // DDA algorithm
        while !hit.hit_wall {
            // Avanzar al siguiente cuadro del mapa
            if side_dist_x < side_dist_y {
                side_dist_x += delta_dist_x;
                map_x += step_x;
                hit.wall_side = 0; // Pared vertical
            } else {
                side_dist_y += delta_dist_y;
                map_y += step_y;
                hit.wall_side = 1; // Pared horizontal
            }

            // Verificar límites del mapa
            if map_x < 0 || map_y < 0 || 
               map_x >= map.height as i32 || map_y >= map.width as i32 {
                hit.hit_wall = true;
                hit.distance = self.max_distance;
                hit.map_x = map_x.max(0) as usize;
                hit.map_y = map_y.max(0) as usize;
                hit.texture_name = "stone".to_string();
                break;
            }

            // CORRECCIÓN IMPORTANTE: Verificar pared después de moverse
            if map.grid[map_x as usize][map_y as usize] == 1 {
                hit.hit_wall = true;
                hit.map_x = map_x as usize;
                hit.map_y = map_y as usize;
                
                // CRUCIAL: Obtener la textura correcta aquí
                hit.texture_name = map.get_wall_texture(map_x as usize, map_y as usize).to_string();
                
                // Debug print para verificar
                if hit.texture_name == "victory" {
                    println!("🎯 VICTORIA WALL DETECTED at ({}, {}) with texture: {}", 
                             map_x, map_y, hit.texture_name);
                }
            }
        }

        // Calcular distancia perpendicular
        if hit.wall_side == 0 {
            hit.distance = ((map_x as f64 - start_x + (1 - step_x) as f64 / 2.0) / dir_x).abs();
            hit.wall_x = start_y + hit.distance * dir_y;
        } else {
            hit.distance = ((map_y as f64 - start_y + (1 - step_y) as f64 / 2.0) / dir_y).abs();
            hit.wall_x = start_x + hit.distance * dir_x;
        }

        // Obtener solo la parte fraccionaria para texturizado
        hit.wall_x -= hit.wall_x.floor();

        // Limitar distancia máxima
        if hit.distance > self.max_distance {
            hit.distance = self.max_distance;
        }
        
        if hit.hit_wall {
            hit.is_corner = self.is_corner(map, hit.map_x, hit.map_y);
        }

        hit
    }

    fn is_corner(&self, map: &Map, x: usize, y: usize) -> bool {
        // Verificar si esta celda es una esquina (tiene paredes en diagonal)
        let neighbors = [
            (x.wrapping_sub(1), y.wrapping_sub(1)), // Arriba-izquierda
            (x.wrapping_sub(1), y + 1),             // Arriba-derecha
            (x + 1, y.wrapping_sub(1)),             // Abajo-izquierda
            (x + 1, y + 1),                        // Abajo-derecha
        ];
        
        let mut wall_count = 0;
        for (nx, ny) in neighbors.iter() {
            if *nx < map.height && *ny < map.width && map.grid[*nx][*ny] == 1 {
                wall_count += 1;
            }
        }
        
        // Considerar esquina si tiene al menos 2 paredes en diagonal
        wall_count >= 2
    }

    pub fn cast_rays(&self, map: &Map, player_x: f64, player_y: f64, player_angle: f64, 
                     fov: f64, num_rays: usize) -> Vec<RaycastHit> {
        let mut hits = Vec::with_capacity(num_rays);
        let half_fov = fov / 2.0;
        
        for i in 0..num_rays {
            let ray_angle = player_angle - half_fov + (i as f64 / num_rays as f64) * fov;
            let hit = self.cast_ray(map, player_x, player_y, ray_angle);
            hits.push(hit);
        }
        
        hits
    }

    // Función para verificar line of sight entre dos puntos (para NPCs)
    pub fn has_line_of_sight(&self, map: &Map, x1: f64, y1: f64, x2: f64, y2: f64) -> bool {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let distance = (dx * dx + dy * dy).sqrt();
        
        if distance < 0.1 {
            return true; // Muy cerca
        }
        
        let angle = dy.atan2(dx);
        let step_size = 0.1; // Paso pequeño para verificar
        let steps = (distance / step_size) as usize;
        
        for i in 1..steps {
            let check_x = x1 + (angle.cos() * step_size * i as f64);
            let check_y = y1 + (angle.sin() * step_size * i as f64);
            
            if map.is_wall(check_x, check_y) {
                return false; // Hay una pared bloqueando
            }
        }
        
        true // No hay obstáculos
    }
}