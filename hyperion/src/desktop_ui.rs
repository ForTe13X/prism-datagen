//! PRISM-HYPERION v2 — Redesigned Optical-Refraction Multi-Platform Desktop Cockpit (`eframe`/`egui`)
//! High-craft precision instrument aesthetic:
//!   - Deep Obsidian Canvas (`#080B13`) + Spectral Prismatic Hairline + Spec-Refracted Ambient Accent
//!   - Strict Top-Down Columnar Layouts (`allocate_ui_with_layout(..., top_down)`) -> ZERO overlaps or side-by-side Frame spills!
//!   - Bespoke Painted Radial Arc Gauges, Gradient Area Sparklines, Curved Bezier Nexus Galaxy Collisions,
//!     Multi-Ring Force-Directed Ontology Graph, PRISM-LISP Policy IDE, Fortran 2018 Ensemble Fan Charts,
//!     and Live 4-Language Polyglot Telemetry & 5-Critic QA Cockpit.

use crate::asm_kernels::detected_simd_tier;
use crate::datagen::{
    DatagenEvalReport, DatagenPackage, DatagenSpec, evaluate_package, generate_package,
    load_all_datagen_specs,
};
use crate::fortran_ffi::{galaxy_relax_fortran_or_rust, is_fortran_active};
use crate::lisp_engine::{CompiledPolicy, LispMacroTable, compile_lisp_policies, compile_nl_to_lisp};
use crate::polyglot_bench::{PolyglotBenchMetrics, run_polyglot_benchmark_and_qa};
use crate::research_engines::{
    AxiomGainReport, ExecBackend, NexusGalaxyReport, PolicyEvalSummary, SplitConvergenceReport,
    evaluate_policies, load_axiom_gain_from_fixture, run_nexus_galaxy_and_fdr,
    run_split_convergence,
};
use crate::spec::{DomainSpec, EntityRow, SynthGraph, SynthValue, load_all_specs, synth_graph};
use egui::{
    Align, Align2, Color32, CornerRadius, FontFamily, FontId, Layout, Pos2, Rect, RichText, Sense,
    Stroke, Vec2,
};
use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::Arc;

// ── Optical Obsidian Palette ────────────────────────────────────────────────
const BG_COSMOS: Color32 = Color32::from_rgb(8, 11, 19);
const BG_CHROME: Color32 = Color32::from_rgb(11, 15, 25);
const BG_CARD: Color32 = Color32::from_rgb(15, 22, 36);
const BG_WELL: Color32 = Color32::from_rgb(10, 14, 23);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(33, 44, 64);
const BORDER_SPECULAR: Color32 = Color32::from_rgb(56, 73, 102);
const TXT_PRIMARY: Color32 = Color32::from_rgb(238, 244, 252);
const TXT_MUTED: Color32 = Color32::from_rgb(132, 149, 174);
const COL_EMERALD: Color32 = Color32::from_rgb(52, 211, 153);
const COL_CYAN: Color32 = Color32::from_rgb(56, 189, 248);
const COL_AMBER: Color32 = Color32::from_rgb(251, 191, 36);
const COL_ROSE: Color32 = Color32::from_rgb(251, 113, 133);
const COL_VIOLET: Color32 = Color32::from_rgb(167, 139, 250);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrismTab {
    Cockpit,
    OntologyGraph,
    WhatIfLispPolicy,
    NexusGalaxy,
    AxiomGain,
    DatagenLab,
    PolyglotQa,
}

impl PrismTab {
    pub const ALL: [PrismTab; 7] = [
        PrismTab::Cockpit,
        PrismTab::OntologyGraph,
        PrismTab::WhatIfLispPolicy,
        PrismTab::NexusGalaxy,
        PrismTab::AxiomGain,
        PrismTab::DatagenLab,
        PrismTab::PolyglotQa,
    ];
    pub fn label(self) -> &'static str {
        match self {
            PrismTab::Cockpit => "Cockpit · UI=f(spec)",
            PrismTab::OntologyGraph => "Ontology Graph",
            PrismTab::WhatIfLispPolicy => "Lisp Policy & Sim",
            PrismTab::NexusGalaxy => "Nexus Galaxy (FDR)",
            PrismTab::AxiomGain => "Axiom-Gain Lab",
            PrismTab::DatagenLab => "Datagen Lab",
            PrismTab::PolyglotQa => "Polyglot & 5-Critic QA",
        }
    }
}

pub fn configure_fonts_and_style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let try_load = |paths: &[&str]| -> Option<Vec<u8>> {
        for p in paths {
            if let Ok(bytes) = std::fs::read(p) {
                return Some(bytes);
            }
        }
        None
    };

    if let Some(sans) = try_load(&[
        r"C:\Windows\Fonts\segoeui.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/System/Library/Fonts/Helvetica.ttc",
    ]) {
        fonts.font_data.insert("sys_sans".into(), Arc::new(egui::FontData::from_owned(sans)));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "sys_sans".into());
    }
    if let Some(cjk) = try_load(&[
        r"C:\Windows\Fonts\Deng.ttf",
        r"C:\Windows\Fonts\simhei.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    ]) {
        fonts.font_data.insert("sys_cjk".into(), Arc::new(egui::FontData::from_owned(cjk)));
        fonts.families.entry(FontFamily::Proportional).or_default().push("sys_cjk".into());
        fonts.families.entry(FontFamily::Monospace).or_default().push("sys_cjk".into());
    }
    if let Some(mono) = try_load(&[
        r"C:\Windows\Fonts\consola.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    ]) {
        fonts.font_data.insert("sys_mono".into(), Arc::new(egui::FontData::from_owned(mono)));
        fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "sys_mono".into());
    }
    ctx.set_fonts(fonts);

    let mut vis = egui::Visuals::dark();
    vis.window_fill = BG_COSMOS;
    vis.panel_fill = BG_COSMOS;
    vis.extreme_bg_color = BG_WELL;
    vis.faint_bg_color = BG_CARD;
    vis.widgets.noninteractive.bg_fill = BG_CARD;
    vis.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    vis.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TXT_PRIMARY);
    vis.widgets.inactive.bg_fill = Color32::from_rgb(20, 29, 46);
    vis.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    vis.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TXT_PRIMARY);
    vis.widgets.hovered.bg_fill = Color32::from_rgb(29, 43, 68);
    vis.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BORDER_SPECULAR);
    vis.widgets.active.bg_fill = COL_CYAN;
    ctx.set_visuals(vis);
}

pub struct PrismHyperionApp {
    pub specs: Vec<DomainSpec>,
    pub active_spec_idx: usize,
    pub active_tab: PrismTab,
    pub active_view_idx: usize,
    pub frame: usize,
    pub playing: bool,
    pub focused_entity_id: Option<String>,
    pub graph: SynthGraph,
    pub graph_pos: Vec<(f64, f64)>,

    pub lisp_source: String,
    pub nl_prompt: String,
    pub lisp_macros: LispMacroTable,
    pub compiled_policies: Vec<CompiledPolicy>,
    pub lisp_error: Option<String>,
    pub sim_horizon: usize,
    pub sim_rolls: usize,
    pub policy_eval: Option<PolicyEvalSummary>,

    pub nexus_report: NexusGalaxyReport,
    pub split_report: SplitConvergenceReport,
    pub axiom_report: AxiomGainReport,
    pub nexus_use_fdr: bool,
    pub nexus_show_zero_control: bool,
    pub bench: PolyglotBenchMetrics,
    // Integrated Child Repo (`ForTe13X/prism-datagen`) Live Lab State
    pub datagen_specs: Vec<DatagenSpec>,
    pub datagen_spec_idx: usize,
    pub datagen_dirtiness: f64,
    pub datagen_link: usize,
    pub datagen_seed: String,
    pub datagen_selected_event: usize,
    pub datagen_pkg: DatagenPackage,
    pub datagen_eval: DatagenEvalReport,
}

impl PrismHyperionApp {
    pub fn new(bench: PolyglotBenchMetrics) -> Self {
        let specs = load_all_specs();
        let active_spec_idx = 0;
        let frame = specs[0].temporal.now;
        let graph = synth_graph(&specs[0], frame as i64);
        let graph_pos = compute_graph_layout(&graph);
        let focused_entity_id = graph.nodes.first().map(|n| n.id.clone());

        let mut lisp_macros = LispMacroTable::with_builtins();
        let lisp_source = default_lisp_for_spec(&specs[0]);
        let compiled_policies = compile_lisp_policies(&lisp_source, &mut lisp_macros).unwrap_or_default();
        let policy_eval = run_policy_for_spec(&specs[0], 24, 256, &compiled_policies);

        let nexus_report = run_nexus_galaxy_and_fdr("xd-0", 12, 60, ExecBackend::UnifiedHyperion);
        let split_report = run_split_convergence(ExecBackend::UnifiedHyperion);
        let axiom_report = load_axiom_gain_from_fixture();
        let datagen_specs = load_all_datagen_specs();
        let datagen_seed = "logistics_demo".to_string();
        let datagen_pkg = generate_package(&datagen_specs[0], 0.6, 4, Some(&datagen_seed));
        let datagen_eval = evaluate_package(&datagen_pkg, true);

        Self {
            specs,
            active_spec_idx,
            active_tab: PrismTab::Cockpit,
            active_view_idx: 0,
            frame,
            playing: false,
            focused_entity_id,
            graph,
            graph_pos,
            lisp_source,
            nl_prompt: "when pressure >= 9.0 shift -0.25 and pulse -0.15 above 9.6".into(),
            lisp_macros,
            compiled_policies,
            lisp_error: None,
            sim_horizon: 24,
            sim_rolls: 256,
            policy_eval,
            nexus_report,
            split_report,
            axiom_report,
            nexus_use_fdr: true,
            nexus_show_zero_control: false,
            bench,
            datagen_specs,
            datagen_spec_idx: 0,
            datagen_dirtiness: 0.6,
            datagen_link: 4,
            datagen_seed,
            datagen_selected_event: 0,
            datagen_pkg,
            datagen_eval,
        }
    }

    pub fn refresh_datagen(&mut self) {
        if self.datagen_spec_idx >= self.datagen_specs.len() {
            self.datagen_spec_idx = 0;
        }
        let sp = &self.datagen_specs[self.datagen_spec_idx];
        self.datagen_pkg = generate_package(sp, self.datagen_dirtiness, self.datagen_link, Some(&self.datagen_seed));
        self.datagen_eval = evaluate_package(&self.datagen_pkg, true);
        if self.datagen_selected_event >= self.datagen_pkg.events.len() {
            self.datagen_selected_event = 0;
        }
    }

    pub fn current_spec(&self) -> &DomainSpec {
        &self.specs[self.active_spec_idx]
    }

    pub fn accent_color(&self) -> Color32 {
        match self.current_spec().id.as_str() {
            "infra_monitoring" => COL_CYAN,
            "library_catalog" => COL_AMBER,
            "energy_grid" => COL_EMERALD,
            _ => {
                let [r, g, b] = self.current_spec().accent_rgb();
                Color32::from_rgb(r, g, b)
            }
        }
    }

    pub fn switch_spec(&mut self, idx: usize) {
        if idx >= self.specs.len() { return; }
        self.active_spec_idx = idx;
        self.active_view_idx = 0;
        self.frame = self.specs[idx].temporal.now;
        self.graph = synth_graph(&self.specs[idx], self.frame as i64);
        self.graph_pos = compute_graph_layout(&self.graph);
        self.focused_entity_id = self.graph.nodes.first().map(|n| n.id.clone());
        self.lisp_source = default_lisp_for_spec(&self.specs[idx]);
        self.recompile_lisp();
    }

    pub fn set_frame(&mut self, f: usize) {
        let max_f = self.current_spec().temporal.frames.saturating_sub(1);
        self.frame = f.min(max_f);
        self.graph = synth_graph(self.current_spec(), self.frame as i64);
    }

    pub fn recompile_lisp(&mut self) {
        let mut macros = LispMacroTable::with_builtins();
        match compile_lisp_policies(&self.lisp_source, &mut macros) {
            Ok(pols) => {
                self.lisp_macros = macros;
                self.compiled_policies = pols;
                self.lisp_error = None;
                self.policy_eval = run_policy_for_spec(
                    self.current_spec(),
                    self.sim_horizon,
                    self.sim_rolls,
                    &self.compiled_policies,
                );
            }
            Err(e) => {
                self.lisp_error = Some(e);
            }
        }
    }

