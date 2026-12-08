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
    LaserTube,
    GasPipe,
    Beam2m,
    TurretBase,
    TurretBaseMH,
    LaserCannon,
    LaserCannonMH,
    LaserCannonRecoil,
    LaserCannonRecoilMH,
    TurretAssembly,
    TurretAssemblyMH,
    AlienFighter,
    AlienFighterMH,
    AlienProbe,
    AlienProbeMH,
    AlienCruiser,
    AlienCruiserMH,
    Galatto,
    Daryl,
    Pachul,
    Amanita,
    Character,
    Cube,
    Sphere,
    Cylinder,
}

impl MeshKind {
    pub const ALL: [MeshKind; 25] = [
        MeshKind::LaserTube,
        MeshKind::GasPipe,
        MeshKind::Beam2m,
        MeshKind::TurretBase,
        MeshKind::TurretBaseMH,
        MeshKind::LaserCannon,
        MeshKind::LaserCannonMH,
        MeshKind::LaserCannonRecoil,
        MeshKind::LaserCannonRecoilMH,
        MeshKind::TurretAssembly,
        MeshKind::TurretAssemblyMH,
        MeshKind::AlienFighter,
        MeshKind::AlienFighterMH,
        MeshKind::AlienProbe,
        MeshKind::AlienProbeMH,
        MeshKind::AlienCruiser,
        MeshKind::AlienCruiserMH,
        MeshKind::Galatto,
        MeshKind::Daryl,
        MeshKind::Pachul,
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
            MeshKind::LaserTube => "Tubo spara laser (default minimal)",
            MeshKind::GasPipe => "Tubo del gas (ultra-semplice 1 cilindro)",
            MeshKind::Beam2m => "Parallelepipedo 2x0.3x0.1 m (6 colori)",
            MeshKind::TurretBase => "Torretta (base + colonna alta)",
            MeshKind::TurretBaseMH => "Torretta MH (dettaglio medio-alto)",
            MeshKind::LaserCannon => "Cannone Laser (sfera snodo, no fiamma)",
            MeshKind::LaserCannonMH => "Cannone Laser MH (sfera snodo, no fiamma)",
            MeshKind::LaserCannonRecoil => "Cannone Laser (sfera snodo + rinculo/fiamma)",
            MeshKind::LaserCannonRecoilMH => "Cannone Laser MH (rinculo + fiamma)",
            MeshKind::TurretAssembly => "Torretta + 2 Cannoni (anteprima combinata)",
            MeshKind::TurretAssemblyMH => "Torretta + 2 Cannoni MH (anteprima combinata)",
            MeshKind::AlienFighter => "Caccia Alieno (stilizzato simmetrico)",
            MeshKind::AlienFighterMH => "Caccia Alieno MH (dettaglio medio-alto)",
            MeshKind::AlienProbe => "Sonda Aliena (stilizzata simmetrica)",
            MeshKind::AlienProbeMH => "Sonda Aliena MH (dettaglio medio-alto)",
            MeshKind::AlienCruiser => "Corazzato Alieno (stilizzato simmetrico)",
            MeshKind::AlienCruiserMH => "Corazzato Alieno MH (dettaglio medio-alto)",
            MeshKind::Galatto => "Galatto (robot navetta interstellare)",
            MeshKind::Daryl => "Daryl (esploratore spaziale)",
            MeshKind::Pachul => "Pachul (creatura aliena)",
            MeshKind::Amanita => "Fungo Amanita (Atlas 4 parti)",
            MeshKind::Character => "Personaggio Drone (stile RUST-JOYSTICK)",
            MeshKind::Cube => "Cubo 6 facce (Atlas a croce)",
            MeshKind::Sphere => "Sfera / Cupola",
            MeshKind::Cylinder => "Cilindro / Torretta",
        }
    }

    pub fn default_folder_name(self) -> &'static str {
        match self {
            MeshKind::LaserTube => "tubo_spara_laser",
            MeshKind::GasPipe => "tubo_gas_semplice",
            MeshKind::Beam2m => "parallelepipedo_2m",
            MeshKind::TurretBase => "torretta",
            MeshKind::TurretBaseMH => "torretta_MH",
            MeshKind::LaserCannon => "cannone",
            MeshKind::LaserCannonMH => "cannone_MH",
            MeshKind::LaserCannonRecoil => "cannone_rinculo",
            MeshKind::LaserCannonRecoilMH => "cannone_rinculo_MH",
            MeshKind::TurretAssembly => "torretta_combinata",
            MeshKind::TurretAssemblyMH => "torretta_combinata_MH",
            MeshKind::AlienFighter => "caccia_alieno",
            MeshKind::AlienFighterMH => "caccia_alieno_MH",
            MeshKind::AlienProbe => "sonda_aliena",
            MeshKind::AlienProbeMH => "sonda_aliena_MH",
            MeshKind::AlienCruiser => "corazzato_alieno",
            MeshKind::AlienCruiserMH => "corazzato_alieno_MH",
            MeshKind::Galatto => "galatto",
            MeshKind::Daryl => "daryl",
            MeshKind::Pachul => "pachul",
            MeshKind::Amanita => "fungo_amanita",
            MeshKind::Character => "drone_joystick",
            MeshKind::Cube => "cubo_6_facce",
            MeshKind::Sphere => "sfera",
            MeshKind::Cylinder => "cilindro",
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
            MeshKind::LaserTube => TexturePreset::LaserTubeAtlas,
            MeshKind::GasPipe => TexturePreset::GasPipeAtlas,
            MeshKind::Beam2m => TexturePreset::Beam2mAtlas,
            MeshKind::TurretBase => TexturePreset::TurretBaseAtlas,
            MeshKind::TurretBaseMH => TexturePreset::TurretBaseMHAtlas,
            MeshKind::LaserCannon
            | MeshKind::LaserCannonRecoil
            | MeshKind::TurretAssembly => TexturePreset::LaserCannonAtlas,
            MeshKind::LaserCannonMH
            | MeshKind::LaserCannonRecoilMH
            | MeshKind::TurretAssemblyMH => TexturePreset::LaserCannonMHAtlas,
            MeshKind::AlienFighter => TexturePreset::AlienFighterAtlas,
            MeshKind::AlienFighterMH => TexturePreset::AlienFighterMHAtlas,
            MeshKind::AlienProbe => TexturePreset::AlienProbeAtlas,
            MeshKind::AlienProbeMH => TexturePreset::AlienProbeMHAtlas,
            MeshKind::AlienCruiser => TexturePreset::AlienCruiserAtlas,
            MeshKind::AlienCruiserMH => TexturePreset::AlienCruiserMHAtlas,
            MeshKind::Galatto => TexturePreset::GalattoAtlas,
            MeshKind::Daryl => TexturePreset::DarylAtlas,
            MeshKind::Pachul => TexturePreset::PachulAtlas,
            MeshKind::Amanita => TexturePreset::AmanitaAtlas,
            MeshKind::Character => TexturePreset::CharacterAtlas,
            MeshKind::Cube => TexturePreset::CubeAtlas,
            MeshKind::Sphere | MeshKind::Cylinder => TexturePreset::UvChecker,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LaserTubeParams {
    pub length: f32,
    pub radius: f32,
}

impl Default for LaserTubeParams {
    fn default() -> Self {
        Self {
            length: 1.80,
            radius: 0.20,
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
    LaserTubeAtlas,
    GasPipeAtlas,
    Beam2mAtlas,
    TurretBaseAtlas,
    TurretBaseMHAtlas,
    LaserCannonAtlas,
    LaserCannonMHAtlas,
    AlienFighterAtlas,
    AlienFighterMHAtlas,
    AlienProbeAtlas,
    AlienProbeMHAtlas,
    AlienCruiserAtlas,
    AlienCruiserMHAtlas,
    GalattoAtlas,
    DarylAtlas,
    PachulAtlas,
    AmanitaAtlas,
    CharacterAtlas,
    CubeAtlas,
    UvChecker,
    OrganicPattern,
    CustomFile,
}

impl TexturePreset {
    pub const BUILTIN: [TexturePreset; 21] = [
        TexturePreset::LaserTubeAtlas,
        TexturePreset::GasPipeAtlas,
        TexturePreset::Beam2mAtlas,
        TexturePreset::TurretBaseAtlas,
        TexturePreset::TurretBaseMHAtlas,
        TexturePreset::LaserCannonAtlas,
        TexturePreset::LaserCannonMHAtlas,
        TexturePreset::AlienFighterAtlas,
        TexturePreset::AlienFighterMHAtlas,
        TexturePreset::AlienProbeAtlas,
        TexturePreset::AlienProbeMHAtlas,
        TexturePreset::AlienCruiserAtlas,
        TexturePreset::AlienCruiserMHAtlas,
        TexturePreset::GalattoAtlas,
        TexturePreset::DarylAtlas,
        TexturePreset::PachulAtlas,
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
            TexturePreset::LaserTubeAtlas => "laser_tube_atlas.png (Tubo laser)",
            TexturePreset::GasPipeAtlas => "gas_pipe_atlas.png (Tubo del gas)",
            TexturePreset::Beam2mAtlas => "parallelepipedo_2m_atlas.png (6 colori)",
            TexturePreset::TurretBaseAtlas => "turret_base_atlas.png (Torretta)",
            TexturePreset::TurretBaseMHAtlas => "turret_base_mh_atlas.png (Torretta MH 1024px)",
            TexturePreset::LaserCannonAtlas => "laser_cannon_atlas.png (Cannone + Fiamma)",
            TexturePreset::LaserCannonMHAtlas => "laser_cannon_mh_atlas.png (Cannone MH 1024px)",
            TexturePreset::AlienFighterAtlas => "alien_fighter_atlas.png (Caccia alieno)",
            TexturePreset::AlienFighterMHAtlas => "alien_fighter_mh_atlas.png (Caccia MH 1024px)",
            TexturePreset::AlienProbeAtlas => "alien_probe_atlas.png (Sonda aliena)",
            TexturePreset::AlienProbeMHAtlas => "alien_probe_mh_atlas.png (Sonda MH 1024px)",
            TexturePreset::AlienCruiserAtlas => "alien_cruiser_atlas.png (Corazzato alieno)",
            TexturePreset::AlienCruiserMHAtlas => "alien_cruiser_mh_atlas.png (Corazzato MH 1024px)",
            TexturePreset::GalattoAtlas => "galatto_atlas.png (Robot Galatto 1024px)",
            TexturePreset::DarylAtlas => "daryl_atlas.png (Daryl 1024px)",
            TexturePreset::PachulAtlas => "pachul_atlas.png (Pachul 1024px)",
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
            TexturePreset::LaserTubeAtlas => Some("laser_tube_atlas.png"),
            TexturePreset::GasPipeAtlas => Some("gas_pipe_atlas.png"),
            TexturePreset::Beam2mAtlas => Some("parallelepipedo_2m_atlas.png"),
            TexturePreset::TurretBaseAtlas => Some("turret_base_atlas.png"),
            TexturePreset::TurretBaseMHAtlas => Some("turret_base_mh_atlas.png"),
            TexturePreset::LaserCannonAtlas => Some("laser_cannon_atlas.png"),
            TexturePreset::LaserCannonMHAtlas => Some("laser_cannon_mh_atlas.png"),
            TexturePreset::AlienFighterAtlas => Some("alien_fighter_atlas.png"),
            TexturePreset::AlienFighterMHAtlas => Some("alien_fighter_mh_atlas.png"),
            TexturePreset::AlienProbeAtlas => Some("alien_probe_atlas.png"),
            TexturePreset::AlienProbeMHAtlas => Some("alien_probe_mh_atlas.png"),
            TexturePreset::AlienCruiserAtlas => Some("alien_cruiser_atlas.png"),
            TexturePreset::AlienCruiserMHAtlas => Some("alien_cruiser_mh_atlas.png"),
            TexturePreset::GalattoAtlas => Some("galatto_atlas.png"),
            TexturePreset::DarylAtlas => Some("daryl_atlas.png"),
            TexturePreset::PachulAtlas => Some("pachul_atlas.png"),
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

    pub fn frame_bounds(min: Vec3, max: Vec3) -> Self {
        let center = (min + max) * 0.5;
        let extent = (max - min).length().max(0.8);
        let mut cam = Self {
            target: center,
            yaw: 0.68,
            pitch: 0.30,
            distance: (extent * 1.75).clamp(MIN_ZOOM_DIST, MAX_ZOOM_DIST),
        };
        cam.clamp();
        cam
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
    #[serde(default)]
    pub laser_tube: LaserTubeParams,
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
        let cam = CameraState {
            target: Vec3::new(0.0, 0.0, 0.90),
            yaw: 0.72,
            pitch: 0.30,
            distance: 3.6,
        };
        Self {
            mesh_kind: MeshKind::LaserTube,
            mapping_mode: MappingMode::UvAtlas,
            shading_mode: ShadingMode::LitSmooth,
            filter_mode: FilterMode::Linear,
            wrap_mode: WrapMode::Repeat,
            texture_preset: TexturePreset::LaserTubeAtlas,
            custom_texture_path: String::new(),
            mesh_segments: 16,
            laser_tube: LaserTubeParams::default(),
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
pub fn objects_dir() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let cwd_objects = cwd.join("objects");
    if cwd_objects.exists() || cwd.join("Cargo.toml").exists() {
        return cwd_objects;
    }
    std::env::var("HOME")
        .map(|h| PathBuf::from(h).join("Downloads").join("rust_texture_objects"))
        .unwrap_or(cwd_objects)
}

pub fn state_json_path() -> PathBuf {
    std::env::var("HOME")
        .map(|h| PathBuf::from(h).join("Downloads"))
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("rust_texture_state.json")
}
