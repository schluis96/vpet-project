# Bichos — Game Design Document

> © 2026 Luis Segura Chillaron · CC BY-SA 4.0 (ver `NOTICE`).

> **Bichos** — *bug* = bicho = fallo informático. Cada criatura es un fallo
> vivo que nace en el sistema, se alimenta de datos, se corrompe si se le
> descuida y evoluciona según cómo se le cuide. Estética digital/cyberpunk,
> inspirada **mecánicamente** en las mascotas virtuales de bolsillo de los 90
> (cuidar, entrenar, combatir, evolucionar). Todo el arte, los nombres y el
> árbol evolutivo son originales.

Fuente de verdad del balance: `crates/vpet-core/src/config.rs` y
`crates/vpet-core/src/species.rs` (`Stage::params`). Si cambias un número
allí, actualiza este documento en el mismo cambio.

---

## 1. Plataformas

| Fase | Plataforma | Pantalla | Entrada |
|------|-----------|----------|---------|
| 1 | PWA (Rust → WebAssembly + Canvas) | 128×128 escalado | 3 botones en pantalla + teclado |
| 2 | ESP32 + TFT color 128×128 | 128×128 nativo | 3 botones físicos |

El núcleo (`vpet-core`) es idéntico en ambas: `no_std`, sin reloj ni E/S.

## 2. Controles

| Botón | Rol general | En Main | En sub-pantallas |
|-------|------------|---------|------------------|
| **A** | Navegar | Mueve el cursor al siguiente icono del menú (con vuelta) | Cicla opciones/páginas/sectores |
| **B** | Confirmar / Acción | Activa el icono resaltado | Ejecuta la opción |
| **C** | Cancelar / Volver | Quita el cursor | Vuelve a Main |

En la etapa **Bit** no hay menú: solo B (avanza la compilación inicial).
En la pantalla de muerte solo B (reinicia).

## 3. Estadísticas de la criatura

| Stat | Rango | Notas |
|------|-------|-------|
| Edad | días | 1 día = 24 h reales desde el arranque de Bit0 |
| Peso | MB | Se fija al peso base de la especie al evolucionar. Mínimo = base/2 |
| Energía | 0–4 | Baja con el tiempo. A 0 → Ping (hambre) |
| Estabilidad | 0–4 | Baja con el tiempo. A 0 → Ping (debilidad). Da +Estab/2 de ataque |
| Caché | 0–4 bloques | Sube con el tiempo. Al llegar a 4 → infección |
| Infectado | bool | Bloquea Train y Battle. 6 h sin Patch → muerte |
| care_mistakes | contador | Por etapa (se reinicia al evolucionar) + total de por vida |
| Combates / victorias | contador | **Acumulados de por vida** |
| Entrenamientos | contador | Éxitos **en la etapa actual** (decide evoluciones) |

Nivel de entrenamiento (por etapa): **Ninguno** 0 · **Bajo** 1–2 · **Medio** 3–7 · **Alto** ≥ 8.

## 4. Árbol evolutivo (14 entidades, 6 etapas)

### 4.0 Niveles (nombres oficiales)

Los niveles **solo** tienen estos nombres. Están definidos en el core
(`Stage::level`, `Stage::name`, `Stage::title`, `Stage::description`) y todos
los frontends los leen de ahí; no existen otras denominaciones (nada de
"Bebé 1", "Niño", "Adulto"…).

| Nivel | Nombre | Título | Descripción |
|-------|--------|--------|-------------|
| 1 | **Bit** | Semilla de datos | Un bloque de datos sin compilar. Aún no es un bicho: solo un fallo latente. |
| 2 | **Spark** | Chispa | El fallo cobra vida. Frágil y hambriento: necesita atención constante. |
| 3 | **Proto** | Prototipo | Primer prototipo estable. Su carácter depende de cómo se le cuidó al nacer. |
| 4 | **Core** | Núcleo | Proceso consolidado. Empieza a combatir y a forjar su reputación. |
| 5 | **Alpha** | Versión alfa | Casi definitivo. Solo los mejor cuidados y más curtidos llegan más lejos. |
| 6 | **Apex** | Cumbre | La forma final del bicho. No evoluciona más. |