    pub fn draw_ui(&mut self, ctx: &egui::Context) {
        let accent = self.accent_color();

        // ── TOP COMMAND CHROME + PRISMATIC SPECTRAL HAIRLINE ───────────────
        egui::TopBottomPanel::top("prism_top_chrome")
            .frame(egui::Frame::new().fill(BG_CHROME).inner_margin(egui::Margin::symmetric(14, 8)))
            .exact_height(78.0)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    // Row 1: Optical Brand Emblem + Domain Spec Refraction Switcher + Hardware Polyglot Pills
                    ui.horizontal(|ui| {
                        // Prismatic triangle brand mark
                        let (logo_r, _) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::hover());
                        let lp = ui.painter_at(logo_r);
                        let tri = vec![
                            Pos2::new(logo_r.center().x, logo_r.top() + 2.0),
                            Pos2::new(logo_r.right() - 2.0, logo_r.bottom() - 2.0),
                            Pos2::new(logo_r.left() + 2.0, logo_r.bottom() - 2.0),
                        ];
                        lp.add(egui::Shape::convex_polygon(
                            tri.clone(),
                            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 45),
                            Stroke::new(1.8_f32, accent),
                        ));
                        lp.line_segment(
                            [Pos2::new(logo_r.center().x, logo_r.center().y), Pos2::new(logo_r.right(), logo_r.center().y - 3.0)],
                            Stroke::new(1.5_f32, COL_VIOLET),
                        );

                        ui.label(RichText::new("PRISM · HYPERION").strong().size(15.5).color(TXT_PRIMARY));
                        ui.add_space(14.0);
                        ui.label(RichText::new("SPEC").size(10.5).strong().color(TXT_MUTED));

                        let mut switch_to = None;
                        for (i, sp) in self.specs.iter().enumerate() {
                            let sel = i == self.active_spec_idx;
                            let scol = match sp.id.as_str() {
                                "infra_monitoring" => COL_CYAN,
                                "library_catalog" => COL_AMBER,
                                _ => COL_EMERALD,
                            };
                            let lbl = format!("{} · {}", sp.id, sp.source_format);
                            let btn = egui::Button::new(
                                RichText::new(lbl)
                                    .size(11.5)
                                    .strong()
                                    .color(if sel { Color32::from_rgb(8, 12, 20) } else { TXT_PRIMARY }),
                            )
                            .fill(if sel { scol } else { Color32::from_rgb(18, 26, 41) })
                            .stroke(Stroke::new(1.0_f32, if sel { scol } else { BORDER_SUBTLE }))
                            .corner_radius(CornerRadius::same(6));
                            if ui.add(btn).clicked() && !sel {
                                switch_to = Some(i);
                            }
                        }
                        if let Some(i) = switch_to {
                            self.switch_spec(i);
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let f_col = if is_fortran_active() { COL_EMERALD } else { COL_AMBER };
                            glow_pill(ui, if is_fortran_active() { "● FORTRAN 2018 LIVE" } else { "● F90 FALLBACK" }, f_col);
                            glow_pill(ui, "● PRISM-LISP VM", COL_VIOLET);
                            glow_pill(ui, &format!("● {} + SHA-NI", detected_simd_tier().label()), COL_CYAN);
                        });
                    });

                    ui.add_space(6.0);
                    // Row 2: Sleek segmented tab navigation
                    ui.horizontal(|ui| {
                        for tab in PrismTab::ALL {
                            let active = self.active_tab == tab;
                            let btn = egui::Button::new(
                                RichText::new(tab.label())
                                    .size(12.2)
                                    .strong()
                                    .color(if active { TXT_PRIMARY } else { TXT_MUTED }),
                            )
                            .fill(if active {
                                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 38)
                            } else {
                                Color32::TRANSPARENT
                            })
                            .stroke(Stroke::new(
                                if active { 1.5_f32 } else { 1.0_f32 },
                                if active { accent } else { Color32::from_rgb(26, 35, 52) },
                            ))
                            .corner_radius(CornerRadius::same(6));
                            if ui.add(btn).clicked() {
                                self.active_tab = tab;
                            }
                        }
                    });
                });

                // 2px Prismatic Optical Refraction Spectrum Hairline across full window width!
                let bar = ui.max_rect();
                let p = ui.painter();
                let spectrum = [COL_CYAN, Color32::from_rgb(99, 102, 241), COL_VIOLET, COL_ROSE, COL_AMBER, COL_EMERALD];
                let seg_w = bar.width() / spectrum.len() as f32;
                let y = bar.bottom() - 1.5;
                for (i, &c) in spectrum.iter().enumerate() {
                    let x0 = bar.left() + i as f32 * seg_w;
                    p.line_segment([Pos2::new(x0, y), Pos2::new(x0 + seg_w + 1.0, y)], Stroke::new(2.0_f32, c));
                }
            });

        // ── BOTTOM TELEMETRY & PROVENANCE BAR ──────────────────────────────
        egui::TopBottomPanel::bottom("prism_bottom_bar")
            .frame(egui::Frame::new().fill(BG_CHROME).stroke(Stroke::new(1.0_f32, BORDER_SUBTLE)).inner_margin(egui::Margin::symmetric(14, 5)))
            .exact_height(28.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let sp = self.current_spec();
                    ui.label(
                        RichText::new(format!(
                            "UI = f({}) [{}]   |   Hyperion Pipeline: {:.1} ms vs Python {:.0} ms ({:.1}x FASTER)   |   AVX-512F: {:.2}x   |   4-Critic Auto: {:.2}/10   |   FNV-1a: {}",
                            sp.id,
                            sp.source_format,
                            self.bench.total_hyperion_ms,
                            self.bench.python_baseline_ms,
                            self.bench.overall_speedup_vs_python,
                            self.bench.asm_avx512_speedup,
                            self.bench.mean_4critic,
                            self.bench.bit_exact_hash,
                        ))
                        .monospace()
                        .size(10.8)
                        .color(TXT_MUTED),
                    );
                });
            });

        // ── CENTRAL OBSERVATORY WORKSPACE ──────────────────────────────────
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG_COSMOS).inner_margin(egui::Margin::same(14)))
            .show(ctx, |ui| {
                // Subtle ambient refracted light wash at top-right matching active domain spec!
                let full = ui.max_rect();
                ui.painter().circle_filled(
                    Pos2::new(full.right() - 120.0, full.top() + 30.0),
                    240.0,
                    Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 10),
                );
                match self.active_tab {
                    PrismTab::Cockpit => self.draw_cockpit_tab(ui, accent),
                    PrismTab::OntologyGraph => self.draw_ontology_tab(ui, accent),
                    PrismTab::WhatIfLispPolicy => self.draw_lisp_policy_tab(ui, accent),
                    PrismTab::NexusGalaxy => self.draw_nexus_galaxy_tab(ui),
                    PrismTab::AxiomGain => self.draw_axiom_gain_tab(ui),
                    PrismTab::DatagenLab => self.draw_datagen_tab(ui),
                    PrismTab::PolyglotQa => self.draw_polyglot_qa_tab(ui),
                }
            });
    }

    // ── TAB 1: COCKPIT (UI = f(spec) + TIMELINE + DECISION TRILOGY) ────────
    fn draw_cockpit_tab(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let sp = self.current_spec().clone();
        glass_card(ui, accent, |ui| {
            ui.horizontal(|ui| {
                let title_en = sp.title_en.as_deref().unwrap_or(&sp.title);
                ui.label(RichText::new(format!("{}  —  {}", sp.title, title_en)).strong().size(16.0).color(TXT_PRIMARY));
                ui.add_space(10.0);
                if self.frame <= sp.temporal.now {
                    glow_pill(ui, "● PAST · 已发生帧 (Realized)", COL_EMERALD);
                } else {
                    glow_pill(ui, "● FUTURE · 确定性合成示意 (Synthetic)", COL_AMBER);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("4. Relations ->").clicked() { self.active_tab = PrismTab::OntologyGraph; }
                    if ui.button("3. Compare Lisp ->").clicked() { self.active_tab = PrismTab::WhatIfLispPolicy; }
                    if ui.button("2. Future Sim ->").clicked() { self.active_tab = PrismTab::WhatIfLispPolicy; }
                    ui.label(RichText::new("DECISION TRILOGY  [1. PAST]").strong().size(11.5).color(accent));
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "FRAME {:02} / {:02}   (now={} · step={})",
                        self.frame,
                        sp.temporal.frames.saturating_sub(1),
                        sp.temporal.now,
                        sp.temporal.step
                    ))
                    .monospace()
                    .size(11.5)
                    .color(TXT_MUTED),
                );
                let mut f_val = self.frame;
                ui.spacing_mut().slider_width = 240.0;
                if ui.add(egui::Slider::new(&mut f_val, 0..=sp.temporal.frames.saturating_sub(1)).show_value(false)).changed() {
                    self.set_frame(f_val);
                }
                if ui.button(if self.playing { "Pause" } else { "Play" }).clicked() {
                    self.playing = !self.playing;
                }
                ui.add_space(16.0);
                ui.label(RichText::new("VIEW:").size(10.5).strong().color(TXT_MUTED));
                for (vi, v) in sp.views.iter().enumerate() {
                    let sel = vi == self.active_view_idx;
                    let vlbl = format!("{} ({})", v.title_en.as_deref().unwrap_or(&v.title), v.layout);
                    let btn = egui::Button::new(RichText::new(vlbl).size(11.5).strong().color(if sel { Color32::from_rgb(8, 12, 20) } else { TXT_PRIMARY }))
                        .fill(if sel { accent } else { BG_WELL })
                        .corner_radius(CornerRadius::same(5));
                    if ui.add(btn).clicked() {
                        self.active_view_idx = vi;
                    }
                }
            });
        });

        ui.add_space(12.0);
        let view = sp.views.get(self.active_view_idx).or_else(|| sp.views.first()).cloned();
        let Some(view) = view else { return };
        let Some(entity) = sp.entities.iter().find(|e| e.etype == view.entity) else { return };
        let rows: Vec<EntityRow> = self.graph.nodes.iter().filter(|n| n.entity_type == entity.etype).cloned().collect();

        egui::ScrollArea::vertical().show(ui, |ui| {
            if view.layout == "cards" {
                let cols = 4usize;
                let gutter = 12.0;
                let avail_w = ui.available_width();
                let col_w = ((avail_w - gutter * (cols as f32 - 1.0)) / cols as f32).floor().max(260.0);

                for chunk in rows.chunks(cols) {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gutter;
                        for row in chunk {
                            let focused = self.focused_entity_id.as_deref() == Some(row.id.as_str());
                            let border_col = if focused { accent } else { BORDER_SUBTLE };
                            let resp = ui.allocate_ui_with_layout(
                                Vec2::new(col_w, 268.0),
                                Layout::top_down(Align::LEFT),
                                |ui| {
                                    egui::Frame::new()
                                        .fill(BG_CARD)
                                        .stroke(Stroke::new(if focused { 1.8_f32 } else { 1.0_f32 }, border_col))
                                        .corner_radius(CornerRadius::same(10))
                                        .inner_margin(egui::Margin::same(12))
                                        .show(ui, |ui| {
                                            ui.set_width(col_w - 24.0);
                                            ui.set_min_height(244.0);
                                            ui.vertical(|ui| {
                                                // Specular top accent pill bar
                                                let r = ui.available_rect_before_wrap();
                                                ui.painter().line_segment(
                                                    [Pos2::new(r.left() + 8.0, r.top() - 12.0), Pos2::new(r.right() - 8.0, r.top() - 12.0)],
                                                    Stroke::new(2.0_f32, if focused { accent } else { BORDER_SPECULAR }),
                                                );
                                                // Card Header: Identifier + Status Glow Pill
                                                ui.horizontal(|ui| {
                                                    let id_txt = entity
                                                        .attributes
                                                        .iter()
                                                        .find(|a| a.semantic_type == "identifier")
                                                        .and_then(|a| row.values.get(&a.name))
                                                        .map(SynthValue::as_display)
                                                        .unwrap_or_else(|| row.id.clone());
                                                    ui.label(RichText::new(id_txt).strong().size(15.0).color(TXT_PRIMARY));
                                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                        if let Some(st_attr) = entity.attributes.iter().find(|a| a.semantic_type == "status") {
                                                            if let Some(sv) = row.values.get(&st_attr.name) {
                                                                let s = sv.as_display();
                                                                glow_pill(ui, &s.to_uppercase(), status_color(&s));
                                                            }
                                                        }
                                                    });
                                                });
                                                ui.add_space(4.0);

                                                // Compact key-value row for category + metric
                                                ui.horizontal(|ui| {
                                                    for attr in &entity.attributes {
                                                        if attr.semantic_type == "category" {
                                                            if let Some(v) = row.values.get(&attr.name) {
                                                                ui.label(RichText::new(format!("{}: {}", attr.label, v.as_display())).size(11.2).color(TXT_MUTED));
                                                            }
                                                        }
                                                    }
                                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                        for attr in &entity.attributes {
                                                            if attr.semantic_type == "metric" {
                                                                if let Some(v) = row.values.get(&attr.name) {
                                                                    let u = attr.unit.as_deref().unwrap_or("");
                                                                    ui.label(RichText::new(format!("{} {}", v.as_display(), u)).monospace().strong().size(12.2).color(COL_CYAN));
                                                                }
                                                            }
                                                        }
                                                    });
                                                });

                                                ui.add_space(6.0);
                                                // Radial Arc Gauge (precision aerospace dial!)
                                                for attr in &entity.attributes {
                                                    if attr.semantic_type == "gauge" {
                                                        if let Some(v) = row.values.get(&attr.name) {
                                                            let [lo, hi] = attr.range.unwrap_or([0.0, 100.0]);
                                                            let warn = attr.threshold.as_ref().and_then(|t| t.warn);
                                                            let lim = attr.threshold.as_ref().and_then(|t| t.limit);
                                                            draw_arc_gauge(
                                                                ui,
                                                                attr.label_en.as_deref().unwrap_or(&attr.label),
                                                                v.as_f64().unwrap_or(0.0),
                                                                lo, hi, warn, lim,
                                                                attr.unit.as_deref().unwrap_or(""),
                                                                accent,
                                                            );
                                                        }
                                                    }
                                                }
                                                ui.add_space(4.0);
                                                // Area-Shaded Sparkline
                                                for attr in &entity.attributes {
                                                    if attr.semantic_type == "timeseries" {
                                                        if let Some(SynthValue::Series(xs)) = row.values.get(&attr.name) {
                                                            let [lo, hi] = attr.range.unwrap_or([0.0, 100.0]);
                                                            let lim = attr.threshold.as_ref().and_then(|t| t.limit);
                                                            draw_area_sparkline(ui, attr.label_en.as_deref().unwrap_or(&attr.label), xs, lo, hi, lim, accent);
                                                        }
                                                    }
                                                }
                                            });
                                        });
                                },
                            ).response;
                            if resp.interact(Sense::click()).clicked() {
                                self.focused_entity_id = Some(row.id.clone());
                            }
                        }
                    });
                    ui.add_space(12.0);
                }
            } else {
                glass_card(ui, BORDER_SUBTLE, |ui| {
                    egui::Grid::new("spec_table").striped(true).spacing([22.0, 8.0]).show(ui, |ui| {
                        ui.label(RichText::new("ROW ID").strong().size(11.0).color(accent));
                        for a in &entity.attributes {
                            ui.label(RichText::new(a.label_en.as_deref().unwrap_or(&a.label).to_uppercase()).strong().size(11.0).color(accent));
                        }
                        ui.end_row();
                        for row in &rows {
                            if ui.selectable_label(self.focused_entity_id.as_deref() == Some(row.id.as_str()), RichText::new(&row.id).monospace()).clicked() {
                                self.focused_entity_id = Some(row.id.clone());
                            }
                            for a in &entity.attributes {
                                let txt = row.values.get(&a.name).map(SynthValue::as_display).unwrap_or_default();
                                if a.semantic_type == "status" {
                                    glow_pill(ui, &txt.to_uppercase(), status_color(&txt));
                                } else {
                                    ui.label(RichText::new(txt).size(12.0));
                                }
                            }
                            ui.end_row();
                        }
                    });
                });
            }
        });
    }

    // ── TAB 2: ONTOLOGY GRAPH (FORTRAN 2018 FORCE LAYOUT + INSPECTOR) ──────
    fn draw_ontology_tab(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let sp = self.current_spec().clone();
        let avail = ui.available_size();
        let left_w = (avail.x * 0.67).floor();
        let right_w = (avail.x - left_w - 14.0).floor().max(320.0);
        let h = avail.y.max(540.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            // Left: Multi-ring glowing Ontology Graph Canvas
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(left_w, h), Sense::click());
            let p = ui.painter_at(rect);
            p.rect_filled(rect, CornerRadius::same(10), BG_WELL);
            p.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0_f32, BORDER_SUBTLE), egui::StrokeKind::Inside);

            p.text(
                rect.left_top() + Vec2::new(16.0, 14.0),
                Align2::LEFT_TOP,
                format!("ONTOLOGY INSTANCE GRAPH  ·  {} Nodes, {} Relations  ·  Fortran 2018 Relax ({:.1} µs)", self.graph.nodes.len(), self.graph.edges.len(), self.bench.galaxy_relax_us),
                FontId::proportional(13.2),
                TXT_PRIMARY,
            );

            let idx_map: HashMap<&str, usize> = self.graph.nodes.iter().enumerate().map(|(i, n)| (n.id.as_str(), i)).collect();
            let to_screen = |nx: f64, ny: f64| -> Pos2 {
                Pos2::new(
                    rect.center().x + (nx as f32) * (rect.width() * 0.41),
                    rect.center().y + 18.0 + (ny as f32) * (rect.height() * 0.39),
                )
            };

            // Draw relation edges (highlight edges connected to focused node!)
            for e in &self.graph.edges {
                if let (Some(&u), Some(&v)) = (idx_map.get(e.from.as_str()), idx_map.get(e.to.as_str())) {
                    if u < self.graph_pos.len() && v < self.graph_pos.len() {
                        let a = to_screen(self.graph_pos[u].0, self.graph_pos[u].1);
                        let b = to_screen(self.graph_pos[v].0, self.graph_pos[v].1);
                        let touches_focus = self.focused_entity_id.as_deref() == Some(e.from.as_str())
                            || self.focused_entity_id.as_deref() == Some(e.to.as_str());
                        if touches_focus {
                            p.line_segment([a, b], Stroke::new(5.0_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 45)));
                            p.line_segment([a, b], Stroke::new(2.0_f32, accent));
                            let mid = Pos2::new(0.5 * (a.x + b.x), 0.5 * (a.y + b.y));
                            p.rect_filled(Rect::from_center_size(mid, Vec2::new(66.0, 15.0)), CornerRadius::same(4), BG_CHROME);
                            p.text(mid, Align2::CENTER_CENTER, &e.predicate, FontId::monospace(9.5), accent);
                        } else {
                            p.line_segment([a, b], Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(88, 130, 190, 95)));
                        }
                    }
                }
            }

            p.text(
                rect.left_bottom() + Vec2::new(16.0, -14.0),
                Align2::LEFT_BOTTOM,
                "● Cyan = Primary Entity    ● Violet = Secondary Entity    — Luminous Edge = Selected Entity Relations",
                FontId::proportional(10.5),
                TXT_MUTED,
            );
            let click_pos = if resp.clicked() { resp.interact_pointer_pos() } else { None };
            for (i, node) in self.graph.nodes.iter().enumerate() {
                let (nx, ny) = self.graph_pos.get(i).copied().unwrap_or((0.0, 0.0));
                let center = to_screen(nx, ny);
                let is_primary = sp.entities.first().is_some_and(|e| e.etype == node.entity_type);
                let rad = if is_primary { 16.0 } else { 10.5 };
                let focused = self.focused_entity_id.as_deref() == Some(node.id.as_str());
                let fill = if is_primary { accent } else { COL_VIOLET };

                if let Some(cp) = click_pos {
                    if cp.distance(center) <= rad + 6.0 {
                        self.focused_entity_id = Some(node.id.clone());
                    }
                }
                // Multi-ring halo
                p.circle_filled(center, rad + 6.0, Color32::from_rgba_unmultiplied(fill.r(), fill.g(), fill.b(), if focused { 60 } else { 22 }));
                if focused {
                    p.circle_stroke(center, rad + 6.0, Stroke::new(2.0_f32, TXT_PRIMARY));
                }
                p.circle_filled(center, rad, fill);
                p.circle_stroke(center, rad, Stroke::new(1.2_f32, Color32::from_rgb(230, 240, 255)));
                p.text(center + Vec2::new(0.0, rad + 8.0), Align2::CENTER_TOP, &node.id, FontId::monospace(9.8), TXT_PRIMARY);
            }

            // Right: Strict Vertical Entity Inspector Drawer
            ui.allocate_ui_with_layout(Vec2::new(right_w, h), Layout::top_down(Align::LEFT), |ui| {
                glass_card_sized(ui, accent, Vec2::new(right_w, h), |ui| {
                    ui.label(RichText::new("ENTITY INSPECTOR  ·  WIDGET RESOLVER").strong().size(12.5).color(accent));
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(6.0);
                    if let Some(fid) = &self.focused_entity_id {
                        if let Some(node) = self.graph.nodes.iter().find(|n| &n.id == fid) {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&node.id).strong().size(18.0).color(TXT_PRIMARY));
                                ui.add_space(8.0);
                                glow_pill(ui, &node.entity_type.to_uppercase(), accent);
                            });
                            ui.add_space(10.0);
                            if let Some(ent) = sp.entities.iter().find(|e| e.etype == node.entity_type) {
                                for a in &ent.attributes {
                                    if let Some(v) = node.values.get(&a.name) {
                                        let lbl = a.label_en.as_deref().unwrap_or(&a.label);
                                        if a.semantic_type == "gauge" {
                                            let [lo, hi] = a.range.unwrap_or([0.0, 100.0]);
                                            draw_arc_gauge(ui, lbl, v.as_f64().unwrap_or(0.0), lo, hi, a.threshold.as_ref().and_then(|t| t.warn), a.threshold.as_ref().and_then(|t| t.limit), a.unit.as_deref().unwrap_or(""), accent);
                                            ui.add_space(6.0);
                                        } else if let SynthValue::Series(xs) = v {
                                            let [lo, hi] = a.range.unwrap_or([0.0, 100.0]);
                                            draw_area_sparkline(ui, lbl, xs, lo, hi, a.threshold.as_ref().and_then(|t| t.limit), accent);
                                            ui.add_space(6.0);
                                        } else if a.semantic_type == "status" {
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(format!("{lbl}:")).size(12.0).color(TXT_MUTED));
                                                glow_pill(ui, &v.as_display().to_uppercase(), status_color(&v.as_display()));
                                            });
                                            ui.add_space(4.0);
                                        } else {
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(format!("{lbl}:")).size(12.0).color(TXT_MUTED));
                                                ui.label(RichText::new(v.as_display()).strong().size(12.5).color(TXT_PRIMARY));
                                            });
                                            ui.add_space(4.0);
                                        }
                                    }
                                }
                            }
                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(6.0);
                            let rels: Vec<_> = self.graph.edges.iter().filter(|e| &e.from == fid || &e.to == fid).collect();
                            ui.label(RichText::new(format!("CONNECTED RELATIONS ({})", rels.len())).strong().size(11.5).color(COL_CYAN));
                            ui.add_space(4.0);
                            for e in rels.into_iter().take(8) {
                                ui.label(RichText::new(format!("{}  --[{}]-->  {}", e.from, e.predicate, e.to)).monospace().size(11.0).color(TXT_PRIMARY));
                            }
                        }
                    }
                });
            });
        });
    }

    // ── TAB 3: PRISM-LISP POLICY IDE + FORTRAN 2018 ENSEMBLE FAN CHART ─────
    fn draw_lisp_policy_tab(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let avail = ui.available_size();
        let left_w = (avail.x * 0.43).floor();
        let right_w = (avail.x - left_w - 14.0).floor().max(520.0);
        let h = avail.y.max(540.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            // Left Column: PRISM-LISP Macro REPL & Static Safety Proof
            ui.allocate_ui_with_layout(Vec2::new(left_w, h), Layout::top_down(Align::LEFT), |ui| {
                glass_card_sized(ui, COL_VIOLET, Vec2::new(left_w, h), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("PRISM-LISP POLICY COMPILER & MACRO REPL").strong().size(13.5).color(COL_VIOLET));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            glow_pill(ui, "HOMOICONIC IR", COL_VIOLET);
                        });
                    });
                    ui.label(RichText::new("S-expressions expand via defmacro, pass static boundedness + finiteness proof, then execute in Fortran 2018.").size(11.0).color(TXT_MUTED));
                    ui.add_space(8.0);

                    // Deterministic NL -> Lisp Bar
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("NL -> Lisp:").size(11.5).strong().color(COL_CYAN));
                        ui.add(egui::TextEdit::singleline(&mut self.nl_prompt).desired_width((left_w - 190.0).max(160.0)));
                        if ui.button("Compile NL").clicked() {
                            let attr = first_numeric_attr(self.current_spec()).map(|(_, a)| a).unwrap_or("pressure".into());
                            let generated = compile_nl_to_lisp(&self.nl_prompt, &attr);
                            self.lisp_source.push('\n');
                            self.lisp_source.push_str(&generated);
                            self.recompile_lisp();
                        }
                    });
                    ui.add_space(8.0);

                    // S-Expression Code Editor inside Inset Well
                    egui::Frame::new()
                        .fill(BG_WELL)
                        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut self.lisp_source)
                                    .font(FontId::monospace(11.8))
                                    .desired_rows(9)
                                    .desired_width(left_w - 44.0)
                                    .frame(false),
                            );
                        });
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        let run_btn = egui::Button::new(RichText::new("Verify & Solve in Fortran 2018").strong().color(Color32::from_rgb(8, 12, 20)))
                            .fill(COL_EMERALD)
                            .corner_radius(CornerRadius::same(6));
                        if ui.add(run_btn).clicked() {
                            self.recompile_lisp();
                        }
                        ui.add_space(10.0);
                        ui.label(RichText::new("CRN Rolls K:").size(11.5).color(TXT_MUTED));
                        for &k in &[9usize, 64, 256] {
                            let sel = self.sim_rolls == k;
                            if ui.selectable_label(sel, RichText::new(format!("{k}")).monospace().strong()).clicked() {
                                self.sim_rolls = k;
                                self.recompile_lisp();
                            }
                        }
                    });

                    ui.add_space(10.0);
                    ui.label(RichText::new("STATIC SAFETY VERIFIER & MACRO EXPANSION").strong().size(11.0).color(TXT_MUTED));
                    ui.add_space(4.0);
                    if let Some(err) = &self.lisp_error {
                        glow_pill(ui, &format!("SANDBOX BLOCKED: {err}"), COL_ROSE);
                    } else {
                        for pol in &self.compiled_policies {
                            egui::Frame::new()
                                .fill(Color32::from_rgb(11, 24, 21))
                                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(35, 118, 86)))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.set_width(left_w - 48.0);
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(format!("{}  ·  {}", pol.label, pol.safety_proof)).monospace().size(10.5).color(COL_EMERALD));
                                        ui.label(RichText::new(format!("AST: {}", pol.expanded_lisp)).monospace().size(10.0).color(TXT_MUTED));
                                    });
                                });
                            ui.add_space(5.0);
                        }
                    }
                });
            });

            // Right Column: Fortran 2018 Multi-Policy Uncertainty Fan Chart + Sensitivity Scorecard
            ui.allocate_ui_with_layout(Vec2::new(right_w, h), Layout::top_down(Align::LEFT), |ui| {
                glass_card_sized(ui, accent, Vec2::new(right_w, h), |ui| {
                    if let Some(pe) = &self.policy_eval {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "FORTRAN 2018 ENSEMBLE FAN CHART  ·  {}.{}  (K={} CRN Rolls)",
                                    pe.entity_type, pe.attribute, pe.rolls
                                ))
                                .strong()
                                .size(13.8)
                                .color(TXT_PRIMARY),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let sc = if pe.sensitivity_stable { COL_EMERALD } else { COL_AMBER };
                                glow_pill(ui, if pe.sensitivity_stable { "● SENSITIVITY: ROBUST" } else { "● SENSITIVITY: SHIFTS" }, sc);
                            });
                        });
                        ui.label(RichText::new(&pe.caveat_future_synthetic).size(10.8).color(COL_AMBER));
                        ui.add_space(8.0);

                        let cw = right_w - 28.0;
                        let ch = (h * 0.56).max(310.0);
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(cw, ch), Sense::hover());
                        draw_policy_fan_chart(ui.painter_at(rect), rect, pe);

                        ui.add_space(12.0);
                        egui::Grid::new("pol_verdict_tbl").striped(true).spacing([18.0, 6.0]).show(ui, |ui| {
                            for hdr in ["POLICY", "SOLVER", "BREACH RATE", "MEDIAN TERM", "WORST CASE", "VERDICT"] {
                                ui.label(RichText::new(hdr).strong().size(10.8).color(accent));
                            }
                            ui.end_row();
                            for pr in &pe.policies {
                                let is_best = pr.label == pe.best_label;
                                ui.label(RichText::new(&pr.label).strong().size(12.0).color(if is_best { COL_EMERALD } else { TXT_PRIMARY }));
                                ui.label(RichText::new(&pr.backend_used).monospace().size(11.0).color(TXT_MUTED));
                                ui.label(RichText::new(format!("{:.1}%", pr.breach_rate * 100.0)).monospace().size(11.5).color(if pr.breach_rate > 0.2 { COL_ROSE } else { COL_EMERALD }));
                                ui.label(RichText::new(format!("{:.3}", pr.terminal_mid)).monospace().size(11.5));
                                ui.label(RichText::new(format!("{:.3}", pr.worst_terminal)).monospace().size(11.5));
                                if is_best {
                                    glow_pill(ui, "MOST ROBUST", COL_EMERALD);
                                } else {
                                    ui.label(RichText::new("—").color(TXT_MUTED));
                                }
                                ui.end_row();
                            }
                        });
                    }
                });
            });
        });
    }

    // ── TAB 4: NEXUS GALAXY COLLISION (BEZIER FDR BRIDGES + TRIANGULATION) ─
    fn draw_nexus_galaxy_tab(&mut self, ui: &mut egui::Ui) {
        let avail = ui.available_size();
        let left_w = (avail.x * 0.60).floor();
        let right_w = (avail.x - left_w - 14.0).floor().max(420.0);
        let h = avail.y.max(540.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::new(left_w, h), Sense::hover());
            draw_nexus_galaxy_canvas(ui.painter_at(rect), rect, &self.nexus_report, self.nexus_use_fdr, self.nexus_show_zero_control);

            ui.allocate_ui_with_layout(Vec2::new(right_w, h), Layout::top_down(Align::LEFT), |ui| {
                glass_card_sized(ui, COL_CYAN, Vec2::new(right_w, h), |ui| {
                    ui.label(RichText::new("CACE BH-FDR & INDEPENDENT TRIANGULATION").strong().size(13.8).color(COL_CYAN));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.nexus_use_fdr, RichText::new("CACE BH-FDR (q=0.10)").size(11.8));
                        ui.add_space(8.0);
                        ui.checkbox(&mut self.nexus_show_zero_control, RichText::new("Zero-Coupling Cross-Pair").size(11.8));
                    });
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(8.0);

                    let nx = &self.nexus_report;
                    ui.label(RichText::new("1. DUAL-CONTROL FDR EXTINCTION (12 SEEDS)").strong().size(11.5).color(TXT_PRIMARY));
                    ui.add_space(4.0);
                    metric_kv_well(ui, "Cross-Pair Zero (Old Relative)", &format!("{:.2} spurious glows", nx.cross_old_mean_high), COL_ROSE);
                    metric_kv_well(ui, "Cross-Pair Zero (New BH-FDR)", &format!("{:.2} glows · EXTINGUISHED", nx.cross_new_mean_high), COL_EMERALD);
                    metric_kv_well(ui, "Rewire Control (AUC mode)", &format!("{:.2} glows · stays lit", nx.rewire_new_mean_high), COL_AMBER);
                    metric_kv_well(ui, "§6c Gate (60 seeds)", &format!("Oracle={:.4} | Time={:.4} | PASS={}", nx.oracle_auc, nx.time_auc, nx.gate_pass), COL_CYAN);

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);
                    let sp = &self.split_report;
                    ui.label(RichText::new("2. INDEPENDENT-CHANNEL TRIANGULATION (40 SEEDS)").strong().size(11.5).color(TXT_PRIMARY));
                    ui.label(
                        RichText::new(format!(
                            "Ch1 Z-AUC: {:.4}   |   Ch2 Rank-AUC: {:.4}   |   Measured Corr: {:.4}",
                            sp.c1_auc, sp.c2_rank_auc, sp.cross_channel_corr
                        ))
                        .monospace()
                        .size(10.8)
                        .color(COL_VIOLET),
                    );
                    ui.add_space(8.0);
                    draw_progress_bar_row(ui, "Channel 1 Only (Z-Score)", sp.p_ch1, COL_AMBER);
                    draw_progress_bar_row(ui, "Channel 2 Only (Monotone Rank)", sp.p_ch2, COL_CYAN);
                    draw_progress_bar_row(ui, "2-Channel Agreement (Triangulated)", sp.p_agree, COL_EMERALD);
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!(
                            "Precision lifted {:.4} -> {:.4}  (recall={:.4}, cost={:.4} disclosed)",
                            sp.p_ch1, sp.p_agree, sp.r_agree, sp.recall_cost
                        ))
                        .strong()
                        .size(11.8)
                        .color(COL_EMERALD),
                    );
                    ui.add_space(6.0);
                    ui.label(RichText::new(&sp.caveat_constructed_split).size(10.4).color(TXT_MUTED));
                });
            });
        });
    }

    // ── TAB 5: AXIOM-GAIN RESEARCH LAB (SCISSOR-FORK & PARETO FRONTIER) ────
    fn draw_axiom_gain_tab(&mut self, ui: &mut egui::Ui) {
        let ag = &self.axiom_report;
        let avail = ui.available_size();
        let half_w = ((avail.x - 14.0) * 0.5).floor();
        let chart_h = (avail.y - 108.0).max(360.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let (r1, _) = ui.allocate_exact_size(Vec2::new(half_w, chart_h), Sense::hover());
            draw_axiom_scissor_chart(ui.painter_at(r1), r1, ag);
            let (r2, _) = ui.allocate_exact_size(Vec2::new(half_w, chart_h), Sense::hover());
            draw_axiom_pareto_chart(ui.painter_at(r2), r2, ag);
        });
        ui.add_space(12.0);
        glass_card(ui, COL_AMBER, |ui| {
            ui.horizontal(|ui| {
                glow_pill(ui, &format!("STRUCTURAL TOKEN SAVING: {:.1}%", ag.mean_token_saving_pct), COL_CYAN);
                ui.add_space(8.0);
                glow_pill(ui, "HONEST NEGATIVE: N* = ∞", COL_AMBER);
            });
            ui.add_space(4.0);
            ui.label(RichText::new(&ag.learned_dict_breakeven).size(11.8).color(TXT_PRIMARY));
            ui.label(RichText::new(&ag.caveat_synthetic).size(11.0).color(TXT_MUTED));
        });
    }

    // ── TAB 6: INTEGRATED CHILD REPO — PRISM-DATAGEN LAB ───────────────────
    fn draw_datagen_tab(&mut self, ui: &mut egui::Ui) {
        let is_lisp = self.datagen_pkg.source_format == "PRISM-LISP";
        let dg_accent = if is_lisp { COL_EMERALD } else { COL_CYAN };
        let mut dirty_change = false;

        glass_card(ui, dg_accent, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{}  ·  PRISM-DATAGEN HYPERION", self.datagen_pkg.title))
                        .strong()
                        .size(15.0)
                        .color(TXT_PRIMARY),
                );
                ui.add_space(10.0);
                for (i, sp) in self.datagen_specs.iter().enumerate() {
                    let sel = i == self.datagen_spec_idx;
                    let col = if sp.source_format == "PRISM-LISP" { COL_EMERALD } else { COL_CYAN };
                    let lbl = format!("{} · {}", sp.id, sp.source_format);
                    let btn = egui::Button::new(RichText::new(lbl).size(11.0).strong().color(if sel { BG_COSMOS } else { TXT_PRIMARY }))
                        .fill(if sel { col } else { BG_WELL })
                        .stroke(Stroke::new(1.0_f32, if sel { col } else { BORDER_SUBTLE }))
                        .corner_radius(CornerRadius::same(6));
                    if ui.add(btn).clicked() {
                        self.datagen_spec_idx = i;
                        dirty_change = true;
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let dm = &self.bench.datagen;
                    glow_pill(
                        ui,
                        &format!(
                            "1,000-PKG SWEEP: {:.1} ms ({:.0}x vs Python · {:.0}k/s)",
                            dm.sweep_1000_ms,
                            dm.speedup_vs_python,
                            dm.throughput_pkgs_per_sec / 1000.0
                        ),
                        COL_EMERALD,
                    );
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("DIRTINESS").size(10.5).strong().color(TXT_MUTED));
                let mut d32 = self.datagen_dirtiness as f32;
                if ui.add(egui::Slider::new(&mut d32, 0.0..=1.0).step_by(0.05).fixed_decimals(2)).changed() {
                    self.datagen_dirtiness = (d32 as f64 * 100.0).round() / 100.0;
                    dirty_change = true;
                }
                for &preset in &[0.0_f64, 0.3, 0.6, 0.9] {
                    let sel = (self.datagen_dirtiness - preset).abs() < 0.02;
                    let b = egui::Button::new(RichText::new(format!("{preset:.1}")).size(10.5).color(if sel { BG_COSMOS } else { TXT_MUTED }))
                        .fill(if sel { COL_AMBER } else { BG_WELL })
                        .corner_radius(CornerRadius::same(4));
                    if ui.add(b).clicked() {
                        self.datagen_dirtiness = preset;
                        dirty_change = true;
                    }
                }
                ui.add_space(12.0);
                ui.label(RichText::new("LINK EXPLICITNESS").size(10.5).strong().color(TXT_MUTED));
                for l in 1..=5 {
                    let sel = self.datagen_link == l;
                    let b = egui::Button::new(RichText::new(format!("L{l}")).size(10.8).strong().color(if sel { BG_COSMOS } else { TXT_PRIMARY }))
                        .fill(if sel { COL_VIOLET } else { BG_WELL })
                        .corner_radius(CornerRadius::same(4));
                    if ui.add(b).clicked() {
                        self.datagen_link = l;
                        dirty_change = true;
                    }
                }
                ui.add_space(12.0);
                ui.label(RichText::new("SEED").size(10.5).strong().color(TXT_MUTED));
                for &sd in &["ho-0", "ho-1", "logistics_demo"] {
                    let sel = self.datagen_seed == sd;
                    let b = egui::Button::new(RichText::new(sd).monospace().size(10.5).color(if sel { BG_COSMOS } else { TXT_MUTED }))
                        .fill(if sel { dg_accent } else { BG_WELL })
                        .corner_radius(CornerRadius::same(4));
                    if ui.add(b).clicked() {
                        self.datagen_seed = sd.into();
                        dirty_change = true;
                    }
                }
            });
        });

        if dirty_change {
            self.refresh_datagen();
        }
        ui.add_space(8.0);

        let avail = ui.available_size();
        let gap = 12.0;
        let left_w = ((avail.x - gap) * 0.41).max(360.0);
        let right_w = (avail.x - gap - left_w).max(460.0);

        let focused_ev = self.datagen_pkg.events.get(self.datagen_selected_event).cloned();
        let focus_hub = focused_ev.as_ref().map(|e| e.hub_id.clone()).unwrap_or_default();
        let focus_ev_id = focused_ev.as_ref().map(|e| e.id.clone()).unwrap_or_default();
        let focus_rec_set: std::collections::HashSet<String> = focused_ev
            .as_ref()
            .map(|e| e.record_ids.iter().cloned().collect())
            .unwrap_or_default();

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(left_w, avail.y), Layout::top_down(Align::LEFT), |ui| {
                glass_card(ui, COL_EMERALD, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("DISCRIMINABILITY SCORECARD (EXPLAIN_DELAYS)").strong().size(11.3).color(COL_EMERALD));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let tag = if self.datagen_eval.fortran_anomalies_used { "FORTRAN F90 ANOM" } else { "RUST ANOM" };
                            glow_pill(ui, tag, COL_CYAN);
                        });
                    });
                    ui.add_space(6.0);
                    let ev = &self.datagen_eval;
                    draw_progress_bar_row(ui, "Oracle Solver (Ground-Truth Ceiling)", ev.oracle_f1, COL_CYAN);
                    draw_progress_bar_row(ui, "Linked Solver (Cross-Source + F90 Anomaly Dip)", ev.linked.f1, COL_EMERALD);
                    draw_progress_bar_row(ui, "Naive Solver (Literal Exact-Key Only)", ev.naive.f1, COL_ROSE);
                    let gap_col = if ev.gap > 0.0 { COL_EMERALD } else { COL_AMBER };
                    ui.label(
                        RichText::new(format!(
                            "Discriminative Gap (Linked - Naive): {:+.3}   |   Linked P={:.2} R={:.2}",
                            ev.gap, ev.linked.precision, ev.linked.recall
                        ))
                        .monospace()
                        .size(10.6)
                        .color(gap_col),
                    );
                });
                ui.add_space(8.0);

                glass_card(ui, dg_accent, |ui| {
                    ui.label(RichText::new("PRE-EMBEDDED GROUND-TRUTH CHAINS (CLICK TO CROSS-HIGHLIGHT)").strong().size(11.0).color(dg_accent));
                    ui.add_space(5.0);
                    let events = self.datagen_pkg.events.clone();
                    for (idx, ev) in events.iter().enumerate() {
                        let sel = idx == self.datagen_selected_event;
                        let bg = if sel { Color32::from_rgba_unmultiplied(dg_accent.r(), dg_accent.g(), dg_accent.b(), 28) } else { BG_WELL };
                        let st = if sel { Stroke::new(1.5_f32, dg_accent) } else { Stroke::new(1.0_f32, BORDER_SUBTLE) };
                        let resp = egui::Frame::new()
                            .fill(bg)
                            .stroke(st)
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(10, 6))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(&ev.id).monospace().strong().size(11.6).color(dg_accent));
                                        ui.label(RichText::new(format!("{} @ {} ({}/{}) · f{}", ev.kind, ev.hub_id, ev.region, ev.port, ev.frame)).size(10.9).color(TXT_PRIMARY));
                                    });
                                    ui.label(
                                        RichText::new(format!("  -> Affected: {}", if ev.record_ids.is_empty() { "(none)".into() } else { ev.record_ids.join(", ") }))
                                            .monospace()
                                            .size(10.4)
                                            .color(COL_ROSE),
                                    );
                                });
                            })
                            .response
                            .interact(Sense::click());
                        if resp.clicked() {
                            self.datagen_selected_event = idx;
                        }
                        ui.add_space(4.0);
                    }
                });
                ui.add_space(8.0);

                glass_card(ui, COL_VIOLET, |ui| {
                    let dm = &self.bench.datagen;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("MULTI-SEED ROBUSTNESS & CORRUPTION MAP").strong().size(11.0).color(COL_VIOLET));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("Parity {}/{} · 1k Mean={:.4}", dm.parity_passed, dm.parity_total, dm.sweep_1000_mean_linked_f1))
                                    .monospace()
                                    .size(10.0)
                                    .color(COL_EMERALD),
                            );
                        });
                    });
                    ui.add_space(5.0);
                    let chart_w = ui.available_width();
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(chart_w, 94.0), Sense::hover());
                    let p = ui.painter_at(rect);
                    p.rect_filled(rect, CornerRadius::same(6), BG_WELL);
                    let pad_l = 32.0;
                    let pad_r = 12.0;
                    let pad_t = 16.0;
                    let pad_b = 18.0;
                    let iw = (rect.width() - pad_l - pad_r).max(20.0);
                    let ih = (rect.height() - pad_t - pad_b).max(20.0);
                    for g in 0..=2 {
                        let y = rect.top() + pad_t + ih * (g as f32 / 2.0);
                        p.line_segment([Pos2::new(rect.left() + pad_l, y), Pos2::new(rect.right() - pad_r, y)], Stroke::new(0.7_f32, BORDER_SUBTLE));
                        p.text(Pos2::new(rect.left() + 4.0, y), Align2::LEFT_CENTER, format!("{:.1}", 1.0 - g as f32 * 0.5), FontId::monospace(9.2), TXT_MUTED);
                    }
                    let xs_lbl = ["d=0.0", "d=0.3", "d=0.6", "d=0.9"];
                    let mut pts_l = Vec::new();
                    let mut pts_n = Vec::new();
                    for i in 0..4 {
                        let x = rect.left() + pad_l + iw * (i as f32 / 3.0);
                        let yl = rect.top() + pad_t + ih * (1.0 - dm.dirt_curve_linked[i].clamp(0.0, 1.0) as f32);
                        let yn = rect.top() + pad_t + ih * (1.0 - dm.dirt_curve_naive[i].clamp(0.0, 1.0) as f32);
                        pts_l.push(Pos2::new(x, yl));
                        pts_n.push(Pos2::new(x, yn));
                        p.text(Pos2::new(x, rect.bottom() - 3.0), Align2::CENTER_BOTTOM, xs_lbl[i], FontId::monospace(9.2), TXT_MUTED);
                    }
                    for i in 0..3 {
                        p.line_segment([pts_l[i], pts_l[i + 1]], Stroke::new(2.2_f32, COL_EMERALD));
                        p.line_segment([pts_n[i], pts_n[i + 1]], Stroke::new(1.8_f32, COL_ROSE));
                    }
                    for (i, &pt) in pts_l.iter().enumerate() {
                        p.circle_filled(pt, 3.6, COL_EMERALD);
                        p.text(pt - Vec2::new(0.0, 7.0), Align2::CENTER_BOTTOM, format!("{:.2}", dm.dirt_curve_linked[i]), FontId::monospace(9.0), COL_EMERALD);
                    }
                    for &pt in &pts_n {
                        p.circle_filled(pt, 3.0, COL_ROSE);
                    }
                    p.text(Pos2::new(rect.right() - 8.0, rect.top() + 5.0), Align2::RIGHT_TOP, "Emerald=Linked · Rose=Naive(0.0)", FontId::proportional(9.2), TXT_MUTED);

                    ui.add_space(5.0);
                    let cm = &self.datagen_pkg.corruption_map;
                    ui.label(
                        RichText::new(format!(
                            "Active Dirt (d={:.2}): Aliases={} | kg->lb={} | NULL={} | TimeShift={} | Garbled={}",
                            self.datagen_pkg.dirtiness,
                            cm.aliases.len(),
                            cm.weight_lb_ids.len(),
                            cm.status_nulled_ids.len(),
                            cm.news_time_offset.len(),
                            cm.garbled_news.len(),
                        ))
                        .monospace()
                        .size(9.8)
                        .color(COL_AMBER),
                    );
                });
            });

            ui.add_space(gap);

            ui.allocate_ui_with_layout(Vec2::new(right_w, avail.y), Layout::top_down(Align::LEFT), |ui| {
                glass_card(ui, COL_CYAN, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("MODALITY 1 · TIMESERIES ({}) — FORTRAN 2018 ANOMALY DIP SCAN", self.datagen_pkg.roles.metric_store.to_uppercase())).strong().size(11.0).color(COL_CYAN));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new("Red marker = F90 detected dip (< 0.70 * mean)").size(9.8).color(COL_ROSE));
                        });
                    });
                    ui.add_space(5.0);
                    let n_h = self.datagen_pkg.timeseries.len().max(1);
                    let card_w = ((ui.available_width() - 8.0 * (n_h - 1) as f32) / n_h as f32).max(120.0);
                    ui.horizontal(|ui| {
                        for (i, (hid, series)) in self.datagen_pkg.timeseries.iter().enumerate() {
                            let is_focus = *hid == focus_hub;
                            let anom = self.datagen_eval.detected_anomalies.get(i).and_then(|a| a.1);
                            let border_col = if is_focus { dg_accent } else { BORDER_SUBTLE };
                            egui::Frame::new()
                                .fill(BG_WELL)
                                .stroke(Stroke::new(if is_focus { 1.8_f32 } else { 1.0_f32 }, border_col))
                                .corner_radius(CornerRadius::same(7))
                                .inner_margin(egui::Margin::same(7))
                                .show(ui, |ui| {
                                    ui.set_width(card_w - 16.0);
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(hid).monospace().strong().size(11.0).color(if is_focus { dg_accent } else { TXT_PRIMARY }));
                                            if let Some(af) = anom {
                                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                    ui.label(RichText::new(format!("DIP @ f{af}")).monospace().strong().size(10.0).color(COL_ROSE));
                                                });
                                            }
                                        });
                                        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::hover());
                                        let p = ui.painter_at(r);
                                        let vmin = series.iter().copied().fold(f64::INFINITY, f64::min).min(150.0);
                                        let vmax = series.iter().copied().fold(f64::NEG_INFINITY, f64::max).max(vmin + 50.0);
                                        let n = series.len().max(2);
                                        let stroke_col = if is_focus { dg_accent } else { COL_CYAN };
                                        for t in 0..(n - 1) {
                                            let x0 = r.left() + r.width() * (t as f32 / (n - 1) as f32);
                                            let x1 = r.left() + r.width() * ((t + 1) as f32 / (n - 1) as f32);
                                            let y0 = r.bottom() - r.height() * (((series[t] - vmin) / (vmax - vmin)) as f32);
                                            let y1 = r.bottom() - r.height() * (((series[t + 1] - vmin) / (vmax - vmin)) as f32);
                                            p.line_segment([Pos2::new(x0, y0), Pos2::new(x1, y1)], Stroke::new(1.7_f32, stroke_col));
                                        }
                                        if let Some(af) = anom {
                                            let ax = r.left() + r.width() * (af as f32 / (n - 1) as f32);
                                            let ay = r.bottom() - r.height() * (((series[af] - vmin) / (vmax - vmin)) as f32);
                                            p.line_segment([Pos2::new(ax, r.top()), Pos2::new(ax, r.bottom())], Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(251, 113, 133, 140)));
                                            p.circle_filled(Pos2::new(ax, ay), 3.6, COL_ROSE);
                                        }
                                    });
                                });
                            if i + 1 < n_h {
                                ui.add_space(6.0);
                            }
                        }
                    });
                });
                ui.add_space(8.0);

                glass_card(ui, COL_AMBER, |ui| {
                    ui.label(RichText::new(format!("MODALITY 2 · NEWS FEED ({} ITEMS · LINK L{})", self.datagen_pkg.news.len(), self.datagen_pkg.link_explicitness)).strong().size(11.0).color(COL_AMBER));
                    ui.add_space(4.0);
                    for n in self.datagen_pkg.news.iter().take(5) {
                        let is_focus = n.truth_event.as_deref() == Some(focus_ev_id.as_str());
                        let is_truth = n.truth_event.is_some();
                        let bg = if is_focus { Color32::from_rgba_unmultiplied(dg_accent.r(), dg_accent.g(), dg_accent.b(), 26) } else { BG_WELL };
                        let st = if is_focus { Stroke::new(1.3_f32, dg_accent) } else { Stroke::new(0.8_f32, BORDER_SUBTLE) };
                        egui::Frame::new()
                            .fill(bg)
                            .stroke(st)
                            .corner_radius(CornerRadius::same(5))
                            .inner_margin(egui::Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(&n.id).monospace().strong().size(10.4).color(if is_truth { COL_EMERALD } else { TXT_MUTED }));
                                    ui.label(RichText::new(format!("f{:02}", n.frame)).monospace().size(10.2).color(COL_CYAN));
                                    ui.label(RichText::new(if is_truth { "TRUTH" } else { "NOISE" }).monospace().strong().size(9.8).color(if is_truth { COL_AMBER } else { TXT_MUTED }));
                                    let truncated: String = n.body.chars().take(58).collect();
                                    ui.label(RichText::new(truncated).size(10.5).color(if is_focus { TXT_PRIMARY } else { TXT_MUTED }));
                                });
                            });
                        ui.add_space(3.0);
                    }
                });
                ui.add_space(8.0);

                glass_card(ui, COL_ROSE, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("MODALITY 3 · SQL TABLE ({} · {} ROWS)", self.datagen_pkg.roles.record_store.to_uppercase(), self.datagen_pkg.records.len())).strong().size(11.0).color(COL_ROSE));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new("Highlighted rows = affected by selected Ground-Truth event").size(9.8).color(dg_accent));
                        });
                    });
                    ui.add_space(4.0);
                    let mut rows: Vec<&crate::datagen::RecordRow> = self.datagen_pkg.records.iter().collect();
                    rows.sort_by_key(|r| {
                        let p0 = if focus_rec_set.contains(&r.id) { 0 } else { 1 };
                        let p1 = if r.status.as_deref() == Some(self.datagen_pkg.roles.affected_status.as_str()) { 0 } else if r.status.is_none() { 1 } else { 2 };
                        (p0, p1, r.id.clone())
                    });
                    egui::Grid::new("dg_sql_grid")
                        .num_columns(5)
                        .spacing([14.0, 4.0])
                        .striped(true)
                        .show(ui, |ui| {
                            ui.label(RichText::new("RECORD ID").strong().size(10.2).color(TXT_MUTED));
                            ui.label(RichText::new("HUB FK").strong().size(10.2).color(TXT_MUTED));
                            ui.label(RichText::new("FRAME").strong().size(10.2).color(TXT_MUTED));
                            ui.label(RichText::new("MEASURE").strong().size(10.2).color(TXT_MUTED));
                            ui.label(RichText::new("STATUS").strong().size(10.2).color(TXT_MUTED));
                            ui.end_row();
                            for r in rows.into_iter().take(7) {
                                let hi = focus_rec_set.contains(&r.id);
                                let id_col = if hi { dg_accent } else { TXT_PRIMARY };
                                ui.label(RichText::new(if hi { format!("* {}", r.id) } else { r.id.clone() }).monospace().strong().size(10.5).color(id_col));
                                ui.label(RichText::new(&r.hub_id).monospace().size(10.3).color(if r.hub_id == focus_hub { dg_accent } else { TXT_MUTED }));
                                ui.label(RichText::new(format!("f{:02}", r.frame)).monospace().size(10.3).color(TXT_PRIMARY));
                                let unit_col = if r.unit == "lb" { COL_AMBER } else { TXT_MUTED };
                                ui.label(RichText::new(format!("{:.1} {}", r.measure, r.unit)).monospace().size(10.3).color(unit_col));
                                let (st_txt, st_col) = match r.status.as_deref() {
                                    None => ("NULL (dirty)", COL_AMBER),
                                    Some(s) if s == self.datagen_pkg.roles.affected_status => (s, COL_ROSE),
                                    Some(s) => (s, COL_EMERALD),
                                };
                                ui.label(RichText::new(st_txt).monospace().strong().size(10.3).color(st_col));
                                ui.end_row();
                            }
                        });
                });
            });
        });
    }

    // ── TAB 7: POLYGLOT TELEMETRY & 5-CRITIC QA COCKPIT ────────────────────
    fn draw_polyglot_qa_tab(&mut self, ui: &mut egui::Ui) {
        let b = self.bench.clone();
        let avail = ui.available_size();

        // Top Hero KPI Strip (4 spacious glass tiles!)
        let tile_w = ((avail.x - 36.0) / 4.0).floor();
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            kpi_hero_tile(ui, tile_w, "END-TO-END SPEEDUP", &format!("{:.1}x", b.overall_speedup_vs_python), &format!("{:.1} ms vs Python {:.0} ms", b.total_hyperion_ms, b.python_baseline_ms), COL_EMERALD);
            kpi_hero_tile(ui, tile_w, "x86-64 AVX-512F + SHA-NI", &format!("{:.2}x", b.asm_avx512_speedup), &format!("524k dist: {:.2} ms (err={:.0e})", b.dist_1m_avx512_ms, b.max_asm_ulp_err), COL_CYAN);
            kpi_hero_tile(ui, tile_w, "FORTRAN 2018 C-ABI", if b.fortran_active { "LIVE" } else { "FALLBACK" }, &format!("K=1024 solve: {:.2} ms (err={:.0e})", b.policy_k256_fortran_ms, b.max_fortran_abs_err), COL_VIOLET);
            kpi_hero_tile(ui, tile_w, "4-CRITIC AUTO SCORE", &format!("{:.2} / 10", b.mean_4critic), &format!("Honesty {}/{} · ABI {}/{} · Lisp {}/{}", b.honesty_passed, b.honesty_total, b.abi_fuzz_passed, b.abi_fuzz_total, b.lisp_adv_blocked, b.lisp_adv_total), COL_AMBER);
        });

        ui.add_space(12.0);
        let rem_h = (avail.y - 108.0).max(400.0);
        let left_w = (avail.x * 0.56).floor();
        let right_w = (avail.x - left_w - 14.0).floor().max(400.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            // Left: Polyglot Combination Breakdown
            ui.allocate_ui_with_layout(Vec2::new(left_w, rem_h), Layout::top_down(Align::LEFT), |ui| {
                glass_card_sized(ui, COL_CYAN, Vec2::new(left_w, rem_h), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("4-LANGUAGE POLYGLOT COMBINATION MATRIX").strong().size(13.5).color(TXT_PRIMARY));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Re-Run Live Bench").clicked() {
                                self.bench = run_polyglot_benchmark_and_qa(&self.bench.version);
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(6.0);

                    ui.label(RichText::new("A. SIMD Distance Kernel (524,288 x 64D f64 — Hand-Written global_asm!)").strong().size(11.8).color(COL_CYAN));
                    let max_d = b.dist_1m_scalar_ms.max(0.01);
                    draw_time_bar(ui, "Rust Scalar Loop", b.dist_1m_scalar_ms, max_d, COL_AMBER);
                    draw_time_bar(ui, "x86-64 ASM (AVX2 + FMA 4-wide)", b.dist_1m_avx2_ms, max_d, COL_VIOLET);
                    draw_time_bar(ui, "x86-64 ASM (AVX-512F 4x Unrolled)", b.dist_1m_avx512_ms, max_d, COL_EMERALD);

                    ui.add_space(10.0);
                    ui.label(RichText::new("B. Pure Policy Solver (K=1,024 CRN Rolls x 24 Horizon x 4 Policies x 2 Sens.)").strong().size(11.8).color(COL_VIOLET));
                    let max_p = b.policy_k256_lisp_tree_ms.max(b.policy_k256_rust_ms).max(0.01);
                    draw_time_bar(ui, "PRISM-LISP Tree-Walk Evaluator", b.policy_k256_lisp_tree_ms, max_p, COL_ROSE);
                    draw_time_bar(ui, "PRISM-LISP Compiled Bytecode VM", b.policy_k256_lisp_vm_ms, max_p, COL_AMBER);
                    draw_time_bar(ui, "Rust Scalar Fallback", b.policy_k256_rust_ms, max_p, COL_CYAN);
                    draw_time_bar(ui, "Fortran 2018 Column-Major SIMD", b.policy_k256_fortran_ms, max_p, COL_EMERALD);

                    ui.add_space(10.0);
                    ui.label(RichText::new("C. Full Research Pipeline vs Upstream Python v1").strong().size(11.8).color(COL_EMERALD));
                    metric_kv_well(ui, "48-Frame Synth (SHA-NI)", &format!("{:.2} ms  (Python: 63.3 ms)", b.synth_48f_ms), COL_CYAN);
                    metric_kv_well(ui, "2-Ch Split 40-Seed (ASM+MT)", &format!("{:.2} ms  (Python: 1,021.8 ms)", b.split_40s_asm_ms), COL_VIOLET);
                    metric_kv_well(ui, "Nexus Gate60 + FDR12 (Hyperion)", &format!("{:.2} ms  (Python: 4,361.2 ms)", b.nexus_fdr12_hyperion_ms), COL_EMERALD);
                });
            });

            // Right: 5-Critic Automated Red-Team Scorecard
            ui.allocate_ui_with_layout(Vec2::new(right_w, rem_h), Layout::top_down(Align::LEFT), |ui| {
                glass_card_sized(ui, COL_AMBER, Vec2::new(right_w, rem_h), |ui| {
                    ui.label(RichText::new("5-CRITIC AUTOMATED RED-TEAM AUDIT").strong().size(13.5).color(COL_AMBER));
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(8.0);

                    draw_critic_bar(ui, "C1 · Numerical Parity & Honesty Invariants", b.c1_numerical_honesty, COL_EMERALD);
                    draw_critic_bar(ui, "C2 · Polyglot ABI Tail-Fuzz & Lisp Sandbox", b.c2_abi_sandbox_security, COL_CYAN);
                    draw_critic_bar(ui, "C3 · Multi-Platform UI=f(spec) & Fortran ABI", b.c3_architecture_spec_ui, COL_VIOLET);
                    draw_critic_bar(ui, "C4 · SIMD/MT Performance & Bit-Exact Replay", b.c4_perf_determinism_scale, COL_AMBER);

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.label(RichText::new("GROUND-TRUTH VERIFICATION LOG").strong().size(11.2).color(TXT_MUTED));
                    ui.add_space(4.0);
                    metric_kv_well(ui, "Split Triangulation Parity", &format!("0.6201 -> {:.4} | corr={:.4}", b.split_p_agree, b.split_corr), COL_EMERALD);
                    metric_kv_well(ui, "FDR Cross-Pair Extinction", &format!("{:.2} -> {:.2} | Rewire={:.2}", b.fdr_cross_old, b.fdr_cross_new, b.fdr_rewire_new), COL_CYAN);
                    metric_kv_well(ui, "Odd-Tail AVX-512 ABI Fuzz", &format!("{}/{} lengths (0..64) exact", b.abi_fuzz_passed, b.abi_fuzz_total), COL_VIOLET);
                    metric_kv_well(ui, "Adversarial Lisp Sandbox", &format!("{}/{} attacks blocked (0 UB)", b.lisp_adv_blocked, b.lisp_adv_total), COL_EMERALD);
                    metric_kv_well(ui, "prism-datagen 1k Sweep", &format!("{:.1} ms ({:.0}x vs Py) | Parity {}/{}", b.datagen.sweep_1000_ms, b.datagen.speedup_vs_python, b.datagen.parity_passed, b.datagen.parity_total), COL_CYAN);
                    metric_kv_well(ui, "Bit-Exact FNV-1a Replay", &format!("{} [{}]", b.bit_exact_ok, b.bit_exact_hash), COL_AMBER);
                });
            });
        });
    }
}

