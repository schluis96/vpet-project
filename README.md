# Bichos

> *Bug* = bicho = fallo informático.

Cría tu propio **bicho**: un fallo informático vivo que nace en el sistema,
se alimenta de datos, se corrompe si lo descuidas y evoluciona según cómo lo
cuides. Estética digital/cyberpunk, inspirada mecánicamente en las mascotas
virtuales de bolsillo de los 90: cuida, entrena, combate y descubre
14 criaturas en un árbol evolutivo de 6 etapas.

- **Núcleo** en Rust `no_std` (`crates/vpet-core`), determinista y sin E/S.
- **PWA** (WebAssembly + Canvas) en `apps/web`, con códice y modo debug.
- **Futuro:** ESP32 con TFT 128×128 y 3 botones.

Diseño completo en [`docs/GDD.md`](docs/GDD.md). Guía de desarrollo en
[`AGENTS.md`](AGENTS.md).

## Probarlo

**Demo online:** https://schluis96.github.io/vpet-project/ (se publica sola
en cada cambio de `main`).

| Página | URL |
|--------|-----|
| Demo jugable | https://schluis96.github.io/vpet-project/ |
| Árbol evolutivo ilustrado | https://schluis96.github.io/vpet-project/arbol/ |
| Galería de sprites | https://schluis96.github.io/vpet-project/sprites/ |

En local:

Todo el toolchain corre en Docker; no hace falta instalar Rust.

```sh
make web     # compila el núcleo a wasm
open apps/web/index.html     # o: make serve  ->  http://localhost:8080
make ci      # tests + compilación no_std + lint
```

## Contribuir

La rama `main` está protegida: los cambios entran solo mediante Pull Request,
con el CI en verde, y los revisa y acepta el autor.

## Licencia

- **Código:** [AGPL-3.0-or-later](LICENSE) con términos adicionales de
  atribución (ver [`NOTICE`](NOTICE)).
- **Arte y documentación:** [CC BY-SA 4.0](LICENSE-ASSETS).

Puedes usar, estudiar, modificar y redistribuir este proyecto libremente,
siempre que tu versión siga siendo libre bajo la misma licencia, publiques su
código (también si la ofreces como servicio web), **mantengas la atribución**
"Basado en Bichos, de Luis Segura Chillaron" y marques tus cambios como tales.

Copyright © 2026 Luis Segura Chillaron.
