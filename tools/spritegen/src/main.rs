// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! spritegen: pipeline de sprites de Bichos.
//!
//! Fuente de verdad: `assets/palette.hex` (16 colores, formato .hex de
//! Lospec; el índice 0 es transparente) y `assets/sprites/<especie>/<pose>.png`
//! (32×32, RGBA; cualquier editor de pixel art).
//!
//! Subcomandos:
//! - `build`  genera `crates/vpet-sprites/src/generated.rs`, `assets/svg/*.svg`
//!   y `apps/sprite-demo/index.html`.
//! - `check`  falla si algún archivo generado no está al día (para CI).
//! - `import-txt <in.txt> <out.png>`  convierte una rejilla de texto
//!   (`.` = transparente, `1`..`f` = índice de paleta) a PNG. Útil para
//!   bocetar sprites a mano o desde scripts.
//! - `import-sheet <hoja.png> <directorio> <tamaño>` separa seis poses RGBA
//!   y las normaliza a 32×32 y a la paleta del proyecto.
//! - `contact-sheet <out.png>` genera una lámina ×4 de todas las poses.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use vpet_core::Species;

mod sheet;

const W: usize = 32;
const H: usize = 32;
const POSES: [(&str, &str); 6] = [
    ("idle0", "Idle0"),
    ("idle1", "Idle1"),
    ("happy", "Happy"),
    ("refuse", "Refuse"),
    ("sleep", "Sleep"),
    ("attack", "Attack"),
];

type Palette = [[u8; 3]; 16];
type Pixels = Vec<u8>; // W*H índices

struct SpriteSrc {
    species: Species,
    pose: usize,
    pixels: Pixels,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("build") => build(false),
        Some("check") => build(true),
        Some("contact-sheet") if args.len() == 2 => load_palette().and_then(|palette| {
            load_sprites(&palette).and_then(|sprites| sheet::contact(Path::new(&args[1]), &palette, &sprites))
        }),
        Some("import-txt") if args.len() == 3 => {
            import_txt(Path::new(&args[1]), Path::new(&args[2]))
        }
        Some("import-sheet") if args.len() == 4 => {
            args[3].parse::<usize>().map_err(|e| e.to_string()).and_then(|size| {
                load_palette().and_then(|palette| sheet::import(Path::new(&args[1]), Path::new(&args[2]), &palette, size))
            })
        }
        _ => Err("uso: spritegen build | check | import-txt <in.txt> <out.png> | import-sheet <hoja.png> <directorio> <tamaño 1..28>".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("spritegen: {e}");
            ExitCode::FAILURE
        }
    }
}

// ---------------------------------------------------------------- entrada

fn load_palette() -> Result<Palette, String> {
    let path = root().join("assets/palette.hex");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let colors: Vec<[u8; 3]> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            let v = u32::from_str_radix(l.trim_start_matches('#'), 16)
                .map_err(|_| format!("palette.hex: color inválido '{l}'"))?;
            Ok([(v >> 16) as u8, (v >> 8) as u8, v as u8])
        })
        .collect::<Result<_, String>>()?;
    colors
        .try_into()
        .map_err(|v: Vec<_>| format!("palette.hex: se esperaban 16 colores, hay {}", v.len()))
}

fn decode_png(path: &Path, palette: &Palette) -> Result<Pixels, String> {
    let err = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let file = fs::File::open(path).map_err(|e| err(&e))?;
    let mut dec = png::Decoder::new(file);
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(|e| err(&e))?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| err(&e))?;
    if (info.width as usize, info.height as usize) != (W, H) {
        return Err(err(&format!(
            "debe medir {W}x{H}, mide {}x{}",
            info.width, info.height
        )));
    }
    let channels = match info.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => return Err(err(&"paleta indexada no expandida")),
    };
    let mut out = Vec::with_capacity(W * H);
    for (i, px) in buf[..W * H * channels].chunks(channels).enumerate() {
        let (rgb, a) = match channels {
            1 => ([px[0]; 3], 255),
            2 => ([px[0]; 3], px[1]),
            3 => ([px[0], px[1], px[2]], 255),
            _ => ([px[0], px[1], px[2]], px[3]),
        };
        if a < 128 {
            out.push(0);
            continue;
        }
        let idx = palette[1..].iter().position(|c| *c == rgb).ok_or_else(|| {
            err(&format!(
                "píxel ({}, {}) = #{:02x}{:02x}{:02x} no está en assets/palette.hex",
                i % W,
                i / W,
                rgb[0],
                rgb[1],
                rgb[2]
            ))
        })?;
        out.push(idx as u8 + 1);
    }
    Ok(out)
}

