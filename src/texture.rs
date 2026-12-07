use std::f32::consts::TAU;
use std::path::{Path, PathBuf};

use image::{ImageBuffer, Rgba, RgbaImage};

use crate::state::{assets_dir, TexturePreset};

#[derive(Clone)]
pub struct LoadedTexture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub status_label: String,
}

impl LoadedTexture {
    pub fn to_egui_color_image(&self) -> egui::ColorImage {
        egui::ColorImage::from_rgba_unmultiplied(
            [self.width as usize, self.height as usize],
            &self.rgba,
        )
    }
}

//--------------------------------------
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//blk
//--------------------------------------
pub fn ensure_builtin_pngs(force_overwrite: bool) -> Result<PathBuf, String> {
    let dir = assets_dir();
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Impossibile creare la cartella assets/: {e}"))?;

    for preset in TexturePreset::BUILTIN {
        if let Some(name) = preset.filename() {
            let path = dir.join(name);
            if force_overwrite || !path.exists() {
                let img = generate_preset_image(preset);
                img.save(&path)
                    .map_err(|e| format!("Errore salvataggio {}: {e}", path.display()))?;
            }
        }
    }
    Ok(dir)
}

//--------------------------------------
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//blk
//--------------------------------------
pub fn load_preset_texture(preset: TexturePreset, custom_path: &str) -> Result<LoadedTexture, String> {
    match preset {
        TexturePreset::CustomFile => {
            if custom_path.trim().is_empty() {
                return Err("Seleziona o inserisci un percorso PNG valido.".to_string());
            }
            load_texture_from_path(Path::new(custom_path.trim()))
        }
        other => {
            let dir = assets_dir();
            let filename = other.filename().unwrap_or("amanita_atlas.png");
            let path = dir.join(filename);
            if path.exists() {
                load_texture_from_path(&path)
            } else {
                let img = generate_preset_image(other);
                let _ = std::fs::create_dir_all(&dir);
                let _ = img.save(&path);
                let (width, height) = img.dimensions();
                Ok(LoadedTexture {
                    width,
                    height,
                    rgba: img.into_raw(),
                    status_label: format!("Generato: {} ({width}x{height})", path.display()),
                })
            }
        }
    }
}

//--------------------------------------
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//blk
//--------------------------------------
pub fn load_texture_from_path(path: &Path) -> Result<LoadedTexture, String> {
    let dyn_img = image::open(path)
        .map_err(|e| format!("Impossibile aprire '{}': {e}", path.display()))?;
    let rgba_img = dyn_img.to_rgba8();
    let (width, height) = rgba_img.dimensions();
    Ok(LoadedTexture {
        width,
        height,
        rgba: rgba_img.into_raw(),
        status_label: format!("Caricato: {} ({width}x{height})", path.display()),
    })
}

//--------------------------------------
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//blk
//--------------------------------------
fn generate_preset_image(preset: TexturePreset) -> RgbaImage {
    match preset {
        TexturePreset::AmanitaAtlas => generate_amanita_atlas(512),
        TexturePreset::CharacterAtlas => generate_character_atlas(512),
        TexturePreset::CubeAtlas => generate_cube_atlas(512),
        TexturePreset::UvChecker => generate_uv_checker(512),
        TexturePreset::OrganicPattern => generate_organic_pattern(512),
        TexturePreset::CustomFile => generate_uv_checker(512),
    }
}

//--------------------------------------
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//blk
//--------------------------------------
fn hash2d(x: i32, y: i32) -> f32 {
    let mut n = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    let u = (n ^ (n >> 16)) as u32;
    (u as f32) / (u32::MAX as f32)
}

//--------------------------------------
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//blk
//--------------------------------------
fn value_noise(x: f32, y: f32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let xf = x - x.floor();
    let yf = y - y.floor();
    let ux = xf * xf * (3.0 - 2.0 * xf);
    let uy = yf * yf * (3.0 - 2.0 * yf);

    let a = hash2d(xi, yi);
    let b = hash2d(xi + 1, yi);
    let c = hash2d(xi, yi + 1);
    let d = hash2d(xi + 1, yi + 1);

    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uy
}

