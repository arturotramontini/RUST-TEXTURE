use std::path::PathBuf;

use egui::{Color32, Pos2, Rect, Sense, Stroke, Vec2};

use crate::mesh::MeshData;
use crate::object3d::{sanitize_object_name, CreatedObjectEntry};
use crate::state::{
    FilterMode, LaserTubeParams, MappingMode, MeshKind, ShadingMode, TexturePreset, WrapMode,
    APP_VERSION,
};

#[derive(Default)]
pub struct UiActions {
    pub mesh_changed: bool,
    pub texture_changed: bool,
    pub sampler_changed: bool,
    pub pick_png_clicked: bool,
    pub reload_png_clicked: bool,
    pub open_assets_clicked: bool,
    pub regen_pngs_clicked: bool,
    pub reset_view_clicked: bool,
    pub reset_uv_clicked: bool,
    pub save_state_clicked: bool,
    pub reset_all_clicked: bool,
    pub open_create_dialog_clicked: bool,
    pub confirm_create_object_clicked: bool,
    pub cancel_create_dialog_clicked: bool,
    pub open_objects_dir_clicked: bool,
    pub refresh_objects_clicked: bool,
    pub load_object_dir: Option<PathBuf>,
    pub reveal_object_dir: Option<PathBuf>,
    pub exit_loaded_object_clicked: bool,
    pub exit_action: Option<bool>,
    pub cancel_exit: bool,
}

