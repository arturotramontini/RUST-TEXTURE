use std::f32::consts::{PI, TAU};

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

use crate::state::{LaserTubeParams, MeshKind};

pub const TURRET_MOUNT_LOW_Y: f32 = 1.65;
pub const TURRET_MOUNT_HIGH_Y: f32 = 4.35;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct TexturedVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub color: [f32; 4],
    pub part_id: u32,
    pub _pad: [u32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct LineVertex {
    pub position: [f32; 3],
    pub color: [f32; 4],
}

#[derive(Clone, Debug)]
pub struct PartInfo {
    pub id: u32,
    pub name: String,
    pub ui_color: [u8; 3],
}

#[derive(Clone, Debug)]
pub struct MeshData {
    pub vertices: Vec<TexturedVertex>,
    pub indices: Vec<u32>,
    pub parts: Vec<PartInfo>,
}

impl MeshData {
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        if self.vertices.is_empty() {
            return (Vec3::ZERO, Vec3::ZERO);
        }
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for v in &self.vertices {
            let p = Vec3::from(v.position);
            min = min.min(p);
            max = max.max(p);
        }
        (min, max)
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
    pub fn build_wireframe_lines(&self, color: [f32; 4]) -> Vec<LineVertex> {
        let mut lines = Vec::with_capacity(self.indices.len() * 2);
        for tri in self.indices.chunks_exact(3) {
            let a = self.vertices[tri[0] as usize];
            let b = self.vertices[tri[1] as usize];
            let c = self.vertices[tri[2] as usize];
            let pa = Vec3::from(a.position) + Vec3::from(a.normal) * 0.004;
            let pb = Vec3::from(b.position) + Vec3::from(b.normal) * 0.004;
            let pc = Vec3::from(c.position) + Vec3::from(c.normal) * 0.004;

            for (p0, p1) in [(pa, pb), (pb, pc), (pc, pa)] {
                lines.push(LineVertex {
                    position: p0.to_array(),
                    color,
                });
                lines.push(LineVertex {
                    position: p1.to_array(),
                    color,
                });
            }
        }
        lines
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
pub fn build_mesh(kind: MeshKind, segments: u32, laser_params: LaserTubeParams) -> MeshData {
    let segs = segments.clamp(6, 48);
    match kind {
        MeshKind::LaserTube => build_laser_tube(segs, laser_params),
        MeshKind::GasPipe => build_gas_pipe(segs, laser_params),
        MeshKind::Beam2m => build_beam_2m(),
        MeshKind::TurretBase => build_turret_base(),
        MeshKind::LaserCannon => build_laser_cannon(false),
        MeshKind::LaserCannonRecoil => build_laser_cannon(true),
        MeshKind::TurretAssembly => build_turret_assembly(),
        MeshKind::AlienFighter => build_alien_fighter(),
        MeshKind::AlienProbe => build_alien_probe(),
        MeshKind::AlienCruiser => build_alien_cruiser(),
        MeshKind::Amanita => build_amanita(segs),
        MeshKind::Character => build_joystick_character(segs),
        MeshKind::Cube => build_cube_atlas(),
        MeshKind::Sphere => build_uv_sphere(segs),
        MeshKind::Cylinder => build_cylinder_atlas(segs),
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
/// Emette un quad garantendo che la normale punti nella direzione `outward_hint`.
#[allow(clippy::too_many_arguments)]
fn push_quad_outward(
    verts: &mut Vec<TexturedVertex>,
    indices: &mut Vec<u32>,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    p3: Vec3,
    uv0: [f32; 2],
    uv1: [f32; 2],
    uv2: [f32; 2],
    uv3: [f32; 2],
    outward_hint: Vec3,
    color: [f32; 4],
    part_id: u32,
) {
    let n = (p1 - p0).cross(p2 - p0);
    if n.dot(outward_hint) >= 0.0 {
        push_quad(verts, indices, p0, p1, p2, p3, uv0, uv1, uv2, uv3, color, part_id);
    } else {
        push_quad(verts, indices, p0, p3, p2, p1, uv0, uv3, uv2, uv1, color, part_id);
    }
}

/// Emette una piastra/ala solida chiusa (6 facce) da 4 angoli centrali + semi-spessore `half_thick`.
#[allow(clippy::too_many_arguments)]
fn push_solid_slab(
    verts: &mut Vec<TexturedVertex>,
    indices: &mut Vec<u32>,
    corners: [Vec3; 4],
    half_thick: Vec3,
    uv_min: [f32; 2],
    uv_max: [f32; 2],
    color: [f32; 4],
    part_id: u32,
) {
    let top: [Vec3; 4] = corners.map(|c| c + half_thick);
    let bot: [Vec3; 4] = corners.map(|c| c - half_thick);
    let center = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
    let (u0, v0, u1, v1) = (uv_min[0], uv_min[1], uv_max[0], uv_max[1]);

    // Faccia superiore (+half_thick) e inferiore (-half_thick)
    push_quad_outward(
        verts, indices, top[0], top[1], top[2], top[3],
        [u0, v1], [u1, v1], [u1, v0], [u0, v0],
        half_thick, color, part_id,
    );
    push_quad_outward(
        verts, indices, bot[0], bot[1], bot[2], bot[3],
        [u0, v1], [u1, v1], [u1, v0], [u0, v0],
        -half_thick, color, part_id,
    );

    // 4 bordi laterali chiusi
    for i in 0..4 {
        let j = (i + 1) % 4;
        let edge_mid = (corners[i] + corners[j]) * 0.5;
        let outward = edge_mid - center;
        push_quad_outward(
            verts, indices, bot[i], bot[j], top[j], top[i],
            [u0, v1], [u1, v1], [u1, v0], [u0, v0],
            outward, color, part_id,
        );
    }
}

/// Piccolo cilindro sfaccettato (es. 6 lati) lungo Z, chiuso sui due tappi.
#[allow(clippy::too_many_arguments)]
fn push_mini_cyl_z(
    verts: &mut Vec<TexturedVertex>,
    indices: &mut Vec<u32>,
    cx: f32,
    cy: f32,
    z0: f32,
    z1: f32,
    r0: f32,
    r1: f32,
    sides: u32,
    uv_min: [f32; 2],
    uv_max: [f32; 2],
    color: [f32; 4],
    part_id: u32,
) {
    let (u0, v0, u1, v1) = (uv_min[0], uv_min[1], uv_max[0], uv_max[1]);
    let center_xy = Vec3::new(cx, cy, 0.0);

    let ring0: Vec<Vec3> = (0..sides)
        .map(|i| {
            let a = (i as f32 / sides as f32) * TAU;
            Vec3::new(cx + r0 * a.cos(), cy + r0 * a.sin(), z0)
        })
        .collect();
    let ring1: Vec<Vec3> = (0..sides)
        .map(|i| {
            let a = (i as f32 / sides as f32) * TAU;
            Vec3::new(cx + r1 * a.cos(), cy + r1 * a.sin(), z1)
        })
        .collect();

    for i in 0..sides as usize {
        let j = (i + 1) % sides as usize;
        let fu0 = u0 + (i as f32 / sides as f32) * (u1 - u0);
        let fu1 = u0 + ((i + 1) as f32 / sides as f32) * (u1 - u0);
        let mid = (ring0[i] + ring0[j] + ring1[i] + ring1[j]) * 0.25;
        let out = Vec3::new(mid.x - center_xy.x, mid.y - center_xy.y, 0.0);
        push_quad_outward(
            verts, indices,
            ring0[i], ring0[j], ring1[j], ring1[i],
            [fu0, v1], [fu1, v1], [fu1, v0], [fu0, v0],
            out, color, part_id,
        );
    }

    // Tappo posteriore (z0, normale -Z)
    let u_mid = (u0 + u1) * 0.5;
    let v_mid = (v0 + v1) * 0.5;
    let c0 = push_vertex(verts, Vec3::new(cx, cy, z0), Vec3::NEG_Z, [u_mid, v_mid], color, part_id);
    for i in 0..sides as usize {
        let j = (i + 1) % sides as usize;
        let vi = push_vertex(verts, ring0[i], Vec3::NEG_Z, [u0, v1], color, part_id);
        let vj = push_vertex(verts, ring0[j], Vec3::NEG_Z, [u1, v1], color, part_id);
        indices.extend_from_slice(&[c0, vj, vi]);
    }

    // Tappo anteriore (z1, normale +Z)
    let c1 = push_vertex(verts, Vec3::new(cx, cy, z1), Vec3::Z, [u_mid, v_mid], color, part_id);
    for i in 0..sides as usize {
        let j = (i + 1) % sides as usize;
        let vi = push_vertex(verts, ring1[i], Vec3::Z, [u0, v0], color, part_id);
        let vj = push_vertex(verts, ring1[j], Vec3::Z, [u1, v0], color, part_id);
        indices.extend_from_slice(&[c1, vi, vj]);
    }
}

/// Piccolo ugello verticale lungo Y (es. ugelli ventrali sotto lo scafo, senza fiamme).
#[allow(clippy::too_many_arguments)]
fn push_mini_cyl_y(
    verts: &mut Vec<TexturedVertex>,
    indices: &mut Vec<u32>,
    cx: f32,
    cz: f32,
    y_bot: f32,
    y_top: f32,
    r_bot: f32,
    r_top: f32,
    sides: u32,
    uv_min: [f32; 2],
    uv_max: [f32; 2],
    color: [f32; 4],
    part_id: u32,
) {
    let (u0, v0, u1, v1) = (uv_min[0], uv_min[1], uv_max[0], uv_max[1]);
    let bot: Vec<Vec3> = (0..sides)
        .map(|i| {
            let a = (i as f32 / sides as f32) * TAU;
            Vec3::new(cx + r_bot * a.cos(), y_bot, cz + r_bot * a.sin())
        })
        .collect();
    let top: Vec<Vec3> = (0..sides)
        .map(|i| {
            let a = (i as f32 / sides as f32) * TAU;
            Vec3::new(cx + r_top * a.cos(), y_top, cz + r_top * a.sin())
        })
        .collect();

    for i in 0..sides as usize {
        let j = (i + 1) % sides as usize;
        let fu0 = u0 + (i as f32 / sides as f32) * (u1 - u0);
        let fu1 = u0 + ((i + 1) as f32 / sides as f32) * (u1 - u0);
        let mid = (bot[i] + bot[j] + top[i] + top[j]) * 0.25;
        let out = Vec3::new(mid.x - cx, 0.0, mid.z - cz);
        push_quad_outward(
            verts, indices,
            bot[i], bot[j], top[j], top[i],
            [fu0, v1], [fu1, v1], [fu1, v0], [fu0, v0],
            out, color, part_id,
        );
    }

    let u_mid = (u0 + u1) * 0.5;
    let v_mid = (v0 + v1) * 0.5;
    let cb = push_vertex(verts, Vec3::new(cx, y_bot, cz), Vec3::NEG_Y, [u_mid, v_mid], color, part_id);
    for i in 0..sides as usize {
        let j = (i + 1) % sides as usize;
        let vi = push_vertex(verts, bot[i], Vec3::NEG_Y, [u0, v1], color, part_id);
        let vj = push_vertex(verts, bot[j], Vec3::NEG_Y, [u1, v1], color, part_id);
        // Da -Y, (cb, vi, vj) con a crescente in XZ guarda verso -Y: controlliamo con prodotto vettoriale
        if (bot[i] - Vec3::new(cx, y_bot, cz))
            .cross(bot[j] - Vec3::new(cx, y_bot, cz))
            .y
            < 0.0
        {
            indices.extend_from_slice(&[cb, vi, vj]);
        } else {
            indices.extend_from_slice(&[cb, vj, vi]);
        }
    }
}

/// Sfera UV compatta usata come giunto sferico meccanico sul pivot dei cannoni.
#[allow(clippy::too_many_arguments)]
fn push_uv_sphere_part(
    verts: &mut Vec<TexturedVertex>,
    indices: &mut Vec<u32>,
    center: Vec3,
    radius: f32,
    segments: u32,
    rings: u32,
    uv_min: [f32; 2],
    uv_max: [f32; 2],
    color: [f32; 4],
    part_id: u32,
) {
    let base = verts.len() as u32;
    let stride = segments + 1;
    let (u0, v0, u1, v1) = (uv_min[0], uv_min[1], uv_max[0], uv_max[1]);

    for ri in 0..=rings {
        let vf = ri as f32 / rings as f32;
        let phi = (1.0 - vf) * PI;
        let sp = phi.sin();
        let cp = phi.cos();
        let v = v0 + (1.0 - vf) * (v1 - v0);

        for si in 0..=segments {
            let uf = si as f32 / segments as f32;
            let theta = uf * TAU;
            let n = Vec3::new(sp * theta.sin(), cp, sp * theta.cos());
            let pos = center + n * radius;
            let u = u0 + uf * (u1 - u0);
            push_vertex(verts, pos, n, [u, v], color, part_id);
        }
    }

    for ri in 0..rings {
        for si in 0..segments {
            let a = base + ri * stride + si;
            let b = a + 1;
            let c = a + stride + 1;
            let d = a + stride;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }
}

/// Piccolo cilindro chiuso su entrambi i tappi lungo Y.
#[allow(clippy::too_many_arguments)]
fn push_mini_cyl_y_closed(
    verts: &mut Vec<TexturedVertex>,
    indices: &mut Vec<u32>,
    cx: f32,
    cz: f32,
    y_bot: f32,
    y_top: f32,
    r_bot: f32,
    r_top: f32,
    sides: u32,
    uv_min: [f32; 2],
    uv_max: [f32; 2],
    color: [f32; 4],
    part_id: u32,
) {
    push_mini_cyl_y(
        verts, indices, cx, cz, y_bot, y_top, r_bot, r_top, sides, uv_min, uv_max, color, part_id,
    );
    let (u0, v0, u1, v1) = (uv_min[0], uv_min[1], uv_max[0], uv_max[1]);
    let top: Vec<Vec3> = (0..sides)
        .map(|i| {
            let a = (i as f32 / sides as f32) * TAU;
            Vec3::new(cx + r_top * a.cos(), y_top, cz + r_top * a.sin())
        })
        .collect();
    let ct = push_vertex(
        verts,
        Vec3::new(cx, y_top, cz),
        Vec3::Y,
        [(u0 + u1) * 0.5, (v0 + v1) * 0.5],
        color,
        part_id,
    );
    for i in 0..sides as usize {
        let j = (i + 1) % sides as usize;
        let vi = push_vertex(verts, top[i], Vec3::Y, [u0, v0], color, part_id);
        let vj = push_vertex(verts, top[j], Vec3::Y, [u1, v0], color, part_id);
        if (top[i] - Vec3::new(cx, y_top, cz))
            .cross(top[j] - Vec3::new(cx, y_top, cz))
            .y
            > 0.0
        {
            indices.extend_from_slice(&[ct, vi, vj]);
        } else {
            indices.extend_from_slice(&[ct, vj, vi]);
        }
    }
}

/// Costruisce l'oggetto 3D 'torretta' dedotto da `immagini/torretta-e-cannone/torretta.png`:
/// - Base quadrata smussata (ottagonale) bicolore: zoccolo inferiore chiaro + corazza superiore blu-acciaio
/// - Anello girevole centrale + colonna verticale ottagonale in metallo scuro
/// - Colletto snodo con 2 ingranaggi/perni laterali (+/-X) e 2 pistoni idraulici (+/-Z)
/// - 1 unita = 1 metro, appoggio a terra in y = 0, centro snodi a y = 1.24.
fn build_turret_base() -> MeshData {
    let mut verts = Vec::new();
    let mut indices = Vec::new();

    let armor_col = [0.24, 0.34, 0.45, 1.0];
    let plinth_col = [0.64, 0.72, 0.79, 1.0];
    let mast_col = [0.27, 0.31, 0.36, 1.0];
    let gear_col = [0.35, 0.40, 0.46, 1.0];

    // Helper: perimetro quadrato a 4 angoli smussati sul piano XZ (8 punti CCW visti da +Y)
    let make_base_ring = |y: f32, half: f32, cut: f32| -> [Vec3; 8] {
        [
            Vec3::new(half - cut, y, half),   // 0
            Vec3::new(half, y, half - cut),   // 1
            Vec3::new(half, y, -(half - cut)),// 2
            Vec3::new(half - cut, y, -half),  // 3
            Vec3::new(-(half - cut), y, -half),// 4
            Vec3::new(-half, y, -(half - cut)),// 5
            Vec3::new(-half, y, half - cut),  // 6
            Vec3::new(-(half - cut), y, half),// 7
        ]
    };

    let push_base_band = |verts: &mut Vec<TexturedVertex>,
                          indices: &mut Vec<u32>,
                          bot: &[Vec3; 8],
                          top: &[Vec3; 8],
                          uv_u: (f32, f32),
                          uv_v: (f32, f32),
                          col: [f32; 4],
                          pid: u32| {
        let y_mid = (bot[0].y + top[0].y) * 0.5;
        let center = Vec3::new(0.0, y_mid, 0.0);
        for i in 0..8 {
            let j = (i + 1) % 8;
            let u0 = uv_u.0 + (i as f32 / 8.0) * (uv_u.1 - uv_u.0);
            let u1 = uv_u.0 + ((i + 1) as f32 / 8.0) * (uv_u.1 - uv_u.0);
            let mid = (bot[i] + bot[j] + top[i] + top[j]) * 0.25;
            push_quad_outward(
                verts, indices,
                bot[i], bot[j], top[j], top[i],
                [u0, uv_v.1], [u1, uv_v.1], [u1, uv_v.0], [u0, uv_v.0],
                mid - center, col, pid,
            );
        }
    };

    // --- PARTE 2 (Basso-SX): ZOCCOLO INFERIORE GRIGIO-CELESTE CHIARO (y = 0.00..0.18, 2.48x2.48 m) ---
    let r_ground = make_base_ring(0.00, 1.24, 0.32);
    let r_plinth_top = make_base_ring(0.18, 1.24, 0.32);
    push_base_band(&mut verts, &mut indices, &r_ground, &r_plinth_top, (0.04, 0.46), (0.54, 0.96), plinth_col, 2);

    // Chiusura inferiore a terra (y = 0.0, normale -Y)
    let bot_c = push_vertex(&mut verts, Vec3::ZERO, Vec3::NEG_Y, [0.25, 0.75], plinth_col, 2);
    for i in 0..8 {
        let j = (i + 1) % 8;
        let vi = push_vertex(&mut verts, r_ground[i], Vec3::NEG_Y, [0.08, 0.92], plinth_col, 2);
        let vj = push_vertex(&mut verts, r_ground[j], Vec3::NEG_Y, [0.42, 0.92], plinth_col, 2);
        if (r_ground[i]).cross(r_ground[j]).y < 0.0 {
            indices.extend_from_slice(&[bot_c, vi, vj]);
        } else {
            indices.extend_from_slice(&[bot_c, vj, vi]);
        }
    }

    // --- PARTE 0 (Alto-SX): CORAZZA SUPERIORE BLU-ACCIAIO CON SMUSSO E GRIGLIE (y = 0.18..0.56) ---
    let r_armor_mid = make_base_ring(0.46, 1.21, 0.31);
    let r_armor_top = make_base_ring(0.56, 1.06, 0.28);
    push_base_band(&mut verts, &mut indices, &r_plinth_top, &r_armor_mid, (0.04, 0.46), (0.14, 0.46), armor_col, 0);
    push_base_band(&mut verts, &mut indices, &r_armor_mid, &r_armor_top, (0.04, 0.46), (0.04, 0.18), armor_col, 0);

    // Copertura superiore piatta della base (y = 0.56, normale +Y)
    let top_c = push_vertex(&mut verts, Vec3::new(0.0, 0.56, 0.0), Vec3::Y, [0.25, 0.25], armor_col, 0);
    for i in 0..8 {
        let j = (i + 1) % 8;
        let uvi = [0.25 + (r_armor_top[i].x / 1.15) * 0.20, 0.25 + (r_armor_top[i].z / 1.15) * 0.20];
        let uvj = [0.25 + (r_armor_top[j].x / 1.15) * 0.20, 0.25 + (r_armor_top[j].z / 1.15) * 0.20];
        let vi = push_vertex(&mut verts, r_armor_top[i], Vec3::Y, uvi, armor_col, 0);
        let vj = push_vertex(&mut verts, r_armor_top[j], Vec3::Y, uvj, armor_col, 0);
        if (r_armor_top[i] - Vec3::new(0.0, 0.56, 0.0))
            .cross(r_armor_top[j] - Vec3::new(0.0, 0.56, 0.0))
            .y
            > 0.0
        {
            indices.extend_from_slice(&[top_c, vi, vj]);
        } else {
            indices.extend_from_slice(&[top_c, vj, vi]);
        }
    }

    // 4 griglie di ventilazione sporgenti sui 4 lati principali della corazza base
    for (cx, cz, hx, hz) in [
        (0.0_f32, 1.21_f32, 0.46_f32, 0.05_f32),
        (0.0, -1.21, 0.46, 0.05),
        (1.21, 0.0, 0.05, 0.46),
        (-1.21, 0.0, 0.05, 0.46),
    ] {
        push_box_part(
            &mut verts, &mut indices,
            Vec3::new(cx, 0.35, cz),
            Vec3::new(hx, 0.12, hz),
            [0.56, 0.56], [0.94, 0.94],
            gear_col, 3,
        );
    }

    // --- PARTE 1 (Alto-DX): ANELLO GIREVOLE + COLONNA VERTICALE ALTA OTTAGONALE ---
    // Anello rotante circolare largo alla base della colonna
    push_mini_cyl_y_closed(
        &mut verts, &mut indices,
        0.0, 0.0, 0.56, 0.65, 0.68, 0.62, 12,
        [0.54, 0.04], [0.96, 0.46], mast_col, 1,
    );
    // Zoccolo cilindrico inferiore della colonna (con spie luminose)
    push_mini_cyl_y_closed(
        &mut verts, &mut indices,
        0.0, 0.0, 0.65, 0.90, 0.36, 0.28, 8,
        [0.54, 0.04], [0.96, 0.46], mast_col, 1,
    );
    // Colonna verticale alta ottagonale (y = 0.86..TURRET_MOUNT_HIGH_Y, r = 0.17 m):
    // termina proprio in cima alla quota del cannone superiore per consentirgli l'alzo fino a +90 gradi!
    push_mini_cyl_y_closed(
        &mut verts, &mut indices,
        0.0, 0.0, 0.86, TURRET_MOUNT_HIGH_Y, 0.17, 0.17, 8,
        [0.54, 0.04], [0.96, 0.46], mast_col, 1,
    );

    // --- PARTE 3 (Basso-DX): DUE COLLARI SNODO 360 GRADI (BASSO & IN CIMA) + PISTONI BASE ---
    // Collare inferiore attorno alla colonna (slot basso, alzo limitato dalla colonna sopra)
    push_mini_cyl_y_closed(
        &mut verts, &mut indices,
        0.0, 0.0, TURRET_MOUNT_LOW_Y - 0.11, TURRET_MOUNT_LOW_Y + 0.11, 0.205, 0.205, 12,
        [0.54, 0.54], [0.96, 0.96], gear_col, 3,
    );
    // Collare/sede superiore posto esattamente IN CIMA alla colonna (slot alto, libero fino a +90 gradi!)
    push_mini_cyl_y_closed(
        &mut verts, &mut indices,
        0.0, 0.0, TURRET_MOUNT_HIGH_Y - 0.14, TURRET_MOUNT_HIGH_Y + 0.02, 0.205, 0.19, 12,
        [0.54, 0.54], [0.96, 0.96], gear_col, 3,
    );

    // Due pistoni idraulici compatti alla base della colonna (sotto la quota del cannone basso!)
    for sign in [-1.0_f32, 1.0_f32] {
        push_mini_cyl_y_closed(
            &mut verts, &mut indices,
            0.0, sign * 0.34, 0.65, 0.96, 0.056, 0.056, 6,
            [0.54, 0.54], [0.96, 0.96], gear_col, 3,
        );
        push_mini_cyl_y_closed(
            &mut verts, &mut indices,
            0.0, sign * 0.34, 0.96, 1.16, 0.032, 0.032, 6,
            [0.06, 0.56], [0.44, 0.94], plinth_col, 2,
        );
        push_box_part(
            &mut verts, &mut indices,
            Vec3::new(0.0, 1.16, sign * 0.26),
            Vec3::new(0.070, 0.058, 0.085),
            [0.56, 0.56], [0.94, 0.94],
            gear_col, 3,
        );
    }

    MeshData {
        vertices: verts,
        indices,
        parts: vec![
            PartInfo {
                id: 0,
                name: "Corazza Base (Alto-SX)".to_string(),
                ui_color: [105, 165, 225],
            },
            PartInfo {
                id: 1,
                name: "Colonna Alta (Alto-DX)".to_string(),
                ui_color: [155, 180, 210],
            },
            PartInfo {
                id: 2,
                name: "Zoccolo Chiaro (Basso-SX)".to_string(),
                ui_color: [195, 225, 245],
            },
            PartInfo {
                id: 3,
                name: "Collari 360 & Pistoni (Basso-DX)".to_string(),
                ui_color: [240, 190, 110],
            },
        ],
    }
}

/// Costruisce l'oggetto 3D 'cannone' dedotto da `immagini/torretta-e-cannone/cannone.png`:
/// - `recoil_with_flame = false` -> `cannone`: canna piena (z = +2.06), SENZA fiamma
/// - `recoil_with_flame = true`  -> `cannone_rinculo`: stessa culatta fissa, canna arretrata di 0.32 m
///   (z = +1.74) per simulare il rinculo + vampa/fiamma laser rosso-arancio-bianco!
/// - Orientamento: 1 unita = 1 metro, pivot in (0, 0, 0), direzione sparo +Z, alto +Y.
fn build_laser_cannon(recoil_with_flame: bool) -> MeshData {
    let mut verts = Vec::new();
    let mut indices = Vec::new();

    let armor_col = [0.24, 0.35, 0.47, 1.0];
    let light_col = [0.68, 0.76, 0.83, 1.0];
    let muzzle_col = [0.42, 0.46, 0.52, 1.0];
    let flame_col = [1.00, 0.45, 0.14, 1.0];

    let recoil_shift = if recoil_with_flame { 0.32_f32 } else { 0.0_f32 };

    // Sezione ottagonale smussata per la culatta e la canna (8 punti CCW visti da +Z)
    let make_oct = |z: f32, wx: f32, hy: f32, bx: f32, by: f32| -> [Vec3; 8] {
        [
            Vec3::new(wx - bx, hy, z),
            Vec3::new(-(wx - bx), hy, z),
            Vec3::new(-wx, hy - by, z),
            Vec3::new(-wx, -(hy - by), z),
            Vec3::new(-(wx - bx), -hy, z),
            Vec3::new(wx - bx, -hy, z),
            Vec3::new(wx, -(hy - by), z),
            Vec3::new(wx, hy - by, z),
        ]
    };

    let push_oct_loft = |verts: &mut Vec<TexturedVertex>,
                         indices: &mut Vec<u32>,
                         sections: &[[Vec3; 8]],
                         v_stops: &[f32],
                         u_range: (f32, f32),
                         col: [f32; 4],
                         pid: u32| {
        for si in 0..(sections.len() - 1) {
            let rear = sections[si];
            let front = sections[si + 1];
            let z_mid = (rear[0].z + front[0].z) * 0.5;
            let axis = Vec3::new(0.0, 0.0, z_mid);
            for ei in 0..8 {
                let ej = (ei + 1) % 8;
                let u0 = u_range.0 + (ei as f32 / 8.0) * (u_range.1 - u_range.0);
                let u1 = u_range.0 + ((ei + 1) as f32 / 8.0) * (u_range.1 - u_range.0);
                let mid = (rear[ei] + rear[ej] + front[ei] + front[ej]) * 0.25;
                push_quad_outward(
                    verts, indices,
                    rear[ei], rear[ej], front[ej], front[ei],
                    [u0, v_stops[si]], [u1, v_stops[si]], [u1, v_stops[si + 1]], [u0, v_stops[si + 1]],
                    mid - axis, col, pid,
                );
            }
        }
    };

    // --- PARTE 0 (Alto-SX): CULATTA APERTA A FORCELLA SUL RETRO + CORPO + CANNA BLU-ACCIAIO ---
    // Culatta posteriore APERTA al centro (corridoio libero |x| < 0.21 sul retro -Z e sotto -Y):
    // permette al cannone superiore in cima alla colonna (r = 0.17 m) di alzarsi fino a +90 gradi in verticale
    // facendo passare la colonna liberamente dentro la forcella posteriore senza compenetrazioni!
    for sign in [-1.0_f32, 1.0_f32] {
        // Guancia laterale corazzata blu-acciaio (sinistra e destra, |x| in 0.21..0.34, z in -0.66..+0.34)
        push_box_part(
            &mut verts, &mut indices,
            Vec3::new(sign * 0.275, 0.02, -0.16),
            Vec3::new(0.065, 0.24, 0.50),
            [0.04, 0.12], [0.46, 0.46],
            armor_col, 0,
        );
        // Contro-flangia posteriore chiara all'estremita di ciascuna guancia (lascia il centro aperto!)
        push_box_part(
            &mut verts, &mut indices,
            Vec3::new(sign * 0.275, 0.02, -0.70),
            Vec3::new(0.055, 0.20, 0.04),
            [0.56, 0.08], [0.94, 0.42],
            light_col, 1,
        );
        // Bordo inferiore chiaro sotto ciascuna guancia (stile bicolore di cannone.png, canale centrale aperto)
        push_box_part(
            &mut verts, &mut indices,
            Vec3::new(sign * 0.275, -0.25, -0.10),
            Vec3::new(0.055, 0.045, 0.44),
            [0.56, 0.08], [0.94, 0.42],
            light_col, 1,
        );
        // Modulo laterale esterno sulla guancia della culatta
        push_box_part(
            &mut verts, &mut indices,
            Vec3::new(sign * 0.35, 0.02, -0.34),
            Vec3::new(0.025, 0.12, 0.16),
            [0.56, 0.08], [0.94, 0.42],
            light_col, 1,
        );
    }

    // Ponte dorsale superiore che unisce le due guance (+Y >= 0.22: a +90 gradi resta dietro la colonna!)
    push_box_part(
        &mut verts, &mut indices,
        Vec3::new(0.0, 0.265, -0.14),
        Vec3::new(0.32, 0.045, 0.48),
        [0.06, 0.10], [0.44, 0.44],
        armor_col, 0,
    );
    // Vano cavi superiore sul ponte della culatta
    push_box_part(
        &mut verts, &mut indices,
        Vec3::new(0.0, 0.315, -0.24),
        Vec3::new(0.18, 0.02, 0.28),
        [0.56, 0.16], [0.94, 0.36],
        light_col, 1,
    );

    // Blocco anteriore chiuso davanti alla sfera (z = +0.28..+0.64: a +90 gradi sale sopra la colonna!)
    let front_breech_secs: [[Vec3; 8]; 2] = [
        make_oct(0.28, 0.25, 0.24, 0.07, 0.07),
        make_oct(0.64, 0.16, 0.17, 0.05, 0.05),
    ];
    push_oct_loft(&mut verts, &mut indices, &front_breech_secs, &[0.24, 0.12], (0.04, 0.46), armor_col, 0);
    // Paratia posteriore del blocco anteriore (z = 0.28, guarda verso la sfera / -Z)
    let fb_c = push_vertex(&mut verts, Vec3::new(0.0, 0.0, 0.28), Vec3::NEG_Z, [0.25, 0.25], armor_col, 0);
    for ei in 0..8 {
        let ej = (ei + 1) % 8;
        let vi = push_vertex(&mut verts, front_breech_secs[0][ei], Vec3::NEG_Z, [0.08, 0.42], armor_col, 0);
        let vj = push_vertex(&mut verts, front_breech_secs[0][ej], Vec3::NEG_Z, [0.42, 0.42], armor_col, 0);
        indices.extend_from_slice(&[fb_c, vj, vi]);
    }

    // Canna ottagonale mobile (arretra di recoil_shift quando spara!)
    let barrel_end = 1.72 - recoil_shift;
    let barrel_secs: [[Vec3; 8]; 2] = [
        make_oct(0.58, 0.125, 0.135, 0.042, 0.042),
        make_oct(barrel_end, 0.118, 0.128, 0.040, 0.040),
    ];
    push_oct_loft(&mut verts, &mut indices, &barrel_secs, &[0.24, 0.04], (0.04, 0.46), armor_col, 0);

    // --- PARTE 1 (Alto-DX): CARENA ANTERIORE CHIARA, SLITTA SUPERIORE & CONDOTTI ---
    // Carena ventrale affusolata sotto la parte anteriore della canna (tutta a z >= 0.34, libera dalla colonna!)
    let under_fin = [
        Vec3::new(0.0, -0.14, 0.34),
        Vec3::new(0.0, -0.24, 0.38),
        Vec3::new(0.0, -0.20, 0.96 - recoil_shift * 0.4),
        Vec3::new(0.0, -0.11, 1.12 - recoil_shift * 0.4),
    ];
    push_solid_slab(
        &mut verts, &mut indices,
        under_fin, Vec3::new(0.08, 0.0, 0.0),
        [0.56, 0.08], [0.94, 0.42],
        light_col, 1,
    );

    // Slitta dorsale chiara inclinata sopra il raccordo canna
    let top_rail = [
        Vec3::new(0.0, 0.24, 0.28),
        Vec3::new(0.0, 0.18, 0.28),
        Vec3::new(0.0, 0.12, 0.94 - recoil_shift * 0.35),
        Vec3::new(0.0, 0.19, 0.80 - recoil_shift * 0.35),
    ];
    push_solid_slab(
        &mut verts, &mut indices,
        top_rail, Vec3::new(0.085, 0.0, 0.0),
        [0.56, 0.08], [0.94, 0.42],
        light_col, 1,
    );

    // --- PARTE 2 (Basso-SX): SFERA DI GIUNTURA SUL PIVOT (0,0,0) + MANICOTTO VOLATA ---
    // Giunto sferico meccanico (r = 0.29 m) centrato sul pivot (0,0,0) dentro la forcella aperta:
    // abbraccia la colonna (r = 0.17 m) permettendo rotazione 360 gradi e alzo verticale a +90 gradi!
    push_uv_sphere_part(
        &mut verts,
        &mut indices,
        Vec3::ZERO,
        0.29,
        14,
        9,
        [0.04, 0.54],
        [0.46, 0.96],
        muzzle_col,
        2,
    );
    // Anello equatoriale di collegamento tra la sfera e le due guance
    push_mini_cyl_z(
        &mut verts,
        &mut indices,
        0.0,
        0.0,
        -0.05,
        0.05,
        0.305,
        0.305,
        12,
        [0.06, 0.56],
        [0.44, 0.94],
        muzzle_col,
        2,
    );

    let muzzle_z = 2.06 - recoil_shift;
    let muzzle_secs: [[Vec3; 8]; 3] = [
        make_oct(barrel_end - 0.02, 0.145, 0.155, 0.050, 0.050),
        make_oct(muzzle_z - 0.04, 0.145, 0.155, 0.050, 0.050),
        make_oct(muzzle_z, 0.125, 0.135, 0.042, 0.042),
    ];
    push_oct_loft(&mut verts, &mut indices, &muzzle_secs, &[0.96, 0.62, 0.54], (0.04, 0.46), muzzle_col, 2);

    // Chiusura bocca anteriore (+Z)
    let bore_uv_c = if recoil_with_flame { [0.75, 0.75] } else { [0.25, 0.75] };
    let bore_col = if recoil_with_flame { flame_col } else { muzzle_col };
    let bore_pid = if recoil_with_flame { 3 } else { 2 };
    let mc = push_vertex(&mut verts, Vec3::new(0.0, 0.0, muzzle_z), Vec3::Z, bore_uv_c, bore_col, bore_pid);
    for ei in 0..8 {
        let ej = (ei + 1) % 8;
        let uv_e = if recoil_with_flame { [0.60, 0.90] } else { [0.10, 0.90] };
        let vi = push_vertex(&mut verts, muzzle_secs[2][ei], Vec3::Z, uv_e, bore_col, bore_pid);
        let vj = push_vertex(&mut verts, muzzle_secs[2][ej], Vec3::Z, uv_e, bore_col, bore_pid);
        indices.extend_from_slice(&[mc, vi, vj]);
    }

    // --- PARTE 3 (Basso-DX): FIAMMA / VAMPA LASER INCANDESCENTE (solo nella variante rinculo!) ---
    if recoil_with_flame {
        let fz0 = muzzle_z - 0.02;
        // 1. Nucleo bulboso bianco-giallo-arancio appena fuori dalla bocca
        push_mini_cyl_z(
            &mut verts, &mut indices,
            0.0, 0.0, fz0, fz0 + 0.22, 0.085, 0.135, 8,
            [0.54, 0.54], [0.96, 0.74], flame_col, 3,
        );
        // 2. Dardo / cono laser affusolato che si estende verso +Z
        push_mini_cyl_z(
            &mut verts, &mut indices,
            0.0, 0.0, fz0 + 0.18, fz0 + 1.18, 0.125, 0.012, 8,
            [0.54, 0.62], [0.96, 0.96], flame_col, 3,
        );
        // 3. Quattro lingue/alette di vampa incrociate attorno alla bocca (effetto flash 3D)
        for angle_deg in [0.0_f32, 45.0, 90.0, 135.0] {
            let a = angle_deg.to_radians();
            let dir = Vec3::new(a.cos(), a.sin(), 0.0);
            let perp = Vec3::new(-a.sin(), a.cos(), 0.0) * 0.014;
            let flare_quad = [
                dir * 0.02 + Vec3::new(0.0, 0.0, fz0 + 0.02),
                dir * 0.25 + Vec3::new(0.0, 0.0, fz0 + 0.16),
                dir * 0.14 + Vec3::new(0.0, 0.0, fz0 + 0.46),
                dir * 0.02 + Vec3::new(0.0, 0.0, fz0 + 0.54),
            ];
            push_solid_slab(
                &mut verts, &mut indices,
                flare_quad, perp,
                [0.56, 0.56], [0.94, 0.94],
                flame_col, 3,
            );
            // Ala opposta simmetrica (-dir)
            let flare_opp = [
                -dir * 0.02 + Vec3::new(0.0, 0.0, fz0 + 0.02),
                -dir * 0.25 + Vec3::new(0.0, 0.0, fz0 + 0.16),
                -dir * 0.14 + Vec3::new(0.0, 0.0, fz0 + 0.46),
                -dir * 0.02 + Vec3::new(0.0, 0.0, fz0 + 0.54),
            ];
            push_solid_slab(
                &mut verts, &mut indices,
                flare_opp, perp,
                [0.56, 0.56], [0.94, 0.94],
                flame_col, 3,
            );
        }
    }

    let mut parts = vec![
        PartInfo {
            id: 0,
            name: "Culatta & Canna (Alto-SX)".to_string(),
            ui_color: [105, 165, 225],
        },
        PartInfo {
            id: 1,
            name: "Slitta & Cavi (Alto-DX)".to_string(),
            ui_color: [195, 225, 245],
        },
        PartInfo {
            id: 2,
            name: "Sfera Snodo & Volata (Basso-SX)".to_string(),
            ui_color: [165, 180, 200],
        },
    ];
    if recoil_with_flame {
        parts.push(PartInfo {
            id: 3,
            name: "Fiamma Laser (Basso-DX)".to_string(),
            ui_color: [255, 130, 60],
        });
    }

    MeshData {
        vertices: verts,
        indices,
        parts,
    }
}

/// Appende una mesh trasformata (traslazione + rotazione) dentro i buffer di destinazione.
fn append_transformed_mesh(
    dst_verts: &mut Vec<TexturedVertex>,
    dst_indices: &mut Vec<u32>,
    src: &MeshData,
    xform: Mat4,
    remap_turret_uv: bool,
) {
    let base = dst_verts.len() as u32;
    for v in &src.vertices {
        let p = xform.transform_point3(Vec3::from(v.position));
        let n = xform
            .transform_vector3(Vec3::from(v.normal))
            .normalize_or_zero();
        let (uv, part_id) = if remap_turret_uv {
            // Rimappa i quadranti di `turret_base_atlas` nei quadranti equivalenti di `laser_cannon_atlas`:
            // 0 (Corazza blu Alto-SX) -> 0 (Alto-SX)
            // 2 (Zoccolo chiaro Basso-SX) -> 1 (Alto-DX grigio chiaro)
            // 1, 3 (Colonna & collari metallo) -> 2 (Basso-SX acciaio grigio)
            match v.part_id {
                0 => (v.uv, 0),
                2 => ([v.uv[0] + 0.50, v.uv[1] - 0.50], 1),
                1 => ([v.uv[0] - 0.50, v.uv[1] + 0.50], 2),
                _ => ([v.uv[0] - 0.50, v.uv[1]], 2),
            }
        } else {
            (v.uv, v.part_id)
        };
        dst_verts.push(TexturedVertex {
            position: p.to_array(),
            normal: if n.length_squared() > 0.0001 {
                n.to_array()
            } else {
                [0.0, 1.0, 0.0]
            },
            uv,
            color: v.color,
            part_id,
            _pad: [0; 3],
        });
    }
    for &idx in &src.indices {
        dst_indices.push(base + idx);
    }
}

/// Anteprima combinata della torretta alta con 2 cannoni montati alle due quote (`1.60 m` e `3.85 m`)
/// tramite le loro sfere di giuntura, orientati a yaw/pitch indipendenti (uno a riposo, uno in rinculo + fiamma).
fn build_turret_assembly() -> MeshData {
    let mut verts = Vec::new();
    let mut indices = Vec::new();

    let turret = build_turret_base();
    let cannon_idle = build_laser_cannon(false);
    let cannon_firing = build_laser_cannon(true);

    // 1. Torretta a terra in (0, 0, 0)
    append_transformed_mesh(&mut verts, &mut indices, &turret, Mat4::IDENTITY, true);

    // 2. Cannone inferiore (slot basso y = 1.65 m): alzo moderato (limitato dalla colonna sopra), senza fiamma
    let low_xf = Mat4::from_translation(Vec3::new(0.0, TURRET_MOUNT_LOW_Y, 0.0))
        * Mat4::from_rotation_y(-0.55)
        * Mat4::from_rotation_x(-0.48);
    append_transformed_mesh(&mut verts, &mut indices, &cannon_idle, low_xf, false);

    // 3. Cannone superiore IN CIMA alla colonna (y = 4.35 m): alzato quasi in verticale (+82 gradi!)
    //    per mostrare la colonna che entra pulita dentro la culatta posteriore aperta a forcella!
    let high_xf = Mat4::from_translation(Vec3::new(0.0, TURRET_MOUNT_HIGH_Y, 0.0))
        * Mat4::from_rotation_y(0.75)
        * Mat4::from_rotation_x(-1.43);
    append_transformed_mesh(&mut verts, &mut indices, &cannon_firing, high_xf, false);

    MeshData {
        vertices: verts,
        indices,
        parts: vec![
            PartInfo {
                id: 0,
                name: "Corazza & Canne (Alto-SX)".to_string(),
                ui_color: [105, 165, 225],
            },
            PartInfo {
                id: 1,
                name: "Zoccolo & Slitte (Alto-DX)".to_string(),
                ui_color: [195, 225, 245],
            },
            PartInfo {
                id: 2,
                name: "Colonna, Sfere & Volate (Basso-SX)".to_string(),
                ui_color: [165, 180, 200],
            },
            PartInfo {
                id: 3,
                name: "Fiamma Laser (Basso-DX)".to_string(),
                ui_color: [255, 130, 60],
            },
        ],
    }
}

/// Costruisce un Caccia Alieno stilizzato e simmetrico ispirato a `immagini/caccia/caccia-alieno.jpg`,
/// senza fiamme/getti dei propulsori (solo ugelli metallici puliti).
/// - Orientamento: 1 unita = 1 metro, centro in (0,0,0), muso e armi lungo +Z, alto +Y.
/// - 4 parti su singolo PNG (quadranti):
///   0: Scafo corazzato verde oliva (Alto-SX)
///   1: Piastra muso con sensori rosso/ambra (Alto-DX)
///   2: Ali spioventi & pod motore con pinne (Basso-SX)
///   3: Cannoni, prese anteriori e ugelli metallici senza fiamme (Basso-DX)
fn build_alien_fighter() -> MeshData {
    let mut verts = Vec::new();
    let mut indices = Vec::new();

    let hull_col = [0.30, 0.38, 0.27, 1.0];
    let sensor_col = [0.14, 0.16, 0.14, 1.0];
    let wing_col = [0.34, 0.42, 0.30, 1.0];
    let metal_col = [0.22, 0.25, 0.27, 1.0];

    // --- PARTE 0: SCAFO CENTRALE SFACCETTATO (4 sezioni esagonali lungo Z, ordine CCW visto da +Z) ---
    let make_hex = |z: f32, top_x: f32, top_y: f32, mid_x: f32, mid_y: f32, bot_x: f32, bot_y: f32| -> [Vec3; 6] {
        [
            Vec3::new(top_x, top_y, z),   // 0: Alto-DX
            Vec3::new(-top_x, top_y, z),  // 1: Alto-SX
            Vec3::new(-mid_x, mid_y, z),  // 2: Lato-SX
            Vec3::new(-bot_x, bot_y, z),  // 3: Basso-SX
            Vec3::new(bot_x, bot_y, z),   // 4: Basso-DX
            Vec3::new(mid_x, mid_y, z),   // 5: Lato-DX
        ]
    };

    let sections: [[Vec3; 6]; 4] = [
        make_hex(-0.92, 0.22, 0.32, 0.42, 0.10, 0.26, -0.14), // coda
        make_hex(-0.18, 0.34, 0.50, 0.66, 0.16, 0.44, -0.26), // dorso corazzato alto
        make_hex(0.50, 0.26, 0.40, 0.56, 0.06, 0.34, -0.22),  // spalle frontali
        make_hex(0.94, 0.18, 0.22, 0.32, -0.02, 0.20, -0.18), // cornice muso
    ];
    let v_stops = [0.46_f32, 0.31, 0.17, 0.04];

    for si in 0..3 {
        let rear = sections[si];
        let front = sections[si + 1];
        let vr = v_stops[si];
        let vf = v_stops[si + 1];
        let z_mid = (rear[0].z + front[0].z) * 0.5;
        let hull_axis = Vec3::new(0.0, 0.06, z_mid);

        for ei in 0..6 {
            let ej = (ei + 1) % 6;
            let u0 = 0.04 + (ei as f32 / 6.0) * 0.42;
            let u1 = 0.04 + ((ei + 1) as f32 / 6.0) * 0.42;
            let face_center = (rear[ei] + rear[ej] + front[ei] + front[ej]) * 0.25;
            push_quad_outward(
                &mut verts,
                &mut indices,
                rear[ei],
                rear[ej],
                front[ej],
                front[ei],
                [u0, vr],
                [u1, vr],
                [u1, vf],
                [u0, vf],
                face_center - hull_axis,
                hull_col,
                0,
            );
        }
    }

    // Chiusura posteriore dello scafo (z = -0.92, normale -Z)
    let rear_sec = sections[0];
    let rear_c = push_vertex(&mut verts, Vec3::new(0.0, 0.09, -0.92), Vec3::NEG_Z, [0.25, 0.42], hull_col, 0);
    for ei in 0..6 {
        let ej = (ei + 1) % 6;
        let vi = push_vertex(&mut verts, rear_sec[ei], Vec3::NEG_Z, [0.10, 0.44], hull_col, 0);
        let vj = push_vertex(&mut verts, rear_sec[ej], Vec3::NEG_Z, [0.40, 0.44], hull_col, 0);
        indices.extend_from_slice(&[rear_c, vj, vi]);
    }

    // --- PARTE 1: PIASTRA MUSO SCURA CON SENSORI ROSSO/AMBRA (Alto-DX) ---
    let nose_back = sections[3];
    let nose_front = make_hex(1.03, 0.14, 0.18, 0.25, -0.02, 0.15, -0.14);
    let nose_axis = Vec3::new(0.0, 0.02, 0.98);
    for ei in 0..6 {
        let ej = (ei + 1) % 6;
        let mid = (nose_back[ei] + nose_back[ej] + nose_front[ei] + nose_front[ej]) * 0.25;
        push_quad_outward(
            &mut verts,
            &mut indices,
            nose_back[ei],
            nose_back[ej],
            nose_front[ej],
            nose_front[ei],
            [0.56, 0.44],
            [0.94, 0.44],
            [0.90, 0.08],
            [0.60, 0.08],
            mid - nose_axis,
            sensor_col,
            1,
        );
    }
    // Faccia frontale dei sensori (+Z): mappa (x, y) direttamente sul quadrante Alto-DX
    let nose_uv = |p: Vec3| -> [f32; 2] {
        let u = 0.75 + (p.x / 0.28).clamp(-1.0, 1.0) * 0.19;
        let v = 0.25 - ((p.y - 0.02) / 0.20).clamp(-1.0, 1.0) * 0.19;
        [u, v]
    };
    let nc = push_vertex(&mut verts, Vec3::new(0.0, 0.02, 1.04), Vec3::Z, [0.75, 0.25], sensor_col, 1);
    for ei in 0..6 {
        let ej = (ei + 1) % 6;
        let vi = push_vertex(&mut verts, nose_front[ei], Vec3::Z, nose_uv(nose_front[ei]), sensor_col, 1);
        let vj = push_vertex(&mut verts, nose_front[ej], Vec3::Z, nose_uv(nose_front[ej]), sensor_col, 1);
        indices.extend_from_slice(&[nc, vi, vj]);
    }

    // --- PARTE 2: ALI SPIOVENTI + POD MOTORE SIMMETRICI + PINNE (Basso-SX) ---
    for sign in [-1.0_f32, 1.0_f32] {
        // Ala principale inclinata verso il basso
        let wing_corners = [
            Vec3::new(sign * 0.50, 0.22, -0.36), // radice posteriore
            Vec3::new(sign * 0.52, 0.20, 0.28),  // radice anteriore
            Vec3::new(sign * 1.54, -0.30, 0.34), // punta anteriore
            Vec3::new(sign * 1.50, -0.32, -0.08), // punta posteriore
        ];
        push_solid_slab(
            &mut verts,
            &mut indices,
            wing_corners,
            Vec3::new(0.0, 0.045, 0.0),
            [0.04, 0.54],
            [0.46, 0.96],
            wing_col,
            2,
        );

        // Piccola carenatura/spalla superiore alla radice dell'ala
        let shoulder_corners = [
            Vec3::new(sign * 0.38, 0.36, -0.32),
            Vec3::new(sign * 0.38, 0.34, 0.22),
            Vec3::new(sign * 0.88, 0.14, 0.14),
            Vec3::new(sign * 0.84, 0.16, -0.28),
        ];
        push_solid_slab(
            &mut verts,
            &mut indices,
            shoulder_corners,
            Vec3::new(0.0, 0.035, 0.0),
            [0.06, 0.06],
            [0.44, 0.44],
            hull_col,
            0,
        );

        // Staffa/aletta verticale sotto la punta dell'ala
        push_box_part(
            &mut verts,
            &mut indices,
            Vec3::new(sign * 1.53, -0.40, 0.16),
            Vec3::new(0.035, 0.09, 0.14),
            [0.08, 0.60],
            [0.42, 0.90],
            wing_col,
            2,
        );

        // Pod/gondola motore compatto sotto l'ala (simmetrico SX e DX)
        push_mini_cyl_z(
            &mut verts,
            &mut indices,
            sign * 0.88,
            -0.24,
            -0.44,
            0.24,
            0.15,
            0.12,
            6,
            [0.06, 0.56],
            [0.44, 0.94],
            wing_col,
            2,
        );
        // Ogiva anteriore del pod
        push_mini_cyl_z(
            &mut verts,
            &mut indices,
            sign * 0.88,
            -0.24,
            0.24,
            0.38,
            0.12,
            0.05,
            6,
            [0.06, 0.56],
            [0.44, 0.94],
            wing_col,
            2,
        );

        // Pinna ventrale inclinata sotto ciascun pod motore
        let fin_corners = [
            Vec3::new(sign * 0.88, -0.32, -0.05),
            Vec3::new(sign * 0.88, -0.32, -0.40),
            Vec3::new(sign * 1.06, -0.58, -0.52),
            Vec3::new(sign * 1.04, -0.56, -0.26),
        ];
        push_solid_slab(
            &mut verts,
            &mut indices,
            fin_corners,
            Vec3::new(0.02, 0.0, 0.0),
            [0.08, 0.58],
            [0.42, 0.92],
            wing_col,
            2,
        );
    }

    // --- PARTE 3: ARMI, PRESE FRONTALI & UGELLI METALLICI PULITI (Basso-DX, SENZA FIAMME) ---
    for sign in [-1.0_f32, 1.0_f32] {
        // Cannone lungo sulla punta dell'ala
        push_mini_cyl_z(
            &mut verts, &mut indices,
            sign * 1.54, -0.33, 0.22, 0.94, 0.036, 0.022, 6,
            [0.54, 0.54], [0.96, 0.96], metal_col, 3,
        );
        // Cannoncino interno vicino alla radice alare
        push_mini_cyl_z(
            &mut verts, &mut indices,
            sign * 0.64, -0.04, 0.30, 0.90, 0.038, 0.024, 6,
            [0.54, 0.54], [0.96, 0.96], metal_col, 3,
        );
        // Due tamburi/prese anteriori sotto il muso (dettaglio iconico della foto)
        push_mini_cyl_z(
            &mut verts, &mut indices,
            sign * 0.24, -0.17, 0.54, 0.92, 0.105, 0.095, 6,
            [0.56, 0.56], [0.94, 0.94], metal_col, 3,
        );
        // Ugello propulsore posteriore principale dello scafo (senza getto!)
        push_mini_cyl_z(
            &mut verts, &mut indices,
            sign * 0.22, 0.08, -1.08, -0.88, 0.12, 0.145, 6,
            [0.54, 0.54], [0.96, 0.96], metal_col, 3,
        );
        // Ugello posteriore del pod motore sotto l'ala (senza getto!)
        push_mini_cyl_z(
            &mut verts, &mut indices,
            sign * 0.88, -0.24, -0.56, -0.42, 0.105, 0.13, 6,
            [0.54, 0.54], [0.96, 0.96], metal_col, 3,
        );
        // Piccolo ugello ventrale di sollevamento sotto la pancia (senza getto!)
        push_mini_cyl_y(
            &mut verts, &mut indices,
            sign * 0.22, -0.16, -0.34, -0.22, 0.08, 0.068, 6,
            [0.54, 0.54], [0.96, 0.96], metal_col, 3,
        );
    }

    MeshData {
        vertices: verts,
        indices,
        parts: vec![
            PartInfo {
                id: 0,
                name: "Scafo (Alto-SX)".to_string(),
                ui_color: [145, 205, 130],
            },
            PartInfo {
                id: 1,
                name: "Muso Sensori (Alto-DX)".to_string(),
                ui_color: [255, 115, 95],
            },
            PartInfo {
                id: 2,
                name: "Ali & Pod (Basso-SX)".to_string(),
                ui_color: [120, 220, 175],
            },
            PartInfo {
                id: 3,
                name: "Armi & Ugelli (Basso-DX)".to_string(),
                ui_color: [155, 185, 225],
            },
        ],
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
/// Parallelepipedo pieno ultra-semplice (1 unita = 1 metro):
/// - Lunghezza 2.0 m lungo +Z (da z = 0.0 a z = 2.0)
/// - Larghezza 0.3 m lungo X (da -0.15 a +0.15)
/// - Altezza   0.1 m lungo Y (da -0.05 a +0.05)
/// - 24 vertici, 12 triangoli, 6 colori esatti mappati su griglia 3x2:
///   Sopra #550000ff, Destra #005500ff, Sotto #000055ff, Sinistra #555500ff,
///   Retro #404040ff, Fronte #606060ff.
fn build_beam_2m() -> MeshData {
    let mut verts = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);

    let hx = 0.15_f32; // larghezza totale 0.3 m
    let hy = 0.05_f32; // altezza totale 0.1 m
    let z0 = 0.0_f32;  // estremita posteriore (pivot)
    let z1 = 2.0_f32;  // estremita anteriore (lunghezza 2.0 m)

    let tile = |col: u32, row: u32| -> ([f32; 2], [f32; 2]) {
        let u0 = col as f32 / 3.0 + 0.02;
        let u1 = (col + 1) as f32 / 3.0 - 0.02;
        let v0 = row as f32 / 2.0 + 0.03;
        let v1 = (row + 1) as f32 / 2.0 - 0.03;
        ([u0, v0], [u1, v1])
    };

    let c = |r: u8, g: u8, b: u8| -> [f32; 4] {
        [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]
    };

    let faces = [
        // 0: Lato Sopra (+Y) -> #550000ff -> col 0, row 0
        (
            Vec3::new(-hx, hy, z1),
            Vec3::new(hx, hy, z1),
            Vec3::new(hx, hy, z0),
            Vec3::new(-hx, hy, z0),
            tile(0, 0),
            c(0x55, 0x00, 0x00),
            0u32,
        ),
        // 1: Lato Destra (+X) -> #005500ff -> col 1, row 0
        (
            Vec3::new(hx, -hy, z1),
            Vec3::new(hx, -hy, z0),
            Vec3::new(hx, hy, z0),
            Vec3::new(hx, hy, z1),
            tile(1, 0),
            c(0x00, 0x55, 0x00),
            1u32,
        ),
        // 2: Lato Sotto (-Y) -> #000055ff -> col 2, row 0
        (
            Vec3::new(-hx, -hy, z0),
            Vec3::new(hx, -hy, z0),
            Vec3::new(hx, -hy, z1),
            Vec3::new(-hx, -hy, z1),
            tile(2, 0),
            c(0x00, 0x00, 0x55),
            2u32,
        ),
        // 3: Lato Sinistra (-X) -> #555500ff -> col 0, row 1
        (
            Vec3::new(-hx, -hy, z0),
            Vec3::new(-hx, -hy, z1),
            Vec3::new(-hx, hy, z1),
            Vec3::new(-hx, hy, z0),
            tile(0, 1),
            c(0x55, 0x55, 0x00),
            3u32,
        ),
        // 4: Estremita Retro (-Z, z = 0.0) -> #404040ff -> col 1, row 1
        (
            Vec3::new(hx, -hy, z0),
            Vec3::new(-hx, -hy, z0),
            Vec3::new(-hx, hy, z0),
            Vec3::new(hx, hy, z0),
            tile(1, 1),
            c(0x40, 0x40, 0x40),
            4u32,
        ),
        // 5: Estremita Fronte (+Z, z = 2.0) -> #606060ff -> col 2, row 1
        (
            Vec3::new(-hx, -hy, z1),
            Vec3::new(hx, -hy, z1),
            Vec3::new(hx, hy, z1),
            Vec3::new(-hx, hy, z1),
            tile(2, 1),
            c(0x60, 0x60, 0x60),
            5u32,
        ),
    ];

    for (p0, p1, p2, p3, (uv_min, uv_max), col, pid) in faces {
        push_quad(
            &mut verts,
            &mut indices,
            p0,
            p1,
            p2,
            p3,
            [uv_min[0], uv_max[1]],
            [uv_max[0], uv_max[1]],
            [uv_max[0], uv_min[1]],
            [uv_min[0], uv_min[1]],
            col,
            pid,
        );
    }

    MeshData {
        vertices: verts,
        indices,
        parts: vec![
            PartInfo { id: 0, name: "Sopra (+Y) #550000".to_string(), ui_color: [220, 80, 80] },
            PartInfo { id: 1, name: "Destra (+X) #005500".to_string(), ui_color: [80, 210, 95] },
            PartInfo { id: 2, name: "Sotto (-Y) #000055".to_string(), ui_color: [95, 130, 245] },
            PartInfo { id: 3, name: "Sinistra (-X) #555500".to_string(), ui_color: [225, 220, 85] },
            PartInfo { id: 4, name: "Retro (-Z) #404040".to_string(), ui_color: [145, 145, 145] },
            PartInfo { id: 5, name: "Fronte (+Z) #606060".to_string(), ui_color: [200, 200, 200] },
        ],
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
/// Esempio didattico ultra-semplice: un semplice 'tubo del gas' fatto di 1 solo cilindro lungo +Z.
/// Con 8 lati produce appena 32 triangoli:
/// - Parte 0: Parete del tubo (1 anello dietro a z=0 + 1 anello davanti a z=length -> 2*N triangoli)
/// - Parte 1: Tappo posteriore (z=0, normale -Z -> N triangoli a ventaglio)
/// - Parte 2: Bocca anteriore (z=length, normale +Z -> N triangoli a ventaglio)
fn build_gas_pipe(segments: u32, params: LaserTubeParams) -> MeshData {
    let mut verts = Vec::new();
    let mut indices = Vec::new();

    let len = params.length.clamp(0.5, 4.0);
    let r = params.radius.clamp(0.06, 0.60);
    let stride = segments + 1;

    let wall_col = [0.62, 0.65, 0.68, 1.0];
    let back_col = [0.35, 0.37, 0.40, 1.0];
    let front_col = [0.18, 0.20, 0.23, 1.0];

    // 1. PARETE LATERALE: due soli anelli (z=0 dietro, z=len davanti)
    let wall_base = verts.len() as u32;
    for (ring_idx, z) in [0.0_f32, len].iter().enumerate() {
        let v = if ring_idx == 0 { 0.96 } else { 0.04 };
        for si in 0..=segments {
            let frac = si as f32 / segments as f32;
            let theta = frac * TAU;
            let (ct, st) = (theta.cos(), theta.sin());
            let pos = Vec3::new(r * ct, r * st, *z);
            let normal = Vec3::new(ct, st, 0.0);
            let u = 0.04 + frac * 0.42;
            push_vertex(&mut verts, pos, normal, [u, v], wall_col, 0);
        }
    }
    for si in 0..segments {
        let a = wall_base + si;
        let b = a + 1;
        let c = a + stride + 1;
        let d = a + stride;
        indices.extend_from_slice(&[a, b, c, a, c, d]);
    }

    // 2. TAPPO POSTERIORE (z = 0, guarda verso -Z) -> Alto-DX del PNG
    let rear_center = push_vertex(&mut verts, Vec3::ZERO, Vec3::NEG_Z, [0.75, 0.25], back_col, 1);
    let rear_ring = verts.len() as u32;
    for si in 0..=segments {
        let theta = (si as f32 / segments as f32) * TAU;
        let (ct, st) = (theta.cos(), theta.sin());
        push_vertex(
            &mut verts,
            Vec3::new(r * ct, r * st, 0.0),
            Vec3::NEG_Z,
            [0.75 + 0.20 * ct, 0.25 + 0.20 * st],
            back_col,
            1,
        );
    }
    for si in 0..segments {
        indices.extend_from_slice(&[rear_center, rear_ring + si + 1, rear_ring + si]);
    }

    // 3. BOCCA ANTERIORE (z = len, guarda verso +Z) -> Basso-DX del PNG
    let front_center = push_vertex(
        &mut verts,
        Vec3::new(0.0, 0.0, len),
        Vec3::Z,
        [0.75, 0.75],
        front_col,
        2,
    );
    let front_ring = verts.len() as u32;
    for si in 0..=segments {
        let theta = (si as f32 / segments as f32) * TAU;
        let (ct, st) = (theta.cos(), theta.sin());
        push_vertex(
            &mut verts,
            Vec3::new(r * ct, r * st, len),
            Vec3::Z,
            [0.75 + 0.20 * ct, 0.75 + 0.20 * st],
            front_col,
            2,
        );
    }
    for si in 0..segments {
        indices.extend_from_slice(&[front_center, front_ring + si, front_ring + si + 1]);
    }

    MeshData {
        vertices: verts,
        indices,
        parts: vec![
            PartInfo {
                id: 0,
                name: "Parete Tubo (Sinistra)".to_string(),
                ui_color: [165, 205, 240],
            },
            PartInfo {
                id: 1,
                name: "Tappo Retro (Alto-DX)".to_string(),
                ui_color: [240, 195, 110],
            },
            PartInfo {
                id: 2,
                name: "Bocca Fronte (Basso-DX)".to_string(),
                ui_color: [120, 235, 185],
            },
        ],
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
/// Costruisce un minimalissimo 'tubo spara laser' pronto per altri programmi (es. RUST-JOYSTICK):
/// - Asse centrale lungo +Z (pivot posteriore in (0, 0, 0), bocca laser in (0, 0, length))
/// - Parte 0: Canna metallica + culatta + slitta superiore +Y (meta sinistra PNG)
/// - Parte 1: Anelli emettitori di energia (quadrante Alto-DX PNG)
/// - Parte 2: Lente emettitore laser frontale (quadrante Basso-DX PNG)
fn build_laser_tube(segments: u32, params: LaserTubeParams) -> MeshData {
    let mut verts = Vec::new();
    let mut indices = Vec::new();

    let len = params.length.clamp(0.5, 4.0);
    let r = params.radius.clamp(0.06, 0.60);
    let stride = segments + 1;

    let barrel_col = [0.34, 0.42, 0.52, 1.0];
    let ring_col = [0.16, 0.88, 0.96, 1.0];
    let lens_col = [0.65, 0.98, 1.00, 1.0];

    // Helper: rivoluzione attorno all'asse +Z (da z posteriore a z anteriore).
    // Con x = rad*cos(theta), y = rad*sin(theta) e theta crescente, (a, b, c) punta verso l'esterno.
    let push_z_lathe = |verts: &mut Vec<TexturedVertex>,
                        indices: &mut Vec<u32>,
                        profile: &[(f32, f32, f32)],
                        uv_u_range: (f32, f32),
                        uv_v_range: (f32, f32),
                        color: [f32; 4],
                        part_id: u32| {
        let rings = profile.len();
        let base = verts.len() as u32;
        for (ri, &(rad, z, v_norm)) in profile.iter().enumerate() {
            let (r_prev, z_prev, _) = profile[ri.saturating_sub(1)];
            let (r_next, z_next, _) = profile[(ri + 1).min(rings - 1)];
            let dr = r_next - r_prev;
            let dz = z_next - z_prev;
            let n_len = (dz * dz + dr * dr).sqrt().max(0.0001);
            let nr = dz / n_len;
            let nz = -dr / n_len;

            for si in 0..=segments {
                let frac = si as f32 / segments as f32;
                let theta = frac * TAU;
                let ct = theta.cos();
                let st = theta.sin();
                let pos = Vec3::new(rad * ct, rad * st, z);
                let normal = Vec3::new(nr * ct, nr * st, nz).normalize_or_zero();
                let u = uv_u_range.0 + frac * (uv_u_range.1 - uv_u_range.0);
                let v = uv_v_range.0 + v_norm * (uv_v_range.1 - uv_v_range.0);
                push_vertex(verts, pos, normal, [u, v], color, part_id);
            }
        }
        for ri in 0..(rings - 1) as u32 {
            for si in 0..segments {
                let a = base + ri * stride + si;
                let b = a + 1;
                let c = a + stride + 1;
                let d = a + stride;
                indices.extend_from_slice(&[a, b, c, a, c, d]);
            }
        }
    };

    // --- PARTE 0: CANNA PRINCIPALE + CULATTA + BOCCA INCASSATA ---
    let barrel_profile: [(f32, f32, f32); 11] = [
        (1.28 * r, 0.00 * len, 1.00), // bordo posteriore culatta
        (1.28 * r, 0.24 * len, 0.76), // corpo culatta
        (1.00 * r, 0.28 * len, 0.71), // raccordo canna
        (1.00 * r, 0.78 * len, 0.24), // canna principale
        (0.96 * r, 0.81 * len, 0.21), // leggero collo
        (1.12 * r, 0.84 * len, 0.17), // collare frontale
        (1.12 * r, 0.95 * len, 0.06), // fascia frontale
        (0.95 * r, 1.00 * len, 0.02), // bordo bocca esterna
        (0.66 * r, 1.00 * len, 0.01), // labbro interno bocca
        (0.62 * r, 0.94 * len, 0.00), // fondo sede lente
        (0.60 * r, 0.94 * len, 0.00), // aggancio lente
    ];
    push_z_lathe(
        &mut verts,
        &mut indices,
        &barrel_profile,
        (0.04, 0.46),
        (0.04, 0.96),
        barrel_col,
        0,
    );

    // Tappo posteriore chiuso a z = 0 (normale -Z)
    let rear_r = 1.28 * r;
    let rear_center = push_vertex(
        &mut verts,
        Vec3::ZERO,
        Vec3::NEG_Z,
        [0.25, 0.92],
        barrel_col,
        0,
    );
    let rear_ring = verts.len() as u32;
    for si in 0..=segments {
        let frac = si as f32 / segments as f32;
        let theta = frac * TAU;
        let pos = Vec3::new(rear_r * theta.cos(), rear_r * theta.sin(), 0.0);
        push_vertex(
            &mut verts,
            pos,
            Vec3::NEG_Z,
            [0.04 + frac * 0.42, 0.96],
            barrel_col,
            0,
        );
    }
    for si in 0..segments {
        indices.extend_from_slice(&[rear_center, rear_ring + si + 1, rear_ring + si]);
    }

    // Minimalissima slitta/mirino superiore (+Y) sulla culatta per riconoscere subito l'alto
    push_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(0.0, 1.32 * r, 0.14 * len),
        Vec3::new(0.24 * r, 0.14 * r, 0.11 * len),
        [0.08, 0.72],
        [0.42, 0.92],
        barrel_col,
        0,
    );

    // --- PARTE 1: DUE ANELLI EMETTITORI DI ENERGIA (Alto-DX) ---
    let ring_rear: [(f32, f32, f32); 4] = [
        (1.01 * r, 0.32 * len, 1.00),
        (1.13 * r, 0.335 * len, 0.70),
        (1.13 * r, 0.385 * len, 0.30),
        (1.01 * r, 0.40 * len, 0.00),
    ];
    push_z_lathe(
        &mut verts,
        &mut indices,
        &ring_rear,
        (0.54, 0.96),
        (0.04, 0.46),
        ring_col,
        1,
    );

    let ring_front: [(f32, f32, f32); 4] = [
        (1.12 * r, 0.855 * len, 1.00),
        (1.22 * r, 0.870 * len, 0.70),
        (1.22 * r, 0.925 * len, 0.30),
        (1.12 * r, 0.940 * len, 0.00),
    ];
    push_z_lathe(
        &mut verts,
        &mut indices,
        &ring_front,
        (0.54, 0.96),
        (0.04, 0.46),
        ring_col,
        1,
    );

    // --- PARTE 2: LENTE LASER FRONTALE (Basso-DX, disco radiale a centro 0.75, 0.75) ---
    let lens_z_edge = 0.945 * len;
    let lens_z_tip = 0.985 * len;
    let lens_r = 0.63 * r;
    let lens_center = push_vertex(
        &mut verts,
        Vec3::new(0.0, 0.0, lens_z_tip),
        Vec3::Z,
        [0.75, 0.75],
        lens_col,
        2,
    );
    let lens_ring = verts.len() as u32;
    for si in 0..=segments {
        let frac = si as f32 / segments as f32;
        let theta = frac * TAU;
        let ct = theta.cos();
        let st = theta.sin();
        let pos = Vec3::new(lens_r * ct, lens_r * st, lens_z_edge);
        let normal = Vec3::new(0.18 * ct, 0.18 * st, 0.98).normalize();
        let u = 0.75 + 0.21 * ct;
        let v = 0.75 + 0.21 * st;
        push_vertex(&mut verts, pos, normal, [u, v], lens_col, 2);
    }
    for si in 0..segments {
        indices.extend_from_slice(&[lens_center, lens_ring + si, lens_ring + si + 1]);
    }

    MeshData {
        vertices: verts,
        indices,
        parts: vec![
            PartInfo {
                id: 0,
                name: "Canna (Sinistra)".to_string(),
                ui_color: [130, 185, 245],
            },
            PartInfo {
                id: 1,
                name: "Anelli Energia (Alto-DX)".to_string(),
                ui_color: [65, 240, 255],
            },
            PartInfo {
                id: 2,
                name: "Lente Laser (Basso-DX)".to_string(),
                ui_color: [170, 255, 210],
            },
        ],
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
fn push_vertex(
    verts: &mut Vec<TexturedVertex>,
    pos: Vec3,
    normal: Vec3,
    uv: [f32; 2],
    color: [f32; 4],
    part_id: u32,
) -> u32 {
    let idx = verts.len() as u32;
    let n = normal.normalize_or_zero();
    verts.push(TexturedVertex {
        position: pos.to_array(),
        normal: if n.length_squared() > 0.0001 {
            n.to_array()
        } else {
            [0.0, 1.0, 0.0]
        },
        uv,
        color,
        part_id,
        _pad: [0; 3],
    });
    idx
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
fn push_quad(
    verts: &mut Vec<TexturedVertex>,
    indices: &mut Vec<u32>,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    p3: Vec3,
    uv0: [f32; 2],
    uv1: [f32; 2],
    uv2: [f32; 2],
    uv3: [f32; 2],
    color: [f32; 4],
    part_id: u32,
) {
    let normal = (p1 - p0).cross(p2 - p0).normalize_or_zero();
    let i0 = push_vertex(verts, p0, normal, uv0, color, part_id);
    let i1 = push_vertex(verts, p1, normal, uv1, color, part_id);
    let i2 = push_vertex(verts, p2, normal, uv2, color, part_id);
    let i3 = push_vertex(verts, p3, normal, uv3, color, part_id);
    indices.extend_from_slice(&[i0, i1, i2, i0, i2, i3]);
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
fn push_box_part(
    verts: &mut Vec<TexturedVertex>,
    indices: &mut Vec<u32>,
    center: Vec3,
    half: Vec3,
    uv_min: [f32; 2],
    uv_max: [f32; 2],
    color: [f32; 4],
    part_id: u32,
) {
    let (u0, v0) = (uv_min[0], uv_min[1]);
    let (u1, v1) = (uv_max[0], uv_max[1]);
    let (hx, hy, hz) = (half.x, half.y, half.z);

    let faces = [
        // +Z Front
        (
            Vec3::new(-hx, -hy, hz),
            Vec3::new(hx, -hy, hz),
            Vec3::new(hx, hy, hz),
            Vec3::new(-hx, hy, hz),
        ),
        // -Z Back
        (
            Vec3::new(hx, -hy, -hz),
            Vec3::new(-hx, -hy, -hz),
            Vec3::new(-hx, hy, -hz),
            Vec3::new(hx, hy, -hz),
        ),
        // +X Right
        (
            Vec3::new(hx, -hy, hz),
            Vec3::new(hx, -hy, -hz),
            Vec3::new(hx, hy, -hz),
            Vec3::new(hx, hy, hz),
        ),
        // -X Left
        (
            Vec3::new(-hx, -hy, -hz),
            Vec3::new(-hx, -hy, hz),
            Vec3::new(-hx, hy, hz),
            Vec3::new(-hx, hy, -hz),
        ),
        // +Y Top
        (
            Vec3::new(-hx, hy, hz),
            Vec3::new(hx, hy, hz),
            Vec3::new(hx, hy, -hz),
            Vec3::new(-hx, hy, -hz),
        ),
        // -Y Bottom
        (
            Vec3::new(-hx, -hy, -hz),
            Vec3::new(hx, -hy, -hz),
            Vec3::new(hx, -hy, hz),
            Vec3::new(-hx, -hy, hz),
        ),
    ];

    for (a, b, c, d) in faces {
        push_quad(
            verts,
            indices,
            center + a,
            center + b,
            center + c,
            center + d,
            [u0, v1],
            [u1, v1],
            [u1, v0],
            [u0, v0],
            color,
            part_id,
        );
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
/// Costruisce una Sonda Aliena compatta, stilizzata e simmetrica ispirata a
/// `immagini/sonda/sonda-aliena.jpg`, senza fiamme/getti dei propulsori (solo 3 ugelli ventrali puliti).
/// - Orientamento: 1 unita = 1 metro, centro in (0,0,0), muso e cannoncini lungo +Z, alto +Y.
/// - 4 parti su singolo PNG (quadranti):
///   0: Scafo compatto stealth grigio-argento (Alto-SX)
///   1: Piastra muso scura con sensori rosso/ambra (Alto-DX)
///   2: Alette stabilizzatrici corte laterali (Basso-SX)
///   3: Cannoncini laterali, 2 tamburi frontali e 3 ugelli ventrali senza fiamme (Basso-DX)
fn build_alien_probe() -> MeshData {
    let mut verts = Vec::new();
    let mut indices = Vec::new();

    let hull_col = [0.46, 0.50, 0.55, 1.0];
    let sensor_col = [0.12, 0.13, 0.15, 1.0];
    let fin_col = [0.36, 0.40, 0.46, 1.0];
    let metal_col = [0.24, 0.27, 0.31, 1.0];

    let make_hex = |z: f32, top_x: f32, top_y: f32, mid_x: f32, mid_y: f32, bot_x: f32, bot_y: f32| -> [Vec3; 6] {
        [
            Vec3::new(top_x, top_y, z),   // 0: Alto-DX
            Vec3::new(-top_x, top_y, z),  // 1: Alto-SX
            Vec3::new(-mid_x, mid_y, z),  // 2: Lato-SX
            Vec3::new(-bot_x, bot_y, z),  // 3: Basso-SX
            Vec3::new(bot_x, bot_y, z),   // 4: Basso-DX
            Vec3::new(mid_x, mid_y, z),   // 5: Lato-DX
        ]
    };

    // --- PARTE 0: SCAFO COMPATTO BOMBATO SFACCETTATO (4 sezioni esagonali lungo Z) ---
    let sections: [[Vec3; 6]; 4] = [
        make_hex(-0.78, 0.24, 0.30, 0.44, 0.08, 0.28, -0.18), // coda compatta
        make_hex(-0.16, 0.38, 0.52, 0.70, 0.14, 0.48, -0.32), // guscio centrale robusto
        make_hex(0.46, 0.28, 0.42, 0.58, 0.06, 0.38, -0.26),  // spalle anteriori
        make_hex(0.86, 0.19, 0.23, 0.34, -0.02, 0.22, -0.20), // cornice muso
    ];
    let v_stops = [0.46_f32, 0.31, 0.17, 0.04];

    for si in 0..3 {
        let rear = sections[si];
        let front = sections[si + 1];
        let vr = v_stops[si];
        let vf = v_stops[si + 1];
        let z_mid = (rear[0].z + front[0].z) * 0.5;
        let hull_axis = Vec3::new(0.0, 0.06, z_mid);

        for ei in 0..6 {
            let ej = (ei + 1) % 6;
            let u0 = 0.04 + (ei as f32 / 6.0) * 0.42;
            let u1 = 0.04 + ((ei + 1) as f32 / 6.0) * 0.42;
            let face_center = (rear[ei] + rear[ej] + front[ei] + front[ej]) * 0.25;
            push_quad_outward(
                &mut verts,
                &mut indices,
                rear[ei],
                rear[ej],
                front[ej],
                front[ei],
                [u0, vr],
                [u1, vr],
                [u1, vf],
                [u0, vf],
                face_center - hull_axis,
                hull_col,
                0,
            );
        }
    }

    // Chiusura posteriore compatta a z = -0.78
    let rear_sec = sections[0];
    let rear_c = push_vertex(&mut verts, Vec3::new(0.0, 0.06, -0.78), Vec3::NEG_Z, [0.25, 0.42], hull_col, 0);
    for ei in 0..6 {
        let ej = (ei + 1) % 6;
        let vi = push_vertex(&mut verts, rear_sec[ei], Vec3::NEG_Z, [0.10, 0.44], hull_col, 0);
        let vj = push_vertex(&mut verts, rear_sec[ej], Vec3::NEG_Z, [0.40, 0.44], hull_col, 0);
        indices.extend_from_slice(&[rear_c, vj, vi]);
    }

    // --- PARTE 1: PIASTRA MUSO SCURA CON SENSORI ROSSO/AMBRA (Alto-DX) ---
    let nose_back = sections[3];
    let nose_front = make_hex(0.95, 0.15, 0.18, 0.26, -0.02, 0.16, -0.15);
    let nose_axis = Vec3::new(0.0, 0.02, 0.90);
    for ei in 0..6 {
        let ej = (ei + 1) % 6;
        let mid = (nose_back[ei] + nose_back[ej] + nose_front[ei] + nose_front[ej]) * 0.25;
        push_quad_outward(
            &mut verts,
            &mut indices,
            nose_back[ei],
            nose_back[ej],
            nose_front[ej],
            nose_front[ei],
            [0.56, 0.44],
            [0.94, 0.44],
            [0.90, 0.08],
            [0.60, 0.08],
            mid - nose_axis,
            sensor_col,
            1,
        );
    }
    let nose_uv = |p: Vec3| -> [f32; 2] {
        let u = 0.75 + (p.x / 0.28).clamp(-1.0, 1.0) * 0.19;
        let v = 0.25 - ((p.y - 0.02) / 0.20).clamp(-1.0, 1.0) * 0.19;
        [u, v]
    };
    let nc = push_vertex(&mut verts, Vec3::new(0.0, 0.02, 0.96), Vec3::Z, [0.75, 0.25], sensor_col, 1);
    for ei in 0..6 {
        let ej = (ei + 1) % 6;
        let vi = push_vertex(&mut verts, nose_front[ei], Vec3::Z, nose_uv(nose_front[ei]), sensor_col, 1);
        let vj = push_vertex(&mut verts, nose_front[ej], Vec3::Z, nose_uv(nose_front[ej]), sensor_col, 1);
        indices.extend_from_slice(&[nc, vi, vj]);
    }

    // --- PARTE 2: DUE ALETTE STABILIZZATRICI CORTE E ORIZZONTALI (Basso-SX) ---
    for sign in [-1.0_f32, 1.0_f32] {
        let stub_wing = [
            Vec3::new(sign * 0.54, 0.20, -0.34), // radice posteriore
            Vec3::new(sign * 0.54, 0.18, 0.20),  // radice anteriore
            Vec3::new(sign * 1.18, 0.10, 0.04),  // punta anteriore corta e affusolata
            Vec3::new(sign * 1.14, 0.10, -0.18), // punta posteriore
        ];
        push_solid_slab(
            &mut verts,
            &mut indices,
            stub_wing,
            Vec3::new(0.0, 0.04, 0.0),
            [0.04, 0.54],
            [0.46, 0.96],
            fin_col,
            2,
        );
    }

    // --- PARTE 3: CANNONCINI LATERALI, 2 TAMBURI FRONTALI & 3 UGELLI VENTRALI (Basso-DX, SENZA FIAMME) ---
    for sign in [-1.0_f32, 1.0_f32] {
        // Supporto/pod compatto del cannoncino subito sotto l'aletta corta
        push_mini_cyl_z(
            &mut verts, &mut indices,
            sign * 0.72, 0.02, -0.16, 0.24, 0.075, 0.068, 6,
            [0.54, 0.54], [0.96, 0.96], metal_col, 3,
        );
        // Canna frontale del cannoncino
        push_mini_cyl_z(
            &mut verts, &mut indices,
            sign * 0.72, 0.02, 0.24, 0.78, 0.036, 0.022, 6,
            [0.54, 0.54], [0.96, 0.96], metal_col, 3,
        );
        // Due tamburi/sensori cilindrici bassi sotto il muso
        push_mini_cyl_z(
            &mut verts, &mut indices,
            sign * 0.25, -0.19, 0.48, 0.84, 0.105, 0.095, 6,
            [0.56, 0.56], [0.94, 0.94], metal_col, 3,
        );
        // Due ugelli ventrali laterali di sostentamento (senza getti!)
        push_mini_cyl_y(
            &mut verts, &mut indices,
            sign * 0.24, -0.10, -0.44, -0.26, 0.095, 0.078, 6,
            [0.54, 0.54], [0.96, 0.96], metal_col, 3,
        );
    }
    // Terzo ugello ventrale centrale posteriore (configurazione a 3 ugelli come nella foto, senza fiamme!)
    push_mini_cyl_y(
        &mut verts, &mut indices,
        0.0, -0.34, -0.42, -0.24, 0.095, 0.078, 6,
        [0.54, 0.54], [0.96, 0.96], metal_col, 3,
    );

    MeshData {
        vertices: verts,
        indices,
        parts: vec![
            PartInfo {
                id: 0,
                name: "Scafo Stealth (Alto-SX)".to_string(),
                ui_color: [175, 195, 220],
            },
            PartInfo {
                id: 1,
                name: "Muso Sensori (Alto-DX)".to_string(),
                ui_color: [255, 115, 95],
            },
            PartInfo {
                id: 2,
                name: "Alette Corte (Basso-SX)".to_string(),
                ui_color: [145, 185, 210],
            },
            PartInfo {
                id: 3,
                name: "Cannoni & 3 Ugelli (Basso-DX)".to_string(),
                ui_color: [190, 210, 235],
            },
        ],
    }
}

/// Costruisce un Corazzato Alieno massiccio, stilizzato e simmetrico ispirato a
/// `immagini/corazzato/corazzato-alieno.jpg`, senza fiamme/getti dei propulsori
/// (solo la batteria dei 6 ugelli metallici posteriori puliti).
/// - Orientamento: 1 unita = 1 metro, centro in (0,0,0), prua verso +Z, poppa 6 motori verso -Z, alto +Y.
/// - 4 parti su singolo PNG (quadranti):
///   0: Scafo corazzato ottagonale blu-acciaio a 2 gradini + sovrastrutture (Alto-SX)
///   1: Trincee laterali illuminate & piastra prua con luci ambra/rosse (Alto-DX)
///   2: Torrette dorsali/ventrali + batterie laterali corazzate con cannoni doppi (Basso-SX)
///   3: Batteria di 6 ugelli posteriori puliti (4 grandi + 2 centrali, senza fiamme) (Basso-DX)
fn build_alien_cruiser() -> MeshData {
    let mut verts = Vec::new();
    let mut indices = Vec::new();

    let hull_col = [0.27, 0.35, 0.45, 1.0];
    let trench_col = [0.12, 0.16, 0.22, 1.0];
    let turret_col = [0.34, 0.41, 0.50, 1.0];
    let nozzle_col = [0.22, 0.25, 0.29, 1.0];

    // Sezione ottagonale smussata (8 punti CCW visti da +Z)
    let make_oct = |z: f32, wx: f32, hy: f32, bevel_x: f32, bevel_y: f32| -> [Vec3; 8] {
        [
            Vec3::new(wx - bevel_x, hy, z),    // 0: Top-R
            Vec3::new(-(wx - bevel_x), hy, z), // 1: Top-L
            Vec3::new(-wx, hy - bevel_y, z),   // 2: Upper-L
            Vec3::new(-wx, -(hy - bevel_y), z),// 3: Lower-L
            Vec3::new(-(wx - bevel_x), -hy, z),// 4: Bot-L
            Vec3::new(wx - bevel_x, -hy, z),   // 5: Bot-R
            Vec3::new(wx, -(hy - bevel_y), z), // 6: Lower-R
            Vec3::new(wx, hy - bevel_y, z),    // 7: Upper-R
        ]
    };

    // --- PARTE 0: SCAFO OTTAGONALE A 2 GRADINI (POPPA MASSICCIA -> PRUA SNELLA) ---
    let sections: [[Vec3; 8]; 6] = [
        make_oct(-1.96, 0.46, 0.58, 0.14, 0.14), // 0: cornice poppa motori
        make_oct(-1.62, 0.52, 0.64, 0.16, 0.16), // 1: blocco poppa massimo
        make_oct(-0.28, 0.50, 0.60, 0.15, 0.15), // 2: fine blocco poppa
        make_oct(0.06, 0.40, 0.46, 0.12, 0.12),  // 3: gradino verso la prua
        make_oct(1.88, 0.36, 0.42, 0.11, 0.11),  // 4: prua lunga corazzata
        make_oct(2.08, 0.26, 0.30, 0.08, 0.08),  // 5: smusso muso frontale
    ];
    let v_stops = [0.46_f32, 0.38, 0.26, 0.20, 0.08, 0.04];

    for si in 0..5 {
        let rear = sections[si];
        let front = sections[si + 1];
        let vr = v_stops[si];
        let vf = v_stops[si + 1];
        let z_mid = (rear[0].z + front[0].z) * 0.5;
        let axis = Vec3::new(0.0, 0.0, z_mid);

        for ei in 0..8 {
            let ej = (ei + 1) % 8;
            let u0 = 0.04 + (ei as f32 / 8.0) * 0.42;
            let u1 = 0.04 + ((ei + 1) as f32 / 8.0) * 0.42;
            let face_center = (rear[ei] + rear[ej] + front[ei] + front[ej]) * 0.25;
            push_quad_outward(
                &mut verts,
                &mut indices,
                rear[ei],
                rear[ej],
                front[ej],
                front[ei],
                [u0, vr],
                [u1, vr],
                [u1, vf],
                [u0, vf],
                face_center - axis,
                hull_col,
                0,
            );
        }
    }

    // Paratia posteriore piana a z = -1.96 (su cui poggiano i 6 ugelli)
    let rear_sec = sections[0];
    let rear_c = push_vertex(&mut verts, Vec3::new(0.0, 0.0, -1.96), Vec3::NEG_Z, [0.25, 0.40], nozzle_col, 3);
    for ei in 0..8 {
        let ej = (ei + 1) % 8;
        let vi = push_vertex(&mut verts, rear_sec[ei], Vec3::NEG_Z, [0.58, 0.58], nozzle_col, 3);
        let vj = push_vertex(&mut verts, rear_sec[ej], Vec3::NEG_Z, [0.92, 0.92], nozzle_col, 3);
        indices.extend_from_slice(&[rear_c, vj, vi]);
    }

    // Rinforzi corazzati laterali inferiori (stile nervature pesanti nella parte centrale)
    for sign in [-1.0_f32, 1.0_f32] {
        // Nervature corazzate ventrali-laterali sul blocco centrale
        for z_rib in [-0.72_f32, -0.46_f32] {
            push_box_part(
                &mut verts, &mut indices,
                Vec3::new(sign * 0.48, -0.34, z_rib),
                Vec3::new(0.08, 0.20, 0.07),
                [0.08, 0.08], [0.42, 0.42],
                hull_col, 0,
            );
        }
        // Carena/sporgenza corazzata della baia centrale inferiore
        push_box_part(
            &mut verts, &mut indices,
            Vec3::new(sign * 0.46, -0.30, 0.02),
            Vec3::new(0.07, 0.16, 0.30),
            [0.08, 0.10], [0.42, 0.42],
            hull_col, 0,
        );
    }

    // Sovrastruttura / ponte di comando sul dorso posteriore + 2 antenne sottili
    push_box_part(
        &mut verts, &mut indices,
        Vec3::new(0.0, 0.68, -1.16),
        Vec3::new(0.22, 0.09, 0.34),
        [0.08, 0.08], [0.42, 0.40],
        hull_col, 0,
    );
    for sign in [-1.0_f32, 1.0_f32] {
        push_box_part(
            &mut verts, &mut indices,
            Vec3::new(sign * 0.08, 0.88, -1.26),
            Vec3::new(0.015, 0.14, 0.015),
            [0.10, 0.60], [0.20, 0.70],
            turret_col, 2,
        );
    }

    // --- PARTE 1: TRINCEE LATERALI ILLUMINATE & PIASTRA FRONTALE PRUA (Alto-DX) ---
    for sign in [-1.0_f32, 1.0_f32] {
        // Fascia trincea scura con file di luci ambra/rosse lungo i fianchi della prua
        push_box_part(
            &mut verts, &mut indices,
            Vec3::new(sign * 0.39, 0.0, 0.96),
            Vec3::new(0.035, 0.11, 0.82),
            [0.54, 0.06], [0.96, 0.44],
            trench_col, 1,
        );
        // Fascia luci secondaria sul blocco poppiero
        push_box_part(
            &mut verts, &mut indices,
            Vec3::new(sign * 0.515, 0.02, -0.78),
            Vec3::new(0.025, 0.12, 0.42),
            [0.56, 0.08], [0.94, 0.42],
            trench_col, 1,
        );
    }

    // Faccia frontale della prua (+Z a z = 2.08)
    let front_sec = sections[5];
    let bow_uv = |p: Vec3| -> [f32; 2] {
        let u = 0.75 + (p.x / 0.28).clamp(-1.0, 1.0) * 0.19;
        let v = 0.25 - (p.y / 0.32).clamp(-1.0, 1.0) * 0.19;
        [u, v]
    };
    let bow_c = push_vertex(&mut verts, Vec3::new(0.0, 0.0, 2.08), Vec3::Z, [0.75, 0.25], trench_col, 1);
    for ei in 0..8 {
        let ej = (ei + 1) % 8;
        let vi = push_vertex(&mut verts, front_sec[ei], Vec3::Z, bow_uv(front_sec[ei]), trench_col, 1);
        let vj = push_vertex(&mut verts, front_sec[ej], Vec3::Z, bow_uv(front_sec[ej]), trench_col, 1);
        indices.extend_from_slice(&[bow_c, vi, vj]);
    }

    // --- PARTE 2: TORRETTE DORSALI/VENTRALI & BATTERIE LATERALI CON CANNONI DOPPI (Basso-SX) ---
    // 3 torrette dorsali (poppa, centro, prua) + 2 torrette ventrali
    let turrets: [(f32, f32, f32); 5] = [
        (0.75, -0.96, 1.0),  // dorsale poppa
        (0.62, -0.05, 1.0),  // dorsale centro
        (0.47, 0.88, 1.0),   // dorsale prua
        (-0.62, -0.68, -1.0),// ventrale poppa
        (-0.47, 0.72, -1.0), // ventrale prua
    ];
    for (ty, tz, dir_y) in turrets {
        push_box_part(
            &mut verts, &mut indices,
            Vec3::new(0.0, ty, tz),
            Vec3::new(0.11, 0.055, 0.13),
            [0.06, 0.56], [0.44, 0.94],
            turret_col, 2,
        );
        for barrel_x in [-0.045_f32, 0.045_f32] {
            push_mini_cyl_z(
                &mut verts, &mut indices,
                barrel_x, ty + dir_y * 0.015, tz + 0.08, tz + 0.36, 0.018, 0.014, 6,
                [0.06, 0.56], [0.44, 0.94], turret_col, 2,
            );
        }
    }

    // 2 pesanti batterie laterali di poppa (scatole armate sporgenti sui fianchi + 2 canne verso +Z)
    for sign in [-1.0_f32, 1.0_f32] {
        push_box_part(
            &mut verts, &mut indices,
            Vec3::new(sign * 0.56, 0.04, -1.32),
            Vec3::new(0.09, 0.16, 0.22),
            [0.06, 0.56], [0.44, 0.94],
            turret_col, 2,
        );
        for barrel_y in [-0.045_f32, 0.055_f32] {
            push_mini_cyl_z(
                &mut verts, &mut indices,
                sign * 0.58, 0.04 + barrel_y, -1.12, -0.74, 0.022, 0.016, 6,
                [0.06, 0.56], [0.44, 0.94], turret_col, 2,
            );
        }
    }

    // --- PARTE 3: BATTERIA DI 6 UGELLI POSTERIORI PULITI (Basso-DX, SENZA FIAMME) ---
    // 4 grandi ugelli agli angoli della poppa
    for sx in [-1.0_f32, 1.0_f32] {
        for sy in [-1.0_f32, 1.0_f32] {
            push_mini_cyl_z(
                &mut verts, &mut indices,
                sx * 0.21, sy * 0.28, -2.20, -1.94, 0.15, 0.125, 8,
                [0.54, 0.54], [0.96, 0.96], nozzle_col, 3,
            );
        }
        // 2 ugelli centrali intermedi
        push_mini_cyl_z(
            &mut verts, &mut indices,
            sx * 0.20, 0.0, -2.14, -1.94, 0.095, 0.082, 8,
            [0.54, 0.54], [0.96, 0.96], nozzle_col, 3,
        );
    }

    MeshData {
        vertices: verts,
        indices,
        parts: vec![
            PartInfo {
                id: 0,
                name: "Scafo Blu-Acciaio (Alto-SX)".to_string(),
                ui_color: [120, 170, 230],
            },
            PartInfo {
                id: 1,
                name: "Trincee & Luci (Alto-DX)".to_string(),
                ui_color: [255, 175, 85],
            },
            PartInfo {
                id: 2,
                name: "Torrette & Armi (Basso-SX)".to_string(),
                ui_color: [165, 200, 225],
            },
            PartInfo {
                id: 3,
                name: "6 Ugelli Poppa (Basso-DX)".to_string(),
                ui_color: [145, 165, 195],
            },
        ],
    }
}

/// Costruisce un fungo Amanita muscaria stilizzato in 4 parti logiche:
/// - Parte 0: Cappella (quadrante Alto-Sinistra del PNG, proiezione polare circolare senza cuciture)
/// - Parte 1: Lamelle sotto la cappella (quadrante Alto-Destra del PNG, disco radiale)
/// - Parte 2: Gambo con bulbo basale (quadrante Basso-Sinistra, srotolamento cilindrico)
/// - Parte 3: Anello / gonnellino (quadrante Basso-Destra, anello svasato)
fn build_amanita(segments: u32) -> MeshData {
    let mut verts = Vec::new();
    let mut indices = Vec::new();

    let cap_color = [0.88, 0.16, 0.14, 1.0];
    let gills_color = [0.95, 0.88, 0.74, 1.0];
    let stem_color = [0.92, 0.89, 0.80, 1.0];
    let ring_color = [0.97, 0.96, 0.90, 1.0];

    // --- PARTE 0: CAPPELLA (profilo organico a cupola, y da 1.28 a 2.38) ---
    // Profilo dal bordo inferiore (t=1.0) fino all'apice (t=0.0): (raggio, y, raggio_uv_norm)
    let cap_profile: [(f32, f32, f32); 7] = [
        (1.24, 1.28, 1.00), // orlo inferiore leggermente incurvato
        (1.30, 1.38, 0.92), // bordo esterno massimo
        (1.22, 1.56, 0.78),
        (1.04, 1.80, 0.62),
        (0.76, 2.06, 0.43),
        (0.42, 2.26, 0.22),
        (0.00, 2.36, 0.00), // cima
    ];
    let rings = cap_profile.len();
    let cap_base = verts.len() as u32;

    for (ri, &(r, y, uv_r)) in cap_profile.iter().enumerate() {
        // Normale del profilo tramite differenze finite tra anelli adiacenti
        let (r_prev, y_prev, _) = cap_profile[ri.saturating_sub(1)];
        let (r_next, y_next, _) = cap_profile[(ri + 1).min(rings - 1)];
        let dr = r_next - r_prev;
        let dy = y_next - y_prev;
        // Lungo il profilo verso l'alto (r diminuisce, y aumenta): normale esterna = (dy, -dr)
        let (nr, ny) = if ri == rings - 1 {
            (0.0, 1.0)
        } else {
            let len = (dy * dy + dr * dr).sqrt().max(0.0001);
            (dy / len, -dr / len)
        };

        for si in 0..=segments {
            let frac = si as f32 / segments as f32;
            let theta = frac * TAU;
            let st = theta.sin();
            let ct = theta.cos();

            // Piccola ondulazione organica sul bordo della cappella
            let wave = if ri <= 1 {
                (theta * 5.0).sin() * 0.025
            } else {
                0.0
            };

            let pos = Vec3::new((r + wave) * st, y + wave * 0.4, (r + wave) * ct);
            let normal = Vec3::new(nr * st, ny, nr * ct).normalize_or_zero();

            // Quadrante Alto-Sinistra del PNG: centro (0.25, 0.25), raggio 0.225
            let u = 0.25 + 0.225 * uv_r * st;
            let v = 0.25 + 0.225 * uv_r * ct;
            push_vertex(&mut verts, pos, normal, [u, v], cap_color, 0);
        }
    }

    let stride = segments + 1;
    for ri in 0..(rings - 1) as u32 {
        for si in 0..segments {
            let a = cap_base + ri * stride + si;
            let b = a + 1;
            let c = a + stride + 1;
            let d = a + stride;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }

    // --- PARTE 1: LAMELLE (sotto la cappella, dal gambo r=0.28 al bordo r=1.24) ---
    let gill_profile: [(f32, f32, f32); 4] = [
        (0.28, 1.46, 0.14), // innesto sul gambo
        (0.62, 1.40, 0.45),
        (0.98, 1.33, 0.78),
        (1.24, 1.28, 1.00), // bordo cappella
    ];
    let gill_rings = gill_profile.len();
    let gill_base = verts.len() as u32;

    for (ri, &(r, y, uv_r)) in gill_profile.iter().enumerate() {
        for si in 0..=segments {
            let frac = si as f32 / segments as f32;
            let theta = frac * TAU;
            let st = theta.sin();
            let ct = theta.cos();
            let wave = if ri == gill_rings - 1 {
                (theta * 5.0).sin() * 0.025
            } else {
                0.0
            };
            let pos = Vec3::new((r + wave) * st, y + wave * 0.4, (r + wave) * ct);
            let normal = Vec3::new(0.18 * st, -0.98, 0.18 * ct).normalize();

            // Quadrante Alto-Destra del PNG: centro (0.75, 0.25), raggio 0.225
            let u = 0.75 + 0.225 * uv_r * st;
            let v = 0.25 + 0.225 * uv_r * ct;
            push_vertex(&mut verts, pos, normal, [u, v], gills_color, 1);
        }
    }

    // Con r crescente e y decrescente, (a, b, c) punta gia verso il basso (-Y)
    for ri in 0..(gill_rings - 1) as u32 {
        for si in 0..segments {
            let a = gill_base + ri * stride + si;
            let b = a + 1;
            let c = a + stride + 1;
            let d = a + stride;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }

    // --- PARTE 2: GAMBO (con leggero bulbo basale e curvatura naturale, y da 0.0 a 1.52) ---
    let stem_profile: [(f32, f32, f32); 7] = [
        (0.28, 0.00, 1.00), // base appoggio
        (0.46, 0.14, 0.88), // bulbo basale tipico dell'Amanita
        (0.42, 0.34, 0.72),
        (0.32, 0.68, 0.50),
        (0.27, 1.02, 0.28),
        (0.26, 1.30, 0.12),
        (0.30, 1.52, 0.00), // innesto nella cappella
    ];
    let stem_rings = stem_profile.len();
    let stem_base = verts.len() as u32;

    for (ri, &(r, y, v_norm)) in stem_profile.iter().enumerate() {
        let (r_prev, y_prev, _) = stem_profile[ri.saturating_sub(1)];
        let (r_next, y_next, _) = stem_profile[(ri + 1).min(stem_rings - 1)];
        let dr = r_next - r_prev;
        let dy = y_next - y_prev;
        let len = (dy * dy + dr * dr).sqrt().max(0.0001);
        let (nr, ny) = (dy / len, -dr / len);

        // Leggera inclinazione organica del gambo
        let bend_x = ((y / 1.52) * PI).sin() * 0.05;

        for si in 0..=segments {
            let frac = si as f32 / segments as f32;
            let theta = frac * TAU;
            let st = theta.sin();
            let ct = theta.cos();
            let pos = Vec3::new(bend_x + r * st, y, r * ct);
            let normal = Vec3::new(nr * st, ny, nr * ct).normalize_or_zero();

            // Quadrante Basso-Sinistra del PNG: u in [0.04..0.46], v in [0.54..0.96]
            let u = 0.04 + frac * 0.42;
            let v = 0.54 + v_norm * 0.42;
            push_vertex(&mut verts, pos, normal, [u, v], stem_color, 2);
        }
    }

    for ri in 0..(stem_rings - 1) as u32 {
        for si in 0..segments {
            let a = stem_base + ri * stride + si;
            let b = a + 1;
            let c = a + stride + 1;
            let d = a + stride;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }

    // Tappo inferiore del gambo (chiusura solido a y = 0)
    let bot_center = push_vertex(
        &mut verts,
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        [0.25, 0.94],
        stem_color,
        2,
    );
    let bot_ring_start = verts.len() as u32;
    for si in 0..=segments {
        let frac = si as f32 / segments as f32;
        let theta = frac * TAU;
        let pos = Vec3::new(0.28 * theta.sin(), 0.0, 0.28 * theta.cos());
        push_vertex(
            &mut verts,
            pos,
            Vec3::new(0.0, -1.0, 0.0),
            [0.04 + frac * 0.42, 0.96],
            stem_color,
            2,
        );
    }
    for si in 0..segments {
        indices.extend_from_slice(&[bot_center, bot_ring_start + si + 1, bot_ring_start + si]);
    }

    // --- PARTE 3: ANELLO / GONNELLINO (collare bianco attorno al gambo) ---
    let ring_profile: [(f32, f32, f32); 3] = [
        (0.45, 0.92, 1.00), // bordo inferiore svasato
        (0.39, 1.08, 0.50),
        (0.27, 1.22, 0.00), // attacco al gambo
    ];
    let r_rings = ring_profile.len();
    let ring_base = verts.len() as u32;

    for (ri, &(r, y, v_norm)) in ring_profile.iter().enumerate() {
        let bend_x = ((y / 1.52) * PI).sin() * 0.05;
        for si in 0..=segments {
            let frac = si as f32 / segments as f32;
            let theta = frac * TAU;
            let st = theta.sin();
            let ct = theta.cos();
            let ruffle = if ri == 0 {
                (theta * 7.0).sin() * 0.028
            } else {
                0.0
            };
            let pos = Vec3::new(bend_x + (r + ruffle) * st, y + ruffle * 0.5, (r + ruffle) * ct);
            let normal = Vec3::new(0.86 * st, 0.51, 0.86 * ct).normalize();

            // Quadrante Basso-Destra del PNG: u in [0.54..0.96], v in [0.54..0.96]
            let u = 0.54 + frac * 0.42;
            let v = 0.54 + v_norm * 0.42;
            push_vertex(&mut verts, pos, normal, [u, v], ring_color, 3);
        }
    }

    for ri in 0..(r_rings - 1) as u32 {
        for si in 0..segments {
            let a = ring_base + ri * stride + si;
            let b = a + 1;
            let c = a + stride + 1;
            let d = a + stride;
            // Doppia faccia per il gonnellino sottile
            indices.extend_from_slice(&[a, b, c, a, c, d]);
            indices.extend_from_slice(&[a, c, b, a, d, c]);
        }
    }

    MeshData {
        vertices: verts,
        indices,
        parts: vec![
            PartInfo {
                id: 0,
                name: "Cappella (Alto-SX)".to_string(),
                ui_color: [255, 95, 95],
            },
            PartInfo {
                id: 1,
                name: "Lamelle (Alto-DX)".to_string(),
                ui_color: [255, 215, 110],
            },
            PartInfo {
                id: 2,
                name: "Gambo (Basso-SX)".to_string(),
                ui_color: [110, 235, 165],
            },
            PartInfo {
                id: 3,
                name: "Anello (Basso-DX)".to_string(),
                ui_color: [120, 200, 255],
            },
        ],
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
/// Costruisce un personaggio/drone corazzato low-poly pensato come prototipo per RUST-JOYSTICK.
/// Tutto mappato su un singolo PNG (`character_atlas.png`) diviso in 4 regioni:
/// - Parte 0: Scafo corazzato (Alto-SX)
/// - Parte 1: Visiera luminosa frontale (Alto-DX)
/// - Parte 2: Ali / Pinne stabilizzatrici (Basso-SX)
/// - Parte 3: Propulsore & Cresta / Nucleo (Basso-DX)
fn build_joystick_character(segments: u32) -> MeshData {
    let mut verts = Vec::new();
    let mut indices = Vec::new();

    let hull_col = [0.24, 0.42, 0.68, 1.0];
    let visor_col = [0.16, 0.94, 0.88, 1.0];
    let wing_col = [0.92, 0.48, 0.16, 1.0];
    let core_col = [0.88, 0.24, 0.56, 1.0];

    let body_segs = (segments / 2).clamp(6, 16);
    let stride = body_segs + 1;

    // --- PARTE 0: SCAFO CORAZZATO (bicono sfaccettato / elmo robotico) ---
    let hull_profile: [(f32, f32, f32); 6] = [
        (0.00, 0.55, 1.00),
        (0.58, 0.72, 0.82),
        (0.86, 1.15, 0.54),
        (0.82, 1.62, 0.28),
        (0.50, 1.96, 0.10),
        (0.00, 2.08, 0.00),
    ];
    let h_rings = hull_profile.len();
    let hull_base = verts.len() as u32;

    for (ri, &(r, y, v_norm)) in hull_profile.iter().enumerate() {
        let (r_prev, y_prev, _) = hull_profile[ri.saturating_sub(1)];
        let (r_next, y_next, _) = hull_profile[(ri + 1).min(h_rings - 1)];
        let dr = r_next - r_prev;
        let dy = y_next - y_prev;
        let (nr, ny) = if ri == 0 {
            (0.0, -1.0)
        } else if ri == h_rings - 1 {
            (0.0, 1.0)
        } else {
            let len = (dy * dy + dr * dr).sqrt().max(0.0001);
            (dy / len, -dr / len)
        };

        for si in 0..=body_segs {
            let frac = si as f32 / body_segs as f32;
            let theta = frac * TAU;
            let st = theta.sin();
            let ct = theta.cos();
            // Leggera forma ovoidale piu larga su X
            let pos = Vec3::new(r * 1.08 * st, y, r * 0.96 * ct);
            let normal = Vec3::new(nr * st, ny, nr * ct).normalize_or_zero();
            let u = 0.04 + frac * 0.42;
            let v = 0.04 + v_norm * 0.42;
            push_vertex(&mut verts, pos, normal, [u, v], hull_col, 0);
        }
    }
    for ri in 0..(h_rings - 1) as u32 {
        for si in 0..body_segs {
            let a = hull_base + ri * stride + si;
            let b = a + 1;
            let c = a + stride + 1;
            let d = a + stride;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }

    // --- PARTE 1: VISIERA FRONTALE (+Z, sporgente con occhi/HUD) ---
    push_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(0.0, 1.40, 0.78),
        Vec3::new(0.56, 0.24, 0.16),
        [0.54, 0.04],
        [0.96, 0.46],
        visor_col,
        1,
    );

    // --- PARTE 2: ALI / PINNE LATERALI (sinistra e destra) ---
    for sign in [-1.0_f32, 1.0_f32] {
        let p_in_bot = Vec3::new(sign * 0.80, 1.05, 0.16);
        let p_in_top = Vec3::new(sign * 0.76, 1.56, -0.04);
        let p_out_top = Vec3::new(sign * 1.62, 1.72, -0.34);
        let p_out_bot = Vec3::new(sign * 1.48, 0.92, -0.22);
        let thick = Vec3::new(0.0, 0.0, 0.09);

        // Faccia frontale e posteriore dell'ala
        if sign > 0.0 {
            push_quad(
                &mut verts,
                &mut indices,
                p_in_bot + thick,
                p_out_bot + thick,
                p_out_top + thick,
                p_in_top + thick,
                [0.04, 0.96],
                [0.46, 0.96],
                [0.46, 0.54],
                [0.04, 0.54],
                wing_col,
                2,
            );
            push_quad(
                &mut verts,
                &mut indices,
                p_out_bot - thick,
                p_in_bot - thick,
                p_in_top - thick,
                p_out_top - thick,
                [0.04, 0.96],
                [0.46, 0.96],
                [0.46, 0.54],
                [0.04, 0.54],
                wing_col,
                2,
            );
        } else {
            push_quad(
                &mut verts,
                &mut indices,
                p_out_bot + thick,
                p_in_bot + thick,
                p_in_top + thick,
                p_out_top + thick,
                [0.04, 0.96],
                [0.46, 0.96],
                [0.46, 0.54],
                [0.04, 0.54],
                wing_col,
                2,
            );
            push_quad(
                &mut verts,
                &mut indices,
                p_in_bot - thick,
                p_out_bot - thick,
                p_out_top - thick,
                p_in_top - thick,
                [0.04, 0.96],
                [0.46, 0.96],
                [0.46, 0.54],
                [0.04, 0.54],
                wing_col,
                2,
            );
        }

        // Bordi superiore, esterno e inferiore dell'ala
        let edge_pairs = [
            (p_in_top, p_out_top),
            (p_out_top, p_out_bot),
            (p_out_bot, p_in_bot),
        ];
        for (a, b) in edge_pairs {
            if sign > 0.0 {
                push_quad(
                    &mut verts,
                    &mut indices,
                    a + thick,
                    b + thick,
                    b - thick,
                    a - thick,
                    [0.06, 0.94],
                    [0.44, 0.94],
                    [0.44, 0.56],
                    [0.06, 0.56],
                    wing_col,
                    2,
                );
            } else {
                push_quad(
                    &mut verts,
                    &mut indices,
                    b + thick,
                    a + thick,
                    a - thick,
                    b - thick,
                    [0.06, 0.94],
                    [0.44, 0.94],
                    [0.44, 0.56],
                    [0.06, 0.56],
                    wing_col,
                    2,
                );
            }
        }
    }

    // --- PARTE 3: PROPULSORE INFERIORE + CRESTA SUPERIORE ---
    // Propulsore conico sotto lo scafo (y da 0.16 a 0.64)
    let thr_profile: [(f32, f32, f32); 3] = [
        (0.42, 0.16, 1.00),
        (0.28, 0.42, 0.50),
        (0.36, 0.64, 0.00),
    ];
    let thr_base = verts.len() as u32;
    for &(r, y, v_norm) in &thr_profile {
        for si in 0..=body_segs {
            let frac = si as f32 / body_segs as f32;
            let theta = frac * TAU;
            let st = theta.sin();
            let ct = theta.cos();
            let pos = Vec3::new(r * st, y, r * ct);
            let normal = Vec3::new(st, -0.25, ct).normalize();
            let u = 0.54 + frac * 0.42;
            let v = 0.54 + v_norm * 0.42;
            push_vertex(&mut verts, pos, normal, [u, v], core_col, 3);
        }
    }
    for ri in 0..2u32 {
        for si in 0..body_segs {
            let a = thr_base + ri * stride + si;
            let b = a + 1;
            let c = a + stride + 1;
            let d = a + stride;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }

    // Cresta / antenna superiore
    push_box_part(
        &mut verts,
        &mut indices,
        Vec3::new(0.0, 2.22, -0.05),
        Vec3::new(0.09, 0.24, 0.34),
        [0.54, 0.54],
        [0.96, 0.96],
        core_col,
        3,
    );

    MeshData {
        vertices: verts,
        indices,
        parts: vec![
            PartInfo {
                id: 0,
                name: "Scafo (Alto-SX)".to_string(),
                ui_color: [110, 175, 255],
            },
            PartInfo {
                id: 1,
                name: "Visiera (Alto-DX)".to_string(),
                ui_color: [80, 255, 235],
            },
            PartInfo {
                id: 2,
                name: "Ali (Basso-SX)".to_string(),
                ui_color: [255, 165, 85],
            },
            PartInfo {
                id: 3,
                name: "Nucleo/Cresta (Basso-DX)".to_string(),
                ui_color: [255, 110, 195],
            },
        ],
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
/// Cubo con 6 facce mappate su una griglia 3x2 di un singolo PNG (`cube_atlas.png`).
fn build_cube_atlas() -> MeshData {
    let mut verts = Vec::new();
    let mut indices = Vec::new();

    let h = 0.85;
    let cy = 1.05;

    // Griglia 3 colonne x 2 righe nell'atlas
    let tile = |col: u32, row: u32| -> ([f32; 2], [f32; 2]) {
        let u0 = col as f32 / 3.0 + 0.01;
        let u1 = (col + 1) as f32 / 3.0 - 0.01;
        let v0 = row as f32 / 2.0 + 0.015;
        let v1 = (row + 1) as f32 / 2.0 - 0.015;
        ([u0, v0], [u1, v1])
    };

    let faces = [
        // 0: Fronte (+Z) -> col 0, row 0
        (
            Vec3::new(-h, cy - h, h),
            Vec3::new(h, cy - h, h),
            Vec3::new(h, cy + h, h),
            Vec3::new(-h, cy + h, h),
            tile(0, 0),
            [0.95, 0.35, 0.35, 1.0],
            0u32,
        ),
        // 1: Destra (+X) -> col 1, row 0
        (
            Vec3::new(h, cy - h, h),
            Vec3::new(h, cy - h, -h),
            Vec3::new(h, cy + h, -h),
            Vec3::new(h, cy + h, h),
            tile(1, 0),
            [0.35, 0.85, 0.45, 1.0],
            1u32,
        ),
        // 2: Retro (-Z) -> col 2, row 0
        (
            Vec3::new(h, cy - h, -h),
            Vec3::new(-h, cy - h, -h),
            Vec3::new(-h, cy + h, -h),
            Vec3::new(h, cy + h, -h),
            tile(2, 0),
            [0.35, 0.58, 0.98, 1.0],
            2u32,
        ),
        // 3: Sinistra (-X) -> col 0, row 1
        (
            Vec3::new(-h, cy - h, -h),
            Vec3::new(-h, cy - h, h),
            Vec3::new(-h, cy + h, h),
            Vec3::new(-h, cy + h, -h),
            tile(0, 1),
            [0.96, 0.78, 0.24, 1.0],
            3u32,
        ),
        // 4: Sopra (+Y) -> col 1, row 1
        (
            Vec3::new(-h, cy + h, h),
            Vec3::new(h, cy + h, h),
            Vec3::new(h, cy + h, -h),
            Vec3::new(-h, cy + h, -h),
            tile(1, 1),
            [0.82, 0.42, 0.96, 1.0],
            4u32,
        ),
        // 5: Sotto (-Y) -> col 2, row 1
        (
            Vec3::new(-h, cy - h, -h),
            Vec3::new(h, cy - h, -h),
            Vec3::new(h, cy - h, h),
            Vec3::new(-h, cy - h, h),
            tile(2, 1),
            [0.24, 0.86, 0.88, 1.0],
            5u32,
        ),
    ];

    for (a, b, c, d, (uv_min, uv_max), col, pid) in faces {
        push_quad(
            &mut verts,
            &mut indices,
            a,
            b,
            c,
            d,
            [uv_min[0], uv_max[1]],
            [uv_max[0], uv_max[1]],
            [uv_max[0], uv_min[1]],
            [uv_min[0], uv_min[1]],
            col,
            pid,
        );
    }

    MeshData {
        vertices: verts,
        indices,
        parts: vec![
            PartInfo { id: 0, name: "Fronte (+Z)".to_string(), ui_color: [255, 110, 110] },
            PartInfo { id: 1, name: "Destra (+X)".to_string(), ui_color: [110, 235, 130] },
            PartInfo { id: 2, name: "Retro (-Z)".to_string(), ui_color: [110, 170, 255] },
            PartInfo { id: 3, name: "Sinistra (-X)".to_string(), ui_color: [255, 210, 90] },
            PartInfo { id: 4, name: "Sopra (+Y)".to_string(), ui_color: [215, 130, 255] },
            PartInfo { id: 5, name: "Sotto (-Y)".to_string(), ui_color: [90, 235, 240] },
        ],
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
/// Sfera UV equirettangolare (ideale per confrontare UV sferico vs triplanare).
fn build_uv_sphere(segments: u32) -> MeshData {
    let mut verts = Vec::new();
    let mut indices = Vec::new();
    let rings = (segments / 2).max(6);
    let radius = 1.05;
    let cy = 1.15;
    let stride = segments + 1;

    for ri in 0..=rings {
        let v = ri as f32 / rings as f32;
        // phi da PI (polo sud) a 0 (polo nord) cosi ri+1 e' piu in alto di ri
        let phi = (1.0 - v) * PI;
        let sp = phi.sin();
        let cp = phi.cos();
        let part_id = if cp >= 0.0 { 0 } else { 1 };
        let col = if part_id == 0 {
            [0.92, 0.36, 0.28, 1.0]
        } else {
            [0.32, 0.68, 0.92, 1.0]
        };

        for si in 0..=segments {
            let u = si as f32 / segments as f32;
            let theta = u * TAU;
            let n = Vec3::new(sp * theta.sin(), cp, sp * theta.cos());
            let pos = Vec3::new(0.0, cy, 0.0) + n * radius;
            push_vertex(&mut verts, pos, n, [u, 1.0 - v], col, part_id);
        }
    }

    for ri in 0..rings {
        for si in 0..segments {
            let a = ri * stride + si;
            let b = a + 1;
            let c = a + stride + 1;
            let d = a + stride;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }

    MeshData {
        vertices: verts,
        indices,
        parts: vec![
            PartInfo { id: 0, name: "Emisfero Nord".to_string(), ui_color: [255, 120, 100] },
            PartInfo { id: 1, name: "Emisfero Sud".to_string(), ui_color: [100, 185, 255] },
        ],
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
/// Cilindro con mantello + tappo superiore + tappo inferiore su 3 zone UV.
fn build_cylinder_atlas(segments: u32) -> MeshData {
    let mut verts = Vec::new();
    let mut indices = Vec::new();

    let radius = 0.78;
    let y_bot = 0.15;
    let y_top = 2.05;
    let stride = segments + 1;

    // Parte 0: Mantello laterale -> meta sinistra UV [0.02..0.48, 0.04..0.96]
    let side_base = verts.len() as u32;
    for (ri, y) in [y_bot, y_top].iter().enumerate() {
        let v = if ri == 0 { 0.96 } else { 0.04 };
        for si in 0..=segments {
            let frac = si as f32 / segments as f32;
            let theta = frac * TAU;
            let n = Vec3::new(theta.sin(), 0.0, theta.cos());
            let pos = Vec3::new(n.x * radius, *y, n.z * radius);
            push_vertex(
                &mut verts,
                pos,
                n,
                [0.02 + frac * 0.46, v],
                [0.36, 0.78, 0.56, 1.0],
                0,
            );
        }
    }
    for si in 0..segments {
        let a = side_base + si;
        let b = a + 1;
        let c = a + stride + 1;
        let d = a + stride;
        indices.extend_from_slice(&[a, b, c, a, c, d]);
    }

    // Parte 1: Tappo superiore -> quadrante Alto-Destra [0.75, 0.25]
    let top_center = push_vertex(
        &mut verts,
        Vec3::new(0.0, y_top, 0.0),
        Vec3::Y,
        [0.75, 0.25],
        [0.94, 0.62, 0.24, 1.0],
        1,
    );
    let top_ring = verts.len() as u32;
    for si in 0..=segments {
        let theta = (si as f32 / segments as f32) * TAU;
        let (st, ct) = (theta.sin(), theta.cos());
        push_vertex(
            &mut verts,
            Vec3::new(radius * st, y_top, radius * ct),
            Vec3::Y,
            [0.75 + 0.22 * st, 0.25 + 0.22 * ct],
            [0.94, 0.62, 0.24, 1.0],
            1,
        );
    }
    for si in 0..segments {
        indices.extend_from_slice(&[top_center, top_ring + si, top_ring + si + 1]);
    }

    // Parte 2: Tappo inferiore -> quadrante Basso-Destra [0.75, 0.75]
    let bot_center = push_vertex(
        &mut verts,
        Vec3::new(0.0, y_bot, 0.0),
        Vec3::NEG_Y,
        [0.75, 0.75],
        [0.44, 0.54, 0.94, 1.0],
        2,
    );
    let bot_ring = verts.len() as u32;
    for si in 0..=segments {
        let theta = (si as f32 / segments as f32) * TAU;
        let (st, ct) = (theta.sin(), theta.cos());
        push_vertex(
            &mut verts,
            Vec3::new(radius * st, y_bot, radius * ct),
            Vec3::NEG_Y,
            [0.75 + 0.22 * st, 0.75 + 0.22 * ct],
            [0.44, 0.54, 0.94, 1.0],
            2,
        );
    }
    for si in 0..segments {
        indices.extend_from_slice(&[bot_center, bot_ring + si + 1, bot_ring + si]);
    }

    MeshData {
        vertices: verts,
        indices,
        parts: vec![
            PartInfo { id: 0, name: "Mantello (Sinistra)".to_string(), ui_color: [105, 225, 155] },
            PartInfo { id: 1, name: "Tappo Sopra (Alto-DX)".to_string(), ui_color: [255, 180, 90] },
            PartInfo { id: 2, name: "Tappo Sotto (Basso-DX)".to_string(), ui_color: [120, 155, 255] },
        ],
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
pub fn build_ground_grid(half_extent: i32) -> Vec<LineVertex> {
    let mut lines = Vec::new();
    let max = half_extent as f32;
    for i in -half_extent..=half_extent {
        let f = i as f32;
        let color = if i == 0 {
            [0.32, 0.42, 0.52, 0.72]
        } else if i % 2 == 0 {
            [0.20, 0.26, 0.34, 0.55]
        } else {
            [0.14, 0.18, 0.24, 0.38]
        };

        lines.push(LineVertex { position: [-max, 0.0, f], color });
        lines.push(LineVertex { position: [max, 0.0, f], color });
        lines.push(LineVertex { position: [f, 0.0, -max], color });
        lines.push(LineVertex { position: [f, 0.0, max], color });
    }
    lines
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
pub fn build_axes_lines(len: f32) -> Vec<LineVertex> {
    vec![
        // Asse X (Rosso)
        LineVertex { position: [0.0, 0.01, 0.0], color: [0.98, 0.28, 0.28, 1.0] },
        LineVertex { position: [len, 0.01, 0.0], color: [0.98, 0.28, 0.28, 1.0] },
        // Asse Y (Verde)
        LineVertex { position: [0.0, 0.01, 0.0], color: [0.28, 0.94, 0.44, 1.0] },
        LineVertex { position: [0.0, len + 0.01, 0.0], color: [0.28, 0.94, 0.44, 1.0] },
        // Asse Z (Azzurro)
        LineVertex { position: [0.0, 0.01, 0.0], color: [0.28, 0.62, 1.00, 1.0] },
        LineVertex { position: [0.0, 0.01, len], color: [0.28, 0.62, 1.00, 1.0] },
    ]
}
