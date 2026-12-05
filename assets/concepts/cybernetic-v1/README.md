# V-Pet — propuestas de formas cibernéticas

© 2026 Luis Segura Chillaron · CC BY-SA 4.0 (ver `NOTICE`).

Exploración visual de las 14 especies del árbol existente. Estas láminas son
referencias de concepto, no PNG de producción ni cambios en las reglas del GDD.
Generadas con `image_gen` integrada; los prompts exactos están en [PROMPTS.md](PROMPTS.md).

## Láminas

[Abrir árbol ilustrado con requisitos de evolución](arbol.html).
Incluye las 14 especies, las 19 rutas y las 21 reglas, conservando su prioridad.
Seleccionar una especie destaca las rutas de entrada y salida y filtra sus requisitos.
Los iconos son ventanas sobre estas láminas, no sprites nuevos.

El árbol se genera con `make concept-tree`, íntegramente en Docker. Lee
`vpet_static()` del WASM recién compilado: especies, etapas, tiempos, umbrales
y condiciones proceden del core. La presentación no evalúa evoluciones.
`arbol.html` es generado; su fuente es `tools/concept-tree/tree.html`.
También se crea una copia autocontenida en `output/arbol-conceptos.html` para
visualizarla sin servidor. Los tiempos se cuentan desde la entrada en cada etapa;
el atajo de cinco pulsaciones B de Bit0 se documenta como en el GDD §4.1.

![Formas iniciales y defensivas](formas-01.png)

![Formas corruptas y superiores](formas-02.png)

## Lenguaje visual

Anatomía reptiliana y mitológica, volúmenes toscos, mandíbulas rectangulares,
placas facetadas, pies y garras grandes. La electrónica tiene función anatómica:
conectores como dientes, disipadores como escamas, antenas como cuernos y cables
como tendones. Protocol usa cian; Firewall, ámbar; Glitch, magenta.

| Especie | Forma propuesta | Relación con IT |
|---------|-----------------|----------------|
| Bit0 | Huevo de procesador con carcasa facetada | Arranque, núcleo binario y pines de zócalo |
| Glint | Reptil pequeño con cresta de diodos | Primer pulso de señal y antenas |
| Vex | Tiranosaurio de mandíbula rectangular | Dientes y cola de conectores Ethernet |
| Mire | Reptil encorvado con melena de cables | Placa dañada y cableado enredado |
| Aegis | Guardián reptiliano con escudo integrado | Firewall, filtrado y protección |
| Krait | Cobra con patas de rapaz y capucha segmentada | Panel de conexiones y fibra óptica |
| Bastion | Anquilosaurio fortaleza | Switch, puertos y disipadores dorsales |
| Wraith | Guiverno esquelético de alas rotas | Captura de paquetes y antenas de escucha |
| Null | Basilisco compacto con rostro de zócalo vacío | Ausencia de datos y componentes desconectados |
| Zero | Humanoide reptiliano con brazo de guadaña | Eliminación de datos y fragmentación |
| Sovereign | Tiranosaurio dragón con corona de antenas | Enrutamiento y control de red |
| Titan | Coloso cuadrúpedo industrial | Infraestructura, racks y refrigeración |
| Archon | Guardián dracónico humanoide alado | Red troncal y matrices de antenas |
| Singularity | Hidra cibernética de núcleo hueco | Convergencia de datos y cómputo |

## Continuidad evolutiva

Vex, Aegis, Krait y Sovereign comparten mandíbula y segmentos de conexión.
Mire transmite cableado y placas irregulares a Bastion y Wraith. Titan conserva
la masa de Bastion y puede incorporar el cableado de Wraith. Archon combina
corona y postura de Sovereign con protección pesada de Titan. Singularity
combina la masa de Titan con las aristas y fragmentos de Zero.

Bit0 y Glint son alternativas conceptuales a su arte actual; sus PNG existentes
se conservan. Los detalles finos de estas ilustraciones deben simplificarse al
pasar a pixel art: la silueta y un rasgo IT principal identifican cada especie.

## Inventario y adaptación a producción

En `assets/sprites/` hay 9 PNG: Bit0 tiene `idle0`, `idle1` y `happy`; Glint
tiene las seis poses. Faltan 75 para completar las seis poses de las 14 especies:
3 de Bit0 y 72 de las otras 12 especies. Este cambio solo aporta conceptos.

Cada futuro PNG debe medir 32×32, usar únicamente `assets/palette.hex` y
transparencia, con una criatura de unos 24 píxeles de ancho (Bit0, unos 18).
Las poses son `idle0`, `idle1`, `happy`, `refuse`, `sleep` y `attack`.
El reposo debe mantener anclaje y volumen; las expresiones deben leerse mediante
ojos, mandíbula y postura, sin depender de detalles pequeños.

Tras dibujar los PNG fuente hay que ejecutar `make sprites` y `make ci`.
Las láminas no se introducen en `assets/sprites/` porque no cumplen ese contrato.