pub struct UiStateMut<'a> {
    pub fps: f64,
    pub pad_connected: bool,
    pub mesh: &'a MeshData,
    pub preview_tex: Option<&'a egui::TextureHandle>,
    pub texture_status: &'a str,
    pub save_status: &'a str,
    pub object_status: &'a str,
    pub objects_root_label: &'a str,
    pub created_objects: &'a [CreatedObjectEntry],
    pub loaded_object_name: Option<&'a str>,
    pub mesh_kind: &'a mut MeshKind,
    pub mesh_segments: &'a mut u32,
    pub laser_tube: &'a mut LaserTubeParams,
    pub mapping_mode: &'a mut MappingMode,
    pub shading_mode: &'a mut ShadingMode,
    pub filter_mode: &'a mut FilterMode,
    pub wrap_mode: &'a mut WrapMode,
    pub texture_preset: &'a mut TexturePreset,
    pub custom_texture_path: &'a mut String,
    pub uv_scale: &'a mut f32,
    pub uv_offset: &'a mut [f32; 2],
    pub triplanar_sharpness: &'a mut f32,
    pub show_wireframe: &'a mut bool,
    pub show_grid: &'a mut bool,
    pub show_axes: &'a mut bool,
    pub show_uv_overlay: &'a mut bool,
    pub auto_rotate: &'a mut bool,
    pub auto_rotate_speed: &'a mut f32,
    pub auto_match_texture: &'a mut bool,
    pub light_azimuth_deg: &'a mut f32,
    pub light_elevation_deg: &'a mut f32,
    pub show_create_dialog: bool,
    pub create_object_name: &'a mut String,
    pub create_open_in_finder: &'a mut bool,
    pub show_exit_confirm: bool,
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
pub fn draw_hud_ui(ctx: &egui::Context, state: &mut UiStateMut<'_>) -> UiActions {
    let mut actions = UiActions::default();

    egui::CentralPanel::default().show(ctx, |ui| {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // --- INTESTAZIONE ---
                ui.horizontal(|ui| {
                    ui.heading(format!("RUST-TEXTURE {APP_VERSION}"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{:.0} FPS", state.fps))
                                .monospace()
                                .color(Color32::from_rgb(130, 230, 170)),
                        );
                    });
                });

                ui.horizontal(|ui| {
                    let (pad_text, pad_col) = if state.pad_connected {
                        ("DualSense connesso", Color32::from_rgb(95, 225, 145))
                    } else {
                        ("Mouse + Tastiera (DualSense off)", Color32::from_rgb(165, 175, 190))
                    };
                    ui.label(egui::RichText::new(pad_text).small().color(pad_col));
                    ui.separator();
                    ui.label(
                        egui::RichText::new(format!(
                            "{} tri / {} vert",
                            state.mesh.triangle_count(),
                            state.mesh.vertices.len()
                        ))
                        .small()
                        .monospace(),
                    );
                });

                ui.separator();

                // --- 0. CREAZIONE & CARTELLE OGGETTI 3D ---
                ui.horizontal(|ui| {
                    let create_btn = egui::Button::new(
                        egui::RichText::new("+ Crea Oggetto 3D")
                            .strong()
                            .color(Color32::from_rgb(240, 252, 255)),
                    )
                    .fill(Color32::from_rgb(24, 118, 152));
                    if ui.add(create_btn).clicked() {
                        actions.open_create_dialog_clicked = true;
                    }
                    if ui.button("Apri objects/").clicked() {
                        actions.open_objects_dir_clicked = true;
                    }
                    if ui.button("Aggiorna").clicked() {
                        actions.refresh_objects_clicked = true;
                    }
                });

                if !state.object_status.is_empty() {
                    let col = if state.object_status.starts_with("Errore") {
                        Color32::from_rgb(245, 115, 115)
                    } else {
                        Color32::from_rgb(125, 228, 175)
                    };
                    ui.label(egui::RichText::new(state.object_status).small().color(col));
                }

                if let Some(loaded_name) = state.loaded_object_name {
                    egui::Frame::group(ui.style())
                        .fill(Color32::from_rgba_unmultiplied(24, 62, 82, 180))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("Cartella attiva: {loaded_name}/"))
                                        .small()
                                        .strong()
                                        .color(Color32::from_rgb(125, 235, 255)),
                                );
                                if ui.small_button("Torna al generatore").clicked() {
                                    actions.exit_loaded_object_clicked = true;
                                }
                            });
                        });
                }

                egui::CollapsingHeader::new(
                    egui::RichText::new(format!(
                        "Oggetti 3D salvati ({})",
                        state.created_objects.len()
                    ))
                    .strong(),
                )
                .default_open(true)
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(state.objects_root_label)
                            .small()
                            .monospace()
                            .color(Color32::from_rgb(155, 175, 195)),
                    );
                    if state.created_objects.is_empty() {
                        ui.label(
                            egui::RichText::new("Nessuna cartella oggetto presente.")
                                .small()
                                .italics(),
                        );
                    } else {
                        for obj in state.created_objects {
                            ui.horizontal(|ui| {
                                let is_active = state.loaded_object_name == Some(obj.name.as_str());
                                let title = if obj.name == "tubo_spara_laser" {
                                    format!("{} (default)", obj.name)
                                } else {
                                    obj.name.clone()
                                };
                                let label_col = if is_active {
                                    Color32::from_rgb(120, 240, 255)
                                } else {
                                    Color32::from_rgb(225, 232, 240)
                                };
                                ui.label(egui::RichText::new(title).small().strong().color(label_col));
                                if obj.triangle_count > 0 {
                                    let tex_tag = if obj.has_texture { "PNG" } else { "no-PNG" };
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{}t/{}v · {tex_tag}",
                                            obj.triangle_count, obj.vertex_count
                                        ))
                                        .small()
                                        .monospace()
                                        .color(Color32::from_rgb(150, 170, 185)),
                                    );
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("Finder").clicked() {
                                        actions.reveal_object_dir = Some(obj.dir.clone());
                                    }
                                    if ui.small_button("Carica").clicked() {
                                        actions.load_object_dir = Some(obj.dir.clone());
                                    }
                                });
                            });
                        }
                    }
                });

                ui.add_space(4.0);

                // --- 1. MODELLO 3D ---
                egui::CollapsingHeader::new(
                    egui::RichText::new("1. Solido 3D (Mesh)").strong(),
                )
                .default_open(true)
                .show(ui, |ui| {
                    let prev_mesh = *state.mesh_kind;
                    ui.horizontal(|ui| {
                        if ui.button("<").clicked() {
                            *state.mesh_kind = state.mesh_kind.prev();
                        }
                        egui::ComboBox::from_id_salt("mesh_kind_combo")
                            .width(250.0)
                            .selected_text(state.mesh_kind.label())
                            .show_ui(ui, |ui| {
                                for kind in MeshKind::ALL {
                                    ui.selectable_value(state.mesh_kind, kind, kind.label());
                                }
                            });
                        if ui.button(">").clicked() {
                            *state.mesh_kind = state.mesh_kind.next();
                        }
                    });

                    if *state.mesh_kind != prev_mesh {
                        actions.mesh_changed = true;
                        if *state.auto_match_texture {
                            *state.texture_preset = state.mesh_kind.recommended_texture();
                            actions.texture_changed = true;
                        }
                    }

                    let prev_segs = *state.mesh_segments;
                    ui.add(
                        egui::Slider::new(state.mesh_segments, 6..=40)
                            .text("Dettaglio (lati)"),
                    );
                    if *state.mesh_segments != prev_segs {
                        actions.mesh_changed = true;
                    }

                    if matches!(*state.mesh_kind, MeshKind::LaserTube | MeshKind::GasPipe) {
                        let prev_params = *state.laser_tube;
                        ui.add(
                            egui::Slider::new(&mut state.laser_tube.length, 0.60..=3.50)
                                .text("Lunghezza tubo"),
                        );
                        ui.add(
                            egui::Slider::new(&mut state.laser_tube.radius, 0.08..=0.45)
                                .text("Raggio tubo"),
                        );
                        if *state.laser_tube != prev_params {
                            actions.mesh_changed = true;
                        }
                    }

                    ui.checkbox(
                        state.auto_match_texture,
                        "Abbina automaticamente il PNG al modello",
                    );
                });

                ui.add_space(4.0);

                // --- 2. METODO DI COLORAZIONE / MAPPATURA ---
                egui::CollapsingHeader::new(
                    egui::RichText::new("2. Modo di Colorazione con Immagine").strong(),
                )
                .default_open(true)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("<").clicked() {
                            *state.mapping_mode = state.mapping_mode.prev();
                        }
                        egui::ComboBox::from_id_salt("mapping_mode_combo")
                            .width(250.0)
                            .selected_text(state.mapping_mode.label())
                            .show_ui(ui, |ui| {
                                for mode in MappingMode::ALL {
                                    ui.selectable_value(state.mapping_mode, mode, mode.label());
                                }
                            });
                        if ui.button(">").clicked() {
                            *state.mapping_mode = state.mapping_mode.next();
                        }
                    });

                    ui.add_space(3.0);
                    egui::Frame::group(ui.style())
                        .fill(Color32::from_rgba_unmultiplied(30, 42, 56, 170))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(state.mapping_mode.description())
                                    .small()
                                    .color(Color32::from_rgb(205, 222, 238)),
                            );
                        });

                    ui.add_space(4.0);
                    ui.add(egui::Slider::new(state.uv_scale, 0.25..=4.0).text("Scala UV / Tiling"));
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut state.uv_offset[0])
                                .speed(0.01)
                                .range(-2.0..=2.0)
                                .prefix("Offset U: "),
                        );
                        ui.add(
                            egui::DragValue::new(&mut state.uv_offset[1])
                                .speed(0.01)
                                .range(-2.0..=2.0)
                                .prefix("Offset V: "),
                        );
                        if ui.button("Reset UV").clicked() {
                            actions.reset_uv_clicked = true;
                        }
                    });

                    if *state.mapping_mode == MappingMode::Triplanar {
                        ui.add(
                            egui::Slider::new(state.triplanar_sharpness, 1.0..=12.0)
                                .text("Nitidezza fusione Triplanare"),
                        );
                    }
                });

                ui.add_space(4.0);

                // --- 3. IMMAGINE PNG & ANTEPRIMA UV ---
                egui::CollapsingHeader::new(
                    egui::RichText::new("3. Immagine PNG & Mappa UV").strong(),
                )
                .default_open(true)
                .show(ui, |ui| {
                    let prev_preset = *state.texture_preset;
                    egui::ComboBox::from_id_salt("texture_preset_combo")
                        .width(310.0)
                        .selected_text(state.texture_preset.label())
                        .show_ui(ui, |ui| {
                            for preset in TexturePreset::BUILTIN {
                                ui.selectable_value(state.texture_preset, preset, preset.label());
                            }
                            ui.selectable_value(
                                state.texture_preset,
                                TexturePreset::CustomFile,
                                TexturePreset::CustomFile.label(),
                            );
                        });
                    if *state.texture_preset != prev_preset {
                        actions.texture_changed = true;
                    }

                    if *state.texture_preset == TexturePreset::CustomFile {
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(state.custom_texture_path)
                                    .hint_text("/percorso/immagine.png")
                                    .desired_width(220.0),
                            );
                            if ui.button("Carica").clicked() {
                                actions.texture_changed = true;
                            }
                        });
                    }

                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Scegli PNG...").clicked() {
                            actions.pick_png_clicked = true;
                        }
                        if ui.button("Ricarica da disco").clicked() {
                            actions.reload_png_clicked = true;
                        }
                        if ui.button("Apri assets/").clicked() {
                            actions.open_assets_clicked = true;
                        }
                        if ui.button("Rigenera PNG").clicked() {
                            actions.regen_pngs_clicked = true;
                        }
                    });

                    ui.label(
                        egui::RichText::new(state.texture_status)
                            .small()
                            .color(Color32::from_rgb(170, 195, 215)),
                    );

                    ui.checkbox(
                        state.show_uv_overlay,
                        "Disegna triangoli UV sopra l'immagine PNG",
                    );

                    // Anteprima quadrata della texture PNG con overlay dei triangoli UV
                    if let Some(tex) = state.preview_tex {
                        draw_png_uv_preview(ui, tex, state.mesh, *state.show_uv_overlay);
                    }

                    // Legenda parti dell'atlas
                    if !state.mesh.parts.is_empty() {
                        ui.add_space(2.0);
                        ui.horizontal_wrapped(|ui| {
                            for part in &state.mesh.parts {
                                let c = Color32::from_rgb(
                                    part.ui_color[0],
                                    part.ui_color[1],
                                    part.ui_color[2],
                                );
                                ui.label(egui::RichText::new("■").color(c));
                                ui.label(egui::RichText::new(&part.name).small());
                            }
                        });
                    }
                });

                ui.add_space(4.0);

                // --- 4. ILLUMINAZIONE, SAMPLER & SCENA ---
                egui::CollapsingHeader::new(
                    egui::RichText::new("4. Illuminazione, Filtro & Scena").strong(),
                )
                .default_open(true)
                .show(ui, |ui| {
                    egui::ComboBox::from_id_salt("shading_mode_combo")
                        .width(260.0)
                        .selected_text(state.shading_mode.label())
                        .show_ui(ui, |ui| {
                            for mode in ShadingMode::ALL {
                                ui.selectable_value(state.shading_mode, mode, mode.label());
                            }
                        });

                    let prev_filter = *state.filter_mode;
                    let prev_wrap = *state.wrap_mode;
                    ui.horizontal(|ui| {
                        ui.label("Filtro:");
                        ui.selectable_value(
                            state.filter_mode,
                            FilterMode::Linear,
                            FilterMode::Linear.label(),
                        );
                        ui.selectable_value(
                            state.filter_mode,
                            FilterMode::Nearest,
                            FilterMode::Nearest.label(),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Bordi:");
                        ui.selectable_value(state.wrap_mode, WrapMode::Repeat, "Repeat");
                        ui.selectable_value(state.wrap_mode, WrapMode::Clamp, "Clamp");
                        ui.selectable_value(state.wrap_mode, WrapMode::Mirror, "Mirror");
                    });
                    if *state.filter_mode != prev_filter || *state.wrap_mode != prev_wrap {
                        actions.sampler_changed = true;
                    }

                    ui.horizontal(|ui| {
                        ui.checkbox(state.show_wireframe, "Wireframe 3D (T)");
                        ui.checkbox(state.show_grid, "Griglia");
                        ui.checkbox(state.show_axes, "Assi XYZ");
                    });

                    ui.horizontal(|ui| {
                        ui.checkbox(state.auto_rotate, "Ruota modello (Space)");
                        if *state.auto_rotate {
                            ui.add(
                                egui::Slider::new(state.auto_rotate_speed, -2.0..=2.0)
                                    .show_value(false),
                            );
                        }
                    });

                    ui.add(
                        egui::Slider::new(state.light_azimuth_deg, -180.0..=180.0)
                            .text("Luce Azimut"),
                    );
                    ui.add(
                        egui::Slider::new(state.light_elevation_deg, 5.0..=88.0)
                            .text("Luce Altezza"),
                    );
                });

                ui.add_space(4.0);

                // --- 5. AZIONI & COMANDI ---
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Reset Vista (R)").clicked() {
                        actions.reset_view_clicked = true;
                    }
                    if ui.button("Salva stato").clicked() {
                        actions.save_state_clicked = true;
                    }
                    if ui.button("Default").clicked() {
                        actions.reset_all_clicked = true;
                    }
                });
                if !state.save_status.is_empty() {
                    let status_col = if state.save_status.starts_with("Errore") {
                        Color32::from_rgb(245, 115, 115)
                    } else {
                        Color32::from_rgb(155, 200, 165)
                    };
                    ui.label(
                        egui::RichText::new(state.save_status)
                            .small()
                            .color(status_col),
                    );
                }

                ui.add_space(4.0);
                egui::CollapsingHeader::new("Comandi 3D (Mouse / Tastiera / DualSense)")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(
                                "Mouse (finestra 3D):\n\
                                 • Trascina SX: Orbita attorno al solido\n\
                                 • Trascina DX: Sposta punto di mira (Pan)\n\
                                 • Rotella / Trackpad: Zoom\n\n\
                                 Tastiera:\n\
                                 • WASD / Frecce: Muovi camera\n\
                                 • Q / E: Abbassa / Alza mira\n\
                                 • Tab: Cambia modo colorazione\n\
                                 • M: Cambia solido 3D\n\
                                 • T: Wireframe triangoli\n\
                                 • Space: Pausa/Riprendi rotazione\n\
                                 • R: Reset vista\n\
                                 • Esc: Conferma uscita (S salva, N esci, Esc annulla)\n\n\
                                 PS5 DualSense:\n\
                                 • Stick DX: Orbita 3D | Stick SX: Muovi camera\n\
                                 • L2 / R2: Zoom | L1 / R1: Ruota modello\n\
                                 • D-Pad SX/DX: Modo colorazione\n\
                                 • D-Pad SU/GIU: Modello 3D\n\
                                 • Triangolo: Wireframe | Quadrato: Luce\n\
                                 • Cerchio: Auto-rotazione | Croce: Reset",
                            )
                            .small(),
                        );
                    });
            });
    });

    if state.show_create_dialog {
        egui::Window::new("Crea Oggetto 3D")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .default_width(340.0)
            .max_width(360.0)
            .show(ctx, |ui| {
                ui.label("Crea una cartella autonoma con i file essenziali per usare questo oggetto 3D texturizzato da altri programmi (es. RUST-JOYSTICK, Blender, Godot).");
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.label("Nome cartella:");
                    ui.add(
                        egui::TextEdit::singleline(state.create_object_name)
                            .hint_text("tubo_spara_laser")
                            .desired_width(200.0),
                    );
                });
                let slug = sanitize_object_name(state.create_object_name);
                ui.label(
                    egui::RichText::new(format!("Destinazione: {}/{slug}/", state.objects_root_label))
                        .small()
                        .monospace()
                        .color(Color32::from_rgb(135, 215, 240)),
                );

                ui.add_space(6.0);
                let prev_mesh = *state.mesh_kind;
                ui.horizontal(|ui| {
                    ui.label("Modello 3D:");
                    egui::ComboBox::from_id_salt("create_dialog_mesh_combo")
                        .width(220.0)
                        .selected_text(state.mesh_kind.label())
                        .show_ui(ui, |ui| {
                            for kind in MeshKind::ALL {
                                ui.selectable_value(state.mesh_kind, kind, kind.label());
                            }
                        });
                });
                if *state.mesh_kind != prev_mesh {
                    actions.mesh_changed = true;
                    // Aggiorna il nome suggerito se era ancora quello di default del modello precedente
                    if sanitize_object_name(state.create_object_name) == prev_mesh.default_folder_name()
                        || state.create_object_name.trim().is_empty()
                    {
                        *state.create_object_name = state.mesh_kind.default_folder_name().to_string();
                    }
                    if *state.auto_match_texture {
                        *state.texture_preset = state.mesh_kind.recommended_texture();
                        actions.texture_changed = true;
                    }
                }

                let prev_segs = *state.mesh_segments;
                ui.add(
                    egui::Slider::new(state.mesh_segments, 6..=40)
                        .text("Dettaglio (lati)"),
                );
                if *state.mesh_segments != prev_segs {
                    actions.mesh_changed = true;
                }

                if matches!(*state.mesh_kind, MeshKind::LaserTube | MeshKind::GasPipe) {
                    let prev_params = *state.laser_tube;
                    ui.add(
                        egui::Slider::new(&mut state.laser_tube.length, 0.60..=3.50)
                            .text("Lunghezza tubo"),
                    );
                    ui.add(
                        egui::Slider::new(&mut state.laser_tube.radius, 0.08..=0.45)
                            .text("Raggio tubo"),
                    );
                    if *state.laser_tube != prev_params {
                        actions.mesh_changed = true;
                    }
                }

                ui.add_space(4.0);
                egui::Frame::group(ui.style())
                    .fill(Color32::from_rgba_unmultiplied(26, 38, 50, 180))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(
                                "File creati nella cartella:\n\
                                 • mesh.obj (geometria 3D, normali, UV, parti)\n\
                                 • material.mtl (materiale collegato al PNG)\n\
                                 • texture.png (texture attiva esportata)\n\
                                 • object.json (metadati, bounds, pivot/muzzle)",
                            )
                            .small()
                            .color(Color32::from_rgb(200, 220, 236)),
                        );
                    });

                ui.add_space(4.0);
                ui.checkbox(
                    state.create_open_in_finder,
                    "Apri cartella nel Finder dopo la creazione",
                );

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let confirm_btn = egui::Button::new(
                        egui::RichText::new("Crea cartella oggetto")
                            .strong()
                            .color(Color32::from_rgb(240, 252, 255)),
                    )
                    .fill(Color32::from_rgb(24, 126, 102));
                    if ui.add(confirm_btn).clicked() {
                        actions.confirm_create_object_clicked = true;
                    }
                    if ui.button("Annulla [Esc]").clicked() {
                        actions.cancel_create_dialog_clicked = true;
                    }
                });
            });
    }

    if state.show_exit_confirm {
        egui::Window::new("Conferma uscita")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label("Vuoi salvare lo stato prima di uscire?");
                ui.small("~/Downloads/rust_texture_state.json");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Sì [S] (Salva ed esci)").clicked() {
                        actions.exit_action = Some(true);
                    }
                    if ui.button("No [N] (Esci senza salvare)").clicked() {
                        actions.exit_action = Some(false);
                    }
                    if ui.button("Cancella [Esc]").clicked() {
                        actions.cancel_exit = true;
                    }
                });
            });
    }

    actions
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
fn draw_png_uv_preview(
    ui: &mut egui::Ui,
    tex: &egui::TextureHandle,
    mesh: &MeshData,
    show_uv_overlay: bool,
) {
    let side = ui.available_width().clamp(180.0, 310.0);
    let (rect, _resp) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    let painter = ui.painter_at(rect);

    painter.image(
        tex.id(),
        rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );

    // Cornice sottile
    painter.rect_stroke(
        rect,
        2.0,
        Stroke::new(1.0_f32, Color32::from_gray(110)),
        egui::StrokeKind::Inside,
    );

    if show_uv_overlay {
        let to_pos = |uv: [f32; 2]| -> Pos2 {
            Pos2::new(
                rect.left() + uv[0].clamp(0.0, 1.0) * rect.width(),
                rect.top() + uv[1].clamp(0.0, 1.0) * rect.height(),
            )
        };

        for tri in mesh.indices.chunks_exact(3) {
            let v0 = mesh.vertices[tri[0] as usize];
            let v1 = mesh.vertices[tri[1] as usize];
            let v2 = mesh.vertices[tri[2] as usize];

            let col = mesh
                .parts
                .iter()
                .find(|p| p.id == v0.part_id)
                .map(|p| Color32::from_rgba_unmultiplied(p.ui_color[0], p.ui_color[1], p.ui_color[2], 195))
                .unwrap_or(Color32::from_rgba_unmultiplied(255, 255, 255, 180));

            let p0 = to_pos(v0.uv);
            let p1 = to_pos(v1.uv);
            let p2 = to_pos(v2.uv);
            let stroke = Stroke::new(0.85_f32, col);
            painter.line_segment([p0, p1], stroke);
            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p2, p0], stroke);
        }
    }
}
