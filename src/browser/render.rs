use super::*;
use glam::{Mat4, Vec3, Vec4};
use web_sys::{CanvasRenderingContext2d, WebGl2RenderingContext as Gl, WebGlProgram};

pub struct Renderer {
    gl: Option<(Gl, WebGlProgram)>,
    flat: Option<CanvasRenderingContext2d>,
}
const VERT: &str = r#"#version 300 es
layout(location=0) in vec3 position;
layout(location=1) in vec4 color;
uniform mat4 matrix;
out vec4 tint;
out vec3 world;
void main(){world=position; tint=color; gl_Position=matrix*vec4(position,1.);}
"#;
const FRAG: &str = r#"#version 300 es
precision highp float;
in vec4 tint;
in vec3 world;
out vec4 pixel;
void main(){
 vec3 rgb=tint.rgb;
 if(world.z < -0.005){
    vec2 grid=abs(fract(world.xy - 0.5)-0.5)/max(fwidth(world.xy),vec2(.001));
    float line=1.-min(min(grid.x,grid.y),1.);
    float d=distance(world.xy,vec2(-1.,-1.));
    rgb=mix(vec3(.195,.235,.285),vec3(.077,.098,.136),smoothstep(1.,14.,d));
    rgb+=line*.072;
 }
 pixel=vec4(rgb,tint.a);
}
"#;
fn setup(canvas: &HtmlCanvasElement) -> Option<(Gl, WebGlProgram)> {
    let g: Gl = canvas.get_context("webgl2").ok()??.dyn_into().ok()?;
    let program = g.create_program()?;
    for (kind, src) in [(Gl::VERTEX_SHADER, VERT), (Gl::FRAGMENT_SHADER, FRAG)] {
        let sh = g.create_shader(kind)?;
        g.shader_source(&sh, src);
        g.compile_shader(&sh);
        if !g.get_shader_parameter(&sh, Gl::COMPILE_STATUS).as_bool()? {
            return None;
        }
        g.attach_shader(&program, &sh);
    }
    g.link_program(&program);
    if !g
        .get_program_parameter(&program, Gl::LINK_STATUS)
        .as_bool()?
    {
        return None;
    }
    g.use_program(Some(&program));
    let buf = g.create_buffer()?;
    g.bind_buffer(Gl::ARRAY_BUFFER, Some(&buf));
    for (i, size, offset) in [(0, 3, 0), (1, 4, 12)] {
        g.enable_vertex_attrib_array(i);
        g.vertex_attrib_pointer_with_i32(i, size, Gl::FLOAT, false, 28, offset);
    }
    g.enable(Gl::DEPTH_TEST);
    g.enable(Gl::BLEND);
    g.blend_func_separate(
        Gl::SRC_ALPHA,
        Gl::ONE_MINUS_SRC_ALPHA,
        Gl::ONE,
        Gl::ONE_MINUS_SRC_ALPHA,
    );
    Some((g, program))
}
impl Renderer {
    pub fn new(canvas: &HtmlCanvasElement) -> Self {
        let gl = setup(canvas);
        let flat = if gl.is_none() {
            canvas
                .get_context("2d")
                .ok()
                .flatten()
                .and_then(|c| c.dyn_into().ok())
        } else {
            None
        };
        Self { gl, flat }
    }
    pub fn draw(&self, app: &App) {
        let canvas = &app.canvas;
        let dpr = window().device_pixel_ratio().min(2.);
        let w = (f64::from(canvas.client_width()) * dpr).max(1.) as u32;
        let h = (f64::from(canvas.client_height()) * dpr).max(1.) as u32;
        if (w, h) != (canvas.width(), canvas.height()) {
            canvas.set_width(w);
            canvas.set_height(h);
        }
        let m = camera(app, w as f32 / h as f32);
        let mut mesh = Mesh(Vec::new());
        scene(&mut mesh, app, self.gl.is_none());
        if let Some((g, program)) = &self.gl {
            g.viewport(0, 0, w as i32, h as i32);
            g.clear_color(0.08, 0.105, 0.145, 1.);
            g.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
            g.uniform_matrix4fv_with_f32_array(
                g.get_uniform_location(program, "matrix").as_ref(),
                false,
                &m.to_cols_array(),
            );
            let arr = js_sys::Float32Array::from(mesh.0.as_slice());
            g.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &arr, Gl::DYNAMIC_DRAW);
            g.draw_arrays(Gl::TRIANGLES, 0, (mesh.0.len() / 7) as i32);
        } else if let Some(ctx) = &self.flat {
            paint(ctx, m, &mesh, w, h);
        }
    }
}
fn camera(a: &App, aspect: f32) -> Mat4 {
    if let Some(game) = &a.game {
        let (x, y, width, height, az) = match game.run.place.kind {
            Kind::Pallet => (0., -0.60, 14.1, 14.3, 0.33_f32),
            Kind::Parallel => (1.35, -1., 23.0, 11.4, 0.08),
            Kind::Ramp => (-2.15, -0.82, 18.0, 15.0, 0.27),
            Kind::Alley => (-1.8, -0.45, 18.8, 14.7, 0.24),
        };
        let center = Vec3::new(x, y, 0.45);
        let (s, c) = az.sin_cos();
        let eye = center + Vec3::new(s * 17., -c * 17., 24.);
        let hh = (width / aspect).max(height) * 0.5;
        let hw = hh * aspect;
        return Mat4::orthographic_rh_gl(-hw, hw, -hh, hh, 0.1, 90.)
            * Mat4::look_at_rh(eye, center, Vec3::Z);
    }
    let pose = a.frame().pose;
    let (mut x, mut y, mut size) = match a.place.kind {
        Kind::Ramp => (-2.26, -0.6, 16.35),
        Kind::Alley => (-2.6, 0.0, 16.5),
        Kind::Parallel => (0.35, -0.5, 22.4),
        Kind::Pallet => (0., 0., 11.5),
    };
    let (az, alt) = if a.view == 1 {
        (0., std::f32::consts::FRAC_PI_2)
    } else {
        (a.az, a.alt)
    };
    if a.view == 2 {
        let [x, y] = pose.point(a.v.base * 0.56, a.v.width * 0.22);
        let eye = Vec3::new(x as f32, y as f32, (a.v.height * 0.78) as f32);
        let dir = Vec3::new(pose.yaw.cos() as f32, pose.yaw.sin() as f32, -0.20);
        return Mat4::perspective_rh_gl((1.22 / a.zoom).clamp(0.5, 2.0), aspect, 0.06, 100.)
            * Mat4::look_at_rh(eye, eye + dir, Vec3::Z);
    }
    if a.manual.is_some() {
        let c = pose.point(a.v.center(), 0.);
        x = c[0] as f32;
        y = c[1] as f32;
        size = 12.;
    }
    if a.manual.is_none() && a.place.depth > 6. && a.place.kind != Kind::Parallel {
        let extra = (a.place.depth - 6.) as f32;
        size += extra;
        y += extra / 2.;
    }
    let center = Vec3::new(x, y, 0.35);
    let (s, c) = az.sin_cos();
    let (t, u) = alt.sin_cos();
    let forward = Vec3::new(-s, c, 0.);
    let eye = center + (-forward * u + Vec3::Z * t) * 30.;
    let hh = (size / aspect).max(if a.view == 1 {
        14.8
    } else {
        10.6 + (a.place.depth as f32 - 6.).max(0.)
    }) * 0.5
        / a.zoom;
    let hw = hh * aspect;
    Mat4::orthographic_rh_gl(-hw, hw, -hh, hh, 0.1, 90.)
        * Mat4::look_at_rh(eye, center, forward * t + Vec3::Z * u)
}
// A software depth buffer keeps thin lines and nearby walls in the correct
// order in Canvas2D, even where two projected triangles intersect.
fn paint(ctx: &CanvasRenderingContext2d, m: Mat4, mesh: &Mesh, w: u32, h: u32) {
    let count = (w * h) as usize;
    let mut pixels = [36, 46, 58, 255u8].repeat(count);
    let mut depth = vec![1.0f32; count];
    for data in mesh.0.as_chunks::<21>().0 {
        let mut points = [Vec3::ZERO; 3];
        let mut visible = true;
        for (out, p) in points.iter_mut().zip(data.as_chunks::<7>().0) {
            let q = m * Vec4::new(p[0], p[1], p[2], 1.);
            if q.w <= 0.01 {
                visible = false;
                break;
            }
            *out = Vec3::new(
                (1. + q.x / q.w) * w as f32 / 2.,
                (1. - q.y / q.w) * h as f32 / 2.,
                q.z / q.w,
            );
        }
        if !visible {
            continue;
        }
        let [a, b, c] = points;
        let low = a.min(b).min(c).max(Vec3::ZERO);
        let high = a
            .max(b)
            .max(c)
            .ceil()
            .min(Vec3::new(w as f32, h as f32, 1.));
        let (u, v) = (b - a, c - a);
        let area = u.x * v.y - u.y * v.x;
        if area.abs() < 0.00001 {
            continue;
        }
        let color = &data[3..6];
        let alpha = data[6];
        for y in low.y as u32..high.y as u32 {
            for x in low.x as u32..high.x as u32 {
                let dx = x as f32 + 0.5 - a.x;
                let dy = y as f32 + 0.5 - a.y;
                let s = (dx * v.y - dy * v.x) / area;
                let t = (dy * u.x - dx * u.y) / area;
                if s < 0. || t < 0. || s + t > 1. {
                    continue;
                }
                let z = a.z + u.z * s + v.z * t;
                let i = (y * w + x) as usize;
                if z >= depth[i] {
                    continue;
                }
                depth[i] = z;
                for (dst, src) in pixels[4 * i..4 * i + 3].iter_mut().zip(color) {
                    *dst = (alpha * src * 255. + (1. - alpha) * f32::from(*dst)) as u8;
                }
            }
        }
    }
    if let Ok(img) =
        web_sys::ImageData::new_with_u8_clamped_array_and_sh(wasm_bindgen::Clamped(&pixels), w, h)
    {
        let _ = ctx.put_image_data(&img, 0., 0.);
    }
}
type Point = [f64; 3];
struct Mesh(Vec<f32>);
fn pt(p: [f64; 2], z: f64) -> Point {
    [p[0], p[1], z]
}
const MINT: u32 = 0x4ceac3;
const RED: u32 = 0xff5267;
fn shade(col: u32, k: f64) -> u32 {
    let ch = |n: u32| (((col >> n & 255) as f64 * k).min(255.) as u32) << n;
    ch(0) + ch(8) + ch(16)
}
impl Mesh {
    fn quad(&mut self, p: [Point; 4], color: u32, opacity: f32) {
        let rgb = [
            (color >> 16) as f32 / 255.,
            ((color >> 8) & 255) as f32 / 255.,
            (color & 255) as f32 / 255.,
        ];
        for i in [0, 1, 2, 0, 2, 3] {
            let [x, y, z] = p[i];
            self.0.extend([
                x as f32, y as f32, z as f32, rgb[0], rgb[1], rgb[2], opacity,
            ]);
        }
    }
    fn line(&mut self, a: [f64; 2], b: [f64; 2], z: f64, width: f64, color: u32) {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let f = width / 2. / dx.hypot(dy).max(1e-8);
        let p = |[x, y]: [f64; 2], s: f64| [x - dy * f * s, y + dx * f * s, z];
        self.quad([p(a, 1.), p(a, -1.), p(b, -1.), p(b, 1.)], color, 1.);
    }
    fn rect(&mut self, b: Block, z: f64, col: u32, alpha: f32) {
        let (x, y, w, d) = (b.x, b.y, b.w / 2., b.d / 2.);
        self.quad(
            [
                [x - w, y - d, z],
                [x + w, y - d, z],
                [x + w, y + d, z],
                [x - w, y + d, z],
            ],
            col,
            alpha,
        );
    }
    fn solid(&mut self, b: Block, z: f64, h: f64, col: u32) {
        let ring = |t: f64| {
            [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                .map(|(x, y)| [b.x + x * b.w / 2., b.y + y * b.d / 2., t])
        };
        let low = ring(z);
        let high = ring(z + h);
        for (i, k) in [0.65, 0.46, 0.58, 0.78].iter().enumerate() {
            let j = (i + 1) % 4;
            self.quad([low[i], low[j], high[j], high[i]], shade(col, *k), 1.);
        }
        self.quad(high, col, 1.);
    }
}
fn scene(m: &mut Mesh, a: &App, flat: bool) {
    let (place, v, f, view, class) = if let Some(g) = &a.game {
        let r = &g.run;
        (
            &r.place,
            r.v,
            r.frame,
            0,
            if r.v.height < 1.53 { 1 } else { 2 },
        )
    } else {
        (&a.place, a.v, a.frame(), a.view, a.class)
    };
    let block = |x, y, w, d| Block::new(false, x, y, w, d);
    if flat {
        for i in -20..=20 {
            let t = f64::from(i);
            m.line([-20., t], [20., t], 0., 0.015, 0x364352);
            m.line([t, -20.], [t, 20.], 0., 0.015, 0x364352);
        }
    } else {
        m.rect(block(0., 0., 180., 180.), -0.01, 0x202734, 1.);
    }
    let d = place.depth;
    let w = place.width;
    let parallel = place.kind == Kind::Parallel;
    let target = if parallel {
        block(0., w / 2., d, w)
    } else {
        block(0., d / 2., w, d)
    };
    m.rect(target, 0.002, MINT, 0.13);
    if place.kind == Kind::Ramp {
        for i in [-1.5, -0.5, 0.5, 1.5] {
            let x = w * i;
            m.line([x, 0.], [x, d - 0.2], 0.004, 0.085, 0xbac6cf);
            m.line([x - 0.16, 0.], [x + 0.16, 0.], 0.005, 0.085, 0xbac6cf);
        }
        m.line(
            [-w * 1.5, d - 0.2],
            [w * 1.5, d - 0.2],
            0.004,
            0.08,
            0xbac6cf,
        );
        for i in -11..=3 {
            let x = f64::from(i) * 0.85;
            m.line([x, -5.83], [x + 0.4, -5.83], 0.004, 0.06, 0xeabe65);
        }
        for i in 0..5 {
            let x = -8.9 + f64::from(i) * 0.5;
            m.line([x, -5.55], [x, -1.3], 0.004, 0.13, 0x4b5767);
        }
    }
    let (x, y) = (target.x, target.y);
    let (hw, hd) = (target.w / 2., target.d / 2.);
    let boundary = [
        [x - hw, y - hd],
        [x + hw, y - hd],
        [x + hw, y + hd],
        [x - hw, y + hd],
    ];
    for i in 0..4 {
        m.line(boundary[i], boundary[(i + 1) % 4], 0.009, 0.075, MINT);
    }
    let yp = if parallel { y } else { d - 1.04 };
    for (p, q) in [
        ([-0.27, -0.48], [-0.27, 0.48]),
        ([-0.27, 0.44], [0.18, 0.44]),
        ([0.18, 0.44], [0.33, 0.29]),
        ([0.33, 0.29], [0.33, 0.09]),
        ([0.33, 0.09], [0.18, -0.06]),
        ([0.18, -0.06], [-0.27, -0.06]),
    ] {
        m.line(
            [x + p[0], yp + p[1]],
            [x + q[0], yp + q[1]],
            0.012,
            0.14,
            MINT,
        );
    }
    if let Some(g) = &a.game {
        // Project both wheel paths at the current steering lock, stopping at first contact.
        if g.run.fits() {
            let mut pose = f.pose;
            let reverse = if g.run.started() { f.reverse } else { parallel };
            let step = if reverse { -0.12 } else { 0.12 };
            for i in 0..30 {
                let next = pose.drive(v, f.steering, step);
                let hit = !place.check(v, next).clear();
                let u = if reverse { -v.rear() } else { v.base + v.front };
                for side in [-0.5, 0.5] {
                    let y = side * v.width;
                    if i % 4 != 3 || hit {
                        m.line(
                            pose.point(u, y),
                            next.point(u, y),
                            0.025,
                            0.056,
                            if hit { RED } else { 0xffd575 },
                        );
                    }
                }
                if hit {
                    break;
                }
                pose = next;
            }
        }
        if place.kind == Kind::Pallet {
            for side in [-1., 1.] {
                for i in 0..6 {
                    let x = side * (w / 2. + 0.45 + i as f64 * 0.38);
                    m.line([x, 0.], [x + side * 0.85, 0.85], 0.012, 0.12, 0x68778a);
                }
                for i in 0..6 {
                    let y = -5.8 + i as f64;
                    m.line(
                        [side * 1.6, y],
                        [side * 1.6, y + 0.5],
                        0.013,
                        0.07,
                        0xdbbe76,
                    );
                }
            }
        }
    } else {
        let frames = a.manual.as_ref().unwrap_or(&a.plan.frames);
        let stride = if flat { 6 } else { 3 };
        let mut prev = frames[0];
        for (i, cur) in frames.iter().enumerate().skip(1) {
            if i % stride != 0 && i + 1 != frames.len() && cur.gap.clear() == prev.gap.clear() {
                continue;
            }
            let from = prev.pose;
            let to = cur.pose;
            let bad = !cur.gap.clear() || !prev.gap.clear();
            let col = if bad { RED } else { MINT };
            let u = v.center();
            let r = v.width / 2. + MIRROR;
            let from_pts = from.traces(v);
            let to_pts = to.traces(v);
            let section = [
                pt(from.point(u, r), 0.015),
                pt(from.point(u, -r), 0.015),
                pt(to.point(u, -r), 0.015),
                pt(to.point(u, r), 0.015),
            ];
            m.quad(section, col, if bad { 0.52 } else { 0.21 });
            for j in 0..6 {
                m.line(
                    from_pts[j],
                    to_pts[j],
                    0.019,
                    if j >= 4 { 0.034 } else { 0.018 },
                    if bad {
                        RED
                    } else if j >= 4 {
                        MINT
                    } else {
                        0x41968c
                    },
                );
            }
            if i % 20 < 12 {
                m.line(
                    from.point(u, 0.),
                    to.point(u, 0.),
                    0.024,
                    0.065,
                    if bad { RED } else { 0xb1fff0 },
                );
            }
            if i % 90 == 0 && i + 35 < frames.len() {
                let sign = if cur.reverse { -1. } else { 1. };
                for side in [-0.20, 0.20] {
                    m.line(
                        to.point(u + 0.1 * sign, 0.),
                        to.point(u - 0.13 * sign, side),
                        0.027,
                        0.085,
                        0xe0fff5,
                    );
                }
            }
            prev = *cur;
        }
    }
    for (i, &b) in place.blocks.iter().enumerate() {
        let danger = matches!(f.gap.cause,Cause::Obstacle(j,_) if j==i) && !f.gap.clear();
        if a.game.is_some() && b.w.min(b.d) >= 1.75 && b.w.max(b.d) >= 4. {
            // A parked car is a fixed obstacle. Its rectangle includes both mirrors.
            let length = b.w.max(b.d);
            let parked = Vehicle {
                width: b.w.min(b.d) - 2. * MIRROR,
                length,
                ..Vehicle::preset(1)
            };
            let yaw = if b.w > b.d {
                0.
            } else if b.x < 0. {
                -RIGHT
            } else {
                RIGHT
            };
            let [x, y] = Pose {
                x: b.x,
                y: b.y,
                yaw,
            }
            .point(-parked.center(), 0.);
            let frame = Frame {
                pose: Pose { x, y, yaw },
                gap: Gap {
                    value: if danger { 0. } else { 1. },
                    cause: Cause::Route,
                },
                steering: 0.,
                reverse: false,
            };
            vehicle(
                m,
                parked,
                frame,
                1,
                if b.x < 0. { 0x5982a8 } else { 0xb57754 },
            );
            continue;
        }
        let col = if danger {
            RED
        } else if a.editing == Some(i) {
            MINT
        } else if b.pillar {
            0xc1cad4
        } else {
            0x8795a7
        };
        let height = if b.pillar {
            2.05
        } else if view == 2 {
            1.6
        } else {
            0.56
        };
        for j in 1..=4 {
            let e = 0.11 * f64::from(j);
            m.rect(
                block(b.x - e / 2., b.y + e / 2., b.w + e, b.d + e),
                0.03 - 0.001 * f64::from(j),
                0x080e18,
                0.17,
            );
        }
        m.solid(b, 0.035, height, col);
        if b.pillar {
            for j in 0..5 {
                m.solid(
                    block(b.x, b.y, b.w + 0.018, b.d + 0.018),
                    0.05 + 0.16 * f64::from(j),
                    0.16,
                    if j % 2 == 0 { 0x252c36 } else { 0xffc243 },
                );
            }
        } else {
            let (nx, ny) = if b.w > b.d { (0., 0.012) } else { (0.012, 0.) };
            m.solid(
                block(b.x, b.y, b.w + nx, b.d + ny),
                height * 0.62,
                0.045,
                0xb6c2ce,
            );
        }
    }
    if view != 2 {
        vehicle(m, v, f, class, 0xedf4ff);
    } else {
        let p = f.pose;
        // Visible edge of the hood and dash, in the driver's reference frame.
        let cockpit =
            |x: f64, y: f64, z: f64| pt(p.point(v.base * 0.56 + x, y), v.height * 0.78 + z);
        m.quad(
            [(-1., 0.48), (1., 0.48), (1., 0.95), (-1., 0.95)]
                .map(|(side, x)| cockpit(x, side * v.width * 0.49, -0.40)),
            if f.gap.clear() { 0x9caec2 } else { RED },
            1.,
        );
        for (z, col) in [(-0.285, 0x47576a), (-0.30, 0x1c2635), (-0.34, 0x101721)] {
            m.quad(
                [(-1., z), (1., z), (1., -1.), (-1., -1.)]
                    .map(|(side, h)| cockpit(0.44 + (z + 0.285) * 0.3, side * v.width, h)),
                col,
                1.,
            );
        }
        let hub = 0.22 * v.width;
        for side in [-1., 1.] {
            m.quad(
                [
                    (0.025, -0.32),
                    (0.13, -0.274),
                    (0.13, -0.296),
                    (0.025, -0.36),
                ]
                .map(|(y, z)| cockpit(0.352, hub + y * side, z)),
                0x0b121e,
                1.,
            );
        }
        m.quad(
            [
                (-0.057, -0.31),
                (0.057, -0.31),
                (0.045, -0.40),
                (-0.045, -0.40),
            ]
            .map(|(y, z)| cockpit(0.349, hub + y, z)),
            0x202b3c,
            1.,
        );
        for i in 0..72 {
            let rim = |n: i32, r: f64| {
                let a = f64::from(n) * std::f64::consts::PI / 36.;
                cockpit(0.35, 0.22 * v.width + a.cos() * r, -0.335 + a.sin() * r)
            };
            m.quad(
                [
                    rim(i, 0.124),
                    rim(i + 1, 0.124),
                    rim(i + 1, 0.146),
                    rim(i, 0.146),
                ],
                0x080f18,
                1.,
            );
            m.quad(
                [
                    rim(i, 0.146),
                    rim(i + 1, 0.146),
                    rim(i + 1, 0.15),
                    rim(i, 0.15),
                ],
                0x536278,
                1.,
            );
        }
    }
}
fn vehicle(m: &mut Mesh, v: Vehicle, f: Frame, class: usize, paint: u32) {
    let p = f.pose;
    let (rear, front, half, h) = (-v.rear(), v.base + v.front, v.width / 2., v.height);
    let white = if f.gap.clear() { paint } else { 0xff5f69 };
    let local = |x, y, z| pt(p.point(x, y), z);
    let ring = |a: f64, b: f64, r: f64, z: f64, cut: f64| {
        [
            (a + cut, -r),
            (b - cut, -r),
            (b, -r + cut),
            (b, r - cut),
            (b - cut, r),
            (a + cut, r),
            (a, r - cut),
            (a, -r + cut),
        ]
        .map(|(x, y)| local(x, y, z))
    };
    for j in 0..5 {
        let e = 0.055 * f64::from(j);
        m.quad(
            [
                (rear - e, -half - e),
                (front + e, -half - e),
                (front + e, half + e),
                (rear - e, half + e),
            ]
            .map(|(x, y)| local(x, y, 0.031 + e * 0.01)),
            0x030810,
            0.2,
        );
    }
    let lower = ring(rear + 0.06, front - 0.07, half - 0.045, 0.14, 0.24);
    let skirt = ring(rear, front, half, 0.32, 0.21);
    let hood = ring(rear + 0.055, front - 0.065, half - 0.025, h * 0.54, 0.22);
    let belt = ring(rear + 0.15, front - 0.27, half - 0.065, h * 0.61, 0.23);
    let (back, nose) = match class {
        1 => (rear + 0.61, v.base + 0.05),
        5 => (v.base - 0.72, front - 0.25),
        _ => (rear + 0.2, v.base + 0.08),
    };
    let glass = ring(back, nose, half - 0.08, h * 0.615, 0.13);
    let roof = ring(
        back + if class == 1 { 0.65 } else { 0.22 },
        nose - if class == 5 { 0.32 } else { 0.74 },
        half - 0.22,
        h * 0.97,
        0.14,
    );
    let cap = ring(
        back + if class == 1 { 0.77 } else { 0.32 },
        nose - if class == 5 { 0.39 } else { 0.84 },
        half - 0.31,
        h,
        0.12,
    );
    let mut band = |a: [Point; 8], b: [Point; 8], base: u32| {
        for (i, k) in [0.74, 0.89, 0.82, 0.79, 0.7, 0.65, 0.62, 0.70]
            .iter()
            .enumerate()
        {
            let j = (i + 1) % 8;
            let col = if base == 0x274460 && i % 2 == 1 {
                shade(white, 0.85)
            } else {
                shade(base, *k)
            };
            m.quad([a[i], a[j], b[j], b[i]], col, 1.);
        }
    };
    band(lower, skirt, 0x36414c);
    band(skirt, hood, white);
    band(hood, belt, white);
    band(belt, glass, white);
    band(glass, roof, 0x274460);
    band(roof, cap, white);
    for i in 1..7 {
        m.quad([cap[0], cap[i], cap[i + 1], cap[i + 1]], white, 1.);
    }
    if class == 5 {
        m.quad(
            [
                (rear + 0.3, -half + 0.2),
                (back - 0.1, -half + 0.2),
                (back - 0.1, half - 0.2),
                (rear + 0.3, half - 0.2),
            ]
            .map(|(x, y)| local(x, y, h * 0.63)),
            0x778399,
            1.,
        );
    }
    for sign in [-1., 1.] {
        let side = half * sign;
        let mid = (back + nose) / 2.;
        m.quad(
            [
                (mid - 0.055, 0.074, 0.62),
                (mid + 0.055, 0.074, 0.62),
                (mid + 0.055, 0.215, 0.968),
                (mid - 0.055, 0.215, 0.968),
            ]
            .map(|(x, t, z)| local(x, side - t * sign, h * z)),
            0x101c2a,
            1.,
        );
        for x in [mid - 0.45, mid + 0.24] {
            m.quad(
                [(x, 0.47), (x + 0.18, 0.47), (x + 0.18, 0.49), (x, 0.49)]
                    .map(|(x, z)| local(x, side - 0.009 * sign, h * z)),
                0x657284,
                1.,
            );
        }
        let mx = v.base - 0.36;
        m.quad(
            [
                (mx - 0.066, half - 0.14),
                (mx + 0.066, half - 0.14),
                (mx + 0.066, half + MIRROR),
                (mx - 0.066, half + MIRROR),
            ]
            .map(|(x, y)| local(x, y * sign, h * 0.64)),
            white,
            1.,
        );
        for (x, col) in [(front, 0xc1f6ff), (rear, 0xff3c4c)] {
            let d = if x == front { -1. } else { 1. };
            m.quad(
                [
                    (0.02, 0.25, 0.42),
                    (0.02, 0.64, 0.42),
                    (0.09, 0.64, 0.56),
                    (0.16, 0.24, 0.55),
                ]
                .map(|(dx, y, z)| local(x + d * dx, sign * y, h * z)),
                col,
                1.,
            );
            m.quad(
                [(0.02, 0.25), (0.35, 0.25), (0.36, 0.33), (0.03, 0.32)]
                    .map(|(dx, z)| local(x + d * dx, sign * (half - 0.035), h * z)),
                col,
                1.,
            );
        }
        for x in [0., v.base] {
            let axle = if x == 0. {
                0.
            } else {
                v.wheel_angle(f.steering, side - 0.08 * sign)
            };
            let wheel = |i: i32, r: f64, off: f64| {
                let angle = f64::from(i) * std::f64::consts::PI / 10.;
                let (s, c) = axle.sin_cos();
                local(
                    x + r * angle.cos() * c - off * sign * s,
                    side - 0.08 * sign + r * angle.cos() * s + off * sign * c,
                    0.325 + r * angle.sin(),
                )
            };
            for i in 0..20 {
                let j = i + 1;
                m.quad(
                    [
                        wheel(i, 0.33, -0.12),
                        wheel(j, 0.33, -0.12),
                        wheel(j, 0.33, 0.12),
                        wheel(i, 0.33, 0.12),
                    ],
                    0x1b2230,
                    1.,
                );
                for (r, t, col) in [
                    (0.33, 0.12, 0x0c111b),
                    (0.217, 0.124, 0xadbacc),
                    (0.17, 0.127, if i % 3 == 0 { 0x303c49 } else { 0x6a7a90 }),
                    (0.065, 0.13, 0xcbd5df),
                ] {
                    let center = wheel(0, 0., t);
                    m.quad([center, wheel(i, r, t), wheel(j, r, t), center], col, 1.);
                }
            }
        }
    }
    m.quad(
        [(-0.48, 0.23), (0.48, 0.23), (0.42, 0.42), (-0.42, 0.42)]
            .map(|(y, z)| local(front + 0.002, y, h * z)),
        0x192430,
        1.,
    );
    m.quad(
        [(-0.22, 0.29), (0.22, 0.29), (0.22, 0.36), (-0.22, 0.36)]
            .map(|(y, z)| local(front + 0.01, y, h * z)),
        0xc3ccde,
        1.,
    );
}
