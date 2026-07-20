# Lab 1 — Relleno de Polígonos con Scanline Fill

Implementación en Rust de un algoritmo de relleno de polígonos (*scanline fill*) usando la librería [raylib](https://www.raylib.com/) a través de sus bindings de Rust ([raylib-rs](https://github.com/raylib-rs/raylib-rs)). El programa genera una imagen en memoria, rellena 5 polígonos definidos por coordenadas, y exporta el resultado como `out.png`.

## Resultado

![Resultado](out.png)

## Algoritmo

El relleno se realiza con un algoritmo de **scanline** clásico:

1. Para cada fila horizontal (`y`) dentro del rango vertical del polígono, se calculan los puntos donde las aristas del polígono cruzan esa línea.
2. Los cruces se ordenan de izquierda a derecha.
3. Se rellenan los píxeles entre cada par de cruces consecutivos (entra–sale, entra–sale...), siguiendo la regla **par-impar** (*even-odd rule*).

### Manejo de agujeros

El Polígono 4 contiene un agujero (Polígono 5) que no debe rellenarse. En lugar de tratarlo como un caso especial, las aristas de ambos polígonos se procesan **juntas** en la misma pasada del algoritmo. Como la regla par-impar acumula cruces de todos los contornos, al entrar a la región del agujero el conteo vuelve a ser par y el relleno se detiene automáticamente ahí — sin necesitar lógica adicional de recorte.

## Polígonos incluidos

| Polígono | Descripción           | Relleno | Línea  |
|----------|-----------------------|---------|--------|
| 1        | Estrella               | Rojo    | Blanco |
| 2        | Rombo                   | Verde   | Negro  |
| 3        | Triángulo               | Azul    | Blanco |
| 4        | Figura compuesta (con agujero) | Morado  | Dorado |
| 5        | Agujero dentro del Polígono 4 | *(sin relleno)* | Dorado |

## Estructura del proyecto
lab_polygon_fill/
├── src/
│ └── main.rs # Algoritmo de scanline fill + definición de los polígonos
├── Cargo.toml # Dependencias (raylib con feature "full")
├── out.png # Imagen resultante
└── .gitignore # Excluye la carpeta target/

## Cómo ejecutar

Requiere tener instalado [Rust](https://www.rust-lang.org/tools/install), [CMake](https://cmake.org/download/) y [LLVM](https://github.com/llvm/llvm-project/releases) (dependencias nativas de raylib).

```bash
git clone https://github.com/samuelrobledo52/Lab1-Graficas.git
cd Lab1-Graficas
cargo run
```

Esto genera (o regenera) `out.png` en la raíz del proyecto.

## Autor

Samuel Antonio Robledo López — Universidad del Valle de Guatemala
