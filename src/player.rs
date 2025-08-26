// player.rs - Lógica del jugador

use crate::map::Map;

#[derive(Debug, Clone)]
pub struct Player {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
    pub speed: f64,
    pub rot_speed: f64,
}

impl Player {
    pub fn new(x: f64, y: f64) -> Self {
        Player {
            x,
            y,
            angle: 0.0,
            speed: 0.005,
            rot_speed: 0.03,
        }
    }

    pub fn move_forward(&mut self, map: &Map) {
        let new_x = self.x + self.angle.cos() * self.speed;
        let new_y = self.y + self.angle.sin() * self.speed;
        if !map.is_wall(new_x, new_y) {
            self.x = new_x;
            self.y = new_y;
        }
    }

    pub fn move_backward(&mut self, map: &Map) {
        let new_x = self.x - self.angle.cos() * self.speed;
        let new_y = self.y - self.angle.sin() * self.speed;
        if !map.is_wall(new_x, new_y) {
            self.x = new_x;
            self.y = new_y;
        }
    }

    pub fn strafe_left(&mut self, map: &Map) {
        let new_x = self.x + self.angle.sin() * self.speed;
        let new_y = self.y - self.angle.cos() * self.speed;
        if !map.is_wall(new_x, new_y) {
            self.x = new_x;
            self.y = new_y;
        }
    }

    pub fn strafe_right(&mut self, map: &Map) {
        let new_x = self.x - self.angle.sin() * self.speed;
        let new_y = self.y + self.angle.cos() * self.speed;
        if !map.is_wall(new_x, new_y) {
            self.x = new_x;
            self.y = new_y;
        }
    }

    pub fn rotate(&mut self, delta: f64) {
        self.angle += delta * self.rot_speed;
    }

    pub fn rotate_left(&mut self) {
        self.rotate(-1.0);
    }

    pub fn rotate_right(&mut self) {
        self.rotate(1.0);
    }

    pub fn set_position(&mut self, x: f64, y: f64) {
        self.x = x;
        self.y = y;
    }

    pub fn get_position(&self) -> (f64, f64) {
        (self.x, self.y)
    }

    pub fn get_direction(&self) -> (f64, f64) {
        (self.angle.cos(), self.angle.sin())
    }
}