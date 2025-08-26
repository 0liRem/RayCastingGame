// sprite.rs - Sistema de sprites con oclusión de NPCs detrás de paredes

use piston_window::*;
use std::collections::HashMap;
use crate::map::Map;
use crate::player::Player;
use crate::raycasting::RaycastEngine;

#[derive(Debug, Clone)]
pub struct Sprite {
    pub x: f64,
    pub y: f64,
    pub texture_name: String,
    pub scale: f64,
    pub visible: bool,
}

impl Sprite {
    pub fn new(x: f64, y: f64, texture_name: String) -> Self {
        Sprite {
            x,
            y,
            texture_name,
            scale: 1.0,
            visible: true,
        }
    }

    pub fn distance_to_player(&self, player: &Player) -> f64 {
        let dx = self.x - player.x;
        let dy = self.y - player.y;
        (dx * dx + dy * dy).sqrt()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum NPCState {
    Idle,
    Patrolling,
    Chasing,
    Returning,
}

#[derive(Debug, Clone)]
pub struct Waypoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone)]
pub struct NPC {
    pub sprite: Sprite,
    pub state: NPCState,
    pub speed: f64,
    pub detection_range: f64,
    pub patrol_points: Vec<Waypoint>,
    pub current_target: usize,
    pub original_position: (f64, f64),
    pub direction: f64,
    pub animation_frame: usize,
    pub animation_timer: f64,
    pub frames_per_direction: usize,
    pub is_visible_to_player: bool, // Nueva propiedad para oclusión
}

impl NPC {
    pub fn new(x: f64, y: f64, texture_name: String) -> Self {
        NPC {
            sprite: Sprite::new(x, y, texture_name),
            state: NPCState::Idle,
            speed: 0.001,
            detection_range: 3.0,
            patrol_points: Vec::new(),
            current_target: 0,
            original_position: (x, y),
            direction: 0.0,
            animation_frame: 0,
            animation_timer: 0.0,
            frames_per_direction: 4,
            is_visible_to_player: true,
        }
    }

    pub fn add_patrol_point(&mut self, x: f64, y: f64) {
        self.patrol_points.push(Waypoint { x, y });
        if self.patrol_points.len() == 1 && self.state == NPCState::Idle {
            self.state = NPCState::Patrolling;
        }
    }

    pub fn create_room_patrol(x: f64, y: f64, texture_name: String, room_size: f64) -> Self {
        let mut npc = Self::new(x, y, texture_name);
        
        let offset = room_size * 0.3;
        npc.add_patrol_point(x - offset, y - offset);
        npc.add_patrol_point(x + offset, y - offset);
        npc.add_patrol_point(x + offset, y + offset);
        npc.add_patrol_point(x - offset, y + offset);
        
        npc
    }

    pub fn update(&mut self, map: &Map, player: &Player, delta_time: f64, raycast_engine: &RaycastEngine) {
        self.animation_timer += delta_time;
        
        if self.animation_timer >= 0.2 {
            self.animation_frame = (self.animation_frame + 1) % self.frames_per_direction;
            self.animation_timer = 0.0;
        }

        // Verificar visibilidad usando line of sight
        self.is_visible_to_player = raycast_engine.has_line_of_sight(
            map, 
            player.x, player.y, 
            self.sprite.x, self.sprite.y
        );

        match self.state {
            NPCState::Idle => {
                if !self.patrol_points.is_empty() {
                    self.state = NPCState::Patrolling;
                }
                self.check_player_detection(player, map, raycast_engine);
            },
            NPCState::Patrolling => {
                self.patrol(map);
                self.check_player_detection(player, map, raycast_engine);
            },
            NPCState::Chasing => {
                if self.sprite.distance_to_player(player) > self.detection_range * 1.5 ||
                   !self.is_visible_to_player {
                    self.state = NPCState::Returning;
                } else {
                    self.chase_player(map, player);
                }
            },
            NPCState::Returning => {
                if self.return_to_patrol(map) {
                    self.state = NPCState::Patrolling;
                }
            },
        }
    }

    fn check_player_detection(&mut self, player: &Player, map: &Map, raycast_engine: &RaycastEngine) {
        let distance = self.sprite.distance_to_player(player);
        
        // Solo puede detectar al jugador si:
        // 1. Está dentro del rango
        // 2. Tiene línea de visión directa
        if distance <= self.detection_range && 
           raycast_engine.has_line_of_sight(map, self.sprite.x, self.sprite.y, player.x, player.y) {
            self.state = NPCState::Chasing;
        }
    }

    fn patrol(&mut self, map: &Map) {
        if self.patrol_points.is_empty() {
            return;
        }

        let target = &self.patrol_points[self.current_target];
        let dx = target.x - self.sprite.x;
        let dy = target.y - self.sprite.y;
        let distance = (dx * dx + dy * dy).sqrt();

        if distance < 0.1 {
            self.current_target = (self.current_target + 1) % self.patrol_points.len();
        } else {
            let move_x = (dx / distance) * self.speed;
            let move_y = (dy / distance) * self.speed;
            
            if !map.is_wall(self.sprite.x + move_x, self.sprite.y + move_y) {
                self.sprite.x += move_x;
                self.sprite.y += move_y;
                self.direction = dy.atan2(dx);
            }
        }
    }

    fn chase_player(&mut self, map: &Map, player: &Player) {
        let dx = player.x - self.sprite.x;
        let dy = player.y - self.sprite.y;
        let distance = (dx * dx + dy * dy).sqrt();

        if distance > 0.1 {
            let chase_speed = self.speed * 1.5;
            let move_x = (dx / distance) * chase_speed;
            let move_y = (dy / distance) * chase_speed;
            
            if !map.is_wall(self.sprite.x + move_x, self.sprite.y + move_y) {
                self.sprite.x += move_x;
                self.sprite.y += move_y;
                self.direction = dy.atan2(dx);
            }
        }
    }

