struct SceneUniform {
    view_proj: mat4x4<f32>,
    model: mat4x4<f32>,
    camera_pos: vec4<f32>,
    light_dir: vec4<f32>,
    uv_params: vec4<f32>,   // x = scale, y = offset_u, z = offset_v, w = triplanar_sharpness
    mode_params: vec4<u32>, // x = mapping_mode, y = shading_mode
};

@group(0) @binding(0)
var<uniform> scene: SceneUniform;

@group(1) @binding(0)
var albedo_tex: texture_2d<f32>;

@group(1) @binding(1)
var albedo_sampler: sampler;

// --- Pipeline 1: Mesh 3D texturizzata ---
struct MeshVertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) part_id: u32,
};

struct MeshVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) local_pos: vec3<f32>,
    @location(3) local_normal: vec3<f32>,
    @location(4) uv: vec2<f32>,
    @location(5) color: vec4<f32>,
    @location(6) @interpolate(flat) part_id: u32,
};

@vertex
fn vs_mesh(in: MeshVertexInput) -> MeshVertexOutput {
    let world_pos4 = scene.model * vec4<f32>(in.position, 1.0);
    let world_norm = normalize((scene.model * vec4<f32>(in.normal, 0.0)).xyz);

    var out: MeshVertexOutput;
    out.clip_position = scene.view_proj * world_pos4;
    out.world_pos = world_pos4.xyz;
    out.world_normal = world_norm;
    out.local_pos = in.position;
    out.local_normal = normalize(in.normal);
    out.uv = in.uv;
    out.color = in.color;
    out.part_id = in.part_id;
    return out;
}

fn compute_projected_uv(
    mapping_mode: u32,
    base_uv: vec2<f32>,
    local_pos: vec3<f32>,
    part_id: u32,
) -> vec2<f32> {
    let scale = scene.uv_params.x;
    let offset = scene.uv_params.yz;

    if (mapping_mode == 0u) {
        // UV Atlas
        return base_uv * scale + offset;
    } else if (mapping_mode == 1u) {
        // Planare dall'alto (XZ)
        let p = local_pos.xz * 0.36 + vec2<f32>(0.5, 0.5);
        return p * scale + offset;
    } else if (mapping_mode == 2u) {
        // Planare frontale (XY)
        let p = vec2<f32>(local_pos.x, -(local_pos.y - 1.15)) * 0.38 + vec2<f32>(0.5, 0.5);
        return p * scale + offset;
    } else if (mapping_mode == 3u) {
        // Proiezione cilindrica attorno all'asse Y
        let theta = atan2(local_pos.x, local_pos.z);
        let u = theta / 6.2831853 + 0.5;
        let v = 1.0 - local_pos.y * 0.42;
        return vec2<f32>(u, v) * scale + offset;
    } else if (mapping_mode == 4u) {
        // Proiezione sferica rispetto al centro verticale del modello
        let dir = normalize(local_pos - vec3<f32>(0.0, 1.15, 0.0));
        let u = atan2(dir.x, dir.z) / 6.2831853 + 0.5;
        let v = acos(clamp(dir.y, -1.0, 1.0)) / 3.1415927;
        return vec2<f32>(u, v) * scale + offset;
    } else if (mapping_mode == 6u) {
        // Palette Low-Poly: ogni parte pesca un tassello/sfumatura dal PNG
        let col = f32(part_id % 2u);
        let row = f32((part_id / 2u) % 2u);
        let cx = 0.25 + col * 0.50;
        let cy = 0.25 + row * 0.50;
        let micro = clamp((local_pos.y - 1.0) * 0.04, -0.06, 0.06);
        return vec2<f32>(cx + micro, cy - micro) + offset;
    }
    return base_uv * scale + offset;
}