En la UI se muestran como "Nivel 3 · Proto (Prototipo)" o, en la pantalla de
128 px, "NV.3".

Lectura visual de cada nivel (sprites 32×32): **Bit** es un huevo de datos sin
rostro ni extremidades; **Spark**, una cría diminuta y simple; **Proto**, una
forma cabezona de extremidades cortas; **Core** consolida anatomía y función IT;
**Alpha** desarrolla maquinaria y volumen; **Apex** alcanza siluetas dracónicas
o mitológicas complejas.

Árbol ilustrado con los sprites de juego, la descripción de cada nivel y los
requisitos de todas las rutas: https://schluis96.github.io/vpet-project/arbol/
(fuente generada: [`docs/art/arbol-evolutivo.html`](art/arbol-evolutivo.html),
con `make evolution-tree` a partir de `vpet_static`).

```mermaid
graph LR
  Bit0 -->|10 min o compilar con B| Glint
  Glint -->|0-1 err| Vex
  Glint -->|2+ err| Mire
  Vex -->|0-1 err + entreno alto| Aegis
  Vex -->|resto| Krait
  Vex -->|4+ err o sin entrenar| Null
  Mire -->|0-2 err + entreno alto| Bastion
  Mire -->|resto| Wraith
  Mire -->|4+ err o sin entrenar| Null
  Aegis -->|>=60% y <=2 err| Sovereign
  Krait -->|>=60% y <=2 err| Sovereign
  Bastion -->|>=60% y entreno alto| Titan
  Wraith -->|>=60% y entreno alto| Titan
  Wraith -->|>=70%| Zero
  Null -->|>=70%| Zero
  Sovereign --> Archon
  Titan -->|1 err| Archon
  Titan -->|0 err| Singularity
  Zero --> Singularity
```

| Etapa | Especies | Atributo | HP/ATK/SPD | Peso base |
|-------|----------|----------|-----------|-----------|
| Bit | Bit0 | Protocol | 2/1/1 | 1 |
| Spark | Glint | Protocol | 4/1/2 | 5 |
| Proto | Vex | Protocol | 10/3/4 | 10 |
| | Mire | Glitch | 12/3/2 | 12 |
| Core | Aegis | Firewall | 18/5/5 | 20 |
| | Krait | Protocol | 16/6/6 | 18 |
| | Bastion | Firewall | 22/5/3 | 25 |
| | Wraith | Glitch | 16/6/6 | 18 |
| | Null | Glitch | 14/5/5 | 15 |
| Alpha | Sovereign | Protocol | 26/8/7 | 30 |
| | Titan | Firewall | 30/8/5 | 40 |
| | Zero | Glitch | 24/9/8 | 25 |
| Apex | Archon | Protocol | 34/11/9 | 40 |
| | Singularity | Glitch | 32/12/10 | 35 |

### 4.1 Reglas (evaluadas en orden; `err` = care_mistakes de la etapa actual)

**Bit → Spark.** Bit0 → Glint a los 10 min, o al pulsar B 5 veces ("compilación inicial").

**Spark → Proto** (Glint vive 1–2 h; el momento exacto se sortea al entrar
en la etapa — es la única etapa con momento aleatorio).
`err ≤ 1` → **Vex**; si no → **Mire**.

**Proto → Core** (a las 24 h).
- Vex: `err ≥ 4` o sin entrenar → **Null**; `err ≤ 1` y entreno alto → **Aegis**; resto → **Krait**.
- Mire: `err ≥ 4` o sin entrenar → **Null**; `err ≤ 2` y entreno alto → **Bastion**; resto → **Wraith**.

> *Interpretación:* el enunciado original deja huecos (p. ej. Vex con 3 errores
> y entreno medio). Se resuelven con la rama "media" (Krait/Wraith) como
> **fallback**, de modo que Null queda reservado al descuido explícito
> (≥ 4 errores o 0 entrenamientos).

