"use strict";
// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

// Bichos (demo web): frontend sin lógica de juego. Solo pinta RenderState, reenvía
// botones, avanza el reloj y presenta el Códice que calcula el core (wasm).

// ============================================================== wasm bridge
async function loadCore() {
  if (!window.VPET_WASM_B64) throw new Error("Falta vpet_wasm.js: ejecuta `make web`.");
  const bin = Uint8Array.from(atob(window.VPET_WASM_B64), c => c.charCodeAt(0));
  const { instance } = await WebAssembly.instantiate(bin, {});
  const w = instance.exports;
  const dec = new TextDecoder(), enc = new TextEncoder();
  const str = len => dec.decode(new Uint8Array(w.memory.buffer, w.vpet_out_ptr(), len));
  const json = len => JSON.parse(str(len));
  const send = s => {
    const b = enc.encode(s);
    const p = w.vpet_in_buf(b.length);
    new Uint8Array(w.memory.buffer, p, b.length).set(b);
    return b.length;
  };
  const check = ok => { if (!ok) throw new Error(str(w.vpet_out_len())); };
  return {
    newGame: (seed, now) => w.vpet_new(seed, now),
    tick: now => w.vpet_tick(now),
    press: b => w.vpet_press(b),
    frame: () => w.vpet_frame(),
    render: () => json(w.vpet_render()),
    debugInfo: () => json(w.vpet_debug_info()),
    codex: () => json(w.vpet_codex()),
    statics: () => json(w.vpet_static()),
    save: () => str(w.vpet_save()),
    load: s => check(w.vpet_load(send(s))),
    debug: cmd => check(w.vpet_debug(send(JSON.stringify(cmd)))),
  };
}

// ============================================================== utilidades
const $ = s => document.querySelector(s);
const $$ = s => [...document.querySelectorAll(s)];
const HOUR = 3600, DAY = 86400;
const TZ = -new Date().getTimezoneOffset() * 60;
const realNow = () => Date.now() / 1000 + TZ;
const tag = e => (typeof e === "string" ? e : Object.keys(e)[0]);
const pad = n => String(n).padStart(2, "0");
const fmtDur = s => {
  if (s == null) return "—";
  s = Math.max(0, Math.floor(s));
  const h = Math.floor(s / HOUR), m = Math.floor((s % HOUR) / 60);
  return h ? `${h} h ${pad(m)} min` : `${m} min`;
};
const fmtHours = s => (s < HOUR ? `${Math.round(s / 60)} min` : `${+(s / HOUR).toFixed(1)} h`);
const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));

let core, S; // S = datos estáticos
const app = {
  clock: realNow(), speed: 1, rs: null, info: null, codex: null, codexKey: "",
  lastSeq: -1, anim: { pose: null, until: 0 }, flashUntil: 0, selected: null,
};

// ============================================================== sprites
const spriteCache = new Map();
function makeCanvas(w, h) { const c = document.createElement("canvas"); c.width = w; c.height = h; return c; }

/// Lienzo 32×32 de una especie/pose. `mode`: "normal" | "silhouette".
function spriteCanvas(name, pose, mode = "normal") {
  const key = `${name}/${pose}/${mode}`;
  if (spriteCache.has(key)) return spriteCache.get(key);
  const art = S.sprites[name];
  const px = art ? (art[pose] || art.idle0) : placeholder(name, pose);
  const c = makeCanvas(32, 32), g = c.getContext("2d");
  for (let i = 0; i < 1024; i++) {
    const v = parseInt(px[i], 16);
    if (!v) continue;
    g.fillStyle = mode === "silhouette" ? (v === 1 ? S.palette[1] : S.palette[3]) : S.palette[v];
    g.fillRect(i % 32, (i / 32) | 0, 1, 1);
  }
  spriteCache.set(key, c);
  return c;
}

