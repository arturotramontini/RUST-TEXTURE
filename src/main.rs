mod gpu;
mod mesh;
mod object3d;
mod state;
mod texture;
mod ui;

use std::collections::VecDeque;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Instant;

use dualsense_mac::{DualSenseReader, DualSenseState};
use glam::{Mat4, Vec3};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::gpu::{GpuState, SceneUniform};
use crate::mesh::{build_mesh, MeshData};
use crate::object3d::{
    ensure_default_laser_tube_object, export_object_package, list_created_objects,
    load_object_from_folder, CreatedObjectEntry, ExportObjectRequest,
};
use crate::state::{
    assets_dir, objects_dir, state_json_path, CameraState, FilterMode, InputState, LaserTubeParams,
    MappingMode, MeshKind, SavedState, ShadingMode, TexturePreset, WindowRect, WrapMode,
    APP_VERSION, FRAME_DURATION, MAX_ZOOM_DIST, MIN_ZOOM_DIST, ROLLING_WINDOW, TARGET_FPS,
};
use crate::texture::{ensure_builtin_pngs, load_preset_texture, LoadedTexture};
use crate::ui::{draw_hud_ui, UiActions, UiStateMut};

struct PadPrevButtons {
    cross: bool,
    circle: bool,
    square: bool,
    triangle: bool,
    dpad_left: bool,
    dpad_right: bool,
    dpad_up: bool,
    dpad_down: bool,
}

impl Default for PadPrevButtons {
    fn default() -> Self {
        Self {
            cross: false,
            circle: false,
            square: false,
            triangle: false,
            dpad_left: false,
            dpad_right: false,
            dpad_up: false,
            dpad_down: false,
        }
    }
}

struct App {
    gpu: Option<GpuState>,
    pad: DualSenseReader,
    pad_prev: PadPrevButtons,
    input: InputState,
    camera: CameraState,

    mesh_kind: MeshKind,
    mesh_segments: u32,
    laser_tube: LaserTubeParams,
    mesh: MeshData,
    active_texture: LoadedTexture,

    created_objects: Vec<CreatedObjectEntry>,
    objects_root_label: String,
    loaded_object_name: Option<String>,
    object_status: String,
    show_create_dialog: bool,
    create_object_name: String,
    create_open_in_finder: bool,

    mapping_mode: MappingMode,
    shading_mode: ShadingMode,
    filter_mode: FilterMode,
    wrap_mode: WrapMode,
    texture_preset: TexturePreset,
    custom_texture_path: String,
    uv_scale: f32,
    uv_offset: [f32; 2],
    triplanar_sharpness: f32,

    show_wireframe: bool,
    show_grid: bool,
    show_axes: bool,
    show_uv_overlay: bool,
    auto_rotate: bool,
    auto_rotate_speed: f32,
    auto_match_texture: bool,
    model_yaw: f32,
    light_azimuth_deg: f32,
    light_elevation_deg: f32,

    view_window_rect: Option<WindowRect>,
    hud_window_rect: Option<WindowRect>,
    save_status: String,

    next_frame_deadline: Instant,
    last_frame: Instant,
    frame_times_ms: VecDeque<f64>,
    fps: f64,
    show_exit_confirm: bool,
    should_exit: bool,
}

