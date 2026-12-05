// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Luis Segura Chillaron. Términos adicionales de atribución en NOTICE.

//! Importación técnica de una hoja RGBA de 3×2 poses: recorte, escala común
//! y cuantización a la paleta. Los PNG resultantes son la fuente editable.

use std::{fs, path::Path};

use crate::{Palette, H, POSES, W};

/// Lámina de inspección: una fila por especie y seis columnas de poses,
/// ampliadas ×4 sin suavizado sobre el color de pantalla del dispositivo.
pub(super) fn contact(
    output: &Path,
    palette: &Palette,
    sprites: &[crate::SpriteSrc],
) -> Result<(), String> {
    let (width, height) = (6 * W * 4, vpet_core::Species::ALL.len() * H * 4);
    let mut rgba = vec![0u8; width * height * 4];
    for p in rgba.chunks_exact_mut(4) {
        p[..3].copy_from_slice(&palette[2]);
        p[3] = 255;
    }
    for s in sprites {
        for y in 0..H {
            for x in 0..W {
                let c = s.pixels[y * W + x] as usize;
                if c == 0 {
                    continue;
                }
                for dy in 0..4 {
                    for dx in 0..4 {
                        let px = s.pose * W * 4 + x * 4 + dx;
                        let py = s.species.index() as usize * H * 4 + y * 4 + dy;
                        let pos = (py * width + px) * 4;
                        rgba[pos..pos + 3].copy_from_slice(&palette[c]);
                    }
                }
            }
        }
    }
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let file = fs::File::create(output).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(&rgba))
        .map_err(|e| e.to_string())
}

#[derive(Clone, Copy)]
struct Bounds {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
}

fn nearest(rgb: [u8; 3], palette: &Palette) -> u8 {
    (1..16)
        .min_by_key(|&i| {
            rgb.iter()
                .zip(palette[i])
                .map(|(&a, b)| (i32::from(a) - i32::from(b)).pow(2))
                .sum::<i32>()
        })
        .unwrap() as u8
}