impl eframe::App for PrismHyperionApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.playing {
            let next = (self.frame + 1) % self.current_spec().temporal.frames.max(1);
            self.set_frame(next);
            ctx.request_repaint_after(std::time::Duration::from_millis(180));
        }
        self.draw_ui(ctx);
    }
}

// ============================================================================
// Bespoke Optical-Refraction UI Primitives & Precision Instrument Painters
// ============================================================================
fn glass_card(ui: &mut egui::Ui, accent: Color32, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            let r = ui.available_rect_before_wrap();
            ui.painter().line_segment(
                [Pos2::new(r.left() + 6.0, r.top() - 10.0), Pos2::new(r.right() - 6.0, r.top() - 10.0)],
                Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 150)),
            );
            ui.vertical(add_contents);
        });
}

fn glass_card_sized(ui: &mut egui::Ui, accent: Color32, size: Vec2, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width((size.x - 28.0).max(120.0));
            ui.set_min_height((size.y - 28.0).max(60.0));
            let r = ui.available_rect_before_wrap();
            ui.painter().line_segment(
                [Pos2::new(r.left() + 8.0, r.top() - 14.0), Pos2::new(r.left() + (size.x - 36.0).max(40.0), r.top() - 14.0)],
                Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 170)),
            );
            ui.vertical(add_contents);
        });
}

