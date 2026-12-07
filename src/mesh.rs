use std::f32::consts::{PI, TAU};

use bytemuck::{Pod, Zeroable};
use glam::Vec3;

use crate::state::MeshKind;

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
    pub name: &'static str,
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
pub fn build_mesh(kind: MeshKind, segments: u32) -> MeshData {
    let segs = segments.clamp(6, 48);
    match kind {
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
                name: "Cappella (Alto-SX)",
                ui_color: [255, 95, 95],
            },
            PartInfo {
                id: 1,
                name: "Lamelle (Alto-DX)",
                ui_color: [255, 215, 110],
            },
            PartInfo {
                id: 2,
                name: "Gambo (Basso-SX)",
                ui_color: [110, 235, 165],
            },
            PartInfo {
                id: 3,
                name: "Anello (Basso-DX)",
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
                name: "Scafo (Alto-SX)",
                ui_color: [110, 175, 255],
            },
            PartInfo {
                id: 1,
                name: "Visiera (Alto-DX)",
                ui_color: [80, 255, 235],
            },
            PartInfo {
                id: 2,
                name: "Ali (Basso-SX)",
                ui_color: [255, 165, 85],
            },
            PartInfo {
                id: 3,
                name: "Nucleo/Cresta (Basso-DX)",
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
            PartInfo { id: 0, name: "Fronte (+Z)", ui_color: [255, 110, 110] },
            PartInfo { id: 1, name: "Destra (+X)", ui_color: [110, 235, 130] },
            PartInfo { id: 2, name: "Retro (-Z)", ui_color: [110, 170, 255] },
            PartInfo { id: 3, name: "Sinistra (-X)", ui_color: [255, 210, 90] },
            PartInfo { id: 4, name: "Sopra (+Y)", ui_color: [215, 130, 255] },
            PartInfo { id: 5, name: "Sotto (-Y)", ui_color: [90, 235, 240] },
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
            PartInfo { id: 0, name: "Emisfero Nord", ui_color: [255, 120, 100] },
            PartInfo { id: 1, name: "Emisfero Sud", ui_color: [100, 185, 255] },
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
            PartInfo { id: 0, name: "Mantello (Sinistra)", ui_color: [105, 225, 155] },
            PartInfo { id: 1, name: "Tappo Sopra (Alto-DX)", ui_color: [255, 180, 90] },
            PartInfo { id: 2, name: "Tappo Sotto (Basso-DX)", ui_color: [120, 155, 255] },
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