//--------------------------------------
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//blk
//--------------------------------------
fn to_rgba(r: f32, g: f32, b: f32) -> Rgba<u8> {
    Rgba([
        (r.clamp(0.0, 1.0) * 255.0) as u8,
        (g.clamp(0.0, 1.0) * 255.0) as u8,
        (b.clamp(0.0, 1.0) * 255.0) as u8,
        255,
    ])
}

//--------------------------------------
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//blk
//--------------------------------------
fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let k = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

//--------------------------------------
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//blk
//--------------------------------------
/// Genera `amanita_atlas.png` (512x512) con 4 quadranti dedicati:
/// - Alto-SX: Cappella rossa Amanita muscaria con pallini bianchi organici
/// - Alto-DX: Lamelle radiali crema/ocra
/// - Basso-SX: Gambo avorio fibroso con base leggermente terrosa
/// - Basso-DX: Anello/gonnellino bianco plissettato
fn generate_amanita_atlas(size: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(size, size);
    let s = size as f32;

    // Lista dei pallini bianchi sulla cappella: (dx, dy, raggio) in coordinate locali [-1..1]
    let mut spots: Vec<(f32, f32, f32)> = vec![(0.02, -0.02, 0.145)];
    for i in 0..7 {
        let a = (i as f32 / 7.0) * TAU + 0.25;
        let dist = 0.34 + (i % 2) as f32 * 0.05;
        let rad = 0.095 + ((i * 3) % 3) as f32 * 0.014;
        spots.push((a.cos() * dist, a.sin() * dist, rad));
    }
    for i in 0..12 {
        let a = (i as f32 / 12.0) * TAU + 0.10;
        let dist = 0.64 + ((i % 3) as f32 - 1.0) * 0.04;
        let rad = 0.072 + ((i * 5) % 4) as f32 * 0.011;
        spots.push((a.cos() * dist, a.sin() * dist, rad));
    }
    for i in 0..16 {
        let a = (i as f32 / 16.0) * TAU + 0.18;
        let dist = 0.86 + (i % 2) as f32 * 0.03;
        let rad = 0.044 + (i % 3) as f32 * 0.008;
        spots.push((a.cos() * dist, a.sin() * dist, rad));
    }

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;
            let n_fine = value_noise(u * 48.0, v * 48.0);
            let n_soft = value_noise(u * 14.0, v * 14.0);

            let rgb = if u < 0.5 && v < 0.5 {
                // --- QUADRANTE ALTO-SX: CAPPELLA AMANITA ---
                let lx = (u - 0.25) / 0.225;
                let ly = (v - 0.25) / 0.225;
                let dist = (lx * lx + ly * ly).sqrt();

                // Gradiente rosso cremisi al centro -> rosso brillante -> bordo aranciato caldo
                let center_red = [0.68, 0.07, 0.06];
                let mid_red = [0.88, 0.14, 0.10];
                let rim_red = [0.94, 0.30, 0.11];
                let mut base = if dist < 0.65 {
                    lerp3(center_red, mid_red, dist / 0.65)
                } else {
                    lerp3(mid_red, rim_red, (dist - 0.65) / 0.38)
                };
                let mottle = (n_soft - 0.5) * 0.10 + (n_fine - 0.5) * 0.05;
                base = [base[0] + mottle, base[1] + mottle * 0.4, base[2] + mottle * 0.3];

                // Pallini bianchi rialzati con leggero contorno crema/ombra
                for &(sx, sy, sr) in &spots {
                    let dx = lx - sx;
                    let dy = ly - sy;
                    // Forma leggermente organica dei pallini
                    let ang = dy.atan2(dx);
                    let wobble = 1.0 + 0.10 * (ang * 3.0 + sx * 12.0).sin() + 0.06 * (ang * 5.0).cos();
                    let d = (dx * dx + dy * dy).sqrt() / (sr * wobble);

                    if d < 1.18 {
                        if d < 0.86 {
                            let dome = 1.0 - d * 0.12;
                            let spot_col = [
                                0.98 * dome + (n_fine - 0.5) * 0.03,
                                0.95 * dome + (n_fine - 0.5) * 0.03,
                                0.86 * dome,
                            ];
                            base = spot_col;
                        } else if d < 1.00 {
                            let t = (d - 0.86) / 0.14;
                            let edge_col = [0.86, 0.80, 0.68];
                            base = lerp3([0.95, 0.91, 0.81], edge_col, t);
                        } else {
                            // Sottile ombra rossa scura attorno alla verruca
                            let t = 1.0 - (d - 1.00) / 0.18;
                            base = lerp3(base, [0.42, 0.04, 0.03], t * 0.45);
                        }
                    }
                }
                base
            } else if u >= 0.5 && v < 0.5 {
                // --- QUADRANTE ALTO-DX: LAMELLE RADIALI ---
                let lx = (u - 0.75) / 0.225;
                let ly = (v - 0.25) / 0.225;
                let dist = (lx * lx + ly * ly).sqrt();
                let ang = ly.atan2(lx);

                let rays = (ang * 44.0).sin() * 0.5 + 0.5;
                let sub_rays = (ang * 88.0).sin() * 0.5 + 0.5;
                let ridge = rays * 0.72 + sub_rays * 0.28;

                let dark_gill = [0.76, 0.66, 0.50];
                let light_gill = [0.97, 0.93, 0.82];
                let mut col = lerp3(dark_gill, light_gill, ridge);

                // Ombra morbida verso l'innesto del gambo e leggero bordo caldo
                let ao = (dist * 1.15).clamp(0.35, 1.0);
                col = [col[0] * ao, col[1] * ao, col[2] * ao];
                if dist > 0.93 {
                    col = lerp3(col, [0.85, 0.22, 0.14], ((dist - 0.93) / 0.12).clamp(0.0, 1.0));
                }
                col
            } else if u < 0.5 && v >= 0.5 {
                // --- QUADRANTE BASSO-SX: GAMBO FIBROSO ---
                let lu = (u - 0.04) / 0.42;
                let lv = (v - 0.54) / 0.42;

                let fibers = value_noise(lu * 44.0, lv * 6.0);
                let specks = value_noise(lu * 24.0, lv * 24.0);
                let top_col = [0.96, 0.93, 0.85];
                let mid_col = [0.91, 0.86, 0.74];
                let base_col = [0.68, 0.60, 0.45];

                let mut col = if lv < 0.72 {
                    lerp3(top_col, mid_col, (lv / 0.72).clamp(0.0, 1.0))
                } else {
                    lerp3(mid_col, base_col, ((lv - 0.72) / 0.28).clamp(0.0, 1.0))
                };
                let delta = (fibers - 0.5) * 0.10 + (specks - 0.5) * 0.05;
                col = [col[0] + delta, col[1] + delta * 0.95, col[2] + delta * 0.85];

                // Piccoli anelli/squame alla base del bulbo
                if lv > 0.76 && lv < 0.92 && specks > 0.66 {
                    col = lerp3(col, [0.98, 0.95, 0.88], 0.5);
                }
                col
            } else {
                // --- QUADRANTE BASSO-DX: ANELLO / GONNELLINO ---
                let lu = (u - 0.54) / 0.42;
                let lv = (v - 0.54) / 0.42;

                let pleats = ((lu * 18.0 * TAU).sin() * 0.5 + 0.5) * 0.12;
                let mut col = [
                    0.96 - pleats + (n_fine - 0.5) * 0.03,
                    0.94 - pleats + (n_fine - 0.5) * 0.03,
                    0.86 - pleats * 1.1,
                ];
                // Orlo dorato morbido sul bordo inferiore del gonnellino
                if lv > 0.82 {
                    let t = ((lv - 0.82) / 0.18).clamp(0.0, 1.0);
                    col = lerp3(col, [0.85, 0.76, 0.58], t * 0.75);
                }
                col
            };

            img.put_pixel(x, y, to_rgba(rgb[0], rgb[1], rgb[2]));
        }
    }

    img
}