fn load_sprites(palette: &Palette) -> Result<Vec<SpriteSrc>, String> {
    let dir = root().join("assets/sprites");
    let mut found = Vec::new();
    let entries = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for name in names {
        let species = Species::ALL
            .into_iter()
            .find(|s| s.name().to_lowercase() == name)
            .ok_or_else(|| format!("assets/sprites/{name}: especie desconocida"))?;
        for entry in fs::read_dir(dir.join(&name)).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.extension().and_then(|e| e.to_str()) != Some("png") {
                continue;
            }
            let stem = path.file_stem().unwrap().to_string_lossy();
            let pose = POSES.iter().position(|(f, _)| *f == stem).ok_or_else(|| {
                let valid: Vec<_> = POSES.iter().map(|p| p.0).collect();
                format!("{}: pose desconocida (válidas: {valid:?})", path.display())
            })?;
            found.push(SpriteSrc {
                species,
                pose,
                pixels: decode_png(&path, palette)?,
            });
        }
    }
    found.sort_by_key(|s| (s.species.index(), s.pose));
    for s in &found {
        if !found.iter().any(|o| o.species == s.species && o.pose == 0) {
            return Err(format!("{}: falta idle0.png", s.species.name()));
        }
    }
    Ok(found)
}

// ---------------------------------------------------------------- salida

fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn sprite_ident(s: &SpriteSrc) -> String {
    format!(
        "{}_{}",
        s.species.name().to_uppercase(),
        POSES[s.pose].0.to_uppercase()
    )
}

fn gen_rust(palette: &Palette, sprites: &[SpriteSrc]) -> String {
    let mut o = String::new();
    o.push_str(
        "// @generated por tools/spritegen. NO EDITAR: modifica assets/ y ejecuta `make sprites`.\n\
         // SPDX-License-Identifier: CC-BY-SA-4.0 (datos de sprites; ver NOTICE)\n\n\
         use crate::{Pose, Sprite};\nuse vpet_core::Species;\n\n",
    );
    o.push_str("/// Paleta en RGB888 (`0xRRGGBB`). El índice 0 es transparente.\n");
    o.push_str("pub const PALETTE_RGB888: [u32; 16] = [\n");
    for c in palette {
        let _ = writeln!(o, "    0x{:02x}{:02x}{:02x},", c[0], c[1], c[2]);
    }
    o.push_str("];\n\n/// Paleta en RGB565 (formato nativo de la TFT).\n");
    o.push_str("pub const PALETTE_RGB565: [u16; 16] = [\n");
    for c in palette {
        let v = ((c[0] as u16 >> 3) << 11) | ((c[1] as u16 >> 2) << 5) | (c[2] as u16 >> 3);
        let _ = writeln!(o, "    0x{v:04x},");
    }
    o.push_str("];\n");
    for s in sprites {
        let _ = write!(
            o,
            "\nstatic {}: Sprite = Sprite {{\n    data: [",
            sprite_ident(s)
        );
        for (i, pair) in s.pixels.chunks(2).enumerate() {
            if i % 16 == 0 {
                o.push_str("\n        ");
            } else {
                o.push(' ');
            }
            let _ = write!(o, "0x{:02x},", (pair[0] << 4) | pair[1]);
        }
        o.push_str("\n    ],\n};\n");
    }
    o.push_str(
        "\npub(crate) fn lookup(species: Species, pose: Pose) -> Option<&'static Sprite> {\n    \
         match (species, pose) {\n",
    );
    for s in sprites {
        let _ = writeln!(
            o,
            "        (Species::{:?}, Pose::{}) => Some(&{}),",
            s.species,
            POSES[s.pose].1,
            sprite_ident(s)
        );
    }
    // Con el catálogo completo el comodín sería inalcanzable y produciría
    // un warning (error en CI). Mantenerlo solo si quedan poses sin arte.
    if sprites.len() < Species::ALL.len() * POSES.len() {
        o.push_str("        _ => None,\n");
    }
    o.push_str("    }\n}\n");
    o
}

fn gen_svg(palette: &Palette, s: &SpriteSrc) -> String {
    let mut o = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {W} {H}\" width=\"{}\" height=\"{}\" \
         shape-rendering=\"crispEdges\">\n<title>{} {}</title>\n",
        W * 10,
        H * 10,
        s.species.name(),
        POSES[s.pose].0
    );
    for y in 0..H {
        let mut x = 0;
        while x < W {
            let c = s.pixels[y * W + x];
            let start = x;
            while x < W && s.pixels[y * W + x] == c {
                x += 1;
            }
            if c != 0 {
                let _ = writeln!(
                    o,
                    "<rect x=\"{start}\" y=\"{y}\" width=\"{}\" height=\"1\" fill=\"{}\"/>",
                    x - start,
                    hex(palette[c as usize])
                );
            }
        }
    }
    o.push_str("</svg>\n");
    o
}