/// Núcleo de datos provisional: visor y esquinas de escaneo indican arte
/// pendiente. Solo representación visual; se sustituye al añadir los PNG.
function placeholder(name, pose) {
  const sp = S.species.find(s => s.name === name);
  const stage = S.stages.findIndex(st => st.name === sp.stage);
  const [main, shade] = { Protocol: [7, 8], Glitch: [9, 10], Firewall: [11, 12] }[sp.attribute];
  const g = Array.from({ length: 32 }, () => Array(32).fill(0));
  const dot = (x, y, c) => { if (x >= 0 && x < 32 && y >= 0 && y < 32) g[y][x] = c; };
  const rect = (x, y, w, h, c) => {
    for (let j = y; j < y + h; j++) for (let i = x; i < x + w; i++) dot(i, j, c);
  };
  const half = [5, 6, 7, 8, 9, 10][stage];
  const dx = pose === "attack" ? 2 : 0;
  const bob = pose === "idle1" ? -1 : pose === "sleep" ? 1 : 0;
  const left = 16 - half + dx, right = 15 + half + dx;
  const top = 24 - half * 2 + bob, bottom = 23 + bob;

  // Sombra fija y carcasa biselada: el núcleo levita sobre la base.
  rect(11, 28, 10, 1, 3); rect(13, 29, 6, 1, 2);
  for (let y = top; y <= bottom; y++) for (let x = left; x <= right; x++) {
    const cut = Math.max(0, 2 - Math.min(y - top, bottom - y));
    if (x < left + cut || x > right - cut) continue;
    const edge = y === top || y === bottom || x === left + cut || x === right - cut;
    dot(x, y, edge ? 1 : (x >= right - 2 || y >= bottom - 2 ? shade : 3));
  }
  rect(left + 3, top + 1, half * 2 - 6, 1, main);
  dot(left + 2, top + 2, 6);
  rect(left + 1, top + 3, 1, Math.max(1, half - 3), main);

  // Visor oscuro y ojos luminosos legibles incluso a escala ×2.
  const ey = top + half - 1;
  rect(left + 2, ey - 1, half * 2 - 4, 5, 1);
  for (const ex of [16 + dx - 3, 16 + dx + 2]) {
    if (pose === "sleep") rect(ex - 1, ey + 2, 3, 1, shade);
    else if (pose === "happy") {
      dot(ex, ey, 6); dot(ex - 1, ey + 1, main); dot(ex + 1, ey + 1, main);
    } else {
      rect(ex, ey, 2, 3, pose === "refuse" ? 14 : 6);
      if (pose === "refuse" || pose === "attack") dot(ex + (ex < 16 + dx ? 0 : 1), ey, 1);
    }
  }
  // Tres contactos inferiores recuerdan un chip todavía sin compilar.
  for (const x of [13, 16, 19]) dot(x + dx, bottom - 1, main);

  // Esquinas abiertas de escaneo: lenguaje visual de «provisional».
  for (const side of [-1, 1]) {
    const x = side < 0 ? left - 3 : right + 3;
    const inward = -side;
    for (const y of [top - 2, bottom + 2]) {
      rect(Math.min(x, x + inward * 2), y, 3, 1, shade);
      dot(x, y + (y < top ? 1 : -1), main);
    }
  }
  if (pose === "attack") {
    rect(2, ey, 4, 1, main); rect(4, ey + 3, 3, 1, shade);
    dot(29, ey - 1, 6); rect(28, ey, 3, 1, main); dot(29, ey + 1, 6);
  }
  if (pose === "sleep") {
    rect(25, 3, 3, 1, 5); dot(26, 4, 5); rect(25, 5, 3, 1, 5);
  }
  return g.flat().map(v => v.toString(16)).join("");
}

// ============================================================== pantalla 128×128
const scr = $("#screen").getContext("2d");
scr.imageSmoothingEnabled = false;

// Fuente 3×5 (mayúsculas, dígitos y algunos signos).
const FONT = {
  "0":"111101101101111","1":"010110010010111","2":"111001111100111","3":"111001111001111","4":"101101111001001",
  "5":"111100111001111","6":"111100111101111","7":"111001010010010","8":"111101111101111","9":"111101111001111",
  A:"010101111101101",B:"110101110101110",C:"011100100100011",D:"110101101101110",E:"111100110100111",
  F:"111100110100100",G:"011100101101011",H:"101101111101101",I:"111010010010111",J:"001001001101010",
  K:"101101110101101",L:"100100100100111",M:"101111111101101",N:"110101101101101",O:"010101101101010",
  P:"110101110100100",Q:"010101101110011",R:"110101110101101",S:"011100010001110",T:"111010010010010",
  U:"101101101101111",V:"101101101101010",W:"101101111111101",X:"101101010101101",Y:"101101010010010",
  Z:"111001010100111",":":"000010000010000","%":"101001010100101","/":"001001010100100",".":"000000000000010",
  "-":"000000111000000","?":"111001010000010","!":"010010010000010",">":"100010001010100","<":"001010100010001",
  "+":"000010111010000"," ":"000000000000000",
};
function text(str, x, y, color, k = 1) {
  scr.fillStyle = color;
  for (const ch of String(str).toUpperCase()) {
    const g = FONT[ch] || FONT["?"];
    for (let i = 0; i < 15; i++) if (g[i] === "1") scr.fillRect(x + (i % 3) * k, y + ((i / 3) | 0) * k, k, k);
    x += 4 * k;
  }
}
const textW = (s, k = 1) => String(s).length * 4 * k - k;
const textC = (s, y, color, k = 1) => text(s, Math.round((128 - textW(s, k)) / 2), y, color, k);

// Iconos 7×7 del menú (orden de MenuItem).
const ICONS = [
  ".#####.#.....##.#.#.##.#.#.##.###.##.....#.#####.", // Status
  "..#.#...#####.##...##.#.#.#.##...##.#####...#.#..", // Feed
  "...##....##....##....#######....##....##....##...", // Train
  "#.....#.#...#...#.#.....#.....#.#...#...#.#.....#", // Battle
  "..###..#######.#.#.#..#.#.#..#.#.#..#.#.#..#####.", // Clean
  "..###...##....##.....##.....##......##...#..####.", // Sleep
  "..###....#.#..###.####.....####.###..#.#....###..", // Patch
  "...#.....###...#####..#####..#####.#######...#...", // Ping
];
const MENU = ["Status", "Feed", "Train", "Battle", "Clean", "Sleep", "Patch", "Ping"];
function icon(i, x, y, color) {
  scr.fillStyle = color;
  const g = ICONS[i];
  for (let p = 0; p < 49; p++) if (g[p] === "#") scr.fillRect(x + (p % 7), y + ((p / 7) | 0), 1, 1);
}

function drawSprite(name, pose, x, y, k, flip = false, mode = "normal") {
  const c = spriteCanvas(name, pose, mode);
  scr.save();
  if (flip) { scr.translate(x + 32 * k, y); scr.scale(-1, 1); x = 0; y = 0; }
  scr.drawImage(c, x, y, 32 * k, 32 * k);
  scr.restore();
}

function poseFor(rs, t) {
  if (rs.asleep) return "sleep";
  if (app.anim.until > t) return app.anim.pose;
  return Math.floor(t / 500) % 2 ? "idle1" : "idle0";
}