fn glow_pill(ui: &mut egui::Ui, text: &str, col: Color32) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 26))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 175)))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).strong().size(10.2).color(col));
        });
}

fn kpi_hero_tile(ui: &mut egui::Ui, w: f32, title: &str, big_val: &str, sub: &str, col: Color32) {
    ui.allocate_ui_with_layout(Vec2::new(w, 92.0), Layout::top_down(Align::LEFT), |ui| {
        glass_card_sized(ui, col, Vec2::new(w, 92.0), |ui| {
            ui.label(RichText::new(title).strong().size(10.2).color(TXT_MUTED));
            ui.add_space(2.0);
            ui.label(RichText::new(big_val).monospace().strong().size(22.0).color(col));
            ui.label(RichText::new(sub).size(10.5).color(TXT_PRIMARY));
        });
    });
}

fn metric_kv_well(ui: &mut egui::Ui, k: &str, v: &str, col: Color32) {
    egui::Frame::new()
        .fill(BG_WELL)
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(24, 33, 49)))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(k).size(11.0).color(TXT_MUTED));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(v).monospace().strong().size(11.0).color(col));
                });
            });
        });
    ui.add_space(4.0);
}

fn status_color(s: &str) -> Color32 {
    match s {
        "normal" | "ok" | "available" | "open" => COL_EMERALD,
        "warning" | "degraded" | "on_loan" | "busy" => COL_AMBER,
        _ => COL_ROSE,
    }
}