//--------------------------------------
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//blk
//--------------------------------------
/// Genera `character_atlas.png` (512x512) per il personaggio drone stile RUST-JOYSTICK:
/// - Alto-SX: Scafo metallico con pannelli e rivetti
/// - Alto-DX: Visiera scura con occhi/barra neon ciano
/// - Basso-SX: Ali arancioni con strisce diagonali di pericolo
/// - Basso-DX: Nucleo plasma magenta + griglie di scarico
fn generate_character_atlas(size: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(size, size);
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;
            let grain = (value_noise(u * 60.0, v * 60.0) - 0.5) * 0.05;

            let rgb = if u < 0.5 && v < 0.5 {
                // Alto-SX: Corazza blu-acciaio con pannelli e riga luminosa
                let lu = (u / 0.5).clamp(0.0, 1.0);
                let lv = (v / 0.5).clamp(0.0, 1.0);
                let mut col = lerp3([0.16, 0.25, 0.38], [0.28, 0.42, 0.58], 1.0 - lv);

                // Linee di giunzione pannelli
                let seam_x = (lu * 4.0).fract();
                let seam_y = (lv * 4.0).fract();
                if seam_x < 0.03 || seam_y < 0.03 {
                    col = [0.08, 0.12, 0.18];
                }
                // Banda equatoriale gialla/ambra
                if (lv - 0.52).abs() < 0.045 {
                    col = [0.95, 0.72, 0.18];
                }
                // Rivetti agli angoli dei pannelli
                let rx = (seam_x - 0.12).abs();
                let ry = (seam_y - 0.12).abs();
                if rx * rx + ry * ry < 0.0012 {
                    col = [0.68, 0.78, 0.88];
                }
                [col[0] + grain, col[1] + grain, col[2] + grain]
            } else if u >= 0.5 && v < 0.5 {
                // Alto-DX: Visiera nera con 2 occhi/lenti neon ciano
                let lu = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                let lv = (v / 0.5).clamp(0.0, 1.0);
                let mut col = [0.07, 0.10, 0.15];

                // Cornice metallica
                if lu < 0.10 || lu > 0.90 || lv < 0.14 || lv > 0.86 {
                    col = [0.22, 0.30, 0.40];
                } else {
                    // Scanlines sottili
                    if (y % 4) == 0 {
                        col = [0.05, 0.14, 0.18];
                    }
                    // Occhio sinistro e occhio destro luminosi
                    let d_left = ((lu - 0.34).powi(2) * 1.4 + (lv - 0.50).powi(2) * 2.2).sqrt();
                    let d_right = ((lu - 0.66).powi(2) * 1.4 + (lv - 0.50).powi(2) * 2.2).sqrt();
                    let d = d_left.min(d_right);
                    if d < 0.14 {
                        col = [0.65, 1.0, 0.98];
                    } else if d < 0.24 {
                        let glow = 1.0 - (d - 0.14) / 0.10;
                        col = lerp3(col, [0.10, 0.92, 0.88], glow);
                    }
                    // Sottile linea centrale HUD
                    if (lv - 0.50).abs() < 0.018 && lu > 0.20 && lu < 0.80 {
                        col = lerp3(col, [0.20, 0.95, 0.90], 0.65);
                    }
                }
                col
            } else if u < 0.5 && v >= 0.5 {
                // Basso-SX: Ali arancione-industriale con bande diagonali scure
                let lu = (u / 0.5).clamp(0.0, 1.0);
                let lv = ((v - 0.5) / 0.5).clamp(0.0, 1.0);
                let mut col = lerp3([0.92, 0.44, 0.12], [0.76, 0.26, 0.10], lu);

                if lu > 0.78 {
                    // Strisce diagonali nero/giallo sul bordo alare
                    let stripe = ((lu * 12.0 + lv * 12.0).floor() as i32) % 2 == 0;
                    col = if stripe {
                        [0.98, 0.80, 0.14]
                    } else {
                        [0.12, 0.13, 0.16]
                    };
                } else if (lv - 0.15).abs() < 0.03 || (lv - 0.85).abs() < 0.03 {
                    col = [0.22, 0.24, 0.28];
                }
                [col[0] + grain, col[1] + grain, col[2] + grain]
            } else {
                // Basso-DX: Nucleo plasma magenta + anelli propulsore
                let lu = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                let lv = ((v - 0.5) / 0.5).clamp(0.0, 1.0);
                let bands = ((lv * 10.0).sin() * 0.5 + 0.5).powf(2.0);
                let pulse = ((lu * 6.0 * TAU).sin() * 0.5 + 0.5) * 0.25;
                let mut col = lerp3([0.16, 0.14, 0.22], [0.95, 0.22, 0.62], bands);
                col = [col[0] + pulse * 0.4, col[1] + pulse * 0.1, col[2] + pulse * 0.3];
                if lv > 0.82 {
                    col = [1.0, 0.86, 0.42];
                }
                col
            };

            img.put_pixel(x, y, to_rgba(rgb[0], rgb[1], rgb[2]));
        }
    }

    img
}

