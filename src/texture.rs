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
pub fn generate_preset_image(preset: TexturePreset) -> RgbaImage {
    match preset {
        TexturePreset::LaserTubeAtlas => generate_laser_tube_atlas(512),
        TexturePreset::GasPipeAtlas => generate_gas_pipe_atlas(512),
        TexturePreset::Beam2mAtlas => generate_beam_2m_atlas(512),
        TexturePreset::TurretBaseAtlas => generate_turret_base_atlas(512),
        TexturePreset::LaserCannonAtlas => generate_laser_cannon_atlas(512),
        TexturePreset::AlienFighterAtlas => generate_alien_fighter_atlas(512),
        TexturePreset::AlienProbeAtlas => generate_alien_probe_atlas(512),
        TexturePreset::AlienCruiserAtlas => generate_alien_cruiser_atlas(512),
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
/// Genera `turret_base_atlas.png` (512x512) ispirato a `immagini/torretta-e-cannone/torretta.png`:
/// - Alto-SX: Corazza superiore blu-acciaio industriale con pannelli, cavi rosso-rame, usura e LED rosso/ambra
/// - Alto-DX: Colonna verticale e anello girevole in acciaio antracite spazzolato con spie base
/// - Basso-SX: Zoccolo inferiore grigio-celeste ghiaccio con pannelli di ispezione e bulloni
/// - Basso-DX: Griglie di ventilazione, ingranaggi laterali e foderi dei pistoni idraulici
fn generate_turret_base_atlas(size: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(size, size);
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;
            let grain = (value_noise(u * 86.0, v * 86.0) - 0.5) * 0.04;
            let wear = value_noise(u * 24.0, v * 24.0);

            let rgb = if u < 0.5 && v < 0.5 {
                // --- ALTO-SX: CORAZZA BLU-ACCIAIO BASE TORRETTA ---
                let lu = (u / 0.5).clamp(0.0, 1.0);
                let lv = (v / 0.5).clamp(0.0, 1.0);
                let mut col = lerp3([0.22, 0.33, 0.44], [0.31, 0.43, 0.56], 1.0 - lv * 0.55);

                let px = (lu * 4.0).fract();
                let py = (lv * 4.0).fract();
                if px < 0.032 || py < 0.032 {
                    col = [0.09, 0.12, 0.16];
                } else if (px < 0.055 || py < 0.055) && wear > 0.58 {
                    col = lerp3(col, [0.72, 0.80, 0.88], 0.45);
                }

                // Fascio cavi scuri/rossi al centro-alto del pannello
                if lv > 0.16 && lv < 0.30 && px > 0.36 && px < 0.64 {
                    let wire = ((px * 26.0).sin() * 0.5 + 0.5) > 0.45;
                    col = if wire { [0.46, 0.16, 0.14] } else { [0.12, 0.14, 0.18] };
                }

                // Piccoli LED rossi e barra ambra come nella foto
                if (lv - 0.68).abs() < 0.025 && (px - 0.16).abs() < 0.032 {
                    col = [0.98, 0.22, 0.16];
                } else if (lv - 0.78).abs() < 0.028 && px > 0.42 && px < 0.72 {
                    col = [1.00, 0.68, 0.18];
                }

                [col[0] + grain, col[1] + grain, col[2] + grain]
            } else if u >= 0.5 && v < 0.5 {
                // --- ALTO-DX: COLONNA VERTICALE ACCIAIO SCURO SPAZZOLATO ---
                let lu = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                let lv = (v / 0.5).clamp(0.0, 1.0);
                let brush = (value_noise(lu * 78.0, lv * 12.0) - 0.5) * 0.05;
                let mut col = lerp3([0.24, 0.28, 0.34], [0.38, 0.43, 0.49], (lu * 2.0 - 1.0).abs());

                let seam_u = (lu * 4.0).fract();
                if seam_u < 0.03 || (lv - 0.50).abs() < 0.015 || (lv - 0.82).abs() < 0.015 {
                    col = [0.09, 0.11, 0.15];
                }
                // Spie rossa e ambra alla base della colonna
                if lv > 0.86 && lv < 0.92 {
                    if (lu - 0.42).abs() < 0.03 {
                        col = [0.98, 0.20, 0.14];
                    } else if (lu - 0.56).abs() < 0.035 {
                        col = [1.00, 0.74, 0.22];
                    }
                }
                [col[0] + brush, col[1] + brush, col[2] + brush]
            } else if u < 0.5 && v >= 0.5 {
                // --- BASSO-SX: ZOCCOLO INFERIORE GRIGIO-CELESTE CHIARO ---
                let lu = (u / 0.5).clamp(0.0, 1.0);
                let lv = ((v - 0.5) / 0.5).clamp(0.0, 1.0);
                let mut col = lerp3([0.66, 0.75, 0.82], [0.54, 0.63, 0.71], lv * 0.7);

                let px = (lu * 4.0).fract();
                let py = (lv * 2.0).fract();
                if px < 0.03 || py < 0.03 {
                    col = [0.22, 0.28, 0.34];
                }
                // Piccoli sportelli/bulloni sullo zoccolo chiaro
                if px > 0.38 && px < 0.62 && lv > 0.40 && lv < 0.78 {
                    col = lerp3(col, [0.40, 0.48, 0.56], 0.55);
                }
                [col[0] + grain, col[1] + grain, col[2] + grain]
            } else {
                // --- BASSO-DX: GRIGLIE VENTILAZIONE, INGRANAGGI & PISTONI ---
                let lu = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                let lv = ((v - 0.5) / 0.5).clamp(0.0, 1.0);
                // Lamelle griglia / denti ingranaggio
                let slat = (lv * 14.0).fract();
                let col = if lu < 0.08 || lu > 0.92 || lv < 0.08 || lv > 0.92 {
                    [0.34, 0.40, 0.47]
                } else if slat < 0.45 {
                    [0.09, 0.11, 0.14]
                } else {
                    [0.30, 0.35, 0.41]
                };
                [col[0] + grain * 0.7, col[1] + grain * 0.7, col[2] + grain * 0.7]
            };

            img.put_pixel(x, y, to_rgba(rgb[0], rgb[1], rgb[2]));
        }
    }

    img
}