@fragment
fn fs_mesh(in: MeshVertexOutput) -> @location(0) vec4<f32> {
    let mapping_mode = scene.mode_params.x;
    let shading_mode = scene.mode_params.y;
    let scale = scene.uv_params.x;
    let offset = scene.uv_params.yz;
    let sharp = max(scene.uv_params.w, 1.0);

    let uv = compute_projected_uv(mapping_mode, in.uv, in.local_pos, in.part_id);

    var albedo: vec3<f32>;
    if (mapping_mode == 5u) {
        // Triplanare: campiona i 3 piani ortogonali e fonde in base alla normale locale
        let wn = pow(abs(normalize(in.local_normal)), vec3<f32>(sharp));
        let w = wn / max(wn.x + wn.y + wn.z, 0.0001);

        let uv_x = (vec2<f32>(in.local_pos.z, -in.local_pos.y) * 0.42 + vec2<f32>(0.5, 0.5)) * scale + offset;
        let uv_y = (in.local_pos.xz * 0.42 + vec2<f32>(0.5, 0.5)) * scale + offset;
        let uv_z = (vec2<f32>(in.local_pos.x, -in.local_pos.y) * 0.42 + vec2<f32>(0.5, 0.5)) * scale + offset;

        let cx = textureSample(albedo_tex, albedo_sampler, uv_x).rgb;
        let cy = textureSample(albedo_tex, albedo_sampler, uv_y).rgb;
        let cz = textureSample(albedo_tex, albedo_sampler, uv_z).rgb;
        albedo = cx * w.x + cy * w.y + cz * w.z;
    } else if (mapping_mode == 7u) {
        // Solo colori parti/vertici (senza immagine)
        albedo = in.color.rgb;
    } else {
        albedo = textureSample(albedo_tex, albedo_sampler, uv).rgb;
    }

    let n = normalize(in.world_normal);

    // Modalita diagnostiche
    if (shading_mode == 2u) {
        // Unlit: colore PNG puro
        return vec4<f32>(albedo, 1.0);
    } else if (shading_mode == 3u) {
        // Debug UV: R=U, G=V + sottile griglia 10x10
        let fuv = fract(uv);
        let gx = step(0.95, fract(fuv.x * 10.0));
        let gy = step(0.95, fract(fuv.y * 10.0));
        let grid = max(gx, gy) * 0.35;
        let dbg = vec3<f32>(fuv.x, fuv.y, 0.18) + vec3<f32>(grid);
        return vec4<f32>(clamp(dbg, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
    } else if (shading_mode == 4u) {
        // Debug normali
        return vec4<f32>(n * 0.5 + vec3<f32>(0.5), 1.0);
    }

    let key_dir = normalize(scene.light_dir.xyz);
    let fill_dir = normalize(vec3<f32>(-key_dir.x, 0.35, -key_dir.z));
    let view_dir = normalize(scene.camera_pos.xyz - in.world_pos);
    let half_vec = normalize(key_dir + view_dir);

    let ndotl = max(dot(n, key_dir), 0.0);
    let fill = max(dot(n, fill_dir), 0.0);
    let rim = pow(1.0 - max(dot(n, view_dir), 0.0), 3.0);

    if (shading_mode == 1u) {
        // Toon / Cel-shading a 3 bande nette + rim light
        var band = 0.34;
        if (ndotl > 0.62) {
            band = 1.05;
        } else if (ndotl > 0.22) {
            band = 0.72;
        }
        let lit = albedo * band + vec3<f32>(0.95, 0.96, 1.0) * (rim * 0.18);
        return vec4<f32>(lit, 1.0);
    }

    // Illuminazione morbida 3D + speculare Blinn-Phong
    let spec = pow(max(dot(n, half_vec), 0.0), 28.0) * 0.22;
    let ambient = 0.26;
    let diffuse = ndotl * 0.74 + fill * 0.18;
    let lit = albedo * (ambient + diffuse)
        + vec3<f32>(1.0, 0.97, 0.92) * spec
        + vec3<f32>(0.45, 0.65, 0.85) * (rim * 0.14);

    return vec4<f32>(lit, 1.0);
}

// --- Pipeline 2: Linee 3D (griglia pavimento, assi XYZ, wireframe mesh) ---
struct LineVertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec4<f32>,
};

struct LineVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_line_world(in: LineVertexInput) -> LineVertexOutput {
    var out: LineVertexOutput;
    out.clip_position = scene.view_proj * vec4<f32>(in.position, 1.0);
    out.color = in.color;
    return out;
}

@vertex
fn vs_line_model(in: LineVertexInput) -> LineVertexOutput {
    var out: LineVertexOutput;
    let world_pos = scene.model * vec4<f32>(in.position, 1.0);
    out.clip_position = scene.view_proj * world_pos;
    out.color = in.color;
    return out;
}

@fragment
fn fs_line(in: LineVertexOutput) -> @location(0) vec4<f32> {
    return in.color;
}
