# AGENTS.md

Guía para agentes (y humanos) que trabajen en este repositorio.

## Proyecto

**Bichos**: mascota virtual de estética digital/cyberpunk donde cada criatura
es un *bug* (bicho = fallo informático) vivo. Inspirada mecánicamente en las
mascotas virtuales de bolsillo de los 90. Diseño completo en
[`docs/GDD.md`](docs/GDD.md).

**Nombre:** en todo texto visible (UI, docs, avisos legales) el proyecto se
llama **Bichos**. Los identificadores técnicos heredados (`vpet-*`, `vpet_*`,
la clave de guardado `vpet-demo-v1`, el repo `vpet-project`) se mantienen de
momento para no romper ramas ni partidas guardadas.

- **Fase 1:** PWA (Rust → WebAssembly + Canvas).
- **Fase 2:** ESP32 con TFT color 128×128 y 3 botones físicos.

## Estructura

```
AGENTS.md
docs/GDD.md              # Diseño del juego (fuente de verdad del diseño)
Cargo.toml               # Workspace
crates/vpet-core/        # Lógica pura, #![no_std]  ← implementado
  src/config.rs          #   constantes de balance
  src/species.rs         #   etapas, especies, atributos, parámetros por etapa
  src/evolution.rs       #   árbol como TABLA de datos (EDGES) + evaluación
  src/codex.rs           #   Códice persistente (descubiertas, rutas, visibilidad)
  src/game.rs            #   máquina de estados: tiempo, menú, ciclo de vida
  src/game/debug.rs      #   modo debug (feature `debug`)
  src/render.rs          #   RenderState / Screen / Event (contrato con frontends)
  src/train.rs           #   minijuego de sincronización
  src/battle.rs          #   combate contra bots
  src/menu.rs, input.rs, rng.rs
  tests/                 #   tests de integración (arnés en tests/common)
crates/vpet-sprites/     # Sprites 32×32 4bpp, #![no_std] (src/generated.rs es GENERADO)
tools/spritegen/         # PNG → generated.rs + assets/svg + apps/sprite-demo (std)
tools/evolution-tree/    # Plantilla → docs/art/arbol-evolutivo.html (GENERADO, make evolution-tree)
assets/palette.hex       # Paleta de 16 colores (formato Lospec; índice 0 = transparente)
assets/sprites/<especie>/<pose>.png   # FUENTE del arte (32×32)
assets/svg/              # GENERADO: SVG escalables
apps/sprite-demo/        # GENERADO: demo HTML de los sprites
crates/vpet-wasm/        # Puente wasm: exportaciones C-ABI + JSON (sin wasm-bindgen)
apps/web/                # PWA/demo: index.html, style.css, app.js (vpet_wasm.js es GENERADO)
.github/                 # CI (make ci), despliegue a Pages (pages.yml) y CODEOWNERS
LICENSE, LICENSE-ASSETS, NOTICE   # AGPL-3.0-or-later + CC BY-SA 4.0 + atribución
docker/, compose.yaml, Makefile   # toolchain dockerizado
```

## Reglas técnicas estrictas

1. **`crates/vpet-core` es `#![no_std]`.** Sin `std`, sin `alloc`, sin
   `HashMap`, sin relojes del sistema, sin E/S. La única dependencia permitida
   es `serde` (`default-features = false`, `features = ["derive"]`), opcional
   tras la feature `serde`. La feature `debug` (comandos de depuración, GDD §12)
   también debe compilar en `no_std`.
2. **El tiempo nunca se lee del OS.** Entra solo por
   `Game::tick(&mut self, now_secs: u64)`. La animación del minijuego avanza
   con `Game::frame()`, que también llama el frontend. Nada de `Instant`,
   `SystemTime` ni `Date.now()` dentro del core.
3. **Entrada = 3 botones.** Toda interacción pasa por
   `Game::press(Button)` con `Button::A` (navegar), `Button::B`
   (confirmar/acción) y `Button::C` (cancelar/volver).
4. **Salida = `RenderState`.** `Game::render()` devuelve un struct `Copy`
   (serializable con `serde`) con todo lo necesario para pintar en Canvas o
   TFT. Los frontends **no contienen lógica de juego**: si un frontend
   necesita calcular algo, añádelo a `RenderState`.
5. **Determinismo.** La aleatoriedad usa el `Rng` interno sembrado en
   `Game::new(seed, now)`. Misma semilla + mismas entradas ⇒ mismo estado.
6. **Todo cambio compila en `no_std` y pasa `cargo test` sin warnings.**

## Entorno: todo en Docker