const HAPPY = new Set(["Ate", "Overclocked", "TrainSuccess", "BattleWon", "Patched", "Cleaned", "Evolved", "Compiling", "TrainHit", "Rebooted"]);
const SAD = new Set(["Refused", "TrainFail", "BattleLost", "TrainMiss", "Infected"]);
function onEvent(rs, t) {
  if (rs.event_seq === app.lastSeq) return;
  const first = app.lastSeq === -1;
  app.lastSeq = rs.event_seq;
  if (first) return;
  const e = tag(rs.event);
  if (HAPPY.has(e)) app.anim = { pose: "happy", until: t + 1200 };
  else if (SAD.has(e)) app.anim = { pose: "refuse", until: t + 1200 };
  if (e === "Evolved") { app.flashUntil = t + 900; app.selected = rs.event.Evolved.to; }
}

function drawScreen(t) {
  const rs = app.rs, P = S.palette;
  onEvent(rs, t);
  scr.fillStyle = P[S.screen_bg];
  scr.fillRect(0, 0, 128, 128);
  scr.fillStyle = "rgba(46,58,102,.35)";
  for (let y = 0; y < 128; y += 4) scr.fillRect(0, y, 128, 1);

  const sc = rs.screen, kind = tag(sc);
  if (kind === "Dead") return drawDead(sc.Dead, P);

  // Barras de iconos
  const blink = Math.floor(t / 400) % 2 === 0;
  for (let i = 0; i < 8; i++) {
    const x = (i % 4) * 32 + 12, y = i < 4 ? 2 : 119;
    const sel = rs.menu_cursor === MENU[i];
    let col = sel ? P[7] : P[4];
    if (MENU[i] === "Ping" && rs.ping !== 0) col = blink ? P[14] : P[4];
    if (sel) { scr.fillStyle = P[1]; scr.fillRect(x - 2, y - 1, 11, 9); }
    icon(i, x, y, col);
  }
  scr.fillStyle = P[3];
  scr.fillRect(0, 11, 128, 1); scr.fillRect(0, 116, 128, 1);

  ({ Main: drawMain, Status: drawStatus, Feed: drawFeed, Train: drawTrain, BattleSelect: drawBattleSelect,
     BattleResult: drawBattleResult, Ping: drawPing })[kind](rs, sc[kind], P, t);

  if (app.flashUntil > t) {
    scr.fillStyle = `rgba(232,241,255,${(app.flashUntil - t) / 900})`;
    scr.fillRect(0, 12, 128, 104);
  }
}

function drawMain(rs, _, P, t) {
  if (rs.stage === "Bit") {
    drawSprite("Bit0", poseFor(rs, t), 32, 18, 2);
    scr.fillStyle = P[4]; scr.fillRect(23, 92, 82, 8);
    scr.fillStyle = P[1]; scr.fillRect(24, 93, 80, 6);
    scr.fillStyle = P[13];
    const seg = 80 / rs.boot_total;
    for (let i = 0; i < rs.boot_progress; i++) scr.fillRect(25 + i * seg, 94, seg - 2, 4);
    textC("COMPILANDO", 104, P[5]);
    return;
  }
  text(`${pad(rs.hour)}:${pad(rs.minute)}`, 3, 15, P[5]);
  drawSprite(rs.species, poseFor(rs, t), 32, 30, 2);
  // Caché: bloques glitch a la derecha.
  for (let i = 0; i < rs.cache; i++) {
    scr.fillStyle = P[9]; scr.fillRect(117, 104 - i * 9, 7, 7);
    scr.fillStyle = P[10]; scr.fillRect(119, 106 - i * 9, 3, 3);
  }
  if (rs.infected && Math.floor(t / 300) % 2) {
    text("!", 6, 98, P[14], 2); text("INF", 13, 102, P[14]);
  }
  if (!rs.lights_on) { scr.fillStyle = "rgba(5,6,11,.72)"; scr.fillRect(0, 12, 128, 104); text("OFF", 3, 15, P[4]); }
}

