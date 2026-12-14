//! Pure-CPU Deterministic `egui` Tessellation Rasterizer (`0%` GPU usage!).
//! Executes the ACTUAL `PrismHyperionApp::draw_ui` through `egui::Context::run`,
//! uploads the `egui` font atlas textures in RAM, rasterizes every tessellated
//! `ClippedPrimitive::Mesh` triangle with premultiplied-alpha blending + scissor clip,
//! and writes lossless PNG screenshots of the REAL native desktop client!

use crate::desktop_ui::{PrismHyperionApp, PrismTab, configure_fonts_and_style};
use egui::{ImageData, RawInput, Rect, TextureId, epaint::Primitive};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

struct CpuTexture {
    w: usize,
    h: usize,
    rgba: Vec<u8>,
}

impl CpuTexture {
    fn from_image_data(data: &ImageData) -> Self {
        match data {
            ImageData::Color(c) => {
                let mut rgba = Vec::with_capacity(c.pixels.len() * 4);
                for px in &c.pixels {
                    rgba.extend_from_slice(&px.to_array());
                }
                Self { w: c.size[0], h: c.size[1], rgba }
            }
            ImageData::Font(f) => {
                let mut rgba = Vec::with_capacity(f.pixels.len() * 4);
                for c in f.srgba_pixels(None) {
                    rgba.extend_from_slice(&c.to_array());
                }
                Self { w: f.size[0], h: f.size[1], rgba }
            }
        }
    }

    fn update_sub(&mut self, pos: [usize; 2], sub: &CpuTexture) {
        for sy in 0..sub.h {
            let dy = pos[1] + sy;
            if dy >= self.h { continue; }
            for sx in 0..sub.w {
                let dx = pos[0] + sx;
                if dx >= self.w { continue; }
                let si = (sy * sub.w + sx) * 4;
                let di = (dy * self.w + dx) * 4;
                self.rgba[di..di + 4].copy_from_slice(&sub.rgba[si..si + 4]);
            }
        }
    }

    #[inline]
    fn sample_bilinear(&self, u: f32, v: f32) -> [f32; 4] {
        let fx = (u * self.w as f32 - 0.5).clamp(0.0, (self.w - 1) as f32);
        let fy = (v * self.h as f32 - 0.5).clamp(0.0, (self.h - 1) as f32);
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let x1 = (x0 + 1).min(self.w - 1);
        let y1 = (y0 + 1).min(self.h - 1);
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;

        let px = |x: usize, y: usize| -> [f32; 4] {
            let i = (y * self.w + x) * 4;
            [
                self.rgba[i] as f32 / 255.0,
                self.rgba[i + 1] as f32 / 255.0,
                self.rgba[i + 2] as f32 / 255.0,
                self.rgba[i + 3] as f32 / 255.0,
            ]
        };
        let c00 = px(x0, y0);
        let c10 = px(x1, y0);
        let c01 = px(x0, y1);
        let c11 = px(x1, y1);
        let mut out = [0.0f32; 4];
        for k in 0..4 {
            let top = c00[k] * (1.0 - tx) + c10[k] * tx;
            let bot = c01[k] * (1.0 - tx) + c11[k] * tx;
            out[k] = top * (1.0 - ty) + bot * ty;
        }
        out
    }
}

