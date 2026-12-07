use std::path::PathBuf;
use std::time::Duration;

use glam::Vec3;
use serde::{Deserialize, Serialize};

pub const APP_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
pub const TARGET_FPS: u32 = 60;
pub const FRAME_DURATION: Duration = Duration::from_nanos(1_000_000_000 / TARGET_FPS as u64);
pub const MSAA_SAMPLE_COUNT: u32 = 4;
pub const ROLLING_WINDOW: usize = 30;
pub const MIN_ZOOM_DIST: f32 = 1.4;
pub const MAX_ZOOM_DIST: f32 = 22.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeshKind {
    Amanita,
    Character,
    Cube,
    Sphere,
    Cylinder,
}

impl MeshKind {
    pub const ALL: [MeshKind; 5] = [
        MeshKind::Amanita,
        MeshKind::Character,
        MeshKind::Cube,
        MeshKind::Sphere,
        MeshKind::Cylinder,
    ];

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
    pub fn label(self) -> &'static str {
        match self {
            MeshKind::Amanita => "Fungo Amanita (Atlas 4 parti)",
            MeshKind::Character => "Personaggio Drone (stile RUST-JOYSTICK)",
            MeshKind::Cube => "Cubo 6 facce (Atlas a croce)",
            MeshKind::Sphere => "Sfera / Cupola",
            MeshKind::Cylinder => "Cilindro / Torretta",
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
    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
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
    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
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
    pub fn recommended_texture(self) -> TexturePreset {
        match self {
            MeshKind::Amanita => TexturePreset::AmanitaAtlas,
            MeshKind::Character => TexturePreset::CharacterAtlas,
            MeshKind::Cube => TexturePreset::CubeAtlas,
            MeshKind::Sphere | MeshKind::Cylinder => TexturePreset::UvChecker,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MappingMode {
    UvAtlas,
    PlanarTop,
    PlanarFront,
    Cylindrical,
    Spherical,
    Triplanar,
    PaletteSwatch,
    VertexParts,
}

impl MappingMode {
    pub const ALL: [MappingMode; 8] = [
        MappingMode::UvAtlas,
        MappingMode::PlanarTop,
        MappingMode::PlanarFront,
        MappingMode::Cylindrical,
        MappingMode::Spherical,
        MappingMode::Triplanar,
        MappingMode::PaletteSwatch,
        MappingMode::VertexParts,
    ];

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
    pub fn as_u32(self) -> u32 {
        match self {
            MappingMode::UvAtlas => 0,
            MappingMode::PlanarTop => 1,
            MappingMode::PlanarFront => 2,
            MappingMode::Cylindrical => 3,
            MappingMode::Spherical => 4,
            MappingMode::Triplanar => 5,
            MappingMode::PaletteSwatch => 6,
            MappingMode::VertexParts => 7,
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
    pub fn label(self) -> &'static str {
        match self {
            MappingMode::UvAtlas => "1. UV Atlas (1 PNG -> piu parti)",
            MappingMode::PlanarTop => "2. Proiezione Planare (Dall'alto XZ)",
            MappingMode::PlanarFront => "3. Proiezione Planare (Frontale XY)",
            MappingMode::Cylindrical => "4. Proiezione Cilindrica (Avvolgimento)",
            MappingMode::Spherical => "5. Proiezione Sferica (Polare)",
            MappingMode::Triplanar => "6. Triplanare (3 assi senza cuciture)",
            MappingMode::PaletteSwatch => "7. Palette Low-Poly (Tasselli colore)",
            MappingMode::VertexParts => "8. Solo Parti/Vertici (Senza immagine)",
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
    pub fn description(self) -> &'static str {
        match self {
            MappingMode::UvAtlas => {
                "Ogni triangolo ha coordinate (u, v) che puntano alla propria regione del PNG unico (cappella, lamelle, gambo, anello)."
            }
            MappingMode::PlanarTop => {
                "Proietta l'immagine dall'alto lungo XZ: utile per terreni o cappelle, ma stira i lati verticali."
            }
            MappingMode::PlanarFront => {
                "Proietta l'immagine frontalmente lungo XY come un proiettore: ideale per decal o vista frontale."
            }
            MappingMode::Cylindrical => {
                "Avvolge il PNG attorno all'asse verticale Y come l'etichetta di una bottiglia."
            }
            MappingMode::Spherical => {
                "Mappa l'immagine su coordinate sferiche (latitudine/longitudine): ideale per pianeti e cupole."
            }
            MappingMode::Triplanar => {
                "Campiona l'immagine sui 3 piani XY, YZ, XZ e li fonde in base alla normale: zero stiramenti e zero cuciture."
            }
            MappingMode::PaletteSwatch => {
                "Tecnica low-poly: ogni parte del modello campiona un piccolo tassello/sfumatura dentro la stessa immagine."
            }
            MappingMode::VertexParts => {
                "Ignora il PNG e mostra il colore base assegnato a ciascuna parte logica della mesh."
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
    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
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
    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShadingMode {
    LitSmooth,
    Toon,
    Unlit,
    UvDebug,
    NormalDebug,
}

impl ShadingMode {
    pub const ALL: [ShadingMode; 5] = [
        ShadingMode::LitSmooth,
        ShadingMode::Toon,
        ShadingMode::Unlit,
        ShadingMode::UvDebug,
        ShadingMode::NormalDebug,
    ];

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
    pub fn as_u32(self) -> u32 {
        match self {
            ShadingMode::LitSmooth => 0,
            ShadingMode::Toon => 1,
            ShadingMode::Unlit => 2,
            ShadingMode::UvDebug => 3,
            ShadingMode::NormalDebug => 4,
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
    pub fn label(self) -> &'static str {
        match self {
            ShadingMode::LitSmooth => "Luce 3D + Speculare",
            ShadingMode::Toon => "Toon / Cel-Shading (Stilizzato)",
            ShadingMode::Unlit => "Unlit (Colore PNG puro)",
            ShadingMode::UvDebug => "Debug UV (Rosso=U, Verde=V)",
            ShadingMode::NormalDebug => "Debug Normali (XYZ)",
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
    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&s| s == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterMode {
    Linear,
    Nearest,
}

impl FilterMode {
    pub fn label(self) -> &'static str {
        match self {
            FilterMode::Linear => "Lineare (Morbido)",
            FilterMode::Nearest => "Nearest (Pixel-Art / Nitido)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WrapMode {
    Repeat,
    Clamp,
    Mirror,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TexturePreset {
    AmanitaAtlas,
    CharacterAtlas,
    CubeAtlas,
    UvChecker,
    OrganicPattern,
    CustomFile,
}

impl TexturePreset {
    pub const BUILTIN: [TexturePreset; 5] = [
        TexturePreset::AmanitaAtlas,
        TexturePreset::CharacterAtlas,
        TexturePreset::CubeAtlas,
        TexturePreset::UvChecker,
        TexturePreset::OrganicPattern,
    ];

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
    pub fn label(self) -> &'static str {
        match self {
            TexturePreset::AmanitaAtlas => "amanita_atlas.png (Fungo 4 parti)",
            TexturePreset::CharacterAtlas => "character_atlas.png (Personaggio)",
            TexturePreset::CubeAtlas => "cube_atlas.png (Cubo 6 facce)",
            TexturePreset::UvChecker => "uv_checker.png (Scacchiera UV)",
            TexturePreset::OrganicPattern => "organic_pattern.png (Trama continua)",
            TexturePreset::CustomFile => "File PNG personalizzato",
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
    pub fn filename(self) -> Option<&'static str> {
        match self {
            TexturePreset::AmanitaAtlas => Some("amanita_atlas.png"),
            TexturePreset::CharacterAtlas => Some("character_atlas.png"),
            TexturePreset::CubeAtlas => Some("cube_atlas.png"),
            TexturePreset::UvChecker => Some("uv_checker.png"),
            TexturePreset::OrganicPattern => Some("organic_pattern.png"),
            TexturePreset::CustomFile => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct WindowRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone)]
pub struct CameraState {
    pub target: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            target: Vec3::new(0.0, 1.05, 0.0),
            yaw: 0.55,
            pitch: 0.34,
            distance: 5.2,
        }
    }
}

impl CameraState {
    pub fn clamp(&mut self) {
        self.pitch = self.pitch.clamp(-1.35, 1.35);
        self.distance = self.distance.clamp(MIN_ZOOM_DIST, MAX_ZOOM_DIST);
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
    pub fn eye_position(&self) -> Vec3 {
        let cp = self.pitch.cos();
        let sp = self.pitch.sin();
        let sy = self.yaw.sin();
        let cy = self.yaw.cos();
        self.target + Vec3::new(sy * cp, sp, cy * cp) * self.distance
    }
}

#[derive(Debug, Default)]
pub struct InputState {
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub sprint: bool,
    pub mouse_left_down: bool,
    pub mouse_right_down: bool,
    pub last_mouse_pos: Option<(f64, f64)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedState {
    pub mesh_kind: MeshKind,
    pub mapping_mode: MappingMode,
    pub shading_mode: ShadingMode,
    pub filter_mode: FilterMode,
    pub wrap_mode: WrapMode,
    pub texture_preset: TexturePreset,
    pub custom_texture_path: String,
    pub mesh_segments: u32,
    pub uv_scale: f32,
    pub uv_offset: [f32; 2],
    pub triplanar_sharpness: f32,
    pub show_wireframe: bool,
    pub show_grid: bool,
    pub show_axes: bool,
    pub show_uv_overlay: bool,
    pub auto_rotate: bool,
    pub auto_rotate_speed: f32,
    pub auto_match_texture: bool,
    pub light_azimuth_deg: f32,
    pub light_elevation_deg: f32,
    pub camera_yaw: f32,
    pub camera_pitch: f32,
    pub camera_distance: f32,
    pub camera_target: [f32; 3],
    pub view_window_rect: Option<WindowRect>,
    pub hud_window_rect: Option<WindowRect>,
}

impl Default for SavedState {
    fn default() -> Self {
        let cam = CameraState::default();
        Self {
            mesh_kind: MeshKind::Amanita,
            mapping_mode: MappingMode::UvAtlas,
            shading_mode: ShadingMode::LitSmooth,
            filter_mode: FilterMode::Linear,
            wrap_mode: WrapMode::Repeat,
            texture_preset: TexturePreset::AmanitaAtlas,
            custom_texture_path: String::new(),
            mesh_segments: 16,
            uv_scale: 1.0,
            uv_offset: [0.0, 0.0],
            triplanar_sharpness: 4.0,
            show_wireframe: false,
            show_grid: true,
            show_axes: true,
            show_uv_overlay: true,
            auto_rotate: true,
            auto_rotate_speed: 0.45,
            auto_match_texture: true,
            light_azimuth_deg: -35.0,
            light_elevation_deg: 52.0,
            camera_yaw: cam.yaw,
            camera_pitch: cam.pitch,
            camera_distance: cam.distance,
            camera_target: cam.target.to_array(),
            view_window_rect: None,
            hud_window_rect: None,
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
pub fn assets_dir() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let candidate = cwd.join("assets");
    if candidate.exists() {
        return candidate;
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let near_exe = dir.join("assets");
            if near_exe.exists() {
                return near_exe;
            }
        }
    }
    std::env::var("HOME")
        .map(|h| PathBuf::from(h).join("Downloads").join("rust_texture_assets"))
        .unwrap_or(candidate)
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
pub fn state_json_path() -> PathBuf {
    std::env::var("HOME")
        .map(|h| PathBuf::from(h).join("Downloads"))
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("rust_texture_state.json")
}