No instales toolchains (rustup, node…) en el equipo anfitrión. Todo se
ejecuta en el contenedor definido en `docker/rust.Dockerfile` y
`compose.yaml` (las cachés de cargo y `target/` viven en volúmenes de Docker).

| Comando | Qué hace |
|---------|----------|
| `make build-image` | Construye la imagen `vpet-rust-dev` |
| `make test` | `cargo test` con `-D warnings` y todas las features |
| `make nostd` | Compila `vpet-core` para `riscv32imc-unknown-none-elf` y `thumbv7em-none-eabihf` (prueba real de `no_std`) |
| `make lint` | `cargo fmt --check` + `clippy -D warnings` |
| `make ci` | `test` + `nostd` + `lint` (obligatorio antes de integrar) |
| `make sprites` | Regenera código, SVG y demo desde los PNG |
| `make sprites-check` | Falla si lo generado no está al día (incluido en `ci`) |
| `make web` | Compila `vpet-wasm` y genera `apps/web/vpet_wasm.js` |
| `make serve` | Sirve `apps/web` en http://localhost:8080 (busybox en Docker) |
| `make evolution-tree` | Regenera el árbol ilustrado `docs/art/arbol-evolutivo.html` desde el WASM |
| `make fmt` | Formatea |
| `make shell` | Shell efímera en el contenedor |
| `make up` / `make exec` / `make down` | Contenedor persistente al que conectarse |

Si hace falta una herramienta nueva, añádela al Dockerfile.

## Convenciones

- **Diseño ↔ código sincronizados.** Un cambio de reglas o balance
  (`config.rs`, `Stage::params`, `evolution.rs`) actualiza `docs/GDD.md` en el
  mismo commit.
- **Tests:**
  - Unitarios junto al módulo (`#[cfg(test)] mod tests`) para funciones puras.
  - Integración en `crates/vpet-core/tests/` usando **solo la API pública**
    mediante el arnés `tests/common::Sim`, que decide leyendo `RenderState`
    (como haría un frontend). Si un test necesita un dato que no está en
    `RenderState`, probablemente el frontend también lo necesite.
  - Las rutas evolutivas se prueban jugando de verdad (botones + tiempo).
- Documentación de código y del juego en español; identificadores en inglés.
- Sin `unsafe` (`#![forbid(unsafe_code)]`).
- **Sprites:** la fuente son los PNG de `assets/sprites/<especie>/<pose>.png`
  (32×32, solo colores de `assets/palette.hex`, transparencia = alfa < 128).
  Poses: `idle0` (obligatoria), `idle1`, `happy`, `refuse`, `sleep`, `attack`;
  las que falten caen a `idle0`. Tras tocarlos, `make sprites`. Nunca edites
  a mano `generated.rs`, `assets/svg/` ni `apps/sprite-demo/`.
  `spritegen import-txt` convierte rejillas de texto a PNG para bocetar.
- Mantén `RenderState` ligero y `Copy`: sin `Vec`, `String` ni referencias.
- **Nombres de nivel = core.** Los 6 niveles se llaman Bit, Spark, Proto,
  Core, Alpha y Apex (niveles 1–6), con título y descripción en
  `Stage::{level,name,title,description}` (GDD §4.0). Ningún frontend, arte ni
  documento inventa otros nombres ("Bebé 1", "Niño", "Adulto"…): se leen
  del core (en la web, `S.stages` vía `vpet_static`).
- **Reglas de evolución = datos.** Cambiar el árbol es editar `EDGES` en
  `evolution.rs` (el orden importa: gana la primera arista que se cumple). El
  Códice y la web leen esa misma tabla; nunca dupliques reglas en el frontend
  (usa `Requirement::check` vía `vpet_codex`).
- **Frontend web:** solo pinta `RenderState`, reenvía botones y avanza el
  reloj. Los iconos y la fuente 3×5 viven de momento en `app.js`; deberán
  pasar a `vpet-sprites` antes del port a ESP32.

## Licencia y contribuciones

- Código: **AGPL-3.0-or-later** con términos adicionales de atribución
  (`NOTICE`). Arte y docs: **CC BY-SA 4.0** (`LICENSE-ASSETS`).
- Todo archivo fuente nuevo lleva la cabecera:
  `// SPDX-License-Identifier: AGPL-3.0-or-later` +
  `// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.`
- La UI debe mostrar siempre los créditos (pie de `apps/web/index.html`).
- `main` está protegida: solo se integra por Pull Request con el check `ci`
  en verde; no se hace push directo a `main`. Trabaja en ramas.

## Definición de terminado

`make ci` en verde y el GDD actualizado si cambió el diseño.
