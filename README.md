# Raycaster - Analog Horror Maze

Un motor de raycasting 3D en tiempo real implementado en Rust usando Raylib. El juego presenta una experiencia de terror analógico con estética VHS, perfect para explorar un laberinto inquietante.

## Descripción del Proyecto

Este es un raycaster tipo Wolfenstein 3D que renderiza un laberinto 3D jugable en tiempo real sin librerías gráficas externas más allá de Raylib. El proyecto incluye:

- **Motor de Raycasting**: Algoritmo DDA para casting de rayos y detección de colisiones
- **Sistema de Control**: Movimiento con WASD/Flechas, rotación con A/D o Q/E
- **Múltiples Tipos de Paredes**: 5 tipos diferentes de paredes con colores temáticos
- **Efectos Visuales VHS**: Scanlines, ruido analógico, aberración cromática, viñeta
- **Iluminación Atmosférica**: Gradiente de oscuridad por distancia
- **Interfaz de Juego**: Menú de inicio y pantalla de victoria estilo VHS

## Requisitos

- Rust 1.70+
- CMake 3.0+
- Compilador C (clang/gcc)

## Compilación

```bash
# Compilación Debug (desarrollo)
cargo build

# Compilación Release (optimizado)
cargo build --release
```

## Ejecución

```bash
# Debug
cargo run

# Release (recomendado para mejor rendimiento)
cargo run --release
```

## Controles del Juego

### Menú Principal
- **ENTER**: Iniciar juego
- **ESC**: Salir

### Jugabilidad
- **W / ↑**: Avanzar
- **S / ↓**: Retroceder
- **A / ←**: Rotar izquierda
- **D / →**: Rotar derecha
- **Q**: Moverse hacia la izquierda (strafing)
- **E**: Moverse hacia la derecha (strafing)
- **ESC**: Ir a menú de victoria (salir del juego)

## Estructura del Proyecto

```
src/
 ├─ main.rs          # Bucle principal y renderizado 3D
 ├─ framebuffer.rs   # Sistema de buffer de píxeles
 ├─ player.rs        # Lógica del jugador y movimiento
 ├─ maze.rs          # Carga y manejo del mapa
 ├─ line.rs          # Algoritmo de Bresenham
 ├─ cast_ray.rs      # Motor de raycasting (DDA)
 ├─ post_fx.rs       # Efectos de post-procesamiento VHS
 └─ audio.rs         # Sistema de audio (preparado para expansión)

assets/
 ├─ textures/        # Texturas de paredes (pendientes)
 ├─ sounds/          # Efectos de sonido (pendientes)
 └─ music/           # Música ambiental (pendiente)

maze.txt            # Mapa del laberinto
```

## Formato del Mapa (maze.txt)

El archivo `maze.txt` define el laberinto usando caracteres especiales:

- `p`: Pared tipo 1 (marrón oscuro) - Concreto sucio
- `g`: Pared tipo 2 (verde oscuro) - Metal oxidado
- `|`: Pared tipo 3 (azul acero) - Tubería industrial
- `+`: Pared tipo 4 (oliva) - Azulejos rotos
- `-`: Pared tipo 5 (marrón rojizo) - Madera podrida
- ` ` (espacio): Área vacía

Ejemplo:
```
pppppppppppppp
p            p
p  g     |   p
p            p
p  +     -   p
p            p
pppppppppppppp
```

## Características Implementadas

### Core (Obligatorio)
- Renderizado 3D por raycasting
- Movimiento del jugador (WASD/Flechas)
- Detección de colisiones
- 5 tipos diferentes de paredes
- Iluminación por distancia
- Menú principal y pantalla de victoria
- Rendimiento > 15 FPS

### Efectos VHS
- Scanlines (líneas de barrido CRT)
- Ruido analógico
- Viñeta (oscurecimiento de esquinas)
- Aberración cromática (separación RGB)
- Color grading oscuro

### Extras (Pendientes)
- Texturas detalladas en paredes
- Sistema de audio completo (música + SFX)
- Sprite de entidad perturbadora
- Minimap en esquina de pantalla
- Glitches visuales avanzados

## Rendimiento

- **Resolución**: 1024x768
- **Framerate Objetivo**: 60 FPS
- **Framerate Mínimo**: 15 FPS (cumplido)
- **Opciones de Optimización**:
  - Reducir resolución (modificar `SCREEN_WIDTH` y `SCREEN_HEIGHT` en `main.rs`)
  - Limitar distancia máxima de rayos (`MAX_RAY_DISTANCE`)
  - Compilar en Release mode

## Tecnología

- **Lenguaje**: Rust 2021 Edition
- **Librería Gráfica**: Raylib 5.0
- **Algoritmos**:
  - DDA (Digital Differential Analyzer) para raycasting
  - Bresenham para líneas
  - Iluminación por distancia

## Concepto Artístico

El proyecto implementa una experiencia de **terror analógico** - estética VHS degradada, colores desaturados, efectos de distorsión visual y atmósfera oscura. La idea es simular una grabación de vigilancia antigua o película VHS corrupta, creando una sensación de inquietud a través de la atmósfera visual más que por elementos aterradores tradicionales.

### Paleta de Colores
- Negro profundo (#000000 - #1a1a1a)
- Gris oscuro (#2a2a2a - #404040)
- Verde monitor CRT (#00FF41)
- Azul frío (#1a3a52)
- Marrón oxidado (#3d2817)

## Planes Futuros

1. **Audio Inmersivo**: Implementar música ambiental y efectos de sonido
2. **Entidades Visuales**: Agregar sprites de entidades perturbadoras
3. **Minimap**: Sistema de mapa 2D en tiempo real
4. **Enemigos**: Sistema de IA para enemigos (opcional)
5. **Multiples Niveles**: Soporte para diferentes mapas
6. **Grabación de Gameplay**: Exportar video del gameplay

## Problemas Conocidos

- Los efectos VHS pueden causar parpadeo en algunos monitores
- El ruido analógico es completamente pseudo-aleatorio
- No hay sonido ni música aún

## Créditos

Desarrollado como proyecto de computación gráfica en Rust.

Tutoriales referenciados:
- [Raycasting Tutorial](https://lodev.org/cgtutor/raycasting.html)
- [Raylib Rust Bindings](https://github.com/deltaphc/raylib-rs)

## Licencia

Proyecto educativo de universidad.

---

**Estado**: En desarrollo activo - Fase de Atmosfera y Efectos
