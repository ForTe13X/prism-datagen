#![allow(dead_code)]
//! PRISM-HYPERION v2 — Multi-Platform Native Desktop Cockpit & Polyglot Engine
//! (Rust + x86-64 AVX-512F/AVX2 Assembly + Embedded Homoiconic Lisp + Fortran 2018 ISO_C_BINDING)
//!
//! Usage:
//!   prism-hyperion                     -> Launch native interactive desktop GUI (`eframe`/`egui`)
//!   prism-hyperion --bench [--tag v2.0] [--out eval.json] -> Run polyglot benchmark + 5-critic QA
//!   prism-hyperion --render-screens <dir>                 -> CPU-only lossless capture of live desktop UI

mod asm_kernels;
mod datagen;
mod desktop_ui;
mod deterministic;
mod fortran_ffi;
mod headless_render;
mod lisp_engine;
mod polyglot_bench;
mod research_engines;
mod spec;

use desktop_ui::{PrismHyperionApp, PrismTab, configure_fonts_and_style};
use polyglot_bench::run_polyglot_benchmark_and_qa;
use std::path::PathBuf;

const VERSION_TAG: &str = "v2.5_unified_datagen";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut bench_mode = false;
    let mut datagen_mode = false;
    let mut start_tab = PrismTab::DatagenLab;
    let mut render_dir: Option<PathBuf> = None;
    let mut gif_dir: Option<(PathBuf, String)> = None;
    let mut out_json: Option<PathBuf> = None;
    let mut dg_export_dir: Option<PathBuf> = None;
    let mut dg_dirt: f64 = 0.6;
    let mut dg_link: usize = 4;
    let mut dg_seed: String = "ho-0".into();
    let mut tag = VERSION_TAG.to_string();

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--bench" | "--qa" => bench_mode = true,
            "--datagen-cli" => datagen_mode = true,
            "--datagen-ui" => start_tab = PrismTab::DatagenLab,
            "--dirtiness" | "-d" if i + 1 < args.len() => {
                i += 1;
                dg_dirt = args[i].parse().unwrap_or(0.6);
            }
            "--link" | "-l" if i + 1 < args.len() => {
                i += 1;
                dg_link = args[i].parse().unwrap_or(4);
            }
            "--seed" | "-s" if i + 1 < args.len() => {
                i += 1;
                dg_seed = args[i].clone();
            }
            "--export-datagen" if i + 1 < args.len() => {
                i += 1;
                dg_export_dir = Some(PathBuf::from(&args[i]));
                datagen_mode = true;
            }
            "--tag" if i + 1 < args.len() => {
                i += 1;
                tag = args[i].clone();
            }
            "--out" if i + 1 < args.len() => {
                i += 1;
                out_json = Some(PathBuf::from(&args[i]));
            }
            "--render-screens" if i + 1 < args.len() => {
                i += 1;
                render_dir = Some(PathBuf::from(&args[i]));
            }
            "--render-gif-frames" if i + 2 < args.len() => {
                let mode = args[i + 1].clone();
                let dir = PathBuf::from(&args[i + 2]);
                gif_dir = Some((dir, mode));
                i += 2;
            }
            _ => {}
        }
        i += 1;
    }

    if datagen_mode {
        let specs = datagen::load_all_datagen_specs();
        let pkg = datagen::generate_package(&specs[0], dg_dirt, dg_link, Some(&dg_seed));
        let ev = datagen::evaluate_package(&pkg, true);
        println!("=== PRISM-DATAGEN HYPERION ({}) ===", pkg.source_id);
        println!("  seed={}  dirtiness={:.2}  link=L{}  fortran_anom={}", pkg.seed, pkg.dirtiness, pkg.link_explicitness, ev.fortran_anomalies_used);
        println!("  naive_f1={:.3}  linked_f1={:.3}  oracle_f1={:.3}  gap={:+.3}", ev.naive.f1, ev.linked.f1, ev.oracle_f1, ev.gap);
        if let Some(dir) = dg_export_dir {
            match datagen::export_package_bundle(&pkg, &dir) {
                Ok(files) => {
                    println!("  Exported {} files:", files.len());
                    for f in files { println!("    - {f}"); }
                }
                Err(e) => { eprintln!("Export error: {e}"); std::process::exit(1); }
            }
        }
        return;
    }

    let metrics = run_polyglot_benchmark_and_qa(&tag);

    if bench_mode || render_dir.is_some() || gif_dir.is_some() {
        println!("=== PRISM-HYPERION {} (Rust + AVX-512 ASM + Lisp + Fortran 2018) ===", metrics.version);
        println!("  SIMD Tier:      {} (AVX-512 speedup: {:.2}x vs scalar, max_err={:.2e})", metrics.simd_tier, metrics.asm_avx512_speedup, metrics.max_asm_ulp_err);
        println!("  Fortran 2018:   active={} (ver={}, max_abs_err={:.2e})", metrics.fortran_active, metrics.fortran_version, metrics.max_fortran_abs_err);
        println!("  Specs Loaded:   {} domains (JSON + PRISM-LISP unified UI=f(spec))", metrics.specs_loaded);
        println!("  Timings:");
        println!("    48-Frame Synth:       {:.3} ms (Python v1: 63.31 ms)", metrics.synth_48f_ms);
        println!("    524k x 64D Dist:      Scalar={:.2} ms | AVX2={:.2} ms | AVX-512F={:.2} ms", metrics.dist_1m_scalar_ms, metrics.dist_1m_avx2_ms, metrics.dist_1m_avx512_ms);
        println!("    Policy K=1024 (x4):   LispTree={:.2} ms | LispVM={:.2} ms | Rust={:.2} ms | Fortran={:.2} ms", metrics.policy_k256_lisp_tree_ms, metrics.policy_k256_lisp_vm_ms, metrics.policy_k256_rust_ms, metrics.policy_k256_fortran_ms);
        println!("    Split 40-Seed:        Rust={:.2} ms | ASM={:.2} ms | Fortran={:.2} ms (Python v1: 1,021.8 ms)", metrics.split_40s_rust_ms, metrics.split_40s_asm_ms, metrics.split_40s_fortran_ms);
        println!("    Nexus+FDR12+Gate60:   Rust={:.2} ms | Hyperion={:.2} ms (Python v1: 4,361.2 ms)", metrics.nexus_fdr12_rust_ms, metrics.nexus_fdr12_hyperion_ms);
        println!("    TOTAL HYPERION:       {:.2} ms vs Python {:.1} ms  ==>  {:.1}x SPEEDUP!", metrics.total_hyperion_ms, metrics.python_baseline_ms, metrics.overall_speedup_vs_python);
        println!("    prism-datagen 1k Swp: {:.2} ms vs Python {:.1} ms  ==>  {:.1}x SPEEDUP! ({:.0} pkgs/s | mean={:.4} | parity={}/{})",
            metrics.datagen.sweep_1000_ms, metrics.datagen.python_sweep_1000_ms, metrics.datagen.speedup_vs_python,
            metrics.datagen.throughput_pkgs_per_sec, metrics.datagen.sweep_1000_mean_linked_f1,
            metrics.datagen.parity_passed, metrics.datagen.parity_total);
        println!("  Parity Check:");
        println!("    Split Triangulation:  p_ch1={:.4} -> p_agree={:.4} | corr={:.4}", metrics.split_p_ch1, metrics.split_p_agree, metrics.split_corr);
        println!("    Nexus Dual-Control:   cross_old={:.2} -> cross_new={:.2} | rewire={:.2} | oracle={:.4} | time={:.4}", metrics.fdr_cross_old, metrics.fdr_cross_new, metrics.fdr_rewire_new, metrics.oracle_auc, metrics.time_auc);
        println!("=== 5-CRITIC AUTOMATED RED-TEAM AUDIT ({}) ===", metrics.version);
        println!("  Critic 1 (Numerical & Honesty):  {:.2}/10  (honesty={}/{})", metrics.c1_numerical_honesty, metrics.honesty_passed, metrics.honesty_total);
        println!("  Critic 2 (ABI & Lisp Sandbox):   {:.2}/10  (abi_fuzz={}/{}, lisp_adv={}/{})", metrics.c2_abi_sandbox_security, metrics.abi_fuzz_passed, metrics.abi_fuzz_total, metrics.lisp_adv_blocked, metrics.lisp_adv_total);
        println!("  Critic 3 (Multi-Plat UI=f(spec)):{:.2}/10  (specs={}, fortran={})", metrics.c3_architecture_spec_ui, metrics.specs_loaded, metrics.fortran_active);
        println!("  Critic 4 (Perf & Determinism):   {:.2}/10  (bit_exact={} [{}], speedup={:.1}x)", metrics.c4_perf_determinism_scale, metrics.bit_exact_ok, metrics.bit_exact_hash, metrics.overall_speedup_vs_python);
        println!("  4-Critic Mean:                   {:.2}/10", metrics.mean_4critic);
        if !metrics.defects_found.is_empty() {
            println!("  DEFECTS CAUGHT:");
            for d in &metrics.defects_found {
                println!("    - {d}");
            }
        }

        if let Some(p) = out_json {
            let txt = serde_json::to_string_pretty(&metrics).expect("json");
            std::fs::write(&p, txt).expect("write eval json");
            println!("Saved metrics -> {}", p.display());
        }

        if let Some(dir) = render_dir {
            let mut app = PrismHyperionApp::new(metrics.clone());
            match headless_render::render_desktop_screenshots_cpu(&mut app, &dir) {
                Ok(paths) => {
                    println!("Rendered {} live native egui desktop screenshots (0% GPU):", paths.len());
                    for p in paths {
                        println!("  - {p}");
                    }
                }
                Err(e) => {
                    eprintln!("Render error: {e}");
                    std::process::exit(1);
                }
            }
        }
        if let Some((dir, mode)) = gif_dir {
            let mut app = PrismHyperionApp::new(metrics);
            match headless_render::render_showcase_gif_frames_cpu(&mut app, &dir, &mode) {
                Ok(paths) => {
                    println!("Rendered {} showcase GIF frames (mode={}, 0% GPU) -> {}", paths.len(), mode, dir.display());
                }
                Err(e) => {
                    eprintln!("GIF render error: {e}");
                    std::process::exit(1);
                }
            }
        }
        return;
    }

    // Native Interactive Multi-Platform Desktop Window (`eframe`/`egui`)
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 880.0])
            .with_title("PRISM-HYPERION v2.5 — Polyglot Semantic Cockpit & Datagen Lab"),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "PRISM-HYPERION v2.5",
        options,
        Box::new(move |cc| {
            configure_fonts_and_style(&cc.egui_ctx);
            let mut app = PrismHyperionApp::new(metrics);
            app.active_tab = start_tab;
            Ok(Box::new(app))
        }),
    );
}