fn gen_demo(palette: &Palette, sprites: &[SpriteSrc]) -> String {
    let mut data = String::from("{\"palette\":[");
    for (i, c) in palette.iter().enumerate() {
        let _ = write!(data, "{}\"{}\"", if i > 0 { "," } else { "" }, hex(*c));
    }
    data.push_str("],\"species\":[");
    let mut by_species: BTreeMap<u8, Vec<&SpriteSrc>> = BTreeMap::new();
    for s in sprites {
        by_species.entry(s.species.index()).or_default().push(s);
    }
    for (n, list) in by_species.values().enumerate() {
        let sp = list[0].species;
        let _ = write!(
            data,
            "{}{{\"name\":\"{}\",\"stage\":\"{}\",\"poses\":{{",
            if n > 0 { "," } else { "" },
            sp.name(),
            sp.stage().name()
        );
        for (k, s) in list.iter().enumerate() {
            let px: String = s.pixels.iter().map(|p| format!("{p:x}")).collect();
            let _ = write!(
                data,
                "{}\"{}\":\"{}\"",
                if k > 0 { "," } else { "" },
                POSES[s.pose].0,
                px
            );
        }
        data.push_str("}}");
    }
    data.push_str("]}");
    let mut svgs = String::new();
    for s in sprites {
        let _ = writeln!(
            svgs,
            "<figure><div class=\"svgbox\">{}</div><figcaption>{} · {}</figcaption></figure>",
            gen_svg(palette, s)
                .replace(" width=\"320\" height=\"320\"", "")
                .trim_end(),
            s.species.name(),
            POSES[s.pose].0
        );
    }
    include_str!("demo_template.html")
        .replace("/*__DATA__*/", &data)
        .replace("<!--__SVGS__-->", &svgs)
}

fn outputs(palette: &Palette, sprites: &[SpriteSrc]) -> BTreeMap<PathBuf, String> {
    let r = root();
    let mut out = BTreeMap::new();
    out.insert(
        r.join("crates/vpet-sprites/src/generated.rs"),
        gen_rust(palette, sprites),
    );
    for s in sprites {
        out.insert(
            r.join(format!(
                "assets/svg/{}_{}.svg",
                s.species.name().to_lowercase(),
                POSES[s.pose].0
            )),
            gen_svg(palette, s),
        );
    }
    out.insert(
        r.join("apps/sprite-demo/index.html"),
        gen_demo(palette, sprites),
    );
    out
}

fn build(check_only: bool) -> Result<(), String> {
    let palette = load_palette()?;
    let sprites = load_sprites(&palette)?;
    let out = outputs(&palette, &sprites);
    let svg_dir = root().join("assets/svg");
    let stale: Vec<PathBuf> = fs::read_dir(&svg_dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("svg"))
                .filter(|p| !out.contains_key(p))
                .collect()
        })
        .unwrap_or_default();
    if check_only {
        let mut bad: Vec<String> = out
            .iter()
            .filter(|(p, c)| fs::read_to_string(p).ok().as_deref() != Some(c.as_str()))
            .map(|(p, _)| p.display().to_string())
            .collect();
        bad.extend(stale.iter().map(|p| format!("{} (sobra)", p.display())));
        if !bad.is_empty() {
            return Err(format!(
                "archivos generados desactualizados; ejecuta `make sprites`:\n  {}",
                bad.join("\n  ")
            ));
        }
        println!("spritegen: {} sprites al día", sprites.len());
        return Ok(());
    }
    fs::create_dir_all(&svg_dir).map_err(|e| e.to_string())?;
    for p in &stale {
        fs::remove_file(p).map_err(|e| e.to_string())?;
    }
    for (path, content) in &out {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(path, content).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    println!("spritegen: {} sprites generados", sprites.len());
    Ok(())
}

// ---------------------------------------------------------------- import-txt

fn import_txt(input: &Path, output: &Path) -> Result<(), String> {
    let palette = load_palette()?;
    let text = fs::read_to_string(input).map_err(|e| format!("{}: {e}", input.display()))?;
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() > H {
        return Err(format!("{}: más de {H} filas", input.display()));
    }
    let mut rgba = vec![0u8; W * H * 4];
    for (y, line) in lines.iter().enumerate() {
        if line.chars().count() > W {
            return Err(format!(
                "{}:{}: más de {W} columnas",
                input.display(),
                y + 1
            ));
        }
        for (x, ch) in line.chars().enumerate() {
            let idx = match ch {
                '.' | ' ' => 0,
                c => c
                    .to_digit(16)
                    .ok_or_else(|| format!("{}:{}: carácter '{c}'", input.display(), y + 1))?,
            } as usize;
            if idx != 0 {
                let o = (y * W + x) * 4;
                rgba[o..o + 3].copy_from_slice(&palette[idx]);
                rgba[o + 3] = 255;
            }
        }
    }
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let file = fs::File::create(output).map_err(|e| format!("{}: {e}", output.display()))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), W as u32, H as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .and_then(|mut w| w.write_image_data(&rgba))
        .map_err(|e| e.to_string())
}