**Core → Alpha** (ventana 36–48 h; requiere **≥ 15 combates** acumulados).
- Aegis / Krait: `≥ 60 %` victorias y `err ≤ 2` → **Sovereign**.
- Bastion / Wraith: `≥ 60 %` y entreno alto → **Titan**.
- Wraith / Null: `≥ 70 %` → **Zero** (Wraith comprueba primero Titan).

Las condiciones se comprueban cada minuto despierto dentro de la ventana. Si a
las 48 h no se cumplen, la evolución queda **bloqueada**: la criatura sigue en
Core hasta morir de vejez.

**Alpha → Apex** (ventana 48–72 h; requiere **≥ 30 combates** acumulados,
**≥ 80 %** victorias y `err ≤ 1` en Alpha). Igual que Core: se comprueba cada
minuto despierto dentro de la ventana; si a las 72 h no se cumple, se bloquea.
- Sovereign → **Archon**.
- Titan con 0 errores → **Singularity**; Titan con 1 error → **Archon**.
- Zero → **Singularity**.

**Apex** es la etapa final.

La evolución nunca ocurre dormido: si llega la hora durante la noche, sucede
al despertar.

## 5. Tiempo y parámetros por etapa

El tiempo **siempre** viene de fuera: `tick(now_secs)`. `now_secs` es hora
**local** en segundos (el frontend suma su zona horaria); la hora del día es
`now_secs % 86400`. Los saltos grandes (dispositivo apagado, pestaña cerrada)
se simulan en pasos de 1 min, así que el resultado es idéntico a haber estado
encendido. Un reloj que retrocede se ignora.

| Etapa | −1 Energía | −1 Estabilidad | +1 Caché | Duerme | Evolución | Muere de vejez |
|-------|-----------|----------------|----------|--------|-----------|----------------|
| Bit | — | — | — | no | 10 min | — |
| Spark | 5 min | 6 min | 15 min | 20:00–08:00 | 1–2 h | — |
| Proto | 30 min | 40 min | 60 min | 21:00–08:00 | 24 h | — |
| Core | 45 min | 60 min | 90 min | 22:00–08:00 | 36–48 h | 96 h en etapa |
| Alpha | 60 min | 75 min | 120 min | 23:00–08:00 | 48–72 h | 96 h en etapa |
| Apex | 75 min | 90 min | 120 min | 23:00–08:00 | — | 120 h en etapa |

Glint nace con Energía 2 y Estabilidad 2. Dormido no hay decaimiento ni caché.

## 6. Menú (8 funciones)

Orden del cursor con A: Status → Feed → Train → Battle → Clean → Sleep → Patch → Ping → (Status…).

| # | Función | Tipo | Comportamiento |
|---|---------|------|----------------|
| 1 | **Status** (Diagnóstico) | Pantalla | 4 páginas: Edad+Peso · Energía · Estabilidad · % victorias. A/B: siguiente página; C: volver |
| 2 | **Feed** (Ingesta) | Pantalla | A alterna **Paquete** (+1 Energía, +1 MB; rechazado con Energía 4) / **Overclock** (+1 Estabilidad, +2 MB). B aplica (se puede repetir). Rechazado dormido |
| 3 | **Train** (Compilar) | Minijuego | Ver §7. Rechazado dormido o infectado |
| 4 | **Battle** (Enlace) | Pantalla | Ver §8. Desde etapa Proto. Rechazado dormido o infectado |
| 5 | **Clean** (Purga) | Acción directa | Caché → 0. No cura la infección |
| 6 | **Sleep** (Suspensión) | Acción directa | Alterna las luces. Al despertar se encienden solas |
| 7 | **Patch** (Parchear) | Acción directa | Cura la infección |
| 8 | **Ping** (Alerta) | Pantalla | Muestra las causas activas. B silencia el sonido (los errores **siguen contando**) |

## 7. Train — barra de sincronización

- Barra de 16 posiciones; un cursor la recorre en vaivén, **1 posición por `frame()`** (el frontend llama a `frame()` a ~20 Hz; el tiempo de juego no avanza).
- Zona de sincronización de 4 posiciones, en una posición aleatoria por intento (nunca bajo el cursor inicial).
- 5 intentos con B. **≥ 3 aciertos = éxito**: +1 Estabilidad, −2 MB, +1 entrenamiento. Fallo: sin efecto.
- C aborta la sesión sin efecto.