/// Genera `laser_cannon_atlas.png` (512x512) ispirato a `immagini/torretta-e-cannone/cannone.png`:
/// - Alto-SX: Culatta e canna blu-acciaio industriale con pannelli, cavi e spie rosse/ambra
/// - Alto-DX: Tappo retro, slitta dorsale, chiglia chiara grigio-celeste e condotti rame/scuri
/// - Basso-SX: Manicotto terminale volata in acciaio grigio spazzolato con tacca di mira rossa
/// - Basso-DX: Fiamma laser incandescente (bianco-oro al nucleo -> arancio vivo -> rosso fuoco)
fn generate_laser_cannon_atlas(size: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(size, size);
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;
            let grain = (value_noise(u * 88.0, v * 88.0) - 0.5) * 0.04;
            let wear = value_noise(u * 26.0, v * 26.0);

            let rgb = if u < 0.5 && v < 0.5 {
                // --- ALTO-SX: CULATTA & CANNA BLU-ACCIAIO ---
                let lu = (u / 0.5).clamp(0.0, 1.0);
                let lv = (v / 0.5).clamp(0.0, 1.0);
                let mut col = lerp3([0.23, 0.34, 0.46], [0.33, 0.45, 0.58], 1.0 - lv * 0.5);

                let px = (lu * 4.0).fract();
                let py = (lv * 5.0).fract();
                if px < 0.03 || py < 0.03 {
                    col = [0.08, 0.11, 0.16];
                } else if (px < 0.055 || py < 0.055) && wear > 0.56 {
                    col = lerp3(col, [0.74, 0.82, 0.90], 0.45);
                }

                // Piccoli LED rossi e ambra sulla culatta
                if lv > 0.55 && lv < 0.85 {
                    if (px - 0.14).abs() < 0.03 && (py - 0.25).abs() < 0.04 {
                        col = [0.98, 0.22, 0.16];
                    } else if (px - 0.82).abs() < 0.04 && (py - 0.65).abs() < 0.04 {
                        col = [1.00, 0.68, 0.18];
                    }
                }
                [col[0] + grain, col[1] + grain, col[2] + grain]
            } else if u >= 0.5 && v < 0.5 {
                // --- ALTO-DX: SLITTA CHIARA, CHIGLIA & CAVI RAME ---
                let lu = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                let lv = (v / 0.5).clamp(0.0, 1.0);
                let mut col = lerp3([0.66, 0.75, 0.83], [0.50, 0.59, 0.68], lv * 0.65);

                let sx = (lu * 4.0).fract();
                let sy = (lv * 4.0).fract();
                if sx < 0.03 || sy < 0.03 {
                    col = [0.18, 0.23, 0.29];
                }
                // Fascia centrale scura con cavi rame/acciaio
                if lv > 0.36 && lv < 0.64 && lu > 0.12 && lu < 0.88 {
                    let stripe = (lv * 28.0).sin() * 0.5 + 0.5;
                    if stripe > 0.65 {
                        col = [0.62, 0.32, 0.18]; // cavo rame/arancio
                    } else if stripe > 0.35 {
                        col = [0.42, 0.46, 0.52]; // cavo acciaio
                    } else {
                        col = [0.10, 0.12, 0.16]; // fondo cavo
                    }
                }
                [col[0] + grain, col[1] + grain, col[2] + grain]
            } else if u < 0.5 && v >= 0.5 {
                // --- BASSO-SX: MANICOTTO VOLATA GRIGIO-ACCIAIO ---
                let lu = (u / 0.5).clamp(0.0, 1.0);
                let lv = ((v - 0.5) / 0.5).clamp(0.0, 1.0);
                let brush = (value_noise(lu * 64.0, lv * 14.0) - 0.5) * 0.05;
                let mut col = lerp3([0.36, 0.40, 0.46], [0.52, 0.56, 0.62], 1.0 - lv * 0.6);

                let seam_u = (lu * 4.0).fract();
                if seam_u < 0.03 || (lv - 0.25).abs() < 0.02 || (lv - 0.72).abs() < 0.02 {
                    col = [0.11, 0.13, 0.17];
                }
                // Piccola tacca/spia rosso scuro sopra il manicotto
                if lv > 0.30 && lv < 0.46 && (lu - 0.50).abs() < 0.06 {
                    col = [0.76, 0.22, 0.16];
                }
                [col[0] + brush, col[1] + brush, col[2] + brush]
            } else {
                // --- BASSO-DX: FIAMMA LASER INCANDESCENTE (BIANCO -> GIALLO -> ARANCIO -> ROSSO) ---
                let lu = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                let lv = ((v - 0.5) / 0.5).clamp(0.0, 1.0);
                let flicker = (value_noise(lu * 24.0, lv * 18.0) - 0.5) * 0.14;
                // lv=0 vicino alla bocca (bianco/giallo rovente), lv=1 verso la punta (arancio/rosso fuoco)
                let t = (lv + flicker).clamp(0.0, 1.0);
                let radial = ((lu - 0.5).abs() * 1.4).clamp(0.0, 1.0);
                let heat = (t * 0.78 + radial * 0.28).clamp(0.0, 1.0);
                if heat < 0.28 {
                    lerp3([1.00, 1.00, 0.94], [1.00, 0.88, 0.42], heat / 0.28)
                } else if heat < 0.62 {
                    lerp3([1.00, 0.88, 0.42], [1.00, 0.42, 0.08], (heat - 0.28) / 0.34)
                } else {
                    lerp3([1.00, 0.42, 0.08], [0.85, 0.10, 0.04], (heat - 0.62) / 0.38)
                }
            };

            img.put_pixel(x, y, to_rgba(rgb[0], rgb[1], rgb[2]));
        }
    }

    img
}

