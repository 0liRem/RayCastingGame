// input.rs - Manejo de entrada del usuario

use piston_window::*;

#[derive(Debug, Clone)]
pub struct KeyState {
    pub w: bool,
    pub a: bool,
    pub s: bool,
    pub d: bool,
    pub left: bool,
    pub right: bool,
    pub shift: bool,
    pub ctrl: bool,
}

impl KeyState {
    pub fn new() -> Self {
        KeyState {
            w: false,
            a: false,
            s: false,
            d: false,
            left: false,
            right: false,
            shift: false,
            ctrl: false,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn has_movement_input(&self) -> bool {
        self.w || self.a || self.s || self.d
    }

    pub fn has_rotation_input(&self) -> bool {
        self.left || self.right
    }
}

#[derive(Debug, Clone)]
pub struct InputHandler {
    pub keys: KeyState,
    pub mouse_sensitivity: f64,
}

impl InputHandler {
    pub fn new() -> Self {
        InputHandler {
            keys: KeyState::new(),
            mouse_sensitivity: 0.005,
        }
    }

    pub fn handle_key_press(&mut self, key: Key) {
        match key {
            Key::W => self.keys.w = true,
            Key::A => self.keys.a = true,
            Key::S => self.keys.s = true,
            Key::D => self.keys.d = true,
            Key::Left => self.keys.left = true,
            Key::Right => self.keys.right = true,
            Key::LShift | Key::RShift => self.keys.shift = true,
            Key::LCtrl | Key::RCtrl => self.keys.ctrl = true,
            _ => {}
        }
    }

    pub fn handle_key_release(&mut self, key: Key) {
        match key {
            Key::W => self.keys.w = false,
            Key::A => self.keys.a = false,
            Key::S => self.keys.s = false,
            Key::D => self.keys.d = false,
            Key::Left => self.keys.left = false,
            Key::Right => self.keys.right = false,
            Key::LShift | Key::RShift => self.keys.shift = false,
            Key::LCtrl | Key::RCtrl => self.keys.ctrl = false,
            _ => {}
        }
    }

    pub fn get_movement_vector(&self) -> (f64, f64) {
        let mut forward = 0.0;
        let mut strafe = 0.0;

        if self.keys.w { forward += 1.0; }
        if self.keys.s { forward -= 1.0; }
        if self.keys.d { strafe += 1.0; }
        if self.keys.a { strafe -= 1.0; }

        (forward, strafe)
    }

    pub fn get_rotation(&self) -> f64 {
        let mut rotation = 0.0;
        if self.keys.left { rotation -= 1.0; }
        if self.keys.right { rotation += 1.0; }
        rotation
    }

    pub fn is_running(&self) -> bool {
        self.keys.shift
    }

    pub fn set_mouse_sensitivity(&mut self, sensitivity: f64) {
        self.mouse_sensitivity = sensitivity.clamp(0.001, 0.1);
    }
}