    fn return_to_patrol(&mut self, map: &Map) -> bool {
        if self.patrol_points.is_empty() {
            return true;
        }

        let target = &self.patrol_points[self.current_target];
        let dx = target.x - self.sprite.x;
        let dy = target.y - self.sprite.y;
        let distance = (dx * dx + dy * dy).sqrt();

        if distance < 0.1 {
            return true;
        }

        let move_x = (dx / distance) * self.speed;
        let move_y = (dy / distance) * self.speed;
        
        if !map.is_wall(self.sprite.x + move_x, self.sprite.y + move_y) {
            self.sprite.x += move_x;
            self.sprite.y += move_y;
            self.direction = dy.atan2(dx);
        }

        false
    }

    pub fn get_current_texture_frame(&self) -> String {
        let angle_degrees = (self.direction.to_degrees() + 360.0) % 360.0;
        let direction_index = ((angle_degrees + 22.5) / 45.0) as usize % 8;
        
        format!("{}_{}", self.sprite.texture_name, 
                direction_index * self.frames_per_direction + self.animation_frame)
    }
}

pub struct SpriteManager {
    pub sprites: Vec<Sprite>,
    pub npcs: Vec<NPC>,
    pub textures: HashMap<String, Vec<Vec<[f32; 4]>>>,
}

impl SpriteManager {
    pub fn new() -> Self {
        SpriteManager {
            sprites: Vec::new(),
            npcs: Vec::new(),
            textures: HashMap::new(),
        }
    }

    pub fn add_sprite(&mut self, sprite: Sprite) {
        self.sprites.push(sprite);
    }

    pub fn add_npc(&mut self, npc: NPC) {
        self.npcs.push(npc);
    }

    pub fn load_sprite_texture(&mut self, name: &str, texture_data: Vec<Vec<[f32; 4]>>) {
        self.textures.insert(name.to_string(), texture_data);
    }

    pub fn update(&mut self, map: &Map, player: &Player, delta_time: f64, raycast_engine: &RaycastEngine) {
        for npc in &mut self.npcs {
            npc.update(map, player, delta_time, raycast_engine);
        }
    }

    pub fn get_visible_sprites_by_distance(&self, player: &Player) -> Vec<(f64, &Sprite)> {
        let mut sprite_distances = Vec::new();
        
        // Añadir sprites estáticos visibles
        for sprite in &self.sprites {
            if sprite.visible {
                let distance = sprite.distance_to_player(player);
                sprite_distances.push((distance, sprite));
            }
        }
        
        // Añadir NPCs que son visibles al jugador
        for npc in &self.npcs {
            if npc.sprite.visible && npc.is_visible_to_player {
                let distance = npc.sprite.distance_to_player(player);
                sprite_distances.push((distance, &npc.sprite));
            }
        }
        
        // Ordenar por distancia (más lejos primero para renderizado correcto)
        sprite_distances.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        
        sprite_distances
    }

    pub fn get_sprites_by_distance(&self, player: &Player) -> Vec<(f64, &Sprite)> {
        // Mantener la función original para compatibilidad
        self.get_visible_sprites_by_distance(player)
    }

    pub fn clear_level(&mut self) {
        self.sprites.clear();
        self.npcs.clear();
    }

    pub fn setup_level1(&mut self) {
        self.clear_level();
        
        // Añadir NPCs para el nivel 1
        let mut guard1 = NPC::new(3.5, 3.5, "guard".to_string());
        guard1.add_patrol_point(3.5, 3.5);
        guard1.add_patrol_point(5.5, 3.5);
        guard1.add_patrol_point(5.5, 5.5);
        guard1.add_patrol_point(3.5, 5.5);
        self.add_npc(guard1);

        let enemy1 = NPC::new(7.5, 7.5, "enemy".to_string());
        self.add_npc(enemy1);

        // Objetos estáticos
        let item1 = Sprite::new(2.5, 2.5, "item".to_string());
        self.add_sprite(item1);

        let pickup1 = Sprite::new(8.5, 1.5, "pickup".to_string());
        self.add_sprite(pickup1);
    }

    pub fn setup_level2(&mut self) {
        self.clear_level();
        
        // NPCs más complejos para el nivel 2
        let mut guard1 = NPC::new(2.5, 5.5, "guard".to_string());
        guard1.add_patrol_point(2.5, 5.5);
        guard1.add_patrol_point(2.5, 8.5);
        guard1.add_patrol_point(5.5, 8.5);
        guard1.add_patrol_point(5.5, 5.5);
        self.add_npc(guard1);

        let mut guard2 = NPC::new(9.5, 2.5, "guard".to_string());
        guard2.add_patrol_point(9.5, 2.5);
        guard2.add_patrol_point(9.5, 4.5);
        self.add_npc(guard2);

        let enemy1 = NPC::new(6.5, 9.5, "enemy".to_string());
        self.add_npc(enemy1);

        // Más objetos para el nivel más grande
        let item1 = Sprite::new(1.5, 9.5, "item".to_string());
        self.add_sprite(item1);

        let pickup1 = Sprite::new(10.5, 1.5, "pickup".to_string());
        self.add_sprite(pickup1);

        let pickup2 = Sprite::new(7.5, 3.5, "pickup".to_string());
        self.add_sprite(pickup2);
    }

    pub fn create_default_npc(&mut self, x: f64, y: f64) {
        let npc = NPC::create_room_patrol(x, y, "guard".to_string(), 2.0);
        self.add_npc(npc);
    }
}