## 8. Battle — combate contra bots

- Sectores **Proto, Core, Alpha, Apex** (A cicla, B combate). El bot es una especie aleatoria de esa etapa con sus stats base.
- Coste: 1 Energía (rechazado con Energía 0) y −1 MB.
- Stats del jugador: base de la especie, **+Estabilidad/2 de ataque**, **−2 velocidad** con sobrepeso (> 2× peso base).
- Triángulo de tipos: **Protocol > Glitch > Firewall > Protocol**.
- Por ronda (máx. 30) ataca primero el más rápido. Impacto: `75 % + 5 % × (SPD_atk − SPD_def)`, limitado a 40–95 %. Daño: `ATK × {5 ventaja, 4 neutral, 3 desventaja} / 4` (mín. 1). Al agotar rondas gana quien conserve mayor % de HP (empate → bot).
- Combates y victorias se acumulan de por vida.

> *Nota de balance:* farmear el sector Proto con una especie Core es muy
> rentable (90–100 % de victorias). Se deja así para la primera versión;
> candidata a ajuste (p. ej. victorias que solo cuenten en sectores ≥ la
> propia etapa).

## 9. Ping y care_mistakes

Causas (bitflags en `RenderState.ping`):

| Causa | Condición |
|-------|-----------|
| HUNGER | Despierto y Energía = 0 |
| WEAK | Despierto y Estabilidad = 0 |
| SLEEP | Dormido con luces encendidas |

Cada causa activa ignorada **más de 20 min** suma **+1 care_mistake** (una
vez por ocurrencia: no vuelve a penalizar hasta que se resuelva y se repita).
En la etapa Bit no hay Pings. Una causa nueva reactiva el sonido silenciado.

## 10. Caché, infección y muerte

- La caché sube 1 bloque por intervalo (despierto). Al llegar a 4 → **infección**.
- Si se parchea sin purgar, el siguiente bloque vuelve a infectar.
- **Fragmentación:** 6 h infectado sin Patch → muerte.
- **Vejez:** superar el tiempo máximo de la etapa (tabla §5) → muerte.
- Al morir: pantalla de muerte con la causa. **B** reinicia a **Bit0** (generación +1).
  Se conserva `discovered_species` (bitmask `u16`, bit = índice de especie).

## 11. Contrato con el frontend (`RenderState`)

El frontend solo hace: `tick(now)` periódicamente, `frame()` a ritmo fijo,
`press(Button)` con cada pulsación y `render()` para pintar. `RenderState` es
`Copy` (y `Serialize` con la feature `serde`) e incluye: pantalla activa con su
estado (`Screen`), cursor del menú, especie/etapa, todas las stats, causas de
Ping y si debe sonar, progreso de compilación, reloj local, bitmask de
especies descubiertas, generación, y el último `Event` + `event_seq` para
disparar animaciones y sonidos.

El estado completo (`Game`) es serializable para guardar/cargar partida.

## 12. Modo debug (feature `debug`)

Solo para desarrollo; no entra en builds normales (ni en el firmware final).
Sigue siendo `no_std` y determinista: los comandos son una entrada más.

- `Game::debug(DebugCommand)`:
  - **Rama/especie:** `SetSpecies(s)` (salta a cualquier especie como si
    acabara de evolucionar; revive si estaba muerta), `EvolveNow` (aplica las
    reglas ignorando el tiempo), `UnlockEvolution`.
  - **Tiempo:** `SetStageAge(secs)`, `SetAge(secs)` (para avanzar de verdad,
    se pasa un `now` mayor a `tick`).
  - **Stats:** `SetEnergy`, `SetStability`, `SetCache`, `SetWeight`,
    `SetInfected`, `SetMistakes`, `SetTrainings`, `SetRecord{battles, wins}`,
    `SetLights`, `ClearPings`.
  - **Ciclo de vida:** `Kill(cause)`, `Reboot`, `SetDiscovered(mask)`, `Reseed(seed)`.
