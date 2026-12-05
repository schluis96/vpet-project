// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.
// Genera docs/art/arbol-evolutivo.html leyendo vpet_static() del WASM compilado:
// especies, niveles, reglas y sprites proceden del core; aquí no se copia ninguna regla.
import { readFileSync, writeFileSync } from 'node:fs';
import vm from 'node:vm';

const context = { window: {} };
vm.runInNewContext(readFileSync('apps/web/vpet_wasm.js', 'utf8'), context);
const { instance } = await WebAssembly.instantiate(Buffer.from(context.window.VPET_WASM_B64, 'base64'), {});
const w = instance.exports;
const length = w.vpet_static();
const data = JSON.parse(new TextDecoder().decode(new Uint8Array(w.memory.buffer, w.vpet_out_ptr(), length)));
const html = readFileSync('tools/evolution-tree/tree.html', 'utf8')
  .replace('<!-- Plantilla de tools/evolution-tree. docs/art/arbol-evolutivo.html es GENERADO (make evolution-tree). -->',
    '<!-- @generated por make evolution-tree desde tools/evolution-tree/tree.html. NO EDITAR. -->')
  .replace('/* CORE_DATA */', JSON.stringify(data));
writeFileSync('docs/art/arbol-evolutivo.html', html);
console.log(`Árbol generado: ${data.species.length} especies, ${data.stages.length} niveles, ${data.edges.length} reglas.`);
