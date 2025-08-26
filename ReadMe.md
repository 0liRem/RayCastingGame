# Raycasting Game - Rust

Un juego de raycasting 3D desarrollado en Rust usando la librería Piston

## Características

- **Motor de Raycasting 3D**: Renderizado pseudo-3D usando técnicas de raycasting clásicas
- **Sistema de Mapas Múltiples**: Navegación entre diferentes niveles con el objetivo de escapar
- **NPCs Inteligentes**: Enemigos y guardias con IA básica de patrullaje y persecución (en proceso)
- **Sistema de Audio**: Música de fondo y efectos de sonido usando Rodio
- **Texturas Dinámicas**: Sistema de texturas para paredes, suelos y techos
- **Minimapa Interactivo**: Visualización del entorno y posiciones de NPCs
- **Menús Completos**: Sistema de menús con configuración de resolución, volumen y selección de niveles
- **Detección de Victoria**: Paredes especiales que activan la progresión entre niveles


## Video Demostración

[![Raycasting Game Demo](https://i9.ytimg.com/vi/NotdGQq2Zjc/mqdefault.jpg?sqp=CLTEt8UG-oaymwEmCMACELQB8quKqQMa8AEB-AH-BIAC4AOKAgwIABABGEIgOih_MA8=&rs=AOn4CLBeRRAabcWppK-i11267UQVVImp3A)](https://youtu.be/NotdGQq2Zjc)




### Dependencias de Rust
```toml
[dependencies]
piston_window = "0.130.0"
find_folder = "0.3.0"
rodio = "0.17"
```

### Requisitos del Sistema
- **Sistema Operativo**: Windows 10+, Linux, macOS
- **Memoria RAM**: 512 MB mínimo
- **Procesador**: Cualquier procesador moderno
- **Audio**: Tarjeta de sonido compatible

## Instalación

### Desde el Código Fuente

1. **Clona el repositorio**:
```bash
git clone https://github.com/0liRem/RayCastingGame
cd proyecto_raycasting
```

2. **Instala Rust** (si no lo tienes):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

3. **Compila y ejecuta**:
```bash
cargo run --release
```

### Estructura de Archivos de Assets

Asegúrate de tener la siguiente estructura de carpetas para los assets:

```
assets/
├── Fonts/
│   └── PistonBlack-Regular.ttf
├── Sound/
│   ├── Music/
│   │   └── OP.ogg
│   └── Effects/
│       ├── back_001.ogg
│       ├── click_002.ogg
│       ├── confirmation_001.ogg
│       └── footstep01.ogg
├── Textures/
│   └── (texturas de paredes)
└── Sprites/
    └── (sprites de NPCs y objetos)
```

## Controles

### Movimiento
- **W, A, S, D**: Movimiento básico (adelante, izquierda, atrás, derecha)
- **Mouse**: Rotación de la cámara
- **Shift**: Correr (movimiento más rápido)
- **Flechas Izquierda/Derecha**: Rotación con teclado

### Interface
- **Tab**: Alternar minimapa
- **ESC**: Salir
- **Enter**: Confirmar selección en menús
- **↑↓**: Navegar en menús

## Arquitectura del Proyecto

### Módulos Principales

- **`main.rs`**: Loop principal del juego y gestión de estados
- **`raycasting.rs`**: Motor de raycasting y cálculos 3D
- **`renderer.rs`**: Sistema de renderizado y gráficos
- **`map.rs`**: Gestión de mapas y geometría del mundo
- **`player.rs`**: Lógica del jugador y movimiento
- **`sprite.rs`**: Sistema de sprites y NPCs
- **`audio.rs`**: Sistema de audio y efectos sonoros
- **`input.rs`**: Manejo de entrada del usuario
- **`menu.rs`**: Sistema de menús y navegación
- **`config.rs`**: Configuración del juego
- **`texture.rs`**: Gestión de texturas

### Estados del Juego

```rust
enum GameState {
    MainMenu,      // Menú principal
    LevelSelect,   // Selección de nivel
    Settings,      // Configuración
    Playing,       // Jugando
    Paused,        // Pausado
    Victory,       // Pantalla de victoria
    GameOver,      // Pantalla de derrota
}
```

## Características Técnicas

### Sistema de Raycasting
- Algoritmo DDA (Digital Differential Analyzer)
- Corrección de distancia perpendicular para evitar efecto "ojo de pez"
- Detección de colisiones optimizada
- Renderizado de texturas en tiempo real

### Sistema de NPCs
- Estados: Idle, Patrolling, Chasing, Returning
- Detección de línea de visión
- Patrullaje por waypoints
- Persecución inteligente del jugador

### Optimizaciones
- Culling de sprites fuera del campo de visión
- Oclusión básica para sprites detrás de paredes
- Gestión eficiente de memoria para texturas
- Cache de cálculos de raycasting

## Niveles Incluidos

### Nivel 1 - Introducción
- Mapa simple 10x10
- Un guardia patrullando
- Objetivo: Alcanzar la pared de victoria

### Nivel 2 - Laberinto
- Mapa complejo 12x12
- Múltiples NPCs
- Desafío aumentado

## Configuración

### Resoluciones Soportadas
- 800x600
- 1024x768
- 1280x720
- 1920x1080

### Opciones de Audio
- Control de volumen (0-100%)
- Música de fondo
- Efectos de sonido

## Desarrollo

### Compilación para Release
```bash
cargo build --release
```

### Pruebas
```bash
cargo test
```

### Generación de Documentación
```bash
cargo doc --open
```

## Contribuir

1. Fork el proyecto
2. Crea una rama para tu feature (`git checkout -b feature/AmazingFeature`)
3. Commit tus cambios (`git commit -m 'Add some AmazingFeature'`)
4. Push a la rama (`git push origin feature/AmazingFeature`)
5. Abre un Pull Request

### Áreas de Mejora

- [ ] Más niveles y mapas
- [ ] Sistema de armas
- [ ] Mejores texturas y sprites
- [ ] Efectos de iluminación
- [ ] Música dinámica
- [ ] Sistema de guardado
- [ ] Editor de mapas
- [ ] Texturas colisionando

## Troubleshooting

### Problemas Comunes

**El audio no funciona**:
- Verifica que los archivos de audio estén en `assets/Sound/`
- Comprueba que tienes los drivers de audio instalados

**Texturado incorrecto**:
- Asegúrate de que las texturas estén en `assets/Textures/`
- Verifica los nombres de archivo en `texture.rs`

**Rendimiento bajo**:
- Compila en modo release (`--release`)
- Reduce la resolución en el menú de configuración

## Créditos

- **Motor**: Desarrollado desde cero en Rust
- **Gráficos**: Piston Game Engine
- **Audio**: Rodio Audio Library
- **Inspiración**: Lunacid


## Changelog

### v1.0.0
- Sistema de raycasting básico implementado
- Dos niveles jugables
- Sistema completo de menús
- Audio y efectos de sonido
- NPCs con IA básica
- Sistema de texturas

---