//--------------------------------------
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//blk
//--------------------------------------
/// Genera `cube_atlas.png` (512x512): griglia 3x2 dove ciascuna delle 6 facce del cubo
/// ha un colore, una cornice, un pattern e un numero (1..6) ben leggibile.
fn generate_cube_atlas(size: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(size, size);
    let s = size as f32;

    let palette: [[f32; 3]; 6] = [
        [0.86, 0.24, 0.24], // 1 Fronte
        [0.22, 0.72, 0.36], // 2 Destra
        [0.24, 0.48, 0.90], // 3 Retro
        [0.92, 0.72, 0.18], // 4 Sinistra
        [0.72, 0.32, 0.88], // 5 Sopra
        [0.18, 0.76, 0.78], // 6 Sotto
    ];

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;
            let col_idx = ((u * 3.0).floor() as usize).min(2);
            let row_idx = ((v * 2.0).floor() as usize).min(1);
            let tile_idx = row_idx * 3 + col_idx;

            let lu = (u * 3.0).fract();
            let lv = (v * 2.0).fract();
            let base = palette[tile_idx];

            // Cornice scura + sottile bordo chiaro interno
            let border = lu < 0.07 || lu > 0.93 || lv < 0.07 || lv > 0.93;
            let inner_frame = (lu > 0.09 && lu < 0.12 && lv > 0.09 && lv < 0.91)
                || (lu > 0.88 && lu < 0.91 && lv > 0.09 && lv < 0.91)
                || (lv > 0.09 && lv < 0.12 && lu > 0.09 && lu < 0.91)
                || (lv > 0.88 && lv < 0.91 && lu > 0.09 && lu < 0.91);

            let mut rgb = if border {
                [base[0] * 0.35, base[1] * 0.35, base[2] * 0.35]
            } else if inner_frame {
                [0.96, 0.96, 0.96]
            } else {
                // Scacchiera tenue sullo sfondo del tassello
                let chk = (((lu * 8.0).floor() as i32 + (lv * 8.0).floor() as i32) & 1) == 0;
                let k = if chk { 1.0 } else { 0.86 };
                [base[0] * k, base[1] * k, base[2] * k]
            };

            // Disegna puntini stile dado (1..6) al centro di ogni faccia per immediato riconoscimento
            let pips: &[(f32, f32)] = match tile_idx {
                0 => &[(0.5, 0.5)],
                1 => &[(0.32, 0.32), (0.68, 0.68)],
                2 => &[(0.30, 0.30), (0.50, 0.50), (0.70, 0.70)],
                3 => &[(0.32, 0.32), (0.68, 0.32), (0.32, 0.68), (0.68, 0.68)],
                4 => &[
                    (0.30, 0.30),
                    (0.70, 0.30),
                    (0.50, 0.50),
                    (0.30, 0.70),
                    (0.70, 0.70),
                ],
                _ => &[
                    (0.32, 0.28),
                    (0.68, 0.28),
                    (0.32, 0.50),
                    (0.68, 0.50),
                    (0.32, 0.72),
                    (0.68, 0.72),
                ],
            };
            for &(px, py) in pips {
                let d = ((lu - px).powi(2) + (lv - py).powi(2)).sqrt();
                if d < 0.085 {
                    rgb = [0.98, 0.98, 0.95];
                } else if d < 0.105 {
                    rgb = [0.12, 0.12, 0.14];
                }
            }

            // Freccia in alto per verificare l'orientamento V
            if (lu - 0.5).abs() < (lv - 0.13).clamp(0.0, 0.08) * 0.9 && lv > 0.13 && lv < 0.20 {
                rgb = [1.0, 1.0, 0.82];
            }

            img.put_pixel(x, y, to_rgba(rgb[0], rgb[1], rgb[2]));
        }
    }

    img
}