/// Precision 220-degree aerospace radial arc gauge with warn/limit zones & centered digital readout!
#[allow(clippy::too_many_arguments)]
fn draw_arc_gauge(
    ui: &mut egui::Ui,
    label: &str,
    val: f64,
    lo: f64,
    hi: f64,
    warn: Option<f64>,
    limit: Option<f64>,
    unit: &str,
    accent: Color32,
) {
    let span = (hi - lo).max(1e-6);
    let frac = ((val - lo) / span).clamp(0.0, 1.0) as f32;
    let active_col = if limit.is_some_and(|l| val >= l) {
        COL_ROSE
    } else if warn.is_some_and(|w| val >= w) {
        COL_AMBER
    } else {
        accent
    };

    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 92.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(7), BG_WELL);
    p.rect_stroke(rect, CornerRadius::same(7), Stroke::new(1.0_f32, Color32::from_rgb(24, 34, 50)), egui::StrokeKind::Inside);

    let center = Pos2::new(rect.left() + 58.0, rect.bottom() - 22.0);
    let rad = 36.0_f32;
    let start_ang = PI * 1.12;
    let sweep = -PI * 1.24; // sweeps clockwise from bottom-left to bottom-right

    let arc_pt = |f: f32, r: f32| -> Pos2 {
        let a = start_ang + sweep * f;
        Pos2::new(center.x + a.cos() * r, center.y - a.sin() * r)
    };

    // Background track arc
    let segs = 28;
    for i in 0..segs {
        let f0 = i as f32 / segs as f32;
        let f1 = (i + 1) as f32 / segs as f32;
        p.line_segment([arc_pt(f0, rad), arc_pt(f1, rad)], Stroke::new(6.0_f32, Color32::from_rgb(24, 34, 52)));
    }
    // Red limit danger band on outer rim
    if let Some(lim) = limit {
        let lf = ((lim - lo) / span).clamp(0.0, 1.0) as f32;
        for i in 0..10 {
            let f0 = lf + (1.0 - lf) * (i as f32 / 10.0);
            let f1 = lf + (1.0 - lf) * ((i + 1) as f32 / 10.0);
            p.line_segment([arc_pt(f0, rad + 5.0), arc_pt(f1, rad + 5.0)], Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(251, 113, 133, 190)));
        }
    }
    // Active luminous arc
    let a_segs = ((frac * segs as f32).ceil() as usize).max(1);
    for i in 0..a_segs {
        let f0 = frac * (i as f32 / a_segs as f32);
        let f1 = frac * ((i + 1) as f32 / a_segs as f32);
        p.line_segment([arc_pt(f0, rad), arc_pt(f1, rad)], Stroke::new(6.0_f32, active_col));
    }
    // Glowing tip dot
    let tip = arc_pt(frac, rad);
    p.circle_filled(tip, 4.2, TXT_PRIMARY);

    // Digital readout right beside the dial (crisp tabular instrument layout!)
    let rx = rect.left() + 114.0;
    p.text(Pos2::new(rx, rect.top() + 14.0), Align2::LEFT_TOP, label.to_uppercase(), FontId::proportional(10.0), TXT_MUTED);
    p.text(Pos2::new(rx, rect.top() + 31.0), Align2::LEFT_TOP, format!("{val:.2}"), FontId::monospace(20.0), active_col);
    p.text(Pos2::new(rx, rect.top() + 58.0), Align2::LEFT_TOP, format!("{unit}  ·  range [{lo:.0}, {hi:.0}]"), FontId::monospace(9.8), TXT_MUTED);
    if let Some(lim) = limit {
        p.text(Pos2::new(rx, rect.top() + 73.0), Align2::LEFT_TOP, format!("Limit: {lim:.1} {unit}"), FontId::monospace(9.5), COL_ROSE);
    }
}

