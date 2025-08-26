// map.rs - Sistema de múltiples mapas mejorado

#[derive(Debug, Clone)]
pub struct Map {
    pub grid: Vec<Vec<u8>>,
    pub width: usize,
    pub height: usize,
    pub name: String,
    pub spawn_point: (f64, f64),
    pub victory_walls: Vec<(usize, usize)>, 
}

impl Map {
    pub fn new() -> Self {
        Self::level1()
    }

    pub fn level1() -> Self {
        let grid = vec![
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 0, 1, 0, 0, 1, 1, 0, 0, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 0, 1, 1, 0, 0, 1, 1, 0, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 0, 0, 0, 1, 1, 0, 0, 0, 1],
            vec![1, 0, 1, 0, 0, 0, 0, 1, 0, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        ];
        
        let height = grid.len();
        let width = if height > 0 { grid[0].len() } else { 0 };
        let mut victory_walls = Vec::new();
        victory_walls.push((9, 9)); // Coordenada de la pared de victoria
        
        Map { 
            grid, 
            width, 
            height, 
            name: "Nivel 1 - Introducción".to_string(),
            spawn_point: (1.5, 1.5),
            victory_walls,
        }
    }

    pub fn level2() -> Self {
        let grid = vec![
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1],
            vec![1, 0, 1, 1, 0, 0, 1, 0, 0, 1, 0, 1],
            vec![1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 1],
            vec![1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1],
            vec![1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 0, 1, 1, 0, 0, 0, 0, 1, 1, 0, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        ];
        
        let height = grid.len();
        let width = if height > 0 { grid[0].len() } else { 0 };
        let mut victory_walls = Vec::new();
        victory_walls.push((10, 10));
        Map { 
            grid, 
            width, 
            height, 
            name: "Nivel 2 - Laberinto".to_string(),
            spawn_point: (1.5, 1.5),
            victory_walls,
        }
    }

    pub fn from_grid(grid: Vec<Vec<u8>>) -> Self {
        let height = grid.len();
        let width = if height > 0 { grid[0].len() } else { 0 };
        let spawn_point = Self::find_spawn_point_in_grid(&grid);
        let victory_walls = Vec::new();
        Map { 
            grid, 
            width, 
            height, 
            name: "Mapa Personalizado".to_string(),
            spawn_point,
            victory_walls,
        }
    }

    pub fn is_wall(&self, x: f64, y: f64) -> bool {
        let x = x as usize;
        let y = y as usize;
        
        if x >= self.height || y >= self.width {
            return true; // Fuera de límites = pared
        }
        
        self.grid[x][y] == 1
    }

    pub fn get_cell(&self, x: usize, y: usize) -> Option<u8> {
        if x < self.height && y < self.width {
            Some(self.grid[x][y])
        } else {
            None
        }
    }

    pub fn is_valid_position(&self, x: f64, y: f64) -> bool {
        let x = x as usize;
        let y = y as usize;
        x < self.height && y < self.width
    }

    pub fn find_spawn_point(&self) -> Option<(f64, f64)> {
        Some(self.spawn_point)
    }

    fn find_spawn_point_in_grid(grid: &Vec<Vec<u8>>) -> (f64, f64) {
        for (i, row) in grid.iter().enumerate() {
            for (j, &cell) in row.iter().enumerate() {
                if cell == 0 { // Espacio libre
                    return (i as f64 + 0.5, j as f64 + 0.5);
                }
            }
        }
        (1.5, 1.5) // Valor por defecto
    }

    pub fn get_dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }
    pub fn is_victory_wall(&self, x: usize, y: usize) -> bool {
        self.victory_walls.contains(&(x, y))
    }

    pub fn get_wall_texture(&self, x: usize, y: usize) -> &str {
            if self.is_victory_wall(x, y) {
                println!("¡Renderizando pared de victoria en ({}, {})!", x, y);
            "victory" // Textura especial para pared de victoria
        } else if x == 0 || y == 0 || x == self.height - 1 || y == self.width - 1 {
            // Paredes exteriores - piedra musgosa
            "mossy_stone"
        } else {
            // Asignar texturas basadas en posición para variedad
            match (x * y) % 7 {
                0 => "brick",
                1 => "stone",
                2 => "mossy_stone",
                3 => "rusty_metal",
                4 => "wood",
                5 => "brick",
                _ => "stone",
            }
        }
}
    pub fn get_floor_texture(&self, x: usize, y: usize) -> &str {
        // Alternar entre texturas de suelo
        if (x + y) % 2 == 0 {
            "stone_floor"
        } else {
            "checker_floor"
        }
    }

    pub fn get_ceiling_texture(&self) -> &str {
        "vaulted_ceiling"
    }
}
pub struct MapManager {
    pub maps: Vec<Map>,
    pub current_map: usize,
}

impl MapManager {
    pub fn new() -> Self {
        MapManager {
            maps: vec![Map::level1(), Map::level2()],
            current_map: 0,
        }
    }
    pub fn get_current_map_ref(&self) -> &Map {
        &self.maps[self.current_map]
    }
    pub fn get_current_map(&self) -> Map {
        self.maps[self.current_map].clone()
    }

    pub fn next_level(&mut self) -> bool {
        if self.current_map + 1 < self.maps.len() {
            self.current_map += 1;
            true
        } else {
            false
        }
    }

    pub fn previous_level(&mut self) -> bool {
        if self.current_map > 0 {
            self.current_map -= 1;
            true
        } else {
            false
        }
    }

    pub fn reset_to_first(&mut self) {
        self.current_map = 0;
    }

    pub fn get_level_info(&self) -> String {
        format!("Nivel {} de {}: {}", 
                self.current_map + 1, 
                self.maps.len(), 
                self.maps[self.current_map].name)
    }
        pub fn get_level_name(&self, index: usize) -> Option<&str> {
        if index < self.maps.len() {
            Some(&self.maps[index].name)
        } else {
            None
        }
    }
    pub fn get_level_count(&self) -> usize {
        self.maps.len()
    }

    pub fn get_level_difficulty(&self, index: usize) -> &'static str {
        // Puedes implementar lógica para determinar la dificultad
        match index {
            0 => "Fácil",
            1 => "Medio",
            _ => "Desconocido",
        }
    }
}