pub fn render_desktop_screenshots_cpu(app: &mut PrismHyperionApp, out_dir: &Path) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("mkdir: {e}"))?;
    let w = 1440usize;
    let h = 860usize;
    let ctx = egui::Context::default();
    configure_fonts_and_style(&ctx);
    let mut textures: HashMap<TextureId, CpuTexture> = HashMap::new();

    let shots: [(&str, usize, PrismTab, bool); 4] = [
        ("desktop_01_cockpit_infra.png", 0, PrismTab::Cockpit, true),
        ("desktop_02_lisp_policy_fortran.png", 0, PrismTab::WhatIfLispPolicy, true),
        ("desktop_03_nexus_galaxy_fdr.png", 0, PrismTab::NexusGalaxy, true),
        ("desktop_04_polyglot_qa_lisp_spec.png", 2, PrismTab::Cockpit, true),
    ];

    let mut saved = Vec::new();
    for (fname, spec_idx, tab, use_fdr) in shots {
        app.switch_spec(spec_idx);
        app.active_tab = tab;
        app.nexus_use_fdr = use_fdr;
        app.nexus_show_zero_control = false;

        // Run 2 layout passes so egui stabilizes dynamic widget sizing & font atlas!
        let mut full_out = None;
        for _ in 0..2 {
            let raw = RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(w as f32, h as f32))),
                ..Default::default()
            };
            let out = ctx.run(raw, |c| app.draw_ui(c));
            for (tid, delta) in &out.textures_delta.set {
                let sub = CpuTexture::from_image_data(&delta.image);
                if let Some(pos) = delta.pos {
                    if let Some(existing) = textures.get_mut(tid) {
                        existing.update_sub(pos, &sub);
                    }
                } else {
                    textures.insert(*tid, sub);
                }
            }
            full_out = Some(out);
        }

        let out = full_out.unwrap();
        let prims = ctx.tessellate(out.shapes, 1.0);
        let mut fb = vec![0u8; w * h * 4];
        for px in fb.chunks_exact_mut(4) {
            px[0] = 13;
            px[1] = 17;
            px[2] = 23;
            px[3] = 255;
        }

        for cp in &prims {
            let clip = cp.clip_rect;
            let cx0 = (clip.min.x.floor() as isize).clamp(0, w as isize) as usize;
            let cy0 = (clip.min.y.floor() as isize).clamp(0, h as isize) as usize;
            let cx1 = (clip.max.x.ceil() as isize).clamp(0, w as isize) as usize;
            let cy1 = (clip.max.y.ceil() as isize).clamp(0, h as isize) as usize;
            if cx0 >= cx1 || cy0 >= cy1 { continue; }

            if let Primitive::Mesh(mesh) = &cp.primitive {
                let tex = textures.get(&mesh.texture_id);
                for tri in mesh.indices.chunks_exact(3) {
                    let v0 = mesh.vertices[tri[0] as usize];
                    let v1 = mesh.vertices[tri[1] as usize];
                    let v2 = mesh.vertices[tri[2] as usize];
                    raster_tri(&mut fb, w, cx0, cy0, cx1, cy1, v0, v1, v2, tex);
                }
            }
        }

        let out_path = out_dir.join(fname);
        let file = File::create(&out_path).map_err(|e| format!("create png: {e}"))?;
        let mut enc = png::Encoder::new(BufWriter::new(file), w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().map_err(|e| format!("png hdr: {e}"))?;
        writer.write_image_data(&fb).map_err(|e| format!("png data: {e}"))?;
        saved.push(out_path.to_string_lossy().to_string());
    }

    // Also render Tab 5 (Axiom-Gain), Tab 6 (Datagen Lab), Tab 7 (Polyglot QA), and Tab 2 (Ontology Graph)!
    for (fname, tab) in [
        ("desktop_05_polyglot_qa.png", PrismTab::PolyglotQa),
        ("desktop_06_ontology_graph.png", PrismTab::OntologyGraph),
        ("desktop_07_axiom_gain.png", PrismTab::AxiomGain),
        ("desktop_08_datagen_lab.png", PrismTab::DatagenLab),
    ] {
        app.switch_spec(0);
        app.active_tab = tab;
        if tab == PrismTab::DatagenLab {
            app.datagen_spec_idx = 0;
            app.datagen_dirtiness = 0.6;
            app.datagen_link = 4;
            app.datagen_seed = "logistics_demo".into();
            app.datagen_selected_event = 0;
            app.refresh_datagen();
        }
        let mut full_out = None;
        for _ in 0..2 {
            let raw = RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(w as f32, h as f32))),
                ..Default::default()
            };
            let out = ctx.run(raw, |c| app.draw_ui(c));
            for (tid, delta) in &out.textures_delta.set {
                let sub = CpuTexture::from_image_data(&delta.image);
                if let Some(pos) = delta.pos {
                    if let Some(existing) = textures.get_mut(tid) {
                        existing.update_sub(pos, &sub);
                    }
                } else {
                    textures.insert(*tid, sub);
                }
            }
            full_out = Some(out);
        }
        let prims = ctx.tessellate(full_out.unwrap().shapes, 1.0);
        let mut fb = vec![0u8; w * h * 4];
        for px in fb.chunks_exact_mut(4) {
            px[0] = 13; px[1] = 17; px[2] = 23; px[3] = 255;
        }
        for cp in &prims {
            let clip = cp.clip_rect;
            let cx0 = (clip.min.x.floor() as isize).clamp(0, w as isize) as usize;
            let cy0 = (clip.min.y.floor() as isize).clamp(0, h as isize) as usize;
            let cx1 = (clip.max.x.ceil() as isize).clamp(0, w as isize) as usize;
            let cy1 = (clip.max.y.ceil() as isize).clamp(0, h as isize) as usize;
            if cx0 >= cx1 || cy0 >= cy1 { continue; }
            if let Primitive::Mesh(mesh) = &cp.primitive {
                let tex = textures.get(&mesh.texture_id);
                for tri in mesh.indices.chunks_exact(3) {
                    raster_tri(
                        &mut fb, w, cx0, cy0, cx1, cy1,
                        mesh.vertices[tri[0] as usize],
                        mesh.vertices[tri[1] as usize],
                        mesh.vertices[tri[2] as usize],
                        tex,
                    );
                }
            }
        }
        let out_path = out_dir.join(fname);
        let file = File::create(&out_path).map_err(|e| format!("create png: {e}"))?;
        let mut enc = png::Encoder::new(BufWriter::new(file), w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().map_err(|e| format!("png hdr: {e}"))?;
        writer.write_image_data(&fb).map_err(|e| format!("png data: {e}"))?;
        saved.push(out_path.to_string_lossy().to_string());
    }

    // Also render Datagen Lab with Native PRISM-LISP spec (grid_incident_datagen.lisp)
    if app.datagen_specs.len() > 1 {
        app.switch_spec(2);
        app.active_tab = PrismTab::DatagenLab;
        app.datagen_spec_idx = 1;
        app.datagen_dirtiness = 0.3;
        app.datagen_link = 4;
        app.datagen_seed = "logistics_demo".into();
        app.datagen_selected_event = 0;
        app.refresh_datagen();
        let mut full_out = None;
        for _ in 0..2 {
            let raw = RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(w as f32, h as f32))),
                ..Default::default()
            };
            let out = ctx.run(raw, |c| app.draw_ui(c));
            for (tid, delta) in &out.textures_delta.set {
                let sub = CpuTexture::from_image_data(&delta.image);
                if let Some(pos) = delta.pos {
                    if let Some(existing) = textures.get_mut(tid) {
                        existing.update_sub(pos, &sub);
                    }
                } else {
                    textures.insert(*tid, sub);
                }
            }
            full_out = Some(out);
        }
        let prims = ctx.tessellate(full_out.unwrap().shapes, 1.0);
        let mut fb = vec![0u8; w * h * 4];
        for px in fb.chunks_exact_mut(4) { px[0] = 8; px[1] = 11; px[2] = 19; px[3] = 255; }
        for cp in &prims {
            let clip = cp.clip_rect;
            let cx0 = (clip.min.x.floor() as isize).clamp(0, w as isize) as usize;
            let cy0 = (clip.min.y.floor() as isize).clamp(0, h as isize) as usize;
            let cx1 = (clip.max.x.ceil() as isize).clamp(0, w as isize) as usize;
            let cy1 = (clip.max.y.ceil() as isize).clamp(0, h as isize) as usize;
            if cx0 >= cx1 || cy0 >= cy1 { continue; }
            if let Primitive::Mesh(mesh) = &cp.primitive {
                let tex = textures.get(&mesh.texture_id);
                for tri in mesh.indices.chunks_exact(3) {
                    raster_tri(&mut fb, w, cx0, cy0, cx1, cy1, mesh.vertices[tri[0] as usize], mesh.vertices[tri[1] as usize], mesh.vertices[tri[2] as usize], tex);
                }
            }
        }
        let out_path = out_dir.join("desktop_09_datagen_lisp_spec.png");
        let file = File::create(&out_path).map_err(|e| format!("create png: {e}"))?;
        let mut enc = png::Encoder::new(BufWriter::new(file), w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().map_err(|e| format!("png hdr: {e}"))?;
        writer.write_image_data(&fb).map_err(|e| format!("png data: {e}"))?;
        saved.push(out_path.to_string_lossy().to_string());
    }

    Ok(saved)
}