impl App {
    fn new() -> Self {
        if let Err(err) = ensure_builtin_pngs(false) {
            eprintln!("Avviso generazione PNG: {err}");
        }
        let default_obj_status = match ensure_default_laser_tube_object() {
            Ok(dir) => format!("Oggetto default pronto: {}", dir.display()),
            Err(err) => {
                eprintln!("Avviso creazione oggetto default: {err}");
                format!("Errore oggetto default: {err}")
            }
        };

        let path = state_json_path();
        let (saved, save_status) = if path.exists() {
            match std::fs::read_to_string(&path)
                .ok()
                .and_then(|raw| serde_json::from_str::<SavedState>(&raw).ok())
            {
                Some(s) => (s, format!("Stato caricato: {}", path.display())),
                None => (SavedState::default(), "Stato iniziale di default".to_string()),
            }
        } else {
            (SavedState::default(), "Pronto (PNG generati in assets/)".to_string())
        };

        let mesh = build_mesh(saved.mesh_kind, saved.mesh_segments, saved.laser_tube);
        let active_texture =
            load_preset_texture(saved.texture_preset, &saved.custom_texture_path)
                .or_else(|_| load_preset_texture(TexturePreset::LaserTubeAtlas, ""))
                .expect("Impossibile caricare la texture iniziale");

        let created_objects = list_created_objects();
        let objects_root_label = objects_dir().display().to_string();
        let create_object_name = saved.mesh_kind.default_folder_name().to_string();

        let now = Instant::now();
        let mut camera = CameraState {
            target: Vec3::from(saved.camera_target),
            yaw: saved.camera_yaw,
            pitch: saved.camera_pitch,
            distance: saved.camera_distance,
        };
        camera.clamp();

        Self {
            gpu: None,
            pad: DualSenseReader::spawn(),
            pad_prev: PadPrevButtons::default(),
            input: InputState::default(),
            camera,
            mesh_kind: saved.mesh_kind,
            mesh_segments: saved.mesh_segments,
            laser_tube: saved.laser_tube,
            mesh,
            active_texture,
            created_objects,
            objects_root_label,
            loaded_object_name: None,
            object_status: default_obj_status,
            show_create_dialog: false,
            create_object_name,
            create_open_in_finder: false,
            mapping_mode: saved.mapping_mode,
            shading_mode: saved.shading_mode,
            filter_mode: saved.filter_mode,
            wrap_mode: saved.wrap_mode,
            texture_preset: saved.texture_preset,
            custom_texture_path: saved.custom_texture_path,
            uv_scale: saved.uv_scale,
            uv_offset: saved.uv_offset,
            triplanar_sharpness: saved.triplanar_sharpness,
            show_wireframe: saved.show_wireframe,
            show_grid: saved.show_grid,
            show_axes: saved.show_axes,
            show_uv_overlay: saved.show_uv_overlay,
            auto_rotate: saved.auto_rotate,
            auto_rotate_speed: saved.auto_rotate_speed,
            auto_match_texture: saved.auto_match_texture,
            model_yaw: 0.0,
            light_azimuth_deg: saved.light_azimuth_deg,
            light_elevation_deg: saved.light_elevation_deg,
            view_window_rect: saved.view_window_rect,
            hud_window_rect: saved.hud_window_rect,
            save_status,
            next_frame_deadline: now,
            last_frame: now,
            frame_times_ms: VecDeque::with_capacity(ROLLING_WINDOW),
            fps: TARGET_FPS as f64,
            show_exit_confirm: false,
            should_exit: false,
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
    fn rebuild_mesh(&mut self) {
        self.loaded_object_name = None;
        self.mesh = build_mesh(self.mesh_kind, self.mesh_segments, self.laser_tube);
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.update_mesh(&self.mesh);
        }
    }

    fn refresh_created_objects(&mut self) {
        self.objects_root_label = objects_dir().display().to_string();
        self.created_objects = list_created_objects();
    }

    fn open_create_dialog(&mut self) {
        if self.loaded_object_name.is_some() {
            self.rebuild_mesh();
            self.reload_active_texture();
        }
        if self.create_object_name.trim().is_empty() {
            self.create_object_name = self.mesh_kind.default_folder_name().to_string();
        }
        self.show_create_dialog = true;
    }

    fn create_object_now(&mut self) {
        let req = ExportObjectRequest {
            name: &self.create_object_name,
            mesh_kind: self.mesh_kind,
            segments: self.mesh_segments,
            laser_params: self.laser_tube,
            mapping_mode: self.mapping_mode,
            uv_scale: self.uv_scale,
            uv_offset: self.uv_offset,
            filter_mode: self.filter_mode,
            wrap_mode: self.wrap_mode,
            mesh: &self.mesh,
            texture: &self.active_texture,
        };
        match export_object_package(&req) {
            Ok(dir) => {
                self.object_status = format!("Creato oggetto 3D: {}", dir.display());
                self.show_create_dialog = false;
                self.refresh_created_objects();
                if self.create_open_in_finder {
                    let _ = Command::new("/usr/bin/open").arg(&dir).spawn();
                }
            }
            Err(err) => {
                self.object_status = format!("Errore creazione oggetto: {err}");
            }
        }
    }

    fn open_objects_folder(&mut self) {
        let dir = objects_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = Command::new("/usr/bin/open").arg(&dir).spawn();
        self.object_status = format!("Aperta cartella: {}", dir.display());
    }

    fn reveal_folder(&mut self, dir: &Path) {
        let _ = Command::new("/usr/bin/open").arg(dir).spawn();
        self.object_status = format!("Aperta cartella: {}", dir.display());
    }

    fn load_created_object(&mut self, dir: &Path) {
        match load_object_from_folder(dir) {
            Ok((mesh, tex, manifest)) => {
                let folder_name = dir
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "oggetto".to_string());
                self.mesh = mesh;
                self.active_texture = tex;
                self.loaded_object_name = Some(folder_name.clone());
                if let Some(m) = manifest {
                    self.filter_mode = m.filter_mode;
                    self.wrap_mode = m.wrap_mode;
                    // Gli UV sono gia baked nel mesh.obj esportato: usiamo UvAtlas scala 1.0
                    self.mapping_mode = MappingMode::UvAtlas;
                    self.uv_scale = 1.0;
                    self.uv_offset = [0.0, 0.0];
                }
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.update_mesh(&self.mesh);
                    gpu.update_texture(&self.active_texture, self.filter_mode, self.wrap_mode);
                }
                self.reset_view();
                self.object_status = format!("Caricato da cartella: {folder_name}/");
            }
            Err(err) => {
                self.object_status = format!("Errore caricamento oggetto: {err}");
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
    fn reload_active_texture(&mut self) {
        match load_preset_texture(self.texture_preset, &self.custom_texture_path) {
            Ok(tex) => {
                self.active_texture = tex;
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.update_texture(&self.active_texture, self.filter_mode, self.wrap_mode);
                }
            }
            Err(err) => {
                self.active_texture.status_label = err;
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
    fn pick_custom_png(&mut self) {
        let script = r#"POSIX path of (choose file of type {"public.png", "public.jpeg"} with prompt "Scegli una immagine PNG/JPEG per colorare il solido 3D")"#;
        let output = Command::new("/usr/bin/osascript")
            .arg("-e")
            .arg(script)
            .output();
        match output {
            Ok(out) if out.status.success() => {
                let chosen = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !chosen.is_empty() {
                    self.custom_texture_path = chosen;
                    self.texture_preset = TexturePreset::CustomFile;
                    self.reload_active_texture();
                }
            }
            Ok(_) => {
                // Utente ha annullato la finestra di scelta file
            }
            Err(e) => {
                self.active_texture.status_label = format!("Errore selettore file: {e}");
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
    fn open_assets_folder(&mut self) {
        let dir = assets_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = Command::new("/usr/bin/open").arg(&dir).spawn();
        self.save_status = format!("Aperta cartella: {}", dir.display());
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
    fn capture_window_rects(&mut self) {
        let Some(gpu) = self.gpu.as_ref() else {
            return;
        };
        if let Ok(pos) = gpu.view_window.outer_position() {
            let sf = gpu.view_window.scale_factor();
            let size = gpu.view_window.inner_size().to_logical::<f64>(sf);
            let lpos = pos.to_logical::<f64>(sf);
            self.view_window_rect = Some(WindowRect {
                x: lpos.x,
                y: lpos.y,
                width: size.width,
                height: size.height,
            });
        }
        if let Ok(pos) = gpu.hud_window.outer_position() {
            let sf = gpu.hud_window.scale_factor();
            let size = gpu.hud_window.inner_size().to_logical::<f64>(sf);
            let lpos = pos.to_logical::<f64>(sf);
            self.hud_window_rect = Some(WindowRect {
                x: lpos.x,
                y: lpos.y,
                width: size.width,
                height: size.height,
            });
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
    fn save_state(&mut self) {
        self.capture_window_rects();
        let saved = SavedState {
            mesh_kind: self.mesh_kind,
            mapping_mode: self.mapping_mode,
            shading_mode: self.shading_mode,
            filter_mode: self.filter_mode,
            wrap_mode: self.wrap_mode,
            texture_preset: self.texture_preset,
            custom_texture_path: self.custom_texture_path.clone(),
            mesh_segments: self.mesh_segments,
            laser_tube: self.laser_tube,
            uv_scale: self.uv_scale,
            uv_offset: self.uv_offset,
            triplanar_sharpness: self.triplanar_sharpness,
            show_wireframe: self.show_wireframe,
            show_grid: self.show_grid,
            show_axes: self.show_axes,
            show_uv_overlay: self.show_uv_overlay,
            auto_rotate: self.auto_rotate,
            auto_rotate_speed: self.auto_rotate_speed,
            auto_match_texture: self.auto_match_texture,
            light_azimuth_deg: self.light_azimuth_deg,
            light_elevation_deg: self.light_elevation_deg,
            camera_yaw: self.camera.yaw,
            camera_pitch: self.camera.pitch,
            camera_distance: self.camera.distance,
            camera_target: self.camera.target.to_array(),
            view_window_rect: self.view_window_rect,
            hud_window_rect: self.hud_window_rect,
        };
        let path = state_json_path();
        match serde_json::to_string_pretty(&saved)
            .map_err(|e| e.to_string())
            .and_then(|json| std::fs::write(&path, json).map_err(|e| e.to_string()))
        {
            Ok(()) => self.save_status = format!("Salvato: {}", path.display()),
            Err(e) => self.save_status = format!("Errore salvataggio: {e}"),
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
    fn reset_view(&mut self) {
        let (bmin, bmax) = self.mesh.bounds();
        self.camera = CameraState::frame_bounds(bmin, bmax);
        self.model_yaw = 0.0;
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
    fn reset_all_to_default(&mut self) {
        let def = SavedState::default();
        self.mesh_kind = def.mesh_kind;
        self.mesh_segments = def.mesh_segments;
        self.laser_tube = def.laser_tube;
        self.mapping_mode = def.mapping_mode;
        self.shading_mode = def.shading_mode;
        self.filter_mode = def.filter_mode;
        self.wrap_mode = def.wrap_mode;
        self.texture_preset = def.texture_preset;
        self.uv_scale = def.uv_scale;
        self.uv_offset = def.uv_offset;
        self.triplanar_sharpness = def.triplanar_sharpness;
        self.show_wireframe = def.show_wireframe;
        self.show_grid = def.show_grid;
        self.show_axes = def.show_axes;
        self.show_uv_overlay = def.show_uv_overlay;
        self.auto_rotate = def.auto_rotate;
        self.auto_rotate_speed = def.auto_rotate_speed;
        self.auto_match_texture = def.auto_match_texture;
        self.light_azimuth_deg = def.light_azimuth_deg;
        self.light_elevation_deg = def.light_elevation_deg;
        self.reset_view();
        self.rebuild_mesh();
        self.reload_active_texture();
        self.save_status = "Ripristinate impostazioni di default".to_string();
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
    fn update_controls(&mut self, dt: f32) {
        if self.auto_rotate {
            self.model_yaw += self.auto_rotate_speed * dt;
        }

        // Direzioni orizzontali relative alla camera
        let forward_xz = Vec3::new(-self.camera.yaw.sin(), 0.0, -self.camera.yaw.cos()).normalize_or_zero();
        let right_xz = Vec3::new(self.camera.yaw.cos(), 0.0, -self.camera.yaw.sin()).normalize_or_zero();

        let move_speed = if self.input.sprint { 5.2 } else { 2.4 };
        let mut move_vec = Vec3::ZERO;
        if self.input.forward {
            move_vec += forward_xz;
        }
        if self.input.backward {
            move_vec -= forward_xz;
        }
        if self.input.right {
            move_vec += right_xz;
        }
        if self.input.left {
            move_vec -= right_xz;
        }
        if self.input.up {
            move_vec.y += 1.0;
        }
        if self.input.down {
            move_vec.y -= 1.0;
        }
        if move_vec.length_squared() > 0.0001 {
            self.camera.target += move_vec.normalize() * move_speed * dt;
        }

        // Input controller PS5 DualSense
        if self.pad.is_connected() {
            let st: DualSenseState = self.pad.state();
            let (lx, ly) = st.left_stick(0.08);
            let (rx, ry) = st.right_stick(0.08);

            // Stick destro: orbita 3D attorno al solido
            self.camera.yaw -= rx * 2.2 * dt;
            self.camera.pitch += ry * 1.8 * dt;

            // Stick sinistro: sposta punto di mira nel piano XZ
            if lx.abs() > 0.0 || ly.abs() > 0.0 {
                self.camera.target += (right_xz * lx - forward_xz * ly) * 2.6 * dt;
            }

            // L2 / R2: Zoom fluido
            let zoom_delta = (st.l2_analog - st.r2_analog) * 5.0 * dt;
            self.camera.distance += zoom_delta;

            // L1 / R1: Ruota il modello sul proprio asse
            if st.l1 {
                self.model_yaw -= 1.8 * dt;
            }
            if st.r1 {
                self.model_yaw += 1.8 * dt;
            }

            // Fronti di salita dei pulsanti digitali
            if st.cross && !self.pad_prev.cross {
                self.reset_view();
            }
            if st.circle && !self.pad_prev.circle {
                self.auto_rotate = !self.auto_rotate;
            }
            if st.triangle && !self.pad_prev.triangle {
                self.show_wireframe = !self.show_wireframe;
            }
            if st.square && !self.pad_prev.square {
                self.shading_mode = self.shading_mode.next();
            }
            if st.dpad_right && !self.pad_prev.dpad_right {
                self.mapping_mode = self.mapping_mode.next();
            }
            if st.dpad_left && !self.pad_prev.dpad_left {
                self.mapping_mode = self.mapping_mode.prev();
            }
            if st.dpad_up && !self.pad_prev.dpad_up {
                self.mesh_kind = self.mesh_kind.next();
                self.rebuild_mesh();
                if self.auto_match_texture {
                    self.texture_preset = self.mesh_kind.recommended_texture();
                    self.reload_active_texture();
                }
            }
            if st.dpad_down && !self.pad_prev.dpad_down {
                self.mesh_kind = self.mesh_kind.prev();
                self.rebuild_mesh();
                if self.auto_match_texture {
                    self.texture_preset = self.mesh_kind.recommended_texture();
                    self.reload_active_texture();
                }
            }

            self.pad_prev = PadPrevButtons {
                cross: st.cross,
                circle: st.circle,
                square: st.square,
                triangle: st.triangle,
                dpad_left: st.dpad_left,
                dpad_right: st.dpad_right,
                dpad_up: st.dpad_up,
                dpad_down: st.dpad_down,
            };
        }

        self.camera.clamp();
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
    fn render(&mut self) {
        let now = Instant::now();
        let raw_dt = (now - self.last_frame).as_secs_f32();
        let dt = raw_dt.clamp(0.001, 0.1);
        self.last_frame = now;

        let frame_ms = (raw_dt as f64) * 1000.0;
        if self.frame_times_ms.len() == ROLLING_WINDOW {
            self.frame_times_ms.pop_front();
        }
        self.frame_times_ms.push_back(frame_ms);
        let avg_ms = self.frame_times_ms.iter().sum::<f64>() / self.frame_times_ms.len().max(1) as f64;
        if avg_ms > 0.0 {
            self.fps = 1000.0 / avg_ms;
        }

        self.update_controls(dt);

        let pad_connected = self.pad.is_connected();
        let mut ui_actions = UiActions::default();

        {
            let Some(gpu) = self.gpu.as_mut() else {
                return;
            };

            let view_frame = match gpu.view_surface.get_current_texture() {
                Ok(f) => f,
                Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                    gpu.view_surface.configure(&gpu.device, &gpu.view_config);
                    return;
                }
                Err(_) => return,
            };

            let hud_frame = match gpu.hud_surface.get_current_texture() {
                Ok(f) => Some(f),
                Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                    gpu.hud_surface.configure(&gpu.device, &gpu.hud_config);
                    None
                }
                Err(_) => None,
            };

            // Aggiorna uniform 3D
            let aspect = gpu.view_config.width as f32 / gpu.view_config.height.max(1) as f32;
            let eye = self.camera.eye_position();
            let view = Mat4::look_at_rh(eye, self.camera.target, Vec3::Y);
            let proj = Mat4::perspective_rh(45.0_f32.to_radians(), aspect, 0.1, 120.0);
            let model = Mat4::from_rotation_y(self.model_yaw);

            let az = self.light_azimuth_deg.to_radians();
            let el = self.light_elevation_deg.to_radians();
            let light_dir = Vec3::new(az.sin() * el.cos(), el.sin(), az.cos() * el.cos()).normalize();

            let uniform = SceneUniform {
                view_proj: (proj * view).to_cols_array_2d(),
                model: model.to_cols_array_2d(),
                camera_pos: [eye.x, eye.y, eye.z, 1.0],
                light_dir: [light_dir.x, light_dir.y, light_dir.z, 0.0],
                uv_params: [
                    self.uv_scale,
                    self.uv_offset[0],
                    self.uv_offset[1],
                    self.triplanar_sharpness,
                ],
                mode_params: [
                    self.mapping_mode.as_u32(),
                    self.shading_mode.as_u32(),
                    0,
                    0,
                ],
            };
            gpu.queue
                .write_buffer(&gpu.scene_buffer, 0, bytemuck::cast_slice(&[uniform]));

            // Costruisci interfaccia egui sulla finestra Controlli
            let raw_input = gpu.egui_state.take_egui_input(&gpu.hud_window);
            let preview_handle = gpu.preview_texture_handle.clone();
            let full_output = gpu.egui_ctx.run(raw_input, |ctx| {
                let mut ui_state = UiStateMut {
                    fps: self.fps,
                    pad_connected,
                    mesh: &self.mesh,
                    preview_tex: preview_handle.as_ref(),
                    texture_status: &self.active_texture.status_label,
                    save_status: &self.save_status,
                    object_status: &self.object_status,
                    objects_root_label: &self.objects_root_label,
                    created_objects: &self.created_objects,
                    loaded_object_name: self.loaded_object_name.as_deref(),
                    mesh_kind: &mut self.mesh_kind,
                    mesh_segments: &mut self.mesh_segments,
                    laser_tube: &mut self.laser_tube,
                    mapping_mode: &mut self.mapping_mode,
                    shading_mode: &mut self.shading_mode,
                    filter_mode: &mut self.filter_mode,
                    wrap_mode: &mut self.wrap_mode,
                    texture_preset: &mut self.texture_preset,
                    custom_texture_path: &mut self.custom_texture_path,
                    uv_scale: &mut self.uv_scale,
                    uv_offset: &mut self.uv_offset,
                    triplanar_sharpness: &mut self.triplanar_sharpness,
                    show_wireframe: &mut self.show_wireframe,
                    show_grid: &mut self.show_grid,
                    show_axes: &mut self.show_axes,
                    show_uv_overlay: &mut self.show_uv_overlay,
                    auto_rotate: &mut self.auto_rotate,
                    auto_rotate_speed: &mut self.auto_rotate_speed,
                    auto_match_texture: &mut self.auto_match_texture,
                    light_azimuth_deg: &mut self.light_azimuth_deg,
                    light_elevation_deg: &mut self.light_elevation_deg,
                    show_create_dialog: self.show_create_dialog,
                    create_object_name: &mut self.create_object_name,
                    create_open_in_finder: &mut self.create_open_in_finder,
                    show_exit_confirm: self.show_exit_confirm,
                };
                ui_actions = draw_hud_ui(ctx, &mut ui_state);
            });

            gpu.egui_state
                .handle_platform_output(&gpu.hud_window, full_output.platform_output);
            let paint_jobs = gpu
                .egui_ctx
                .tessellate(full_output.shapes, full_output.pixels_per_point);
            let screen_desc = egui_wgpu::ScreenDescriptor {
                size_in_pixels: [gpu.hud_config.width, gpu.hud_config.height],
                pixels_per_point: full_output.pixels_per_point,
            };

            let mut encoder = gpu
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("main_encoder"),
                });

            for (id, delta) in &full_output.textures_delta.set {
                gpu.egui_renderer
                    .update_texture(&gpu.device, &gpu.queue, *id, delta);
            }
            gpu.egui_renderer.update_buffers(
                &gpu.device,
                &gpu.queue,
                &mut encoder,
                &paint_jobs,
                &screen_desc,
            );

            // Pass 1: Finestra 3D (Metal + MSAA 4x + Depth32Float)
            let view_color = view_frame
                .texture
                .create_view(&wgpu::TextureViewDescriptor::default());
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("scene_3d_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &gpu.msaa_view,
                        resolve_target: Some(&view_color),
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: 0.055,
                                g: 0.075,
                                b: 0.105,
                                a: 1.0,
                            }),
                            store: wgpu::StoreOp::Discard,
                        },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &gpu.depth_view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Discard,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });

                // Griglia pavimento & Assi XYZ
                if self.show_grid {
                    pass.set_pipeline(&gpu.world_line_pipeline);
                    pass.set_bind_group(0, &gpu.scene_bind_group, &[]);
                    pass.set_vertex_buffer(0, gpu.grid_vertex_buffer.slice(..));
                    pass.draw(0..gpu.grid_vertex_count, 0..1);
                }
                if self.show_axes {
                    pass.set_pipeline(&gpu.world_line_pipeline);
                    pass.set_bind_group(0, &gpu.scene_bind_group, &[]);
                    pass.set_vertex_buffer(0, gpu.axes_vertex_buffer.slice(..));
                    pass.draw(0..gpu.axes_vertex_count, 0..1);
                }

                // Solido 3D texturizzato
                pass.set_pipeline(&gpu.mesh_pipeline);
                pass.set_bind_group(0, &gpu.scene_bind_group, &[]);
                pass.set_bind_group(1, &gpu.texture_bind_group, &[]);
                pass.set_vertex_buffer(0, gpu.mesh_vertex_buffer.slice(..));
                pass.set_index_buffer(
                    gpu.mesh_index_buffer.slice(..),
                    wgpu::IndexFormat::Uint32,
                );
                pass.draw_indexed(0..gpu.mesh_index_count, 0, 0..1);

                // Wireframe triangoli opzionale
                if self.show_wireframe && gpu.wire_vertex_count > 0 {
                    pass.set_pipeline(&gpu.model_line_pipeline);
                    pass.set_bind_group(0, &gpu.scene_bind_group, &[]);
                    pass.set_vertex_buffer(0, gpu.wire_vertex_buffer.slice(..));
                    pass.draw(0..gpu.wire_vertex_count, 0..1);
                }
            }

            // Pass 2: Finestra Controlli egui
            if let Some(ref hf) = hud_frame {
                let hud_color = hf
                    .texture
                    .create_view(&wgpu::TextureViewDescriptor::default());
                let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("hud_egui_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &hud_color,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: 0.06,
                                g: 0.07,
                                b: 0.09,
                                a: 1.0,
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                let mut pass = pass.forget_lifetime();
                gpu.egui_renderer
                    .render(&mut pass, &paint_jobs, &screen_desc);
            }

            for id in &full_output.textures_delta.free {
                gpu.egui_renderer.free_texture(id);
            }

            gpu.queue.submit(std::iter::once(encoder.finish()));
            view_frame.present();
            if let Some(hf) = hud_frame {
                hf.present();
            }
        }

        // Gestione azioni richieste dalla UI dopo la presentazione del frame
        if ui_actions.mesh_changed {
            self.rebuild_mesh();
        }
        if ui_actions.texture_changed || ui_actions.reload_png_clicked {
            self.reload_active_texture();
        }
        if ui_actions.sampler_changed {
            if let Some(gpu) = self.gpu.as_mut() {
                gpu.update_sampler(self.filter_mode, self.wrap_mode);
            }
        }
        if ui_actions.pick_png_clicked {
            self.pick_custom_png();
        }
        if ui_actions.open_assets_clicked {
            self.open_assets_folder();
        }
        if ui_actions.regen_pngs_clicked {
            match ensure_builtin_pngs(true) {
                Ok(dir) => {
                    self.save_status = format!("Rigenerati i PNG in {}", dir.display());
                    self.reload_active_texture();
                }
                Err(e) => self.save_status = e,
            }
        }
        if ui_actions.reset_uv_clicked {
            self.uv_scale = 1.0;
            self.uv_offset = [0.0, 0.0];
        }
        if ui_actions.reset_view_clicked {
            self.reset_view();
        }
        if ui_actions.save_state_clicked {
            self.save_state();
        }
        if ui_actions.reset_all_clicked {
            self.reset_all_to_default();
        }
        if ui_actions.open_create_dialog_clicked {
            self.open_create_dialog();
        }
        if ui_actions.confirm_create_object_clicked {
            self.create_object_now();
        }
        if ui_actions.cancel_create_dialog_clicked {
            self.show_create_dialog = false;
        }
        if ui_actions.open_objects_dir_clicked {
            self.open_objects_folder();
        }
        if ui_actions.refresh_objects_clicked {
            self.refresh_created_objects();
        }
        if let Some(dir) = ui_actions.load_object_dir {
            self.load_created_object(&dir);
        }
        if let Some(dir) = ui_actions.reveal_object_dir {
            self.reveal_folder(&dir);
        }
        if ui_actions.exit_loaded_object_clicked {
            self.rebuild_mesh();
            self.reload_active_texture();
            self.reset_view();
            self.object_status = "Tornato al generatore procedurale".to_string();
        }
        if ui_actions.cancel_exit {
            self.show_exit_confirm = false;
        }
        if let Some(save_before_exit) = ui_actions.exit_action {
            if save_before_exit {
                self.save_state();
            }
            self.show_exit_confirm = false;
            self.should_exit = true;
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_none() {
            let hud_rect = self.hud_window_rect.unwrap_or(WindowRect {
                x: 36.0,
                y: 60.0,
                width: 390.0,
                height: 820.0,
            });
            let hud_attrs = Window::default_attributes()
                .with_title(format!("RUST-TEXTURE {APP_VERSION} — Controlli & Mappa UV"))
                .with_inner_size(LogicalSize::new(
                    hud_rect.width.clamp(300.0, 2560.0),
                    hud_rect.height.clamp(360.0, 2560.0),
                ))
                .with_position(LogicalPosition::new(
                    hud_rect.x.clamp(-3840.0, 5120.0),
                    hud_rect.y.clamp(-1440.0, 2560.0),
                ));
            let hud_window = Arc::new(
                event_loop
                    .create_window(hud_attrs)
                    .expect("Impossibile creare la finestra Controlli"),
            );

            let view_rect = self.view_window_rect.unwrap_or(WindowRect {
                x: 440.0,
                y: 60.0,
                width: 960.0,
                height: 820.0,
            });
            let view_attrs = Window::default_attributes()
                .with_title(format!("RUST-TEXTURE {APP_VERSION} — Laboratorio Mesh 3D (Metal)"))
                .with_inner_size(LogicalSize::new(
                    view_rect.width.clamp(360.0, 4096.0),
                    view_rect.height.clamp(300.0, 2560.0),
                ))
                .with_position(LogicalPosition::new(
                    view_rect.x.clamp(-3840.0, 5120.0),
                    view_rect.y.clamp(-1440.0, 2560.0),
                ));
            let view_window = Arc::new(
                event_loop
                    .create_window(view_attrs)
                    .expect("Impossibile creare la finestra 3D"),
            );

            self.gpu = Some(GpuState::new(
                view_window,
                hud_window,
                &self.mesh,
                &self.active_texture,
                self.filter_mode,
                self.wrap_mode,
            ));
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
    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let (is_view, is_hud, egui_wants_kb) = if let Some(gpu) = self.gpu.as_mut() {
            let is_hud = window_id == gpu.hud_window.id();
            let is_view = window_id == gpu.view_window.id();
            if is_hud {
                let _ = gpu.egui_state.on_window_event(&gpu.hud_window, &event);
            }
            (is_view, is_hud, is_hud && gpu.egui_ctx.wants_keyboard_input())
        } else {
            (false, false, false)
        };

        match event {
            WindowEvent::CloseRequested => {
                self.show_exit_confirm = true;
                if let Some(gpu) = self.gpu.as_ref() {
                    gpu.hud_window.set_minimized(false);
                    gpu.hud_window.focus_window();
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(gpu) = self.gpu.as_mut() {
                    if is_view {
                        gpu.resize_view(size.width, size.height);
                    } else if is_hud {
                        gpu.resize_hud(size.width, size.height);
                    }
                }
                self.capture_window_rects();
            }
            WindowEvent::Moved(_) => {
                self.capture_window_rects();
            }
            WindowEvent::ModifiersChanged(mods) => {
                self.input.sprint = mods.state().shift_key();
            }
            WindowEvent::KeyboardInput { event, .. }
                if self.show_exit_confirm || !egui_wants_kb || matches!(event.physical_key, PhysicalKey::Code(KeyCode::Escape)) =>
            {
                let pressed = event.state == ElementState::Pressed;
                if let PhysicalKey::Code(code) = event.physical_key {
                    if self.show_exit_confirm {
                        if pressed && !event.repeat {
                            match code {
                                KeyCode::KeyS => {
                                    self.save_state();
                                    self.show_exit_confirm = false;
                                    self.should_exit = true;
                                }
                                KeyCode::KeyN => {
                                    self.show_exit_confirm = false;
                                    self.should_exit = true;
                                }
                                KeyCode::Escape => {
                                    self.show_exit_confirm = false;
                                }
                                _ => {}
                            }
                        }
                        return;
                    }
                    if self.show_create_dialog && code == KeyCode::Escape && pressed && !event.repeat {
                        self.show_create_dialog = false;
                        return;
                    }
                    if egui_wants_kb {
                        return;
                    }
                    match code {
                        KeyCode::KeyW | KeyCode::ArrowUp => self.input.forward = pressed,
                        KeyCode::KeyS | KeyCode::ArrowDown => self.input.backward = pressed,
                        KeyCode::KeyA | KeyCode::ArrowLeft => self.input.left = pressed,
                        KeyCode::KeyD | KeyCode::ArrowRight => self.input.right = pressed,
                        KeyCode::KeyE => self.input.up = pressed,
                        KeyCode::KeyQ => self.input.down = pressed,
                        KeyCode::ShiftLeft | KeyCode::ShiftRight => self.input.sprint = pressed,
                        KeyCode::Space if pressed && !event.repeat => {
                            self.auto_rotate = !self.auto_rotate;
                        }
                        KeyCode::KeyR if pressed && !event.repeat => {
                            self.reset_view();
                        }
                        KeyCode::KeyT if pressed && !event.repeat => {
                            self.show_wireframe = !self.show_wireframe;
                        }
                        KeyCode::Tab if pressed && !event.repeat => {
                            self.mapping_mode = self.mapping_mode.next();
                        }
                        KeyCode::KeyM if pressed && !event.repeat => {
                            self.mesh_kind = self.mesh_kind.next();
                            self.rebuild_mesh();
                            if self.auto_match_texture {
                                self.texture_preset = self.mesh_kind.recommended_texture();
                                self.reload_active_texture();
                            }
                        }
                        KeyCode::Escape if pressed && !event.repeat => {
                            self.show_exit_confirm = !self.show_exit_confirm;
                            if self.show_exit_confirm {
                                if let Some(gpu) = self.gpu.as_ref() {
                                    gpu.hud_window.set_minimized(false);
                                    gpu.hud_window.focus_window();
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } if is_view => match button {
                MouseButton::Left => {
                    self.input.mouse_left_down = state == ElementState::Pressed;
                    if !self.input.mouse_left_down && !self.input.mouse_right_down {
                        self.input.last_mouse_pos = None;
                    }
                }
                MouseButton::Right => {
                    self.input.mouse_right_down = state == ElementState::Pressed;
                    if !self.input.mouse_left_down && !self.input.mouse_right_down {
                        self.input.last_mouse_pos = None;
                    }
                }
                _ => {}
            },
            WindowEvent::CursorMoved { position, .. } if is_view => {
                if self.input.mouse_left_down || self.input.mouse_right_down {
                    if let Some((lx, ly)) = self.input.last_mouse_pos {
                        let dx = (position.x - lx) as f32;
                        let dy = (position.y - ly) as f32;
                        if self.input.mouse_left_down {
                            self.camera.yaw -= dx * 0.008;
                            self.camera.pitch += dy * 0.008;
                            self.camera.clamp();
                        }
                        if self.input.mouse_right_down {
                            let pan_scale = self.camera.distance * 0.0018;
                            let right = Vec3::new(self.camera.yaw.cos(), 0.0, -self.camera.yaw.sin());
                            self.camera.target -= right * (dx * pan_scale);
                            self.camera.target.y += dy * pan_scale;
                        }
                    }
                    self.input.last_mouse_pos = Some((position.x, position.y));
                }
            }
            WindowEvent::MouseWheel { delta, .. } if is_view => {
                let scroll = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => (p.y / 38.0) as f32,
                };
                let step = (self.camera.distance * 0.14).max(0.10);
                self.camera.distance =
                    (self.camera.distance - scroll * step).clamp(MIN_ZOOM_DIST, MAX_ZOOM_DIST);
            }
            WindowEvent::RedrawRequested if is_view => {
                self.render();
            }
            _ => {}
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
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.should_exit {
            event_loop.exit();
            return;
        }
        let now = Instant::now();
        if now >= self.next_frame_deadline {
            if let Some(gpu) = self.gpu.as_ref() {
                gpu.view_window.request_redraw();
            }
            self.next_frame_deadline += FRAME_DURATION;
            if self.next_frame_deadline < now {
                self.next_frame_deadline = now + FRAME_DURATION;
            }
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame_deadline));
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
fn main() {
    let event_loop = EventLoop::new().expect("Impossibile creare EventLoop");
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App::new();
    event_loop.run_app(&mut app).expect("Errore nel loop app");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_meshes_pngs_and_shader() {
        for kind in MeshKind::ALL {
            let m = build_mesh(kind, 16, LaserTubeParams::default());
            assert!(m.triangle_count() > 0, "Mesh {:?} vuota", kind);
            for &idx in &m.indices {
                assert!((idx as usize) < m.vertices.len(), "Indice fuori range");
            }
        }

        let dir = ensure_builtin_pngs(true).expect("Generazione PNG fallita");
        for preset in TexturePreset::BUILTIN {
            let loaded = load_preset_texture(preset, "").expect("Caricamento PNG fallito");
            assert!(
                loaded.width == 512 || loaded.width == 1024,
                "Dimensione imprevista {} per {:?}",
                loaded.width,
                preset
            );
            assert_eq!(loaded.width, loaded.height);
            assert_eq!(loaded.rgba.len(), (loaded.width * loaded.height * 4) as usize);
            let fname = preset.filename().unwrap();
            assert!(dir.join(fname).exists());
        }

        // Verifica generazione e ricaricamento dell'oggetto default 'tubo_spara_laser'
        let obj_dir = ensure_default_laser_tube_object().expect("Creazione tubo_spara_laser fallita");
        assert!(obj_dir.join("mesh.obj").exists());
        assert!(obj_dir.join("material.mtl").exists());
        assert!(obj_dir.join("texture.png").exists());
        assert!(obj_dir.join("object.json").exists());

        let (loaded_mesh, loaded_tex, manifest) =
            load_object_from_folder(&obj_dir).expect("Ricaricamento tubo_spara_laser fallito");
        assert!(loaded_mesh.triangle_count() > 0);
        assert_eq!(loaded_mesh.parts.len(), 3);
        assert_eq!(loaded_tex.width, 512);
        assert_eq!(loaded_tex.height, 512);
        let manifest = manifest.expect("Manifest object.json mancante");
        assert_eq!(manifest.name, "tubo_spara_laser");
        assert_eq!(manifest.anchors.pivot, [0.0, 0.0, 0.0]);
        assert!(manifest.anchors.muzzle.is_some());
        assert_eq!(manifest.anchors.aim_dir, Some([0.0, 0.0, 1.0]));

        // Validazione completa dello shader WGSL su GPU Metal tramite wgpu
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        if let Some(adapter) = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())) {
            if let Ok((device, _queue)) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default(), None)) {
                let _shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("test_shader"),
                    source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
                });
            }
        }
    }
}