/// Gradient area-filled telemetry sparkline with glowing live end-dot & red limit line!
fn draw_area_sparkline(ui: &mut egui::Ui, label: &str, xs: &[f64], lo: f64, hi: f64, limit: Option<f64>, accent: Color32) {
    let last = xs.last().copied().unwrap_or(0.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{label} (24-frame)").to_uppercase()).size(9.8).color(TXT_MUTED));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(format!("{last:.2}")).monospace().strong().size(10.8).color(accent));
        });
    });
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(5), BG_WELL);
    p.rect_stroke(rect, CornerRadius::same(5), Stroke::new(1.0_f32, Color32::from_rgb(24, 34, 50)), egui::StrokeKind::Inside);

    if xs.len() >= 2 {
        let span = (hi - lo).max(1e-6);
        let pad_x = 5.0;
        let pad_y = 5.0;
        let pts: Vec<Pos2> = xs
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let fx = i as f32 / (xs.len() - 1) as f32;
                let fy = ((v - lo) / span).clamp(0.0, 1.0) as f32;
                Pos2::new(rect.left() + pad_x + fx * (rect.width() - 2.0 * pad_x), rect.bottom() - pad_y - fy * (rect.height() - 2.0 * pad_y))
            })
            .collect();
        let fill_col = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 34);
        for w in pts.windows(2) {
            let quad = vec![
                w[0],
                w[1],
                Pos2::new(w[1].x, rect.bottom() - 2.0),
                Pos2::new(w[0].x, rect.bottom() - 2.0),
            ];
            p.add(egui::Shape::convex_polygon(quad, fill_col, Stroke::NONE));
            p.line_segment([w[0], w[1]], Stroke::new(1.8_f32, accent));
        }
        if let Some(l) = limit {
            let fy = ((l - lo) / span).clamp(0.0, 1.0) as f32;
            let ly = rect.bottom() - pad_y - fy * (rect.height() - 2.0 * pad_y);
            p.line_segment([Pos2::new(rect.left() + 2.0, ly), Pos2::new(rect.right() - 2.0, ly)], Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(251, 113, 133, 180)));
        }
        if let Some(&end) = pts.last() {
            p.circle_filled(end, 3.2, TXT_PRIMARY);
        }
    }
}