//--------------------------------------
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//blk
//--------------------------------------
/// Genera `uv_checker.png` (512x512): scacchiera diagnostica UV divisa in 4 quadranti colorati.
fn generate_uv_checker(size: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(size, size);
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;

            let q_col = match (u >= 0.5, v >= 0.5) {
                (false, false) => [0.90, 0.28, 0.26], // Alto-SX: Rosso
                (true, false) => [0.24, 0.76, 0.42],  // Alto-DX: Verde
                (false, true) => [0.26, 0.52, 0.94],  // Basso-SX: Blu
                (true, true) => [0.94, 0.72, 0.20],   // Basso-DX: Ambra
            };

            let cell_x = (u * 16.0).floor() as i32;
            let cell_y = (v * 16.0).floor() as i32;
            let dark = ((cell_x + cell_y) & 1) == 0;

            let mut rgb = if dark {
                [q_col[0] * 0.52, q_col[1] * 0.52, q_col[2] * 0.52]
            } else {
                lerp3(q_col, [0.97, 0.97, 0.97], 0.58)
            };

            // Croce centrale e bordi bianchi per distinguere i 4 quadranti
            if (u - 0.5).abs() < 0.006 || (v - 0.5).abs() < 0.006 {
                rgb = [1.0, 1.0, 1.0];
            } else if u < 0.01 || u > 0.99 || v < 0.01 || v > 0.99 {
                rgb = [0.10, 0.10, 0.12];
            }

            // Cerchio diagnostico al centro di ogni quadrante per vedere subito gli stiramenti
            let qcx = if u < 0.5 { 0.25 } else { 0.75 };
            let qcy = if v < 0.5 { 0.25 } else { 0.75 };
            let d = ((u - qcx).powi(2) + (v - qcy).powi(2)).sqrt();
            if (d - 0.16).abs() < 0.007 {
                rgb = [0.98, 0.98, 0.98];
            }

            img.put_pixel(x, y, to_rgba(rgb[0], rgb[1], rgb[2]));
        }
    }

    img
}

//--------------------------------------
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//
//blk
//--------------------------------------
/// Genera `organic_pattern.png` (512x512): trama continua perfettamente ripetibile (tileable)
/// utile per testare proiezioni planari, cilindriche, sferiche e triplanari.
fn generate_organic_pattern(size: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(size, size);
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;

            let wave = (u * 3.0 * TAU + (v * 2.0 * TAU).sin() * 1.4).sin() * 0.5 + 0.5;
            let cross_wave = (v * 4.0 * TAU + (u * 2.0 * TAU).cos() * 1.2).sin() * 0.5 + 0.5;
            let rings = ((u * 4.0 * TAU).cos() * (v * 4.0 * TAU).cos()) * 0.5 + 0.5;

            let mut rgb = lerp3([0.16, 0.34, 0.42], [0.88, 0.56, 0.24], wave * 0.65 + cross_wave * 0.35);
            if rings > 0.78 {
                rgb = lerp3(rgb, [0.96, 0.92, 0.78], ((rings - 0.78) / 0.22).clamp(0.0, 1.0));
            }
            img.put_pixel(x, y, to_rgba(rgb[0], rgb[1], rgb[2]));
        }
    }

    img
}