function cells(n, filled, color, P, y) {
  for (let i = 0; i < 4; i++) {
    const x = 18 + i * 24;
    scr.fillStyle = P[4]; scr.fillRect(x, y, 20, 14);
    scr.fillStyle = i < filled ? color : P[1]; scr.fillRect(x + 1, y + 1, 18, 12);
  }
}
function drawStatus(rs, st, P) {
  const lv = S.stages.find(st => st.name === rs.stage);
  textC(`${rs.species} NV.${lv.level}`, 16, P[7]);
  const page = st.page;
  if (page === "AgeWeight") {
    text("EDAD", 18, 32, P[5]); text(`${rs.age_days} D`, 18, 40, P[6], 3);
    text("PESO", 18, 66, P[5]); text(`${rs.weight_mb} MB`, 18, 74, P[6], 3);
  } else if (page === "Energy") {
    textC("ENERGIA", 38, P[5]); cells(4, rs.energy, P[13], P, 54);
  } else if (page === "Stability") {
    textC("ESTABILIDAD", 38, P[5]); cells(4, rs.stability, P[7], P, 54);
  } else {
    textC("VICTORIAS", 30, P[5]); textC(`${rs.win_rate}%`, 44, P[6], 4);
    textC(`${rs.wins}/${rs.battles}`, 74, P[5], 2);
  }
  const pages = ["AgeWeight", "Energy", "Stability", "WinRate"];
  pages.forEach((p, i) => { scr.fillStyle = p === page ? P[7] : P[3]; scr.fillRect(52 + i * 7, 106, 4, 4); });
}
function drawFeed(rs, f, P) {
  textC("INGESTA", 16, P[7]);
  const opts = [["PAQUETE", "+1 ENERGIA"], ["OVERCLOCK", "+1 ESTAB."]];
  opts.forEach(([a, b], i) => {
    const y = 36 + i * 26, sel = (f.option === "Packet") === (i === 0);
    if (sel) text(">", 8, y, P[7], 2);
    text(a, 20, y, sel ? P[6] : P[4], 2); text(b, 20, y + 12, P[5]);
  });
  text(`E ${rs.energy}/4  S ${rs.stability}/4`, 20, 96, P[5]);
}
function drawTrain(rs, tr, P) {
  const s = tr.Train || tr;
  textC("COMPILAR", 16, P[7]);
  const x0 = 16, cw = 6;
  for (let i = 0; i < 16; i++) {
    const inZone = i >= s.zone_start && i < s.zone_start + 4;
    scr.fillStyle = inZone ? P[13] : P[3];
    scr.fillRect(x0 + i * cw, 52, cw - 1, 14);
  }
  if (!s.finished) { scr.fillStyle = P[6]; scr.fillRect(x0 + s.cursor * cw - 1, 48, cw + 1, 22); }
  for (let i = 0; i < 5; i++) {
    let c = P[3];
    if (i < s.attempts) c = i < s.hits ? P[13] : P[14];
    scr.fillStyle = c; scr.fillRect(42 + i * 9, 78, 6, 6);
  }
  if (s.finished) textC(s.hits >= 3 ? "SYNC OK" : "FALLO", 92, s.hits >= 3 ? P[13] : P[14], 2);
  else textC("B = SYNC", 96, P[5]);
}
function drawBattleSelect(rs, b, P) {
  textC("ENLACE", 16, P[7]);
  textC("SECTOR", 40, P[5]);
  textC(`< ${b.sector} >`, 52, P[6], 2);
  textC(`${rs.wins}/${rs.battles} VICT.`, 80, P[5]);
  textC("B LUCHAR", 96, P[7]);
}
function drawBattleResult(rs, b, P) {
  const o = b.outcome;
  drawSprite(rs.species, o.won ? "happy" : "refuse", 8, 20, 1.5);
  drawSprite(o.enemy, o.won ? "refuse" : "happy", 72, 20, 1.5, true);
  const bar = (x, hp, max, c) => {
    scr.fillStyle = P[3]; scr.fillRect(x, 72, 46, 5);
    scr.fillStyle = c; scr.fillRect(x, 72, Math.round(46 * hp / max), 5);
  };
  bar(8, o.player_hp, o.player_max_hp, P[13]); bar(74, o.enemy_hp, o.enemy_max_hp, P[14]);
  text(o.enemy, 74, 80, P[5]);
  textC(o.won ? "VICTORIA" : "DERROTA", 94, o.won ? P[13] : P[14], 2);
}
function drawPing(rs, _, P, t) {
  textC("ALERTA", 16, P[14]);
  const c = rs.ping, lines = [];
  if (c & 1) lines.push("SIN ENERGIA");
  if (c & 2) lines.push("INESTABLE");
  if (c & 4) lines.push("LUCES ON");
  if (!lines.length) lines.push("TODO OK");
  lines.forEach((l, i) => textC(l, 40 + i * 14, P[6], 2 - (l.length > 10 ? 1 : 0)));
  textC(rs.alert_sound ? "B SILENCIAR" : "SILENCIADO", 100, P[5]);
}
function drawDead(cause, P) {
  scr.fillStyle = P[1]; scr.fillRect(0, 0, 128, 128);
  scr.fillStyle = P[4]; scr.fillRect(48, 34, 32, 40); scr.fillRect(52, 30, 24, 4);
  scr.fillStyle = P[3]; scr.fillRect(62, 40, 4, 22); scr.fillRect(56, 46, 16, 4);
  textC(cause === "Fragmentation" ? "FRAGMENTADO" : "FIN DE CICLO", 84, P[14]);
  textC("B REINICIAR", 104, P[5]);
}

// ============================================================== paneles
function trainingText(req) {
  if (req.max_training === "None") return "sin entrenar";
  if (req.min_training === "High") return `entreno alto (≥ ${S.training_high})`;
  if (req.min_training === "Medium") return `entreno medio (≥ ${S.training_medium})`;
  return null;
}
/// Condiciones legibles de una arista: [{key, label}]
function reqParts(edge) {
  const r = edge.req, out = [];
  if (edge.unconditional) return [{ key: null, label: "en cualquier otro caso" }];
  if (r.min_mistakes > 0 && r.max_mistakes === 255) out.push({ key: "mistakes", label: `≥ ${r.min_mistakes} errores` });
  else if (r.max_mistakes !== 255) out.push({ key: "mistakes", label: r.min_mistakes ? `${r.min_mistakes}–${r.max_mistakes} errores` : r.max_mistakes === 0 ? "0 errores" : `≤ ${r.max_mistakes} errores` });
  const tr = trainingText(r); if (tr) out.push({ key: "training", label: tr });
  if (r.min_battles) out.push({ key: "battles", label: `≥ ${r.min_battles} combates` });
  if (r.min_win_pct) out.push({ key: "win_rate", label: `≥ ${r.min_win_pct} % victorias` });
  return out;
}
function windowText(stageName) {
  const st = S.stages.find(s => s.name === stageName);
  if (stageName === "Bit") return "a los 10 min o al compilar con B";
  if (st.evolve_min == null) return "etapa final";
  if (st.evolve_random) return `entre ${fmtHours(st.evolve_min)} y ${fmtHours(st.evolve_max)}`;
  if (st.evolve_min === st.evolve_max) return `a las ${fmtHours(st.evolve_min)}`;
  return `entre ${fmtHours(st.evolve_min)} y ${fmtHours(st.evolve_max)} (cada minuto)`;
}
const speciesInfo = name => S.species.find(s => s.name === name);
/// Nombres de nivel: SIEMPRE los del core (Stage::level/name/title).
const stageInfo = name => S.stages.find(s => s.name === name);
const stageLabel = name => { const st = stageInfo(name); return `Nivel ${st.level} · ${st.name} (${st.title})`; };
const isDiscovered = name => app.codex.nodes[speciesInfo(name).index] === "Discovered";