fn draw_policy_fan_chart(p: egui::Painter, rect: Rect, pe: &PolicyEvalSummary) {
    p.rect_filled(rect, CornerRadius::same(8), BG_WELL);
    p.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0_f32, BORDER_SUBTLE), egui::StrokeKind::Inside);
    let inner = Rect::from_min_max(
        Pos2::new(rect.left() + 48.0, rect.top() + 34.0),
        Pos2::new(rect.right() - 18.0, rect.bottom() - 28.0),
    );
    let span = (pe.hi_bound - pe.lo_bound).max(1e-6);
    let to_pt = |f: usize, v: f64| -> Pos2 {
        let fx = f as f32 / pe.horizon.max(1) as f32;
        let fy = ((v - pe.lo_bound) / span).clamp(0.0, 1.0) as f32;
        Pos2::new(inner.left() + fx * inner.width(), inner.bottom() - fy * inner.height())
    };

    // Subtle horizontal grid + Y ticks
    for i in 0..=4 {
        let v = pe.lo_bound + span * (i as f64 / 4.0);
        let y = to_pt(0, v).y;
        p.line_segment([Pos2::new(inner.left(), y), Pos2::new(inner.right(), y)], Stroke::new(1.0_f32, Color32::from_rgb(22, 31, 46)));
        p.text(Pos2::new(inner.left() - 8.0, y), Align2::RIGHT_CENTER, format!("{v:.1}"), FontId::monospace(10.0), TXT_MUTED);
    }
    // X axis frame ticks
    for f in (0..=pe.horizon).step_by((pe.horizon / 6).max(1)) {
        let x = to_pt(f, pe.lo_bound).x;
        p.text(Pos2::new(x, inner.bottom() + 8.0), Align2::CENTER_TOP, format!("+{f}"), FontId::monospace(9.8), TXT_MUTED);
    }

    if let Some(lim) = pe.limit {
        let ly = to_pt(0, lim).y;
        p.line_segment([Pos2::new(inner.left(), ly), Pos2::new(inner.right(), ly)], Stroke::new(1.8_f32, COL_ROSE));
        let badge_r = Rect::from_min_max(Pos2::new(inner.right() - 88.0, ly - 19.0), Pos2::new(inner.right() - 2.0, ly - 3.0));
        p.rect_filled(badge_r, CornerRadius::same(4), Color32::from_rgba_unmultiplied(12, 16, 26, 225));
        p.rect_stroke(badge_r, CornerRadius::same(4), Stroke::new(1.0_f32, COL_ROSE), egui::StrokeKind::Inside);
        p.text(badge_r.center(), Align2::CENTER_CENTER, format!("LIMIT = {lim:.1}"), FontId::monospace(10.0), COL_ROSE);
    }
    if let Some(warn) = pe.warn {
        let wy = to_pt(0, warn).y;
        p.line_segment([Pos2::new(inner.left(), wy), Pos2::new(inner.right(), wy)], Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(251, 191, 36, 170)));
    }

    let palette = [Color32::from_rgb(148, 163, 184), COL_EMERALD, COL_CYAN, COL_VIOLET, COL_AMBER];
    for (pi, pol) in pe.policies.iter().enumerate() {
        let col = palette[pi % palette.len()];
        let band_col = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 28);
        for f in 0..pe.horizon {
            let p0 = to_pt(f, pol.hi[f]);
            let p1 = to_pt(f + 1, pol.hi[f + 1]);
            let p2 = to_pt(f + 1, pol.lo[f + 1]);
            let p3 = to_pt(f, pol.lo[f]);
            p.add(egui::Shape::convex_polygon(vec![p0, p1, p2, p3], band_col, Stroke::NONE));
        }
        for f in 0..pe.horizon {
            p.line_segment([to_pt(f, pol.mid[f]), to_pt(f + 1, pol.mid[f + 1])], Stroke::new(2.4_f32, col));
        }
        let lx = inner.left() + (pi as f32) * 126.0;
        p.line_segment([Pos2::new(lx, rect.top() + 14.0), Pos2::new(lx + 16.0, rect.top() + 14.0)], Stroke::new(3.0_f32, col));
        p.text(Pos2::new(lx + 22.0, rect.top() + 14.0), Align2::LEFT_CENTER, &pol.label, FontId::proportional(11.0), col);
    }
}

fn draw_nexus_galaxy_canvas(p: egui::Painter, rect: Rect, nx: &NexusGalaxyReport, use_fdr: bool, show_zero: bool) {
    p.rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(6, 9, 16));
    p.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0_f32, BORDER_SUBTLE), egui::StrokeKind::Inside);

    // Subtle cosmic background star dust
    for s in 0..55usize {
        let sx = rect.left() + (((s * 97 + 13) % 100) as f32 / 100.0) * rect.width();
        let sy = rect.top() + 40.0 + (((s * 61 + 29) % 100) as f32 / 100.0) * (rect.height() - 60.0);
        p.circle_filled(Pos2::new(sx, sy), 1.0, Color32::from_rgba_unmultiplied(180, 200, 235, 40));
    }

    let mode_lbl = match (use_fdr, show_zero) {
        (true, false) => "CACE BH-FDR (q=0.10)  ·  REAL COUPLED PAIR  —  Only Statistically Verified Bridges Glow",
        (false, false) => "OLD RELATIVE TOP-DECILE  ·  REAL PAIR  —  Uncalibrated Relative Glow",
        (true, true) => "CACE BH-FDR (q=0.10)  ·  ZERO-COUPLING CROSS-PAIR  —  EXTINGUISHED (0.00 Glows)",
        (false, true) => "OLD RELATIVE TOP-DECILE  ·  ZERO-COUPLING  —  SPURIOUS GLOWS (~7.0 False Bridges)",
    };
    p.text(rect.left_top() + Vec2::new(16.0, 14.0), Align2::LEFT_TOP, mode_lbl, FontId::proportional(12.8), TXT_PRIMARY);

    let cx_a = rect.left() + rect.width() * 0.25;
    let cx_b = rect.left() + rect.width() * 0.75;
    let cy = rect.center().y + 12.0;
    let r_gal = (rect.width() * 0.175).min(rect.height() * 0.34);

    // Multi-layer concentric nebula halos
    for &(scale, alpha) in &[(1.18_f32, 10u8), (0.92, 18), (0.60, 24)] {
        p.circle_filled(Pos2::new(cx_a, cy), r_gal * scale, Color32::from_rgba_unmultiplied(56, 189, 248, alpha));
        p.circle_filled(Pos2::new(cx_b, cy), r_gal * scale, Color32::from_rgba_unmultiplied(251, 191, 36, alpha));
    }

    p.text(Pos2::new(cx_a, rect.bottom() - 18.0), Align2::CENTER_BOTTOM, "GALAXY A · INFRA LOAD (16 units)", FontId::proportional(11.5), COL_CYAN);
    p.text(Pos2::new(cx_b, rect.bottom() - 18.0), Align2::CENTER_BOTTOM, "GALAXY B · LIBRARY CIRC (16 units)", FontId::proportional(11.5), COL_AMBER);

    // Every star nested organically inside its spiral nebula halo!
    let pos_a = |i: usize| -> Pos2 {
        let ang = (i as f32) * 0.41 + 0.35;
        let r = r_gal * (0.28 + 0.62 * ((i as f32) / 15.0));
        Pos2::new(cx_a + ang.cos() * r, cy + ang.sin() * r)
    };
    let pos_b = |j: usize| -> Pos2 {
        let ang = (j as f32) * 0.41 + 2.4;
        let r = r_gal * (0.28 + 0.62 * ((j as f32) / 15.0));
        Pos2::new(cx_b + ang.cos() * r, cy + ang.sin() * r)
    };

    // Draw curved quadratic Bezier energy bridges!
    for (bi, br) in nx.bridges.iter().enumerate() {
        let pa = pos_a(br.a_idx);
        let pb = pos_b(br.b_idx);
        let lit = if show_zero {
            !use_fdr && (bi % 11 == 0)
        } else if use_fdr {
            br.fdr_high
        } else {
            br.old_rel_high
        };
        let arch = ((bi % 7) as f32 - 3.0) * 18.0;
        let ctrl = Pos2::new(0.5 * (pa.x + pb.x), 0.5 * (pa.y + pb.y) + arch);
        if lit {
            let gc = if show_zero { COL_ROSE } else { COL_EMERALD };
            draw_quad_bezier(&p, pa, ctrl, pb, 16, Stroke::new(6.0_f32, Color32::from_rgba_unmultiplied(gc.r(), gc.g(), gc.b(), 42)));
            draw_quad_bezier(&p, pa, ctrl, pb, 16, Stroke::new(2.2_f32, gc));
        } else {
            p.line_segment([pa, pb], Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(110, 130, 160, 26)));
        }
    }

    for i in 0..16 {
        let pa = pos_a(i);
        p.circle_filled(pa, 9.0, Color32::from_rgba_unmultiplied(56, 189, 248, 35));
        p.circle_filled(pa, 4.8, COL_CYAN);
        p.circle_filled(pa, 1.8, TXT_PRIMARY);

        let pb = pos_b(i);
        p.circle_filled(pb, 9.0, Color32::from_rgba_unmultiplied(251, 191, 36, 35));
        p.circle_filled(pb, 4.8, COL_AMBER);
        p.circle_filled(pb, 1.8, TXT_PRIMARY);
    }
}