- `Game::debug_info() -> DebugInfo`: estado oculto (edad de etapa, ventana de
  evolución, si está bloqueada, **`next_evolution`** = qué daría evolucionar
  ahora, errores/entrenamientos totales, tiempo infectado, tiempo de cada Ping).

## 13. Arte y sprites

- **Formato:** 32×32 píxeles, paleta indexada de 16 colores (4 bpp, 512 B por
  fotograma). Índice 0 = transparente. En la TFT 128×128 se dibujan a ×2.
- **Tamaño de la criatura dentro del lienzo:** dimensión máxima por etapa:
  Bit y Spark 18 px, Proto 22 px, Core 24 px, Alpha 26 px y Apex 28 px.
  Las seis poses de una especie comparten escala y línea de apoyo; dormir
  reduce la altura sin agrandar el cuerpo. El resto queda transparente.
- **Fondo de pantalla:** índice 2 (`SCREEN_BG`), nunca el 1: el índice 1 es
  el contorno de los sprites y debe contrastar con el fondo.
- **Paleta** (`assets/palette.hex`): fondos azul noche (1–4), grises/blanco
  (5–6) y neones por atributo: **Protocol cian** (7–8), **Glitch magenta**
  (9–a), **Firewall ámbar** (b–c), más verde ácido (d), rojo alerta (e) y
  amarillo (f).
- **Poses por especie:** `idle0`/`idle1` (reposo animado), `happy`, `refuse`,
  `sleep`, `attack`. Si falta una pose se usa `idle0`.
- **Pipeline:** PNG (fuente, editable en Aseprite/Piskel/…) → `make sprites` →
  arrays `no_std` en `vpet-sprites` (ESP32 y PWA), SVG escalables en
  `assets/svg/` y demo en `apps/sprite-demo/index.html`.
- Las barras de progreso (compilación de Bit0), iconos de menú y textos los
  pinta el frontend a partir de `RenderState`; no forman parte del sprite.
- **Estado:** las 14 especies tienen las seis poses (84 PNG). Bit0 se representa
  como huevo cibernético y Glint como bebé; las demás siguen los conceptos de
  reptiles, dinosaurios, máquinas y criaturas mitológicas vinculadas a IT.
  La importación de hojas de referencia se documenta en `assets/sprites/ART.md`.

## 14. Códice ("DataDex")

Registro persistente que **sobrevive a la muerte y al reinicio** (va dentro
del guardado de `Game`).

- **Por especie:** veces obtenida, vida (generación) en que se obtuvo por
  primera vez, y combates/victorias librados siendo esa especie.
- **Rutas:** qué aristas del árbol se han recorrido evolucionando de verdad.
- **Visibilidad (estilo Digimon World):**
  - *Descubierta* (obtenida alguna vez): se ve su sprite, datos y descripción.
  - *Entrevista* (alguna predecesora descubierta): silueta "???" en el árbol.
  - *Desconocida*: no aparece. El árbol crece según se juega.
- **Requisitos:** los de una evolución se revelan cuando su destino está
  descubierto. Para la criatura actual se muestra, condición a condición, qué
  se cumple ya (✓) y qué falta (✗).
- Las reglas del árbol son una tabla de datos (`EDGES`): el juego y el
  Códice usan exactamente la misma fuente.
- Pendiente: pantalla de Códice navegable con A/B/C en el propio dispositivo
  (hoy se consulta en el panel lateral de la PWA).

## 15. Demo web (`apps/web`)

Dispositivo jugable (pantalla 128×128 + botones A/B/C o teclas A/S/D), reloj
simulado con velocidades ×1–×3600 y saltos de tiempo, panel de estado con la
próxima evolución, **escenarios** que colocan a la criatura justo antes de
cada rama, panel **debug** (feature `debug` del core) y el **Códice** con el
árbol. Guarda la partida en `localStorage`. Todas las especies actuales usan
sus sprites PNG a través de `vpet-sprites` y del WASM. El recurso procedural
de emergencia permanece disponible para futuras especies sin arte, pero no
se utiliza para ninguna de las 14 especies del catálogo actual.