/// Aristas agrupadas por par from→to (Null tiene dos reglas alternativas).
function edgeGroups(filter) {
  const groups = new Map();
  S.edges.forEach((e, i) => {
    if (!filter(e)) return;
    const k = `${e.from}>${e.to}`;
    if (!groups.has(k)) groups.set(k, { from: e.from, to: e.to, idx: [] });
    groups.get(k).idx.push(i);
  });
  return [...groups.values()];
}
function reqHtml(group, withCheck) {
  return group.idx.map(i => {
    const e = S.edges[i], chk = withCheck ? app.codex.edges[i].check : null;
    return reqParts(e).map(p => {
      if (!chk || !p.key) return esc(p.label);
      return `<span class="${chk[p.key] ? "ok" : "bad"}">${chk[p.key] ? "✓" : "✗"} ${esc(p.label)}</span>`;
    }).join(" · ");
  }).join(" <i>ó</i> ");
}

function renderStats() {
  const rs = app.rs, info = app.info;
  const flags = [rs.asleep && "durmiendo", !rs.lights_on && "luces off", rs.infected && "infectado",
    rs.ping && "ping", tag(rs.screen) === "Dead" && "muerto"].filter(Boolean);
  const rows = [
    ["Especie", rs.species], ["Nivel", stageLabel(rs.stage)], ["Vida nº", rs.generation],
    ["Energía", `${rs.energy}/4`], ["Estabilidad", `${rs.stability}/4`], ["Caché", `${rs.cache}/4`],
    ["Peso", `${rs.weight_mb} MB`], ["Combates", `${rs.wins}/${rs.battles} (${rs.win_rate} %)`],
    ["Entrenos (etapa)", rs.stage_trainings], ["Errores (etapa)", rs.stage_mistakes],
    ["Edad de etapa", fmtDur(info.stage_age_secs)], ["Estado", flags.join(", ") || "normal"],
  ];
  $("#stats").innerHTML = rows.map(([k, v]) => `<dt>${k}</dt><dd>${esc(v)}</dd>`).join("");

  const groups = edgeGroups(e => e.from === rs.species);
  let html = "";
  if (!groups.length) html = `<p class="muted">Etapa final: no evoluciona más.</p>`;
  else {
    html += `<p class="muted">Ventana: ${windowText(rs.stage)} · lleva ${fmtDur(info.stage_age_secs)}${info.evolution_locked ? ' · <span class="bad">ventana cerrada</span>' : ""}</p>`;
    for (const g of groups) {
      const known = isDiscovered(g.to);
      html += `<div class="opt"><b>${known ? esc(g.to) : "???"}</b>${info.next_evolution === g.to && known ? ' <span class="ok">← ahora mismo</span>' : ""}
        <div class="req">${known ? reqHtml(g, true) : "Requisitos desconocidos: obtenla para revelarlos."}</div></div>`;
    }
  }
  $("#next-evo").innerHTML = html;

  const di = [
    ["now", new Date((info.now - TZ) * 1000).toLocaleString()],
    ["evolve_at", fmtDur(info.evolve_at)], ["evolve_max", fmtDur(info.evolve_max)],
    ["evolution_locked", info.evolution_locked], ["next_evolution", info.next_evolution ?? "—"],
    ["total_mistakes", info.total_mistakes], ["total_trainings", info.total_trainings],
    ["infected_for", fmtDur(info.infected_for)],
    ["ping_for", info.ping_for.map(p => (p == null ? "—" : fmtDur(p))).join(" / ")],
  ];
  $("#dbg-info").innerHTML = di.map(([k, v]) => `<dt>${k}</dt><dd>${esc(v)}</dd>`).join("");
  for (const k of ["energy", "stability", "cache"]) {
    const el = $(`#dbg-${k}`);
    if (document.activeElement !== el) el.value = rs[k];
    $(`#dbg-${k}-v`).textContent = rs[k];
  }
}

function renderClock() {
  const d = Math.floor(app.clock / DAY), s = app.clock % DAY;
  $("#clock").textContent = `${pad(Math.floor(s / HOUR))}:${pad(Math.floor((s % HOUR) / 60))}`;
  $("#clock-day").textContent = `día ${d - app.dayZero + 1}`;
  $$("#speeds button").forEach(b => b.setAttribute("aria-pressed", +b.dataset.speed === app.speed));
}