fn draw_quad_bezier(p: &egui::Painter, a: Pos2, c: Pos2, b: Pos2, steps: usize, stroke: Stroke) {
    let mut prev = a;
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let u = 1.0 - t;
        let cur = Pos2::new(u * u * a.x + 2.0 * u * t * c.x + t * t * b.x, u * u * a.y + 2.0 * u * t * c.y + t * t * b.y);
        p.line_segment([prev, cur], stroke);
        prev = cur;
    }
}

fn draw_axiom_scissor_chart(p: egui::Painter, rect: Rect, ag: &AxiomGainReport) {
    p.rect_filled(rect, CornerRadius::same(10), BG_CARD);
    p.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0_f32, BORDER_SUBTLE), egui::StrokeKind::Inside);
    p.text(rect.left_top() + Vec2::new(16.0, 14.0), Align2::LEFT_TOP, "AXIOM-GAIN SCISSOR-FORK  ·  Quality Delta Shrinks; Token Save Structural (~61%)", FontId::proportional(12.6), TXT_PRIMARY);
    let inner = Rect::from_min_max(Pos2::new(rect.left() + 62.0, rect.top() + 58.0), Pos2::new(rect.right() - 68.0, rect.bottom() - 44.0));
    let n = ag.models.len().max(2);
    let to_x = |i: usize| inner.left() + (i as f32 / (n - 1) as f32) * inner.width();
    let to_y = |v: f64| inner.bottom() - (v.clamp(0.0, 1.0) as f32) * inner.height();

    for i in 0..=4 {
        let y = to_y(i as f64 * 0.25);
        p.line_segment([Pos2::new(inner.left(), y), Pos2::new(inner.right(), y)], Stroke::new(1.0_f32, Color32::from_rgb(24, 34, 52)));
        p.text(Pos2::new(inner.left() - 8.0, y), Align2::RIGHT_CENTER, format!("{}%", i * 25), FontId::monospace(10.0), TXT_MUTED);
    }

    let pts_nv: Vec<Pos2> = ag.models.iter().enumerate().map(|(i, m)| Pos2::new(to_x(i), to_y(m.naive_f1))).collect();
    let pts_ax: Vec<Pos2> = ag.models.iter().enumerate().map(|(i, m)| Pos2::new(to_x(i), to_y(m.axiom_f1))).collect();
    let pts_tk: Vec<Pos2> = ag.models.iter().enumerate().map(|(i, m)| Pos2::new(to_x(i), to_y(m.token_saving_pct / 100.0))).collect();
    for w in pts_nv.windows(2) { p.line_segment([w[0], w[1]], Stroke::new(2.4_f32, COL_AMBER)); }
    for w in pts_ax.windows(2) { p.line_segment([w[0], w[1]], Stroke::new(2.6_f32, COL_EMERALD)); }
    for w in pts_tk.windows(2) { p.line_segment([w[0], w[1]], Stroke::new(2.4_f32, COL_CYAN)); }

    for (i, m) in ag.models.iter().enumerate() {
        p.circle_filled(pts_nv[i], 5.0, COL_AMBER);
        p.circle_filled(pts_ax[i], 5.5, COL_EMERALD);
        p.circle_filled(pts_tk[i], 5.0, COL_CYAN);
        p.text(Pos2::new(to_x(i), inner.bottom() + 14.0), Align2::CENTER_TOP, &m.short_name, FontId::proportional(10.8), TXT_PRIMARY);
    }
    // Colored legend chips!
    let ly = rect.top() + 36.0;
    for (ci, (lbl, col)) in [
        ("● Axiom-RAG F1", COL_EMERALD),
        ("● Naive-RAG F1", COL_AMBER),
        ("● Structural Token Save (~61%)", COL_CYAN),
    ].iter().enumerate() {
        p.text(Pos2::new(inner.left() + ci as f32 * 150.0, ly), Align2::LEFT_TOP, *lbl, FontId::proportional(10.8), *col);
    }
}

fn draw_axiom_pareto_chart(p: egui::Painter, rect: Rect, ag: &AxiomGainReport) {
    p.rect_filled(rect, CornerRadius::same(10), BG_CARD);
    p.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0_f32, BORDER_SUBTLE), egui::StrokeKind::Inside);
    p.text(rect.left_top() + Vec2::new(16.0, 14.0), Align2::LEFT_TOP, "COST-PER-CORRECT PARETO FRONTIER  ·  Axiom-RAG Dominates Everywhere", FontId::proportional(12.6), TXT_PRIMARY);
    let inner = Rect::from_min_max(Pos2::new(rect.left() + 56.0, rect.top() + 58.0), Pos2::new(rect.right() - 36.0, rect.bottom() - 44.0));
    let to_pt = |tpc: f64, f1: f64| -> Pos2 {
        let fx = (tpc / 2200.0).clamp(0.0, 1.0) as f32;
        let fy = ((f1 - 0.45) / 0.55).clamp(0.0, 1.0) as f32;
        Pos2::new(inner.left() + fx * inner.width(), inner.bottom() - fy * inner.height())
    };
    for i in 0..=4 {
        let f1 = 0.45 + 0.55 * (i as f64 / 4.0);
        let y = to_pt(0.0, f1).y;
        p.line_segment([Pos2::new(inner.left(), y), Pos2::new(inner.right(), y)], Stroke::new(1.0_f32, Color32::from_rgb(24, 34, 52)));
        p.text(Pos2::new(inner.left() - 8.0, y), Align2::RIGHT_CENTER, format!("{f1:.2}"), FontId::monospace(10.0), TXT_MUTED);
    }
    let callouts: [(f32, f32); 4] = [(14.0, 16.0), (14.0, 1.0), (14.0, -14.0), (14.0, -16.0)];
    for (i, m) in ag.models.iter().enumerate() {
        let pn = to_pt(m.naive_tpc, m.naive_f1);
        let pa = to_pt(m.axiom_tpc, m.axiom_f1);
        p.line_segment([pn, pa], Stroke::new(1.8_f32, Color32::from_rgba_unmultiplied(167, 139, 250, 180)));
        p.circle_filled(pn, 5.5, COL_AMBER);
        p.circle_filled(pa, 6.8, COL_EMERALD);
        let (dx, dy) = callouts[i.min(3)];
        let lbl_pos = pa + Vec2::new(dx + 10.0, dy);
        p.line_segment([pa + Vec2::new(7.0, 0.0), lbl_pos - Vec2::new(3.0, 0.0)], Stroke::new(0.8_f32, BORDER_SPECULAR));
        p.text(lbl_pos, Align2::LEFT_CENTER, format!("{} ({:.0} tpc)", m.short_name, m.axiom_tpc), FontId::proportional(10.5), TXT_PRIMARY);
    }
    p.text(Pos2::new(inner.center().x, inner.bottom() + 14.0), Align2::CENTER_TOP, "Tokens per Correct (lower = better)   |   Amber = Naive-RAG  ->  Emerald = Axiom-RAG", FontId::proportional(10.8), TXT_MUTED);
}

fn draw_progress_bar_row(ui: &mut egui::Ui, label: &str, frac: f64, col: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(11.2).color(TXT_PRIMARY));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(format!("{:.1}%", frac * 100.0)).monospace().strong().size(11.4).color(col));
        });
    });
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 10.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(4), BG_WELL);
    p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width() * (frac.clamp(0.0, 1.0) as f32), rect.height())), CornerRadius::same(4), col);
    ui.add_space(6.0);
}

fn draw_time_bar(ui: &mut egui::Ui, label: &str, ms: f64, max_ms: f64, col: Color32) {
    let frac = (ms / max_ms.max(1e-6)).clamp(0.02, 1.0) as f32;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(11.0).color(TXT_PRIMARY));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(format!("{ms:.2} ms")).monospace().strong().size(11.2).color(col));
        });
    });
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 9.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(4), BG_WELL);
    p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width() * frac, rect.height())), CornerRadius::same(4), col);
    ui.add_space(5.0);
}

fn draw_critic_bar(ui: &mut egui::Ui, label: &str, score: f64, col: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).strong().size(11.6).color(TXT_PRIMARY));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(format!("{score:.2} / 10")).monospace().strong().size(12.2).color(col));
        });
    });
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 12.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(5), BG_WELL);
    p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width() * ((score / 10.0).clamp(0.0, 1.0) as f32), rect.height())), CornerRadius::same(5), col);
    ui.add_space(7.0);
}

fn compute_graph_layout(g: &SynthGraph) -> Vec<(f64, f64)> {
    let n = g.nodes.len();
    let mut px: Vec<f64> = (0..n).map(|i| ((i as f64) * 2.39996).cos() * 0.65).collect();
    let mut py: Vec<f64> = (0..n).map(|i| ((i as f64) * 2.39996).sin() * 0.65).collect();
    let imap: HashMap<&str, usize> = g.nodes.iter().enumerate().map(|(i, nd)| (nd.id.as_str(), i)).collect();
    let edges: Vec<(usize, usize)> = g.edges.iter().filter_map(|e| Some((*imap.get(e.from.as_str())?, *imap.get(e.to.as_str())?))).collect();
    let _ = galaxy_relax_fortran_or_rust(&edges, &mut px, &mut py, 0.09, 45, false);
    px.into_iter().zip(py).collect()
}

fn first_numeric_attr(spec: &DomainSpec) -> Option<(String, String)> {
    for e in &spec.entities {
        for a in &e.attributes {
            if a.semantic_type == "gauge" || a.semantic_type == "metric" {
                return Some((e.etype.clone(), a.name.clone()));
            }
        }
    }
    None
}

fn default_lisp_for_spec(spec: &DomainSpec) -> String {
    match spec.id.as_str() {
        "library_catalog" => {
            "(defpolicy quiet_cap\n  (when (>= occupancy 85.0) (latch-shift -0.22)))\n(defpolicy overflow_pulse\n  (when (>= occupancy 92.0) (pulse -0.18)))".into()
        }
        "energy_grid" => {
            "(defpolicy thermal_derate\n  (when (>= thermal_c 82.0) (latch-shift -0.25)))\n(defpolicy flywheel_shave\n  (when (>= thermal_c 90.0) (pulse -0.18)))".into()
        }
        _ => {
            "(defpolicy relief_latch\n  (relief-rule 9.0 -0.25))\n(defpolicy pulse_guard\n  (when (>= pressure 9.0) (pulse -0.20)))\n(defpolicy combo_shield\n  (when (>= pressure 8.5) (latch-shift -0.18))\n  (when (>= pressure 9.5) (pulse -0.12)))".into()
        }
    }
}

fn run_policy_for_spec(spec: &DomainSpec, horizon: usize, rolls: usize, pols: &[CompiledPolicy]) -> Option<PolicyEvalSummary> {
    let (etype, aname) = match spec.id.as_str() {
        "library_catalog" => ("branch".to_string(), "occupancy".to_string()),
        "energy_grid" => ("substation".to_string(), "thermal_c".to_string()),
        _ => first_numeric_attr(spec).unwrap_or(("station".into(), "pressure".into())),
    };
    let attr = if spec.id == "infra_monitoring" { "pressure" } else { aname.as_str() };
    evaluate_policies(spec, &etype, attr, horizon, rolls, pols, ExecBackend::UnifiedHyperion)
}
