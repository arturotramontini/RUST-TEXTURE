use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use glam::Vec3;
use image::RgbaImage;
use serde::{Deserialize, Serialize};

use crate::mesh::{
    build_mesh, MeshData, PartInfo, TexturedVertex, TURRET_MOUNT_HIGH_Y, TURRET_MOUNT_LOW_Y,
};
use crate::state::{
    objects_dir, FilterMode, LaserTubeParams, MappingMode, MeshKind, TexturePreset, WrapMode,
    APP_VERSION,
};
use crate::texture::{generate_preset_image, load_texture_from_path, LoadedTexture};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoordinateSystemMeta {
    pub handedness: String,
    pub up: String,
    pub forward: String,
    #[serde(default = "default_unit_meter")]
    pub unit: String,
}

fn default_unit_meter() -> String {
    "meter".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectBoundsMeta {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub size: [f32; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectAnchorsMeta {
    pub pivot: [f32; 3],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muzzle: Option<[f32; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aim_dir: Option<[f32; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mounts: Option<Vec<[f32; 3]>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectPartMeta {
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectManifest {
    pub format_version: u32,
    pub name: String,
    pub generator: String,
    pub mesh_file: String,
    pub material_file: String,
    pub texture_file: String,
    pub mesh_kind: MeshKind,
    pub segments: u32,
    pub mapping_mode: MappingMode,
    pub uv_origin: String,
    pub uv_scale: f32,
    pub uv_offset: [f32; 2],
    pub filter_mode: FilterMode,
    pub wrap_mode: WrapMode,
    pub coordinate_system: CoordinateSystemMeta,
    pub vertex_count: usize,
    pub triangle_count: usize,
    pub bounds: ObjectBoundsMeta,
    pub anchors: ObjectAnchorsMeta,
    pub parts: Vec<ObjectPartMeta>,
}

#[derive(Debug, Clone)]
pub struct CreatedObjectEntry {
    pub name: String,
    pub dir: PathBuf,
    pub vertex_count: usize,
    pub triangle_count: usize,
    pub has_texture: bool,
}

pub struct ExportObjectRequest<'a> {
    pub name: &'a str,
    pub mesh_kind: MeshKind,
    pub segments: u32,
    pub laser_params: LaserTubeParams,
    pub mapping_mode: MappingMode,
    pub uv_scale: f32,
    pub uv_offset: [f32; 2],
    pub filter_mode: FilterMode,
    pub wrap_mode: WrapMode,
    pub mesh: &'a MeshData,
    pub texture: &'a LoadedTexture,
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
pub fn sanitize_object_name(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_sep = false;
    for ch in raw.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_sep = false;
        } else if (ch == '_' || ch == '-' || ch.is_whitespace()) && !out.is_empty() && !prev_sep {
            out.push('_');
            prev_sep = true;
        }
    }
    let trimmed = out.trim_matches('_').to_string();
    if trimmed.is_empty() {
        "oggetto_3d".to_string()
    } else {
        trimmed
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
fn compute_effective_uv(
    mapping_mode: MappingMode,
    base_uv: [f32; 2],
    local_pos: [f32; 3],
    part_id: u32,
    uv_scale: f32,
    uv_offset: [f32; 2],
) -> [f32; 2] {
    let (u, v) = match mapping_mode {
        MappingMode::UvAtlas | MappingMode::Triplanar | MappingMode::VertexParts => (
            base_uv[0] * uv_scale + uv_offset[0],
            base_uv[1] * uv_scale + uv_offset[1],
        ),
        MappingMode::PlanarTop => (
            (local_pos[0] * 0.36 + 0.5) * uv_scale + uv_offset[0],
            (local_pos[2] * 0.36 + 0.5) * uv_scale + uv_offset[1],
        ),
        MappingMode::PlanarFront => (
            (local_pos[0] * 0.38 + 0.5) * uv_scale + uv_offset[0],
            (-(local_pos[1] - 1.15) * 0.38 + 0.5) * uv_scale + uv_offset[1],
        ),
        MappingMode::Cylindrical => {
            let theta = local_pos[0].atan2(local_pos[2]);
            let u = theta / std::f32::consts::TAU + 0.5;
            let v = 1.0 - local_pos[1] * 0.42;
            (u * uv_scale + uv_offset[0], v * uv_scale + uv_offset[1])
        }
        MappingMode::Spherical => {
            let dir = (Vec3::from(local_pos) - Vec3::new(0.0, 1.15, 0.0)).normalize_or_zero();
            let u = dir.x.atan2(dir.z) / std::f32::consts::TAU + 0.5;
            let v = dir.y.clamp(-1.0, 1.0).acos() / std::f32::consts::PI;
            (u * uv_scale + uv_offset[0], v * uv_scale + uv_offset[1])
        }
        MappingMode::PaletteSwatch => {
            let col = (part_id % 2) as f32;
            let row = ((part_id / 2) % 2) as f32;
            let cx = 0.25 + col * 0.50;
            let cy = 0.25 + row * 0.50;
            let micro = ((local_pos[1] - 1.0) * 0.04).clamp(-0.06, 0.06);
            (cx + micro + uv_offset[0], cy - micro + uv_offset[1])
        }
    };
    [u, v]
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
pub fn export_object_package_to(
    root_dir: &Path,
    req: &ExportObjectRequest<'_>,
) -> Result<PathBuf, String> {
    let slug = sanitize_object_name(req.name);
    let obj_dir = root_dir.join(&slug);
    std::fs::create_dir_all(&obj_dir)
        .map_err(|e| format!("Impossibile creare la cartella '{}': {e}", obj_dir.display()))?;

    // 1. texture.png
    let img = RgbaImage::from_raw(req.texture.width, req.texture.height, req.texture.rgba.clone())
        .ok_or_else(|| "Buffer RGBA texture non valido per esportazione PNG.".to_string())?;
    let tex_path = obj_dir.join("texture.png");
    img.save(&tex_path)
        .map_err(|e| format!("Errore salvataggio '{}': {e}", tex_path.display()))?;

    // 2. material.mtl (standard Wavefront MTL con percorso relativo a texture.png)
    let mtl = format!(
        "# Materiale generato da RUST-TEXTURE {APP_VERSION}\n\
         newmtl main\n\
         Ka 0.250000 0.250000 0.250000\n\
         Kd 1.000000 1.000000 1.000000\n\
         Ks 0.220000 0.220000 0.220000\n\
         Ns 28.000000\n\
         d 1.000000\n\
         illum 2\n\
         map_Kd texture.png\n"
    );
    let mtl_path = obj_dir.join("material.mtl");
    std::fs::write(&mtl_path, mtl)
        .map_err(|e| format!("Errore scrittura '{}': {e}", mtl_path.display()))?;

    // 3. mesh.obj (standard Wavefront OBJ: v, vt con V invertito 1-v, vn, gruppi per parte)
    let mut obj = String::with_capacity(req.mesh.vertices.len() * 64 + req.mesh.indices.len() * 16);
    let _ = writeln!(obj, "# Oggetto 3D '{}' generato da RUST-TEXTURE {APP_VERSION}", slug);
    let _ = writeln!(obj, "# Sistema coordinate: mano destra, +Y alto, +Z fronte/sparo");
    let _ = writeln!(obj, "# Convenzione UV OBJ: origine in basso a sinistra (v_wgpu = 1.0 - v_obj)");
    let _ = writeln!(obj, "mtllib material.mtl");
    let _ = writeln!(obj, "o {slug}");

    for v in &req.mesh.vertices {
        let _ = writeln!(
            obj,
            "v {:.6} {:.6} {:.6}",
            v.position[0], v.position[1], v.position[2]
        );
    }
    for v in &req.mesh.vertices {
        let uv = compute_effective_uv(
            req.mapping_mode,
            v.uv,
            v.position,
            v.part_id,
            req.uv_scale,
            req.uv_offset,
        );
        // Wavefront OBJ usa V=0 in basso, mentre PNG/wgpu usa V=0 in alto
        let v_obj = 1.0 - uv[1];
        let _ = writeln!(obj, "vt {:.6} {:.6}", uv[0], v_obj);
    }
    for v in &req.mesh.vertices {
        let _ = writeln!(
            obj,
            "vn {:.6} {:.6} {:.6}",
            v.normal[0], v.normal[1], v.normal[2]
        );
    }

    let _ = writeln!(obj, "usemtl main");

    // Raggruppa i triangoli per part_id per esportare gruppi puliti (`g ...`)
    let mut tris_by_part: BTreeMap<u32, Vec<[u32; 3]>> = BTreeMap::new();
    for tri in req.mesh.indices.chunks_exact(3) {
        let pid = req
            .mesh
            .vertices
            .get(tri[0] as usize)
            .map(|v| v.part_id)
            .unwrap_or(0);
        tris_by_part
            .entry(pid)
            .or_default()
            .push([tri[0], tri[1], tri[2]]);
    }

    for (pid, tris) in tris_by_part {
        let part_label = req
            .mesh
            .parts
            .iter()
            .find(|p| p.id == pid)
            .map(|p| sanitize_object_name(&p.name))
            .unwrap_or_else(|| format!("parte_{pid}"));
        let _ = writeln!(obj, "g {part_label}");
        for [i0, i1, i2] in tris {
            let a = i0 + 1;
            let b = i1 + 1;
            let c = i2 + 1;
            let _ = writeln!(obj, "f {a}/{a}/{a} {b}/{b}/{b} {c}/{c}/{c}");
        }
    }

    let obj_path = obj_dir.join("mesh.obj");
    std::fs::write(&obj_path, obj)
        .map_err(|e| format!("Errore scrittura '{}': {e}", obj_path.display()))?;

    // 4. object.json (metadati essenziali per uso rapido da RUST-JOYSTICK o altri motori)
    let (bmin, bmax) = req.mesh.bounds();
    let bsize = bmax - bmin;
    let anchors = match req.mesh_kind {
        MeshKind::LaserTube | MeshKind::GasPipe => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, 0.0, req.laser_params.length.clamp(0.5, 4.0)]),
            aim_dir: Some([0.0, 0.0, 1.0]),
            mounts: None,
        },
        MeshKind::Beam2m => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, 0.0, 2.0]),
            aim_dir: Some([0.0, 0.0, 1.0]),
            mounts: None,
        },
        MeshKind::TurretBase
        | MeshKind::TurretBaseMH
        | MeshKind::TurretAssembly
        | MeshKind::TurretAssemblyMH => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, TURRET_MOUNT_HIGH_Y, 0.0]),
            aim_dir: Some([0.0, 1.0, 0.0]),
            mounts: Some(vec![
                [0.0, TURRET_MOUNT_LOW_Y, 0.0],
                [0.0, TURRET_MOUNT_HIGH_Y, 0.0],
            ]),
        },
        MeshKind::LaserCannon | MeshKind::LaserCannonMH => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, 0.0, 2.06]),
            aim_dir: Some([0.0, 0.0, 1.0]),
            mounts: None,
        },
        MeshKind::LaserCannonRecoil | MeshKind::LaserCannonRecoilMH => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, 0.0, 1.74]),
            aim_dir: Some([0.0, 0.0, 1.0]),
            mounts: None,
        },
        MeshKind::AlienFighter => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, 0.02, 1.04]),
            aim_dir: Some([0.0, 0.0, 1.0]),
            mounts: None,
        },
        MeshKind::AlienFighterMH => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, 0.02, 1.08]),
            aim_dir: Some([0.0, 0.0, 1.0]),
            mounts: None,
        },
        MeshKind::AlienProbe => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, 0.02, 0.96]),
            aim_dir: Some([0.0, 0.0, 1.0]),
            mounts: None,
        },
        MeshKind::AlienProbeMH => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, 0.02, 0.99]),
            aim_dir: Some([0.0, 0.0, 1.0]),
            mounts: None,
        },
        MeshKind::AlienCruiser => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, 0.0, 2.08]),
            aim_dir: Some([0.0, 0.0, 1.0]),
            mounts: None,
        },
        MeshKind::AlienCruiserMH => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, 0.0, 2.16]),
            aim_dir: Some([0.0, 0.0, 1.0]),
            mounts: None,
        },
        MeshKind::Galatto => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, 1.81, 0.28]),
            aim_dir: Some([0.0, 0.0, 1.0]),
            mounts: None,
        },
        MeshKind::Daryl => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, 1.24, 0.27]),
            aim_dir: Some([0.0, 0.0, 1.0]),
            mounts: None,
        },
        MeshKind::Pachul => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: Some([0.0, 0.72, 0.40]),
            aim_dir: Some([0.0, 0.0, 1.0]),
            mounts: None,
        },
        _ => ObjectAnchorsMeta {
            pivot: [0.0, 0.0, 0.0],
            muzzle: None,
            aim_dir: None,
            mounts: None,
        },
    };

    let manifest = ObjectManifest {
        format_version: 1,
        name: slug,
        generator: format!("rust-texture {APP_VERSION}"),
        mesh_file: "mesh.obj".to_string(),
        material_file: "material.mtl".to_string(),
        texture_file: "texture.png".to_string(),
        mesh_kind: req.mesh_kind,
        segments: req.segments,
        mapping_mode: req.mapping_mode,
        uv_origin: "bottom_left_obj".to_string(),
        uv_scale: req.uv_scale,
        uv_offset: req.uv_offset,
        filter_mode: req.filter_mode,
        wrap_mode: req.wrap_mode,
        coordinate_system: CoordinateSystemMeta {
            handedness: "right_handed".to_string(),
            up: "+Y".to_string(),
            forward: "+Z".to_string(),
            unit: "meter".to_string(),
        },
        vertex_count: req.mesh.vertices.len(),
        triangle_count: req.mesh.triangle_count(),
        bounds: ObjectBoundsMeta {
            min: bmin.to_array(),
            max: bmax.to_array(),
            size: bsize.to_array(),
        },
        anchors,
        parts: req
            .mesh
            .parts
            .iter()
            .map(|p| ObjectPartMeta {
                id: p.id,
                name: p.name.clone(),
            })
            .collect(),
    };

    let json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Errore serializzazione object.json: {e}"))?;
    let json_path = obj_dir.join("object.json");
    std::fs::write(&json_path, json)
        .map_err(|e| format!("Errore scrittura '{}': {e}", json_path.display()))?;

    Ok(obj_dir)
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
pub fn export_object_package(req: &ExportObjectRequest<'_>) -> Result<PathBuf, String> {
    let root = objects_dir();
    export_object_package_to(&root, req)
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
/// Garantisce che esistano gli oggetti iniziali `tubo_spara_laser` (default)
/// e `tubo_gas_semplice` (esempio didattico ultra-semplice a 8 lati = 32 triangoli) in `objects/`.
pub fn ensure_default_laser_tube_object() -> Result<PathBuf, String> {
    let root = objects_dir();
    let default_dir = ensure_builtin_object_folder(
        &root,
        "tubo_spara_laser",
        MeshKind::LaserTube,
        TexturePreset::LaserTubeAtlas,
        16,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "tubo_gas_semplice",
        MeshKind::GasPipe,
        TexturePreset::GasPipeAtlas,
        8,
        LaserTubeParams {
            length: 1.60,
            radius: 0.18,
        },
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "parallelepipedo_2m",
        MeshKind::Beam2m,
        TexturePreset::Beam2mAtlas,
        1,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "caccia_alieno",
        MeshKind::AlienFighter,
        TexturePreset::AlienFighterAtlas,
        6,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "caccia_alieno_MH",
        MeshKind::AlienFighterMH,
        TexturePreset::AlienFighterMHAtlas,
        12,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "sonda_aliena",
        MeshKind::AlienProbe,
        TexturePreset::AlienProbeAtlas,
        6,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "sonda_aliena_MH",
        MeshKind::AlienProbeMH,
        TexturePreset::AlienProbeMHAtlas,
        12,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "corazzato_alieno",
        MeshKind::AlienCruiser,
        TexturePreset::AlienCruiserAtlas,
        8,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "corazzato_alieno_MH",
        MeshKind::AlienCruiserMH,
        TexturePreset::AlienCruiserMHAtlas,
        12,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "torretta",
        MeshKind::TurretBase,
        TexturePreset::TurretBaseAtlas,
        8,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "torretta_MH",
        MeshKind::TurretBaseMH,
        TexturePreset::TurretBaseMHAtlas,
        16,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "cannone",
        MeshKind::LaserCannon,
        TexturePreset::LaserCannonAtlas,
        8,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "cannone_MH",
        MeshKind::LaserCannonMH,
        TexturePreset::LaserCannonMHAtlas,
        12,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "cannone_rinculo",
        MeshKind::LaserCannonRecoil,
        TexturePreset::LaserCannonAtlas,
        8,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "cannone_rinculo_MH",
        MeshKind::LaserCannonRecoilMH,
        TexturePreset::LaserCannonMHAtlas,
        12,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "galatto",
        MeshKind::Galatto,
        TexturePreset::GalattoAtlas,
        12,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "daryl",
        MeshKind::Daryl,
        TexturePreset::DarylAtlas,
        14,
        LaserTubeParams::default(),
    )?;
    let _ = ensure_builtin_object_folder(
        &root,
        "pachul",
        MeshKind::Pachul,
        TexturePreset::PachulAtlas,
        24,
        LaserTubeParams::default(),
    )?;
    Ok(default_dir)
}

fn ensure_builtin_object_folder(
    root: &Path,
    name: &str,
    mesh_kind: MeshKind,
    texture_preset: TexturePreset,
    segments: u32,
    laser_params: LaserTubeParams,
) -> Result<PathBuf, String> {
    let target_dir = root.join(name);
    if target_dir.join("mesh.obj").exists()
        && target_dir.join("material.mtl").exists()
        && target_dir.join("texture.png").exists()
        && target_dir.join("object.json").exists()
    {
        return Ok(target_dir);
    }

    let mesh = build_mesh(mesh_kind, segments, laser_params);
    let img = generate_preset_image(texture_preset);
    let (width, height) = img.dimensions();
    let tex = LoadedTexture {
        width,
        height,
        rgba: img.into_raw(),
        status_label: format!("{} (default)", texture_preset.filename().unwrap_or("texture.png")),
    };

    let req = ExportObjectRequest {
        name,
        mesh_kind,
        segments,
        laser_params,
        mapping_mode: MappingMode::UvAtlas,
        uv_scale: 1.0,
        uv_offset: [0.0, 0.0],
        filter_mode: FilterMode::Linear,
        wrap_mode: WrapMode::Repeat,
        mesh: &mesh,
        texture: &tex,
    };
    export_object_package_to(root, &req)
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
pub fn list_created_objects() -> Vec<CreatedObjectEntry> {
    let root = objects_dir();
    let Ok(read_dir) = std::fs::read_dir(&root) else {
        return Vec::new();
    };

    let mut entries = Vec::new();
    for entry in read_dir.flatten() {
        let dir = entry.path();
        if !dir.is_dir() || !dir.join("mesh.obj").exists() {
            continue;
        }
        let folder_name = dir
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "oggetto".to_string());

        let manifest = std::fs::read_to_string(dir.join("object.json"))
            .ok()
            .and_then(|raw| serde_json::from_str::<ObjectManifest>(&raw).ok());

        let (vertex_count, triangle_count) = manifest
            .as_ref()
            .map(|m| (m.vertex_count, m.triangle_count))
            .unwrap_or((0, 0));

        entries.push(CreatedObjectEntry {
            name: folder_name,
            has_texture: dir.join("texture.png").exists(),
            dir,
            vertex_count,
            triangle_count,
        });
    }

    // Metti `tubo_spara_laser` in cima come oggetto di default, poi ordine alfabetico
    entries.sort_by(|a, b| {
        let a_def = a.name == "tubo_spara_laser";
        let b_def = b.name == "tubo_spara_laser";
        b_def.cmp(&a_def).then_with(|| a.name.cmp(&b.name))
    });
    entries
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
/// Carica un oggetto 3D dalla sua cartella (`mesh.obj` + `texture.png` + `object.json` opzionale)
/// per ispezionarlo e verificarlo direttamente dentro RUST-TEXTURE.
pub fn load_object_from_folder(
    dir: &Path,
) -> Result<(MeshData, LoadedTexture, Option<ObjectManifest>), String> {
    let manifest = std::fs::read_to_string(dir.join("object.json"))
        .ok()
        .and_then(|raw| serde_json::from_str::<ObjectManifest>(&raw).ok());

    let obj_file = manifest
        .as_ref()
        .map(|m| m.mesh_file.as_str())
        .unwrap_or("mesh.obj");
    let tex_file = manifest
        .as_ref()
        .map(|m| m.texture_file.as_str())
        .unwrap_or("texture.png");

    let mesh = parse_obj_file(&dir.join(obj_file), manifest.as_ref())?;
    let tex_path = dir.join(tex_file);
    let texture = if tex_path.exists() {
        load_texture_from_path(&tex_path)?
    } else {
        let img = generate_preset_image(TexturePreset::UvChecker);
        let (width, height) = img.dimensions();
        LoadedTexture {
            width,
            height,
            rgba: img.into_raw(),
            status_label: format!("Fallback UV checker (manca {})", tex_path.display()),
        }
    };

    Ok((mesh, texture, manifest))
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
fn resolve_obj_index(raw: &str, len: usize) -> Option<usize> {
    let idx: isize = raw.parse().ok()?;
    if idx > 0 {
        let u = (idx - 1) as usize;
        if u < len { Some(u) } else { None }
    } else if idx < 0 {
        let u = len as isize + idx;
        if u >= 0 && (u as usize) < len {
            Some(u as usize)
        } else {
            None
        }
    } else {
        None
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
fn parse_obj_file(path: &Path, manifest: Option<&ObjectManifest>) -> Result<MeshData, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Impossibile leggere '{}': {e}", path.display()))?;

    let part_palette: [[u8; 3]; 6] = [
        [130, 185, 245],
        [65, 240, 255],
        [170, 255, 210],
        [255, 190, 95],
        [255, 115, 165],
        [195, 145, 255],
    ];

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();

    let mut vertices: Vec<TexturedVertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut parts: Vec<PartInfo> = Vec::new();
    let mut current_part_id: u32 = 0;

    let ensure_part = |parts: &mut Vec<PartInfo>, name: &str| -> u32 {
        if let Some(existing) = parts.iter().find(|p| p.name == name) {
            return existing.id;
        }
        let id = parts.len() as u32;
        let ui_color = part_palette[(id as usize) % part_palette.len()];
        parts.push(PartInfo {
            id,
            name: name.to_string(),
            ui_color,
        });
        id
    };

    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut tokens = line.split_whitespace();
        let Some(tag) = tokens.next() else {
            continue;
        };
        match tag {
            "v" => {
                let x = tokens.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
                let y = tokens.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
                let z = tokens.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
                positions.push([x, y, z]);
            }
            "vt" => {
                let u = tokens.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
                let v_obj = tokens.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
                // Riconverti da convenzione OBJ (V=0 in basso) a wgpu/PNG (V=0 in alto)
                uvs.push([u, 1.0 - v_obj]);
            }
            "vn" => {
                let x = tokens.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
                let y = tokens.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.0);
                let z = tokens.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
                normals.push([x, y, z]);
            }
            "g" => {
                let gname = tokens.collect::<Vec<_>>().join(" ");
                let display = if gname.is_empty() {
                    "parte_0".to_string()
                } else {
                    gname
                };
                current_part_id = ensure_part(&mut parts, &display);
            }
            "f" => {
                if parts.is_empty() {
                    current_part_id = ensure_part(&mut parts, "mesh");
                }
                let ui_c = parts
                    .get(current_part_id as usize)
                    .map(|p| p.ui_color)
                    .unwrap_or([180, 200, 220]);
                let part_color = [
                    ui_c[0] as f32 / 255.0,
                    ui_c[1] as f32 / 255.0,
                    ui_c[2] as f32 / 255.0,
                    1.0,
                ];

                let mut face_verts: Vec<u32> = Vec::new();
                for vert_tok in tokens {
                    let mut segs = vert_tok.split('/');
                    let p_idx = segs
                        .next()
                        .and_then(|s| resolve_obj_index(s, positions.len()));
                    let uv_idx = segs
                        .next()
                        .filter(|s| !s.is_empty())
                        .and_then(|s| resolve_obj_index(s, uvs.len()));
                    let n_idx = segs
                        .next()
                        .filter(|s| !s.is_empty())
                        .and_then(|s| resolve_obj_index(s, normals.len()));

                    let Some(pi) = p_idx else {
                        continue;
                    };
                    let pos = positions[pi];
                    let uv = uv_idx.map(|i| uvs[i]).unwrap_or([0.0, 0.0]);
                    let normal = n_idx.map(|i| normals[i]).unwrap_or([0.0, 1.0, 0.0]);
                    let idx = vertices.len() as u32;
                    vertices.push(TexturedVertex {
                        position: pos,
                        normal,
                        uv,
                        color: part_color,
                        part_id: current_part_id,
                        _pad: [0; 3],
                    });
                    face_verts.push(idx);
                }

                // Triangolazione a ventaglio per facce da 3 o piu vertici
                if face_verts.len() >= 3 {
                    for i in 1..(face_verts.len() - 1) {
                        indices.extend_from_slice(&[
                            face_verts[0],
                            face_verts[i],
                            face_verts[i + 1],
                        ]);
                    }
                }
            }
            _ => {}
        }
    }

    if indices.is_empty() {
        return Err(format!("Nessun triangolo valido trovato in '{}'", path.display()));
    }

    // Se il manifest contiene i nomi leggibili delle parti, aggiorniamoli se il numero combacia
    if let Some(m) = manifest {
        if m.parts.len() == parts.len() {
            for (p, mp) in parts.iter_mut().zip(m.parts.iter()) {
                p.name = mp.name.clone();
            }
        }
    }

    Ok(MeshData {
        vertices,
        indices,
        parts,
    })
}