// ============================================================== códice
const ORDER = {
  Bit: ["Bit0"], Spark: ["Glint"], Proto: ["Vex", "Mire"],
  Core: ["Aegis", "Krait", "Bastion", "Wraith", "Null"], Alpha: ["Sovereign", "Titan", "Zero"],
  Apex: ["Archon", "Singularity"],
};
const COLW = 128, TREE_H = 560, NODE_W = 104, NODE_H = 92;
function nodePos(name) {
  const st = speciesInfo(name).stage, stIdx = S.stages.findIndex(s => s.name === st);
  const list = ORDER[st], i = list.indexOf(name);
  const avail = TREE_H - 40;
  return { x: 16 + stIdx * COLW, y: 40 + ((i + 0.5) * avail) / list.length - NODE_H / 2 };
}

function renderCodex() {
  const c = app.codex;
  const key = JSON.stringify([c.nodes, c.known_edges, c.current, c.entries, app.selected, app.rs.screen === "Dead"]);
  if (key === app.codexKey) return;
  app.codexKey = key;
  const n = c.nodes.filter(x => x === "Discovered").length;
  $("#codex-count").textContent = `${n}/${S.species.length} descubiertas`;
  $("#codex-bar").style.width = `${(100 * n) / S.species.length}%`;

  const tree = $("#tree");
  tree.querySelectorAll(".node,.col-title").forEach(e => e.remove());
  S.stages.forEach((st, i) => {
    const t = document.createElement("div");
    t.className = "col-title"; t.style.left = `${16 + i * COLW - 8}px`; t.textContent = `Nv.${st.level} ${st.name}`; t.title = `${st.title}: ${st.description}`;
    tree.appendChild(t);
  });
  for (const sp of S.species) {
    const state = c.nodes[sp.index];
    if (state === "Unknown") continue;
    const { x, y } = nodePos(sp.name);
    const el = document.createElement("div");
    el.className = `node ${state.toLowerCase()}${c.current === sp.name ? " current" : ""}${app.selected === sp.name ? " selected" : ""}`;
    el.style.left = `${x}px`; el.style.top = `${y}px`;
    const cv = makeCanvas(64, 64), g = cv.getContext("2d");
    g.imageSmoothingEnabled = false;
    g.drawImage(spriteCanvas(sp.name, "idle0", state === "Discovered" ? "normal" : "silhouette"), 0, 0, 64, 64);
    el.appendChild(cv);
    el.insertAdjacentHTML("beforeend", `<div class="nm">${state === "Discovered" ? esc(sp.name) : "???"}</div>`
      + (c.current === sp.name ? `<span class="badge">●</span>` : "")
      + (state === "Discovered" && !sp.has_art ? `<span class="badge" title="Arte provisional" style="left:5px;right:auto;color:var(--amber)">◇</span>` : ""));
    el.onclick = () => { app.selected = sp.name; renderCodex(); };
    tree.appendChild(el);
  }
  // Líneas
  const svg = $("#tree-lines");
  let paths = "";
  for (const g of edgeGroups(() => true)) {
    const vis = g.idx.some(i => c.edges[i].visible);
    if (!vis) continue;
    const a = nodePos(g.from), b = nodePos(g.to);
    const x1 = a.x + NODE_W, y1 = a.y + NODE_H / 2, x2 = b.x, y2 = b.y + NODE_H / 2;
    const known = g.idx.some(i => c.edges[i].known), req = g.idx.some(i => c.edges[i].req_visible);
    const mx = (x1 + x2) / 2;
    paths += `<path class="edge${known ? " known" : req ? " req" : ""}" d="M${x1},${y1} C${mx},${y1} ${mx},${y2} ${x2},${y2}"/>`;
  }
  svg.innerHTML = paths;
  renderDetail();
}

function renderDetail() {
  let name = app.selected || app.codex.current;
  if (app.codex.nodes[speciesInfo(name).index] === "Unknown") name = app.selected = app.codex.current;
  const sp = speciesInfo(name), state = app.codex.nodes[sp.index], d = $("#detail");
  const disc = state === "Discovered", e = app.codex.entries[sp.index];
  const cv = makeCanvas(128, 128), g = cv.getContext("2d");
  g.imageSmoothingEnabled = false;
  g.drawImage(spriteCanvas(name, "idle0", disc ? "normal" : "silhouette"), 0, 0, 128, 128);

  let html = `<div class="hero"><div id="detail-cv"></div><div>
    <h4>${disc ? esc(name) : "???"}</h4>
    <span class="chip" title="${esc(stageInfo(sp.stage).description)}">${esc(stageLabel(sp.stage))}</span>${disc ? `<span class="chip ${sp.attribute}">${sp.attribute}</span>` : ""}
    ${disc && !sp.has_art ? `<span class="chip" style="color:var(--amber)">arte provisional</span>` : ""}
    ${app.codex.current === name ? `<div class="ok" style="margin-top:6px">● criatura actual</div>` : ""}
  </div></div>`;
  if (disc) {
    html += `<p class="lore">${esc(sp.lore)}</p><dl class="stats">
      <dt>HP / ATK / SPD</dt><dd>${sp.hp} / ${sp.atk} / ${sp.spd}</dd>
      <dt>Peso base</dt><dd>${sp.weight} MB</dd>
      <dt>Veces obtenida</dt><dd>${e.times_obtained}</dd>
      <dt>Primera vez</dt><dd>${e.first_generation ? `vida nº ${e.first_generation}` : "—"}</dd>
      <dt>Combates como ${esc(name)}</dt><dd>${e.wins}/${e.battles}</dd></dl>`;
  } else {
    html += `<p class="lore muted">Forma entrevista en el árbol. Obtenla para registrar sus datos y revelar cómo se consigue.</p>`;
  }
  const incoming = edgeGroups(x => x.to === name);
  if (incoming.length) {
    html += `<h3>Cómo se obtiene</h3><ul>`;
    for (const gr of incoming) {
      const fromKnown = isDiscovered(gr.from);
      if (!fromKnown) { html += `<li><b>Desde ???</b></li>`; continue; }
      html += `<li><b>Desde ${esc(gr.from)}</b> · ${windowText(speciesInfo(gr.from).stage)}
        <div class="req">${disc ? reqHtml(gr, false) : "requisitos desconocidos"}</div></li>`;
    }
    html += `</ul>`;
  }
  const outgoing = edgeGroups(x => x.from === name);
  if (disc && outgoing.length) {
    const isCur = app.codex.current === name;
    html += `<h3>Evoluciona a · ${windowText(sp.stage)}</h3><ul>`;
    for (const gr of outgoing) {
      const known = isDiscovered(gr.to);
      html += `<li><b>${known ? esc(gr.to) : "???"}</b><div class="req">${known ? reqHtml(gr, isCur) : "requisitos desconocidos"}</div></li>`;
    }
    html += `</ul>`;
  }
  d.innerHTML = html;
  $("#detail-cv").appendChild(cv);
}