pub(super) fn import(
    input: &Path,
    output: &Path,
    palette: &Palette,
    size: usize,
) -> Result<(), String> {
    if !(1..=28).contains(&size) {
        return Err("el tamaño debe estar entre 1 y 28 píxeles".into());
    }
    let file = fs::File::open(input).map_err(|e| e.to_string())?;
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut bytes = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut bytes).map_err(|e| e.to_string())?;
    if info.color_type != png::ColorType::Rgba {
        return Err("la hoja debe tener transparencia RGBA real".into());
    }
    let (width, height) = (info.width as usize, info.height as usize);
    if width % 3 != 0 || height % 2 != 0 || width < 96 || height < 64 {
        return Err("la hoja debe contener 3 columnas × 2 filas de celdas iguales".into());
    }
    if !bytes.chunks_exact(4).any(|p| p[3] < 128) {
        return Err("la hoja no contiene ningún píxel transparente".into());
    }
    let (cw, ch) = (width / 3, height / 2);
    let mut bounds = Vec::new();
    // Cuantizar antes de reducir evita crear colores ajenos a la paleta.
    let mut indexed: Vec<u8> = bytes[..info.buffer_size()]
        .chunks_exact(4)
        .map(|p| {
            // Las hojas de referencia pueden traer halos semitransparentes.
            // Solo importamos el trazo opaco; el PNG final usa alfa 0/255.
            if p[3] < 240 {
                0
            } else {
                nearest([p[0], p[1], p[2]], palette)
            }
        })
        .collect();
    // La IA puede desplazar una pose unos píxeles respecto a la rejilla.
    // Buscar un pasillo transparente cerca de cada división evita cortarla.
    let mut columns = [[0usize; 4]; 2];
    for (row, cuts) in columns.iter_mut().enumerate() {
        cuts[3] = width;
        for (division, cut) in cuts.iter_mut().enumerate().take(3).skip(1) {
            let expected = division * cw;
            let (count, _, x) = (expected - cw / 4..=expected + cw / 4)
                .map(|x| {
                    (
                        (row * ch..(row + 1) * ch)
                            .filter(|&y| indexed[y * width + x] != 0)
                            .count(),
                        x.abs_diff(expected),
                        x,
                    )
                })
                .min()
                .unwrap();
            if count > 0 {
                return Err(format!(
                    "fila {row}: no hay separación transparente entre poses"
                ));
            }
            *cut = x;
        }
    }
    for cell in 0..6 {
        let row = cell / 3;
        let column = cell % 3;
        let (ox, oy) = (columns[row][column], row * ch);
        let cw = columns[row][column + 1] - ox;
        // Conservar la criatura conectada, descartando motas y restos ajenos
        // en el margen de la hoja. Las poses no incluyen partículas sueltas.
        let mut visited = vec![false; cw * ch];
        let mut largest_component = Vec::new();
        for start in 0..cw * ch {
            if visited[start] || indexed[(oy + start / cw) * width + ox + start % cw] == 0 {
                continue;
            }
            let mut component = vec![start];
            visited[start] = true;
            let mut cursor = 0;
            while cursor < component.len() {
                let p = component[cursor];
                cursor += 1;
                let (x, y) = (p % cw, p / cw);
                for ny in y.saturating_sub(1)..=(y + 1).min(ch - 1) {
                    for nx in x.saturating_sub(1)..=(x + 1).min(cw - 1) {
                        let q = ny * cw + nx;
                        if !visited[q] && indexed[(oy + ny) * width + ox + nx] != 0 {
                            visited[q] = true;
                            component.push(q);
                        }
                    }
                }
            }
            if component.len() > largest_component.len() {
                largest_component = component;
            }
        }
        let mut keep = vec![false; cw * ch];
        for p in largest_component {
            keep[p] = true;
        }
        for (p, &included) in keep.iter().enumerate() {
            if !included {
                indexed[(oy + p / cw) * width + ox + p % cw] = 0;
            }
        }
        let mut b = Bounds {
            left: ox + cw,
            top: oy + ch,
            right: 0,
            bottom: 0,
        };
        for y in oy..oy + ch {
            for x in ox..ox + cw {
                if indexed[y * width + x] != 0 {
                    b.left = b.left.min(x);
                    b.right = b.right.max(x + 1);
                    b.top = b.top.min(y);
                    b.bottom = b.bottom.max(y + 1);
                }
            }
        }
        if b.right == 0 || b.bottom == 0 {
            return Err(format!("celda {cell}: no contiene una criatura"));
        }
        if b.left == ox || b.top == oy || b.right == ox + cw || b.bottom == oy + ch {
            return Err(format!("celda {cell}: el dibujo toca el borde; límites {},{}–{},{} en celda {ox},{oy} de {cw}×{ch}", b.left,b.top,b.right,b.bottom));
        }
        bounds.push(b);
    }
    let largest = bounds
        .iter()
        .map(|b| (b.right - b.left).max(b.bottom - b.top))
        .max()
        .unwrap();
    let scale = size as f64 / largest as f64;
    let mut frames = Vec::new();
    for b in bounds {
        let fw = (((b.right - b.left) as f64 * scale).round() as usize).clamp(1, size);
        let fh = (((b.bottom - b.top) as f64 * scale).round() as usize).clamp(1, size);
        let mut rgba = vec![0u8; W * H * 4];
        let mut visible = 0;
        for y in 0..fh {
            for x in 0..fw {
                let x0 = b.left + x * (b.right - b.left) / fw;
                let x1 = b.left + (x + 1) * (b.right - b.left) / fw;
                let y0 = b.top + y * (b.bottom - b.top) / fh;
                let y1 = b.top + (y + 1) * (b.bottom - b.top) / fh;
                let mut counts = [0usize; 16];
                for sy in y0..y1 {
                    for sx in x0..x1 {
                        counts[indexed[sy * width + sx] as usize] += 1;
                    }
                }
                let total: usize = counts.iter().sum();
                // Cobertura suficiente para preservar contornos sin halos.
                if total == 0 || counts[0] * 2 > total {
                    continue;
                }
                let color = (1..16).max_by_key(|&i| counts[i]).unwrap();
                let p = ((28 - fh + y) * W + (W - fw) / 2 + x) * 4;
                rgba[p..p + 3].copy_from_slice(&palette[color]);
                rgba[p + 3] = 255;
                visible += 1;
            }
        }
        if visible < 20 {
            return Err("la reducción produjo una pose casi vacía".into());
        }
        frames.push(rgba);
    }
    for (name, _) in POSES {
        if output.join(format!("{name}.png")).exists() {
            return Err(format!(
                "{} ya existe; no se sobrescribe arte fuente",
                output.display()
            ));
        }
    }
    fs::create_dir_all(output).map_err(|e| e.to_string())?;
    for ((name, _), rgba) in POSES.iter().zip(frames) {
        let file =
            fs::File::create(output.join(format!("{name}.png"))).map_err(|e| e.to_string())?;
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), W as u32, H as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .and_then(|mut writer| writer.write_image_data(&rgba))
            .map_err(|e| e.to_string())?;
    }
    println!(
        "{}: 6 poses RGBA de 32×32, escala común {scale:.4}",
        output.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantization_keeps_exact_palette_colors_and_never_uses_transparency() {
        let palette = crate::load_palette().unwrap();
        for i in 1..16 {
            assert_eq!(nearest(palette[i], &palette), i as u8);
        }
        assert_ne!(nearest([0, 0, 0], &palette), 0);
    }
}
