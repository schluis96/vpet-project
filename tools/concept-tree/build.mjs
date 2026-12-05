// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.
// Genera documentación visual leyendo los datos del core compilado, sin copiar reglas.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import vm from 'node:vm';

const dir = 'assets/concepts/cybernetic-v1';
const context = { window: {} };
vm.runInNewContext(readFileSync('apps/web/vpet_wasm.js', 'utf8'), context);
const { instance } = await WebAssembly.instantiate(Buffer.from(context.window.VPET_WASM_B64, 'base64'), {});
const w = instance.exports;
const length = w.vpet_static();
const data = JSON.parse(new TextDecoder().decode(new Uint8Array(w.memory.buffer, w.vpet_out_ptr(), length)));
delete data.sprites;
let html = readFileSync('tools/concept-tree/tree.html', 'utf8').replace('/* CORE_DATA */', JSON.stringify(data));
writeFileSync(`${dir}/arbol.html`, html);
// Versión autocontenida para mostrar en conversación, sin depender de un servidor.
for (let i = 1; i <= 2; i++) {
  html = html.replaceAll(`formas-0${i}.png`, `data:image/png;base64,${readFileSync(`${dir}/formas-0${i}.png`).toString('base64')}`);
}
mkdirSync('output', {recursive:true});
writeFileSync('output/arbol-conceptos.html', html);
console.log(`Árbol generado: ${data.species.length} especies, ${data.edges.length} reglas.`);