// ============================================================== acciones
function refresh() {
  app.rs = core.render();
  app.info = core.debugInfo();
  app.codex = core.codex();
}
function dbg(cmd) { core.debug(cmd); refresh(); renderStats(); renderCodex(); save(); }
function advanceTo(t) { app.clock = Math.max(app.clock, t); core.tick(Math.floor(app.clock)); }
function jumpToDaytime() {
  const s = app.clock % DAY;
  if (s >= 9 * HOUR && s < 18 * HOUR) return;
  let noon = Math.floor(app.clock / DAY) * DAY + 12 * HOUR;
  if (noon <= app.clock) noon += DAY;
  advanceTo(noon);
}

const SCENARIOS = [
  ["Inicio", [
    ["Bit0 recién instanciado", { species: "Bit0" }],
    ["Glint → Vex (bien cuidado)", { species: "Glint", mistakes: 0, age: 2 * HOUR }],
    ["Glint → Mire (2 errores)", { species: "Glint", mistakes: 2, age: 2 * HOUR }],
  ]],
  ["Proto → Core", [
    ["Vex → Aegis", { species: "Vex", mistakes: 0, trainings: 8, age: 24 * HOUR }],
    ["Vex → Krait", { species: "Vex", mistakes: 2, trainings: 3, age: 24 * HOUR }],
    ["Vex → Null (descuido)", { species: "Vex", mistakes: 5, trainings: 0, age: 24 * HOUR }],
    ["Mire → Bastion", { species: "Mire", mistakes: 1, trainings: 8, age: 24 * HOUR }],
    ["Mire → Wraith", { species: "Mire", mistakes: 3, trainings: 3, age: 24 * HOUR }],
    ["Mire → Null", { species: "Mire", mistakes: 0, trainings: 0, age: 24 * HOUR }],
  ]],
  ["Core → Alpha", [
    ["Aegis → Sovereign", { species: "Aegis", mistakes: 0, record: [15, 12], age: 36 * HOUR }],
    ["Krait → Sovereign", { species: "Krait", mistakes: 2, record: [16, 10], age: 36 * HOUR }],
    ["Bastion → Titan", { species: "Bastion", trainings: 8, record: [15, 10], age: 36 * HOUR }],
    ["Wraith → Zero", { species: "Wraith", trainings: 0, record: [20, 15], age: 36 * HOUR }],
    ["Null → Zero", { species: "Null", record: [20, 15], age: 36 * HOUR }],
    ["Aegis sin combates (se estanca)", { species: "Aegis", record: [3, 3], age: 48 * HOUR }],
  ]],
  ["Alpha → Apex", [
    ["Sovereign → Archon", { species: "Sovereign", mistakes: 1, record: [30, 27], age: 48 * HOUR }],
    ["Titan → Singularity (0 errores)", { species: "Titan", mistakes: 0, record: [30, 30], age: 48 * HOUR }],
    ["Titan → Archon (1 error)", { species: "Titan", mistakes: 1, record: [30, 27], age: 48 * HOUR }],
    ["Zero → Singularity", { species: "Zero", mistakes: 0, record: [32, 28], age: 48 * HOUR }],
  ]],
  ["Situaciones", [
    ["Infectado", { species: "Vex", infected: true, cache: 4 }],
    ["Hambriento y débil", { species: "Krait", energy: 0, stability: 0 }],
    ["Archon al final de su vida", { species: "Archon", age: 120 * HOUR }],
  ]],
];
function applyScenario(sc) {
  jumpToDaytime();
  core.debug({ SetSpecies: sc.species });
  core.debug({ SetEnergy: sc.energy ?? 4 });
  core.debug({ SetStability: sc.stability ?? 4 });
  core.debug({ SetCache: sc.cache ?? 0 });
  core.debug({ SetInfected: !!sc.infected });
  core.debug({ SetMistakes: sc.mistakes ?? 0 });
  core.debug({ SetTrainings: sc.trainings ?? 0 });
  if (sc.record) core.debug({ SetRecord: { battles: sc.record[0], wins: sc.record[1] } });
  if (sc.age) core.debug({ SetStageAge: sc.age - 60 });
  core.debug("ClearPings");
  app.selected = sc.species;
  refresh(); renderStats(); renderCodex(); save();
}