/// Genera `alien_fighter_atlas.png` (512x512) ispirato a `immagini/caccia/caccia-alieno.jpg`:
/// - Alto-SX: Corazza verde oliva militare con linee di pannello, usura leggera e spie ambra
/// - Alto-DX: Piastra frontale scura del muso con cluster di sensori rosso/ambra luminosi
/// - Basso-SX: Ali e pod motore verde oliva con nervature strutturali e luci di estremita rosse
/// - Basso-DX: Metallo gunmetal scuro per cannoni, prese frontali e ugelli puliti (senza fiamme)
fn generate_alien_fighter_atlas(size: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(size, size);
    let s = size as f32;

    // Sensori luminosi del muso: (u_loc, v_loc, raggio, colore_nucleo, colore_alone)
    let sensors: [(f32, f32, f32, [f32; 3], [f32; 3]); 6] = [
        (0.50, 0.24, 0.085, [1.00, 0.42, 0.30], [0.95, 0.12, 0.08]), // rosso alto centrale
        (0.50, 0.56, 0.075, [1.00, 0.85, 0.42], [0.96, 0.48, 0.08]), // ambra centrale
        (0.24, 0.46, 0.070, [1.00, 0.38, 0.26], [0.92, 0.10, 0.08]), // rosso guancia SX
        (0.76, 0.46, 0.070, [1.00, 0.38, 0.26], [0.92, 0.10, 0.08]), // rosso guancia DX
        (0.32, 0.72, 0.060, [1.00, 0.80, 0.35], [0.92, 0.42, 0.06]), // ambra basso SX
        (0.68, 0.72, 0.060, [1.00, 0.80, 0.35], [0.92, 0.42, 0.06]), // ambra basso DX
    ];

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;
            let grain = (value_noise(u * 85.0, v * 85.0) - 0.5) * 0.045;
            let wear = value_noise(u * 26.0, v * 26.0);

            let rgb = if u < 0.5 && v < 0.5 {
                // --- ALTO-SX: SCAFO CORAZZATO VERDE OLIVA ---
                let lu = (u / 0.5).clamp(0.0, 1.0);
                let lv = (v / 0.5).clamp(0.0, 1.0);
                let mut col = lerp3([0.23, 0.30, 0.21], [0.34, 0.42, 0.30], 1.0 - lv * 0.7);

                // Pannelli corazzati e giunzioni scure
                let sx = (lu * 4.0).fract();
                let sy = (lv * 4.0).fract();
                if sx < 0.028 || sy < 0.028 {
                    col = [0.10, 0.13, 0.10];
                } else if (sx < 0.055 || sy < 0.055) && wear > 0.62 {
                    // Leggera scrostamento metallico chiaro vicino agli spigoli dei pannelli
                    col = lerp3(col, [0.58, 0.63, 0.56], 0.55);
                }

                // Piccole spie ambra rettangolari sui fianchi dello scafo
                if (lv - 0.35).abs() < 0.022 && ((lu - 0.25).abs() < 0.028 || (lu - 0.75).abs() < 0.028) {
                    col = [0.98, 0.58, 0.12];
                }

                [col[0] + grain, col[1] + grain, col[2] + grain]
            } else if u >= 0.5 && v < 0.5 {
                // --- ALTO-DX: PIASTRA FRONTALE MUSO + SENSORI ROSSO/AMBRA ---
                let lu = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                let lv = (v / 0.5).clamp(0.0, 1.0);
                let mut col = [0.10 + grain * 0.5, 0.12 + grain * 0.5, 0.10 + grain * 0.5];

                // Cornice esterna verde scuro corazzato
                if lu < 0.10 || lu > 0.90 || lv < 0.10 || lv > 0.90 {
                    col = [0.22 + grain, 0.28 + grain, 0.20 + grain];
                } else if (lu - 0.5).abs() < 0.014 {
                    col = [0.06, 0.07, 0.06];
                }

                // Punti luce sensori con alone morbido
                for &(sx, sy, sr, core, glow) in &sensors {
                    let d = ((lu - sx).powi(2) + (lv - sy).powi(2)).sqrt();
                    if d < sr * 0.55 {
                        col = core;
                    } else if d < sr * 1.45 {
                        let t = 1.0 - (d - sr * 0.55) / (sr * 0.90);
                        let k = t.clamp(0.0, 1.0).powf(1.6);
                        col = lerp3(col, glow, k);
                    }
                }
                col
            } else if u < 0.5 && v >= 0.5 {
                // --- BASSO-SX: ALI SPIOVENTI & POD MOTORE ---
                let lu = (u / 0.5).clamp(0.0, 1.0);
                let lv = ((v - 0.5) / 0.5).clamp(0.0, 1.0);
                let mut col = lerp3([0.28, 0.36, 0.25], [0.20, 0.26, 0.18], lu);

                // Nervature alari e giunzioni
                let rib_u = (lu * 3.0).fract();
                let rib_v = (lv * 5.0).fract();
                if rib_u < 0.025 || rib_v < 0.025 {
                    col = [0.11, 0.14, 0.11];
                }
                // Banda chiara salvia lungo la corda dell'ala
                if (lv - 0.52).abs() < 0.06 {
                    col = lerp3(col, [0.46, 0.54, 0.42], 0.55);
                }
                // Micro luce di navigazione rossa vicino alla punta alare
                if lu > 0.86 && lu < 0.93 && (lv - 0.25).abs() < 0.035 {
                    col = [0.96, 0.18, 0.12];
                }

                [col[0] + grain, col[1] + grain, col[2] + grain]
            } else {
                // --- BASSO-DX: CANNONI, PRESE & UGELLI METALLICI PULITI ---
                let lu = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                let lv = ((v - 0.5) / 0.5).clamp(0.0, 1.0);
                let brush = (value_noise(lu * 64.0, lv * 12.0) - 0.5) * 0.05;
                let mut col = lerp3([0.16, 0.18, 0.20], [0.30, 0.33, 0.36], 1.0 - lv);

                // Anelli metallici/rigature canna e ugello
                let ring = (lv * 8.0).fract();
                if ring < 0.08 {
                    col = [0.10, 0.12, 0.14];
                } else if lv < 0.18 {
                    // Leggera brunitura termica sull'orlo dell'ugello (senza fiamme)
                    col = lerp3(col, [0.22, 0.20, 0.26], 0.5);
                }
                [col[0] + brush, col[1] + brush, col[2] + brush]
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
/// Genera `parallelepipedo_2m_atlas.png` (512x512): griglia 3x2 a tinta piatta esatta
/// con i 6 colori richiesti per i 4 lati lunghi e le 2 estremita.
fn generate_beam_2m_atlas(size: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(size, size);
    let s = size as f32;

    let tiles: [Rgba<u8>; 6] = [
        Rgba([0x55, 0x00, 0x00, 0xff]), // 0: Sopra (+Y)
        Rgba([0x00, 0x55, 0x00, 0xff]), // 1: Destra (+X)
        Rgba([0x00, 0x00, 0x55, 0xff]), // 2: Sotto (-Y)
        Rgba([0x55, 0x55, 0x00, 0xff]), // 3: Sinistra (-X)
        Rgba([0x40, 0x40, 0x40, 0xff]), // 4: Retro (-Z)
        Rgba([0x60, 0x60, 0x60, 0xff]), // 5: Fronte (+Z)
    ];

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;
            let col = ((u * 3.0).floor() as usize).min(2);
            let row = ((v * 2.0).floor() as usize).min(1);
            img.put_pixel(x, y, tiles[row * 3 + col]);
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
/// Genera `gas_pipe_atlas.png` (512x512) per il tubo del gas ultra-semplice (1 solo cilindro):
/// - Meta sinistra (u < 0.5): acciaio zincato grezzo con sottile saldatura e fascia gialla da tubo del gas
/// - Alto-DX: tappo posteriore pieno in ferro scuro
/// - Basso-DX: bocca anteriore con bordo metallico e foro interno nero (effetto tubo cavo!)
fn generate_gas_pipe_atlas(size: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(size, size);
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;

            let rgb = if u < 0.5 {
                // Meta sinistra: parete del tubo del gas
                let lu = ((u - 0.04) / 0.42).clamp(0.0, 1.0);
                let lv = ((v - 0.04) / 0.92).clamp(0.0, 1.0);
                let grain = (value_noise(lu * 54.0, lv * 18.0) - 0.5) * 0.07;
                let speck = (value_noise(lu * 110.0, lv * 110.0) - 0.5) * 0.03;

                // Acciaio zincato grigio-caldo opaco
                let mut col = [0.54 + grain + speck, 0.56 + grain + speck, 0.58 + grain + speck];

                // Sottile saldatura longitudinale (per vedere subito il bordo UV u=0.5)
                if (lu - 0.5).abs() < 0.012 {
                    col = [0.34, 0.36, 0.38];
                }

                // Classica fascia gialla identificativa da tubo del gas verso la meta
                if lv > 0.44 && lv < 0.56 {
                    col = [0.88 + grain * 0.6, 0.70 + grain * 0.5, 0.14];
                }

                // Leggera filettatura / anelli scuri alle estremita
                if lv < 0.07 || lv > 0.93 {
                    let thread = (((lv * 95.0).sin() * 0.5 + 0.5) - 0.5) * 0.14;
                    col = [0.40 + thread, 0.41 + thread, 0.43 + thread];
                }
                col
            } else if v < 0.5 {
                // Alto-DX: tappo posteriore pieno in ferro scuro
                let lx = (u - 0.75) / 0.20;
                let ly = (v - 0.25) / 0.20;
                let dist = (lx * lx + ly * ly).sqrt();
                let grain = (value_noise(u * 90.0, v * 90.0) - 0.5) * 0.05;
                if dist > 0.85 {
                    [0.44 + grain, 0.46 + grain, 0.48 + grain]
                } else {
                    [0.24 + grain, 0.26 + grain, 0.29 + grain]
                }
            } else {
                // Basso-DX: bocca anteriore (spessore tubo metallico + buco nero al centro)
                let lx = (u - 0.75) / 0.20;
                let ly = (v - 0.75) / 0.20;
                let dist = (lx * lx + ly * ly).sqrt();
                let grain = (value_noise(u * 90.0, v * 90.0) - 0.5) * 0.04;
                if dist < 0.66 {
                    // Foro interno buio del tubo
                    let depth = (dist / 0.66).powi(2) * 0.08;
                    [0.03 + depth, 0.04 + depth, 0.05 + depth]
                } else if dist < 0.74 {
                    // Ombra del bordo interno
                    [0.20, 0.22, 0.25]
                } else {
                    // Spessore metallico del bordo del tubo
                    [0.56 + grain, 0.58 + grain, 0.61 + grain]
                }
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
/// Genera `laser_tube_atlas.png` (512x512) per il minimalissimo 'tubo spara laser':
/// - Meta sinistra (u < 0.5): Canna metallica spazzolata, culatta scura, feritoie di raffreddamento e banda ambra
/// - Alto-DX (u >= 0.5, v < 0.5): Anelli emettitori con fascia luminosa ciano/elettrico
/// - Basso-DX (u >= 0.5, v >= 0.5): Lente laser radiale concentrica (nucleo bianco-ciano -> ciano -> blu ottico)
fn generate_laser_tube_atlas(size: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(size, size);
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;

            let rgb = if u < 0.5 {
                // --- META SINISTRA: CANNA METALLICA ---
                let lu = ((u - 0.04) / 0.42).clamp(0.0, 1.0);
                let lv = ((v - 0.04) / 0.92).clamp(0.0, 1.0);

                // Grana metallica spazzolata lungo la canna
                let brush = (value_noise(lu * 72.0, lv * 10.0) - 0.5) * 0.06;
                let fine = (value_noise(lu * 120.0, lv * 120.0) - 0.5) * 0.025;

                // Base titanio-ardesia: culatta posteriore (lv > 0.72) piu scura
                let mut col = if lv > 0.72 {
                    lerp3([0.16, 0.20, 0.27], [0.24, 0.30, 0.39], 1.0 - (lv - 0.72) / 0.28)
                } else {
                    lerp3([0.30, 0.37, 0.46], [0.42, 0.50, 0.60], 1.0 - lv / 0.72)
                };

                // Linee di giunzione pannelli longitudinali e anulari
                let seam_u = (lu * 4.0).fract();
                if seam_u < 0.022 || (lv - 0.72).abs() < 0.008 || (lv - 0.22).abs() < 0.008 {
                    col = [0.09, 0.12, 0.17];
                }

                // Banda industriale ambra/arancio vicino alla bocca (lv in 0.11..0.17)
                if lv > 0.11 && lv < 0.17 {
                    let stripe = ((lu * 16.0 + lv * 20.0).floor() as i32) % 2 == 0;
                    col = if stripe {
                        [0.95, 0.68, 0.14]
                    } else {
                        [0.14, 0.16, 0.20]
                    };
                }

                // Feritoie di raffreddamento lungo la parte centrale della canna
                if lv > 0.36 && lv < 0.62 {
                    let slot_u = (lu * 8.0).fract();
                    let slot_v = ((lv - 0.36) * 20.0).fract();
                    if slot_u > 0.28 && slot_u < 0.72 && slot_v > 0.35 && slot_v < 0.68 {
                        col = [0.08, 0.13, 0.19];
                    }
                }

                [col[0] + brush + fine, col[1] + brush + fine, col[2] + brush + fine]
            } else if v < 0.5 {
                // --- QUADRANTE ALTO-DX: ANELLI EMETTITORI DI ENERGIA ---
                let lu = ((u - 0.54) / 0.42).clamp(0.0, 1.0);
                let lv = ((v - 0.04) / 0.42).clamp(0.0, 1.0);

                if lv < 0.22 || lv > 0.78 {
                    // Ghiera metallica scura di contenimento
                    let m = (value_noise(lu * 64.0, lv * 20.0) - 0.5) * 0.04;
                    [0.13 + m, 0.17 + m, 0.23 + m]
                } else {
                    // Nucleo energetico ciano con celle segmentate
                    let dist_center = ((lv - 0.50).abs() / 0.28).clamp(0.0, 1.0);
                    let cell = (lu * 12.0).fract();
                    let rib = if cell < 0.10 { 0.45 } else { 1.0 };
                    let core = lerp3([0.72, 1.00, 1.00], [0.06, 0.78, 0.96], dist_center);
                    [core[0] * rib, core[1] * rib, core[2] * rib]
                }
            } else {
                // --- QUADRANTE BASSO-DX: LENTE LASER RADIALE ---
                let lx = (u - 0.75) / 0.21;
                let ly = (v - 0.75) / 0.21;
                let dist = (lx * lx + ly * ly).sqrt();
                let ang = ly.atan2(lx);

                if dist < 0.26 {
                    // Nucleo incandescente bianco-ciano
                    lerp3([1.0, 1.0, 1.0], [0.68, 0.98, 1.0], dist / 0.26)
                } else if dist < 0.62 {
                    // Corona plasma ciano intenso
                    let t = (dist - 0.26) / 0.36;
                    let pulse = 0.92 + 0.08 * (ang * 8.0).cos();
                    let c = lerp3([0.48, 0.96, 1.0], [0.05, 0.62, 0.95], t);
                    [c[0] * pulse, c[1] * pulse, c[2] * pulse]
                } else if dist < 0.90 {
                    // Ottica blu profondo con sottile anello collimatore
                    let t = (dist - 0.62) / 0.28;
                    let mut c = lerp3([0.05, 0.35, 0.68], [0.05, 0.14, 0.28], t);
                    if (dist - 0.76).abs() < 0.03 {
                        c = [0.35, 0.92, 1.0];
                    }
                    c
                } else {
                    // Ghiera esterna ottica scura
                    [0.10, 0.13, 0.18]
                }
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
/// Genera `alien_probe_atlas.png` (512x512) ispirato a `immagini/sonda/sonda-aliena.jpg`:
/// - Alto-SX: Corazza grigio-argento satinato / antracite stealth con pannelli e spie ambra
/// - Alto-DX: Piastra muso nero-antracite con cluster di sensori rosso/ambra luminosi
/// - Basso-SX: Alette stabilizzatrici corte in titanio scuro con luce rossa in punta
/// - Basso-DX: Cannoncini, tamburi anteriori e 3 ugelli metallici puliti (senza fiamme)
fn generate_alien_probe_atlas(size: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(size, size);
    let s = size as f32;

    let sensors: [(f32, f32, f32, [f32; 3], [f32; 3]); 6] = [
        (0.50, 0.24, 0.085, [1.00, 0.42, 0.30], [0.95, 0.12, 0.08]), // rosso alto centrale
        (0.50, 0.56, 0.075, [1.00, 0.85, 0.42], [0.96, 0.48, 0.08]), // ambra centrale
        (0.24, 0.46, 0.070, [1.00, 0.38, 0.26], [0.92, 0.10, 0.08]), // rosso guancia SX
        (0.76, 0.46, 0.070, [1.00, 0.38, 0.26], [0.92, 0.10, 0.08]), // rosso guancia DX
        (0.32, 0.72, 0.060, [1.00, 0.80, 0.35], [0.92, 0.42, 0.06]), // ambra basso SX
        (0.68, 0.72, 0.060, [1.00, 0.80, 0.35], [0.92, 0.42, 0.06]), // ambra basso DX
    ];

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;
            let grain = (value_noise(u * 90.0, v * 90.0) - 0.5) * 0.035;

            let rgb = if u < 0.5 && v < 0.5 {
                // --- ALTO-SX: SCAFO GRIGIO-ARGENTO STEALTH ---
                let lu = (u / 0.5).clamp(0.0, 1.0);
                let lv = (v / 0.5).clamp(0.0, 1.0);
                // Sfumatura antracite sul dorso -> argento satinato chiaro sui fianchi
                let mut col = lerp3([0.24, 0.28, 0.33], [0.54, 0.58, 0.64], lv * 0.75);

                let sx = (lu * 4.0).fract();
                let sy = (lv * 4.0).fract();
                if sx < 0.026 || sy < 0.026 {
                    col = [0.09, 0.11, 0.14];
                } else if sx < 0.045 || sy < 0.045 {
                    // Sottile riflesso metallico lungo lo spigolo del pannello
                    col = lerp3(col, [0.76, 0.80, 0.86], 0.35);
                }

                // Piccole spie laterali ambra
                if (lv - 0.36).abs() < 0.022 && ((lu - 0.25).abs() < 0.028 || (lu - 0.75).abs() < 0.028) {
                    col = [0.98, 0.56, 0.10];
                }

                [col[0] + grain, col[1] + grain, col[2] + grain]
            } else if u >= 0.5 && v < 0.5 {
                // --- ALTO-DX: PIASTRA MUSO NERO-ANTRACITE + SENSORI ---
                let lu = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                let lv = (v / 0.5).clamp(0.0, 1.0);
                let mut col = [0.08 + grain * 0.4, 0.09 + grain * 0.4, 0.11 + grain * 0.4];

                if lu < 0.10 || lu > 0.90 || lv < 0.10 || lv > 0.90 {
                    col = [0.24 + grain, 0.27 + grain, 0.32 + grain];
                } else if (lu - 0.5).abs() < 0.014 {
                    col = [0.05, 0.06, 0.07];
                }

                for &(sx, sy, sr, core, glow) in &sensors {
                    let d = ((lu - sx).powi(2) + (lv - sy).powi(2)).sqrt();
                    if d < sr * 0.55 {
                        col = core;
                    } else if d < sr * 1.45 {
                        let t = 1.0 - (d - sr * 0.55) / (sr * 0.90);
                        let k = t.clamp(0.0, 1.0).powf(1.6);
                        col = lerp3(col, glow, k);
                    }
                }
                col
            } else if u < 0.5 && v >= 0.5 {
                // --- BASSO-SX: ALETTE CORTE IN TITANIO SCURO ---
                let lu = (u / 0.5).clamp(0.0, 1.0);
                let lv = ((v - 0.5) / 0.5).clamp(0.0, 1.0);
                let mut col = lerp3([0.36, 0.40, 0.46], [0.20, 0.23, 0.28], lu);

                let rib_u = (lu * 3.0).fract();
                let rib_v = (lv * 4.0).fract();
                if rib_u < 0.025 || rib_v < 0.025 {
                    col = [0.10, 0.12, 0.15];
                }
                // Sottile banda argento sul bordo d'attacco
                if lv < 0.14 {
                    col = lerp3(col, [0.64, 0.69, 0.75], 0.5);
                }
                // Lucina rossa sulla punta dell'aletta corta
                if lu > 0.85 && lu < 0.94 && (lv - 0.48).abs() < 0.045 {
                    col = [0.98, 0.18, 0.12];
                }

                [col[0] + grain, col[1] + grain, col[2] + grain]
            } else {
                // --- BASSO-DX: CANNONCINI, TAMBURI & 3 UGELLI METALLICI PULITI ---
                let lu = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                let lv = ((v - 0.5) / 0.5).clamp(0.0, 1.0);
                let brush = (value_noise(lu * 64.0, lv * 14.0) - 0.5) * 0.045;
                let mut col = lerp3([0.18, 0.21, 0.25], [0.40, 0.44, 0.49], 1.0 - lv);

                let ring = (lv * 8.0).fract();
                if ring < 0.09 {
                    col = [0.09, 0.11, 0.14];
                } else if lv < 0.18 {
                    // Leggera brunitura termica metallica sull'ugello (senza fiamme)
                    col = lerp3(col, [0.24, 0.22, 0.28], 0.45);
                }
                [col[0] + brush, col[1] + brush, col[2] + brush]
            };

            img.put_pixel(x, y, to_rgba(rgb[0], rgb[1], rgb[2]));
        }
    }

    img
}

/// Genera `alien_cruiser_atlas.png` (512x512) ispirato a `immagini/corazzato/corazzato-alieno.jpg`:
/// - Alto-SX: Corazza navale blu-acciaio/ardesia con grandi piastre, giunzioni, usura e micro-spie
/// - Alto-DX: Trincee laterali scure con file di finestrelle/luci calde ambra e spie rosse
/// - Basso-SX: Torrette e batterie laterali blindate grigio-blu con rigature canne
/// - Basso-DX: Batteria 6 ugelli posteriori in acciaio brunito pulito (senza fiamme)
fn generate_alien_cruiser_atlas(size: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(size, size);
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;
            let grain = (value_noise(u * 92.0, v * 92.0) - 0.5) * 0.038;
            let wear = value_noise(u * 28.0, v * 28.0);

            let rgb = if u < 0.5 && v < 0.5 {
                // --- ALTO-SX: SCAFO CORAZZATO BLU-ACCIAIO NAVALE ---
                let lu = (u / 0.5).clamp(0.0, 1.0);
                let lv = (v / 0.5).clamp(0.0, 1.0);

                // Sfumatura blu-ardesia scuro sul dorso/fianchi -> acciaio piu chiaro verso la pancia
                let mut col = lerp3([0.16, 0.23, 0.32], [0.36, 0.46, 0.58], ((lu - 0.5).abs() * 1.4).clamp(0.0, 1.0));

                // Griglia di grandi piastre corazzate
                let px = (lu * 6.0).fract();
                let py = (lv * 8.0).fract();
                let cell_id = ((lu * 6.0).floor() as i32) * 13 + ((lv * 8.0).floor() as i32) * 7;
                let plate_tint = (((cell_id & 3) as f32) - 1.5) * 0.025;
                col = [col[0] + plate_tint, col[1] + plate_tint, col[2] + plate_tint * 1.2];

                if px < 0.032 || py < 0.032 {
                    col = [0.07, 0.10, 0.14];
                } else if (px < 0.06 || py < 0.06) && wear > 0.58 {
                    // Usura/graffi metallici sugli spigoli delle piastre
                    col = lerp3(col, [0.68, 0.76, 0.84], 0.42);
                }

                // Micro-spie ambra e rosse sparse sulle piastre (stile astronave capitale)
                if py > 0.44 && py < 0.54 {
                    if (cell_id % 5 == 0) && (px > 0.22 && px < 0.30 || px > 0.36 && px < 0.44) {
                        col = [1.00, 0.68, 0.16];
                    } else if (cell_id % 7 == 0) && px > 0.68 && px < 0.76 {
                        col = [0.96, 0.20, 0.14];
                    }
                }

                [col[0] + grain, col[1] + grain, col[2] + grain]
            } else if u >= 0.5 && v < 0.5 {
                // --- ALTO-DX: TRINCEE LATERALI SCURE & LUCI AMBRA/ROSSE ---
                let lu = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                let lv = (v / 0.5).clamp(0.0, 1.0);
                let mut col = [0.06 + grain * 0.4, 0.09 + grain * 0.4, 0.13 + grain * 0.4];

                // Cornici metalliche superiore e inferiore della trincea
                if lv < 0.14 || lv > 0.86 {
                    col = [0.22 + grain, 0.29 + grain, 0.38 + grain];
                } else {
                    // Nervature verticali interne della trincea
                    let rib = (lu * 12.0).fract();
                    if rib < 0.10 {
                        col = [0.14, 0.19, 0.26];
                    }
                    // Doppia fila di micro-luci ambra/arancio + qualche spia rossa
                    let win_u = (lu * 24.0).fract();
                    let win_idx = (lu * 24.0).floor() as i32;
                    let on_row_top = (lv - 0.36).abs() < 0.055;
                    let on_row_bot = (lv - 0.64).abs() < 0.055;
                    if (on_row_top || on_row_bot) && win_u > 0.25 && win_u < 0.72 {
                        let hash = hash2d(win_idx, if on_row_top { 1 } else { 2 });
                        if hash > 0.42 {
                            col = [1.00, 0.72, 0.22];
                        } else if hash < 0.16 {
                            col = [0.98, 0.22, 0.14];
                        }
                    }
                }
                col
            } else if u < 0.5 && v >= 0.5 {
                // --- BASSO-SX: TORRETTE & BATTERIE LATERALI BLINDATE ---
                let lu = (u / 0.5).clamp(0.0, 1.0);
                let lv = ((v - 0.5) / 0.5).clamp(0.0, 1.0);
                let mut col = lerp3([0.24, 0.31, 0.40], [0.38, 0.46, 0.56], 1.0 - lv * 0.6);

                let seam_u = (lu * 4.0).fract();
                let seam_v = (lv * 6.0).fract();
                if seam_u < 0.035 || seam_v < 0.04 {
                    col = [0.10, 0.13, 0.18];
                }
                // Piccola striscia di identificazione chiara sulla torretta
                if (lv - 0.24).abs() < 0.035 {
                    col = [0.58, 0.66, 0.75];
                }
                [col[0] + grain, col[1] + grain, col[2] + grain]
            } else {
                // --- BASSO-DX: 6 UGELLI POSTERIORI IN ACCIAIO BRUNITO (SENZA FIAMME) ---
                let lu = ((u - 0.5) / 0.5).clamp(0.0, 1.0);
                let lv = ((v - 0.5) / 0.5).clamp(0.0, 1.0);
                let brush = (value_noise(lu * 70.0, lv * 12.0) - 0.5) * 0.045;
                let mut col = lerp3([0.14, 0.17, 0.21], [0.36, 0.41, 0.47], 1.0 - lv);

                let ring = (lv * 10.0).fract();
                if ring < 0.10 {
                    col = [0.08, 0.10, 0.13];
                } else if lv < 0.20 {
                    // Leggera brunitura blu-violacea da metallo scaldato (ma spento/senza fiamme)
                    col = lerp3(col, [0.22, 0.26, 0.36], 0.55);
                }
                [col[0] + brush, col[1] + brush, col[2] + brush]
            };

            img.put_pixel(x, y, to_rgba(rgb[0], rgb[1], rgb[2]));
        }
    }

    img
}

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