/// Pure-CPU deterministic multi-frame renderer for animated README showcase GIFs (0% GPU!).
pub fn render_showcase_gif_frames_cpu(
    app: &mut PrismHyperionApp,
    out_dir: &Path,
    mode: &str,
) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("mkdir: {e}"))?;
    let ctx = egui::Context::default();
    configure_fonts_and_style(&ctx);

    let w = 1280usize;
    let h = 768usize;
    let mut textures: HashMap<TextureId, CpuTexture> = HashMap::new();
    let mut saved = Vec::new();

    // (spec_idx, frame, tab, fdr, dg_spec, dg_dirt, dg_link, dg_ev)
    let scenes: Vec<(usize, usize, PrismTab, bool, usize, f64, usize, usize)> = if mode == "datagen" {
        vec![
            (0, 36, PrismTab::DatagenLab, true, 0, 0.0, 1, 0),
            (0, 36, PrismTab::DatagenLab, true, 0, 0.0, 2, 0),
            (0, 36, PrismTab::DatagenLab, true, 0, 0.0, 4, 0),
            (0, 36, PrismTab::DatagenLab, true, 0, 0.3, 4, 0),
            (0, 36, PrismTab::DatagenLab, true, 0, 0.6, 4, 0),
            (0, 36, PrismTab::DatagenLab, true, 0, 0.6, 4, 1),
            (0, 36, PrismTab::DatagenLab, true, 0, 0.9, 4, 1),
            (0, 36, PrismTab::DatagenLab, true, 0, 0.9, 5, 0),
            (2, 28, PrismTab::DatagenLab, true, 1, 0.3, 4, 0),
            (2, 28, PrismTab::DatagenLab, true, 1, 0.6, 4, 1),
            (0, 36, PrismTab::PolyglotQa, true, 0, 0.6, 4, 0),
        ]
    } else {
        vec![
            (0, 26, PrismTab::Cockpit, true, 0, 0.6, 4, 0),
            (0, 32, PrismTab::Cockpit, true, 0, 0.6, 4, 0),
            (0, 38, PrismTab::Cockpit, true, 0, 0.6, 4, 0),
            (2, 28, PrismTab::Cockpit, true, 0, 0.6, 4, 0),
            (1, 24, PrismTab::Cockpit, true, 0, 0.6, 4, 0),
            (0, 36, PrismTab::OntologyGraph, true, 0, 0.6, 4, 0),
            (0, 36, PrismTab::WhatIfLispPolicy, true, 0, 0.6, 4, 0),
            (0, 36, PrismTab::NexusGalaxy, false, 0, 0.6, 4, 0),
            (0, 36, PrismTab::NexusGalaxy, true, 0, 0.6, 4, 0),
            (0, 36, PrismTab::AxiomGain, true, 0, 0.6, 4, 0),
            (0, 36, PrismTab::DatagenLab, true, 0, 0.0, 1, 0),
            (0, 36, PrismTab::DatagenLab, true, 0, 0.6, 4, 0),
            (2, 28, PrismTab::DatagenLab, true, 1, 0.3, 4, 1),
            (0, 36, PrismTab::PolyglotQa, true, 0, 0.6, 4, 0),
        ]
    };

    for (idx, (sp, fr, tab, fdr, dg_sp, dg_d, dg_l, dg_ev)) in scenes.into_iter().enumerate() {
        app.switch_spec(sp);
        app.set_frame(fr);
        app.active_tab = tab;
        app.nexus_use_fdr = fdr;
        app.datagen_spec_idx = dg_sp.min(app.datagen_specs.len().saturating_sub(1));
        app.datagen_dirtiness = dg_d;
        app.datagen_link = dg_l;
        app.datagen_seed = "logistics_demo".into();
        app.datagen_selected_event = dg_ev;
        app.refresh_datagen();

        let mut full_out = None;
        for _ in 0..2 {
            let raw = RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(w as f32, h as f32))),
                ..Default::default()
            };
            let out = ctx.run(raw, |c| app.draw_ui(c));
            for (tid, delta) in &out.textures_delta.set {
                let sub = CpuTexture::from_image_data(&delta.image);
                if let Some(pos) = delta.pos {
                    if let Some(existing) = textures.get_mut(tid) {
                        existing.update_sub(pos, &sub);
                    }
                } else {
                    textures.insert(*tid, sub);
                }
            }
            full_out = Some(out);
        }
        let prims = ctx.tessellate(full_out.unwrap().shapes, 1.0);
        let mut fb = vec![0u8; w * h * 4];
        for px in fb.chunks_exact_mut(4) { px[0] = 8; px[1] = 11; px[2] = 19; px[3] = 255; }
        for cp in &prims {
            let clip = cp.clip_rect;
            let cx0 = (clip.min.x.floor() as isize).clamp(0, w as isize) as usize;
            let cy0 = (clip.min.y.floor() as isize).clamp(0, h as isize) as usize;
            let cx1 = (clip.max.x.ceil() as isize).clamp(0, w as isize) as usize;
            let cy1 = (clip.max.y.ceil() as isize).clamp(0, h as isize) as usize;
            if cx0 >= cx1 || cy0 >= cy1 { continue; }
            if let Primitive::Mesh(mesh) = &cp.primitive {
                let tex = textures.get(&mesh.texture_id);
                for tri in mesh.indices.chunks_exact(3) {
                    raster_tri(&mut fb, w, cx0, cy0, cx1, cy1, mesh.vertices[tri[0] as usize], mesh.vertices[tri[1] as usize], mesh.vertices[tri[2] as usize], tex);
                }
            }
        }
        let out_path = out_dir.join(format!("frame_{idx:02}.png"));
        let file = File::create(&out_path).map_err(|e| format!("create png: {e}"))?;
        let mut enc = png::Encoder::new(BufWriter::new(file), w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().map_err(|e| format!("png hdr: {e}"))?;
        writer.write_image_data(&fb).map_err(|e| format!("png data: {e}"))?;
        saved.push(out_path.to_string_lossy().to_string());
    }
    Ok(saved)
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn raster_tri(
    fb: &mut [u8],
    fb_w: usize,
    cx0: usize,
    cy0: usize,
    cx1: usize,
    cy1: usize,
    v0: egui::epaint::Vertex,
    v1: egui::epaint::Vertex,
    v2: egui::epaint::Vertex,
    tex: Option<&CpuTexture>,
) {
    let min_x = v0.pos.x.min(v1.pos.x).min(v2.pos.x).floor().max(cx0 as f32) as usize;
    let max_x = v0.pos.x.max(v1.pos.x).max(v2.pos.x).ceil().min(cx1 as f32) as usize;
    let min_y = v0.pos.y.min(v1.pos.y).min(v2.pos.y).floor().max(cy0 as f32) as usize;
    let max_y = v0.pos.y.max(v1.pos.y).max(v2.pos.y).ceil().min(cy1 as f32) as usize;
    if min_x >= max_x || min_y >= max_y {
        return;
    }

    let edge = |ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32| -> f32 {
        (px - ax) * (by - ay) - (py - ay) * (bx - ax)
    };
    let area = edge(v0.pos.x, v0.pos.y, v1.pos.x, v1.pos.y, v2.pos.x, v2.pos.y);
    if area.abs() < 1e-5 {
        return;
    }
    let inv_area = 1.0 / area;

    // egui vertex colors are premultiplied sRGBA!
    let c0 = [v0.color.r() as f32 / 255.0, v0.color.g() as f32 / 255.0, v0.color.b() as f32 / 255.0, v0.color.a() as f32 / 255.0];
    let c1 = [v1.color.r() as f32 / 255.0, v1.color.g() as f32 / 255.0, v1.color.b() as f32 / 255.0, v1.color.a() as f32 / 255.0];
    let c2 = [v2.color.r() as f32 / 255.0, v2.color.g() as f32 / 255.0, v2.color.b() as f32 / 255.0, v2.color.a() as f32 / 255.0];

    for y in min_y..max_y {
        let py = y as f32 + 0.5;
        let row_off = y * fb_w;
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let w0 = edge(v1.pos.x, v1.pos.y, v2.pos.x, v2.pos.y, px, py) * inv_area;
            let w1 = edge(v2.pos.x, v2.pos.y, v0.pos.x, v0.pos.y, px, py) * inv_area;
            let w2 = 1.0 - w0 - w1;
            if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                continue;
            }
            let vr = c0[0] * w0 + c1[0] * w1 + c2[0] * w2;
            let vg = c0[1] * w0 + c1[1] * w1 + c2[1] * w2;
            let vb = c0[2] * w0 + c1[2] * w1 + c2[2] * w2;
            let va = c0[3] * w0 + c1[3] * w1 + c2[3] * w2;

            let (sr, sg, sb, sa) = if let Some(t) = tex {
                let u = v0.uv.x * w0 + v1.uv.x * w1 + v2.uv.x * w2;
                let v = v0.uv.y * w0 + v1.uv.y * w1 + v2.uv.y * w2;
                let tc = t.sample_bilinear(u, v);
                (vr * tc[0], vg * tc[1], vb * tc[2], va * tc[3])
            } else {
                (vr, vg, vb, va)
            };

            if sa <= 1e-4 {
                continue;
            }
            let di = (row_off + x) * 4;
            let inv_a = 1.0 - sa;
            let dr = fb[di] as f32 / 255.0;
            let dg = fb[di + 1] as f32 / 255.0;
            let db = fb[di + 2] as f32 / 255.0;
            fb[di] = ((sr + dr * inv_a).clamp(0.0, 1.0) * 255.0) as u8;
            fb[di + 1] = ((sg + dg * inv_a).clamp(0.0, 1.0) * 255.0) as u8;
            fb[di + 2] = ((sb + db * inv_a).clamp(0.0, 1.0) * 255.0) as u8;
            fb[di + 3] = 255;
        }
    }
}