function setupUi() {
  $$("[data-btn]").forEach(b => b.addEventListener("click", () => { core.press(+b.dataset.btn); }));
  document.addEventListener("keydown", e => {
    if (e.target.closest("input,select,textarea")) return;
    const b = { a: 0, s: 1, b: 1, d: 2, c: 2 }[e.key.toLowerCase()];
    if (b === undefined || e.repeat) return;
    core.press(b);
    const el = $(`[data-btn="${b}"]`); el.classList.add("pressed"); setTimeout(() => el.classList.remove("pressed"), 120);
  });
  $$("[data-speed]").forEach(b => b.onclick = () => { app.speed = +b.dataset.speed; renderClock(); });
  $$("[data-skip]").forEach(b => b.onclick = () => { advanceTo(app.clock + +b.dataset.skip); });
  $("#to-noon").onclick = () => { let n = Math.floor(app.clock / DAY) * DAY + 12 * HOUR; if (n <= app.clock) n += DAY; advanceTo(n); };
  $$("[role=tab]").forEach(t => t.onclick = () => {
    $$("[role=tab]").forEach(x => x.setAttribute("aria-selected", x === t));
    $$(".tab-panel").forEach(p => (p.hidden = p.dataset.panel !== t.dataset.tab));
  });

  const sel = $("#dbg-species");
  sel.innerHTML = S.species.map(s => `<option>${s.name}</option>`).join("");
  const num = id => Math.max(0, +$(id).value || 0);
  const actions = {
    species: () => { app.selected = sel.value; dbg({ SetSpecies: sel.value }); },
    mistakes: () => dbg({ SetMistakes: Math.min(255, num("#dbg-mistakes")) }),
    trainings: () => dbg({ SetTrainings: num("#dbg-trainings") }),
    record: () => dbg({ SetRecord: { battles: num("#dbg-battles"), wins: num("#dbg-wins") } }),
    age: () => dbg({ SetStageAge: Math.round(num("#dbg-age") * HOUR) }),
    evolve: () => dbg("EvolveNow"), unlock: () => dbg("UnlockEvolution"),
    infect: () => dbg({ SetInfected: true }), cure: () => dbg({ SetInfected: false }),
    kill: () => dbg({ Kill: "OldAge" }), reboot: () => dbg("Reboot"),
    "codex-all": () => dbg({ SetDiscovered: 0xffff }), "codex-reset": () => dbg("ResetCodex"),
    new: () => { if (confirm("¿Borrar la partida y el códice?")) newGame(); },
  };
  $$("[data-dbg]").forEach(b => b.onclick = () => actions[b.dataset.dbg]());
  for (const k of ["energy", "stability", "cache"]) {
    const cmd = { energy: "SetEnergy", stability: "SetStability", cache: "SetCache" }[k];
    $(`#dbg-${k}`).oninput = e => dbg({ [cmd]: +e.target.value });
  }
  const box = $("#scenarios");
  for (const [group, list] of SCENARIOS) {
    const d = document.createElement("details");
    d.open = group === "Proto → Core";
    d.innerHTML = `<summary>${group}</summary><div class="list"></div>`;
    for (const [label, sc] of list) {
      const b = document.createElement("button");
      b.textContent = label; b.onclick = () => applyScenario(sc);
      d.querySelector(".list").appendChild(b);
    }
    box.appendChild(d);
  }
}

// ============================================================== guardado
const KEY = "vpet-demo-v1";
function save() {
  try {
    localStorage.setItem(KEY, JSON.stringify({
      game: core.save(), clock: app.clock, real: realNow(), speed: app.speed, dayZero: app.dayZero,
    }));
  } catch (_) { /* sin almacenamiento: la demo sigue funcionando */ }
}
function restore() {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return false;
    const s = JSON.parse(raw);
    core.load(s.game);
    // El tiempo real transcurrido desde el último guardado cuenta a ×1.
    app.clock = s.clock + Math.max(0, realNow() - s.real);
    app.speed = s.speed ?? 1;
    app.dayZero = s.dayZero ?? Math.floor(app.clock / DAY);
    core.tick(Math.floor(app.clock));
    return true;
  } catch (_) { return false; }
}
function newGame() {
  try { localStorage.removeItem(KEY); } catch (_) {}
  app.clock = realNow(); app.speed = 1; app.dayZero = Math.floor(app.clock / DAY);
  app.selected = null; app.lastSeq = -1;
  core.newGame(Math.floor(Math.random() * 2 ** 32), Math.floor(app.clock));
  refresh(); renderStats(); renderCodex(); save();
}

// ============================================================== bucle
async function main() {
  core = await loadCore();
  S = core.statics();
  setupUi();
  if (!restore()) newGame();
  refresh();
  let last = performance.now(), frameAcc = 0, panelAcc = 1, saveAcc = 0;
  const loop = t => {
    const dt = Math.min((t - last) / 1000, 0.25);
    last = t;
    app.clock += dt * app.speed;
    core.tick(Math.floor(app.clock));
    for (frameAcc += dt; frameAcc >= 0.05; frameAcc -= 0.05) core.frame(); // minijuego a 20 Hz
    app.rs = core.render();
    drawScreen(t);
    if ((panelAcc += dt) >= 0.25) {
      panelAcc = 0;
      app.info = core.debugInfo(); app.codex = core.codex();
      renderStats(); renderClock(); renderCodex();
    }
    if ((saveAcc += dt) >= 3) { saveAcc = 0; save(); }
    requestAnimationFrame(loop);
  };
  requestAnimationFrame(loop);
  addEventListener("beforeunload", save);
}
main().catch(e => { const el = $("#error"); el.hidden = false; el.textContent = `Error: ${e.message}`; console.error(e); });
