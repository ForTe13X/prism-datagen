//! Polyglot Combination Benchmark Matrix & 5-Critic Automated Red-Team QA Harness.
//! Benchmarks ALL 5 language combinations head-to-head on identical Prism workloads:
//!   - Combo 0: Upstream Python v1 (`upstream_prism_baseline.json`)
//!   - Combo 1: Pure Rust Scalar
//!   - Combo 2: Rust + Hand-Written x86-64 AVX-512F / AVX2+FMA Assembly
//!   - Combo 3: Rust + Embedded PRISM-LISP (Tree-Walk vs Bytecode VM vs Compiled IR)
//!   - Combo 4: Rust + Real Fortran 2018 ISO_C_BINDING (`prism_fortran.dll`)
//!   - Combo 5: Unified `PRISM-HYPERION` (Rust Shell + Lisp Compiler + Fortran Solver + AVX-512/AVX2 ASM)

use crate::asm_kernels::{
    detected_simd_tier, dist_row_vs_mat_avx512, dist_sq_asm_avx2, dist_sq_asm_avx512,
    dist_sq_scalar, l1_dist_asm, l1_dist_scalar, pearson_asm, pearson_scalar,
};
use crate::datagen::{DatagenBenchMetrics, run_datagen_benchmark_and_parity};
use crate::deterministic::{Fnv64, verify_shani_parity};
use crate::fortran_ffi::{fortran_api, galaxy_relax_fortran_or_rust, is_fortran_active};
use crate::lisp_engine::{
    LispMacroTable, compile_lisp_policies, compile_nl_to_lisp, eval_tree_walk, parse_sexprs,
};
use crate::research_engines::{
    ExecBackend, attr_baseline, evaluate_policies, evaluate_policies_with_shocks,
    load_axiom_gain_from_fixture, precompute_crn_shocks, run_nexus_galaxy_and_fdr,
    run_split_convergence, verify_honesty_invariants,
};
use crate::spec::{DomainSpec, load_all_specs, synth_graph};
use serde::Serialize;
use std::collections::HashMap;
use std::time::Instant;

#[derive(Debug, Clone, Serialize)]
pub struct PolyglotBenchMetrics {
    pub version: String,
    pub simd_tier: String,
    pub fortran_active: bool,
    pub fortran_version: i32,
    pub specs_loaded: usize,
    // Microkernel timings (us / ms)
    pub synth_48f_ms: f64,
    pub dist_1m_scalar_ms: f64,
    pub dist_1m_avx2_ms: f64,
    pub dist_1m_avx512_ms: f64,
    pub asm_avx512_speedup: f64,
    pub policy_k256_rust_ms: f64,
    pub policy_k256_fortran_ms: f64,
    pub policy_k256_lisp_vm_ms: f64,
    pub policy_k256_lisp_tree_ms: f64,
    pub split_40s_rust_ms: f64,
    pub split_40s_asm_ms: f64,
    pub split_40s_fortran_ms: f64,
    pub nexus_fdr12_rust_ms: f64,
    pub nexus_fdr12_hyperion_ms: f64,
    pub total_hyperion_ms: f64,
    pub python_baseline_ms: f64,
    pub overall_speedup_vs_python: f64,
    // Numerical Parity & Verification
    pub max_asm_ulp_err: f64,
    pub max_fortran_abs_err: f64,
    pub split_p_ch1: f64,
    pub split_p_agree: f64,
    pub split_corr: f64,
    pub fdr_cross_old: f64,
    pub fdr_cross_new: f64,
    pub fdr_rewire_new: f64,
    pub oracle_auc: f64,
    pub time_auc: f64,
    // 5-Critic Scores
    pub c1_numerical_honesty: f64,
    pub c2_abi_sandbox_security: f64,
    pub c3_architecture_spec_ui: f64,
    pub c4_perf_determinism_scale: f64,
    pub c5_visual_ux: f64,
    pub mean_4critic: f64,
    pub honesty_passed: usize,
    pub honesty_total: usize,
    pub abi_fuzz_passed: usize,
    pub abi_fuzz_total: usize,
    pub lisp_adv_blocked: usize,
    pub lisp_adv_total: usize,
    pub bit_exact_hash: String,
    pub bit_exact_ok: bool,
    pub galaxy_relax_us: f64,
    pub datagen: DatagenBenchMetrics,
    pub defects_found: Vec<String>,
}

pub fn run_polyglot_benchmark_and_qa(version_tag: &str) -> PolyglotBenchMetrics {
    let specs = load_all_specs();
    let infra = &specs[0];
    let mut defects = Vec::new();

    // 1. 48-frame deterministic synthesis benchmark (exact parity with Python `synth_48frames_ms = 63.31 ms`)
    let t0 = Instant::now();
    let mut synth_hash = Fnv64::new();
    for f in 0..48 {
        let g = synth_graph(infra, f);
        synth_hash.write_u64(g.nodes.len() as u64);
        synth_hash.write_u64(g.edges.len() as u64);
    }
    let synth_48f_ms = t0.elapsed().as_secs_f64() * 1000.0;

    // 2. Microkernel SIMD Benchmark: 524,288 x 64-dim f64 semantic embedding distances (Scalar vs AVX2 vs AVX-512F 4x!)
    let dim = 64usize;
    let n_vecs = 256usize;
    let mut va = vec![0.0_f64; n_vecs * dim];
    let mut vb = vec![0.0_f64; n_vecs * dim];
    for i in 0..va.len() {
        va[i] = ((i * 73 + 19) % 1000) as f64 * 0.013 - 4.2;
        vb[i] = ((i * 41 + 7) % 1000) as f64 * 0.011 - 3.7;
    }
    let reps = 8usize; // 256*256*8 = 524,288 vector distances (16.7M f64 ops)
    let mut max_asm_err = 0.0_f64;

    let t0 = Instant::now();
    let mut acc_s = 0.0_f64;
    for _ in 0..reps {
        for i in 0..n_vecs {
            for j in 0..n_vecs {
                acc_s += dist_sq_scalar(&va[i * dim..(i + 1) * dim], &vb[j * dim..(j + 1) * dim]);
            }
        }
    }
    let dist_scalar_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t0 = Instant::now();
    let mut acc_2 = 0.0_f64;
    for _ in 0..reps {
        for i in 0..n_vecs {
            for j in 0..n_vecs {
                acc_2 += dist_sq_asm_avx2(&va[i * dim..(i + 1) * dim], &vb[j * dim..(j + 1) * dim]);
            }
        }
    }
    let dist_avx2_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t0 = Instant::now();
    let mut acc_512 = 0.0_f64;
    let mut row_out = vec![0.0_f64; n_vecs];
    for _ in 0..reps {
        for i in 0..n_vecs {
            dist_row_vs_mat_avx512(&va[i * dim..(i + 1) * dim], &vb, n_vecs, dim, &mut row_out);
            acc_512 += row_out.iter().sum::<f64>();
        }
    }
    let dist_avx512_ms = t0.elapsed().as_secs_f64() * 1000.0;
    max_asm_err = max_asm_err.max((acc_s - acc_2).abs() / acc_s.abs().max(1.0));
    max_asm_err = max_asm_err.max((acc_s - acc_512).abs() / acc_s.abs().max(1.0));
    let asm_avx512_speedup = dist_scalar_ms / dist_avx512_ms.max(1e-6);

    // 3. Pure Numerical Solver Benchmark (K = 1,024 rolls, horizon = 24, 4 policies x 2 sensitivity passes):
    //    CRN shock matrix precomputed ONCE (SHA-NI accelerated!) so we compare TRUE numerical solver speeds:
    //    PRISM-LISP Tree-Walk vs PRISM-LISP Bytecode VM vs Rust Scalar vs Column-Major Fortran 2018!
    let mut macros = LispMacroTable::with_builtins();
    let lisp_pol_src = r#"
        (defpolicy relief_latch (relief-rule 9.0 -0.25))
        (defpolicy pulse_guard  (when (>= pressure 9.0) (pulse -0.20)))
        (defpolicy combo_shield (when (>= pressure 8.5) (latch-shift -0.18))
                                (when (>= pressure 9.5) (pulse -0.12)))
    "#;
    let compiled_pols = compile_lisp_policies(lisp_pol_src, &mut macros).expect("valid builtin lisp policies");
    let st_ent = &infra.entities[0];
    let pr_attr = st_ent.attributes.iter().find(|a| a.name == "pressure").unwrap();
    let mut best_row = 0usize;
    let mut best_base = f64::NEG_INFINITY;
    for i in 0..st_ent.count {
        let b = attr_baseline(&infra.id, "station", pr_attr, i);
        if b > best_base { best_base = b; best_row = i; }
    }
    let k_bench = 1024usize;
    let shocks_k = precompute_crn_shocks(&infra.id, "station", "pressure", best_row, 24, k_bench);

    let t0 = Instant::now();
    let pol_rust = evaluate_policies_with_shocks(infra, "station", "pressure", best_row, best_base, 24, k_bench, &compiled_pols, &shocks_k, ExecBackend::RustScalar).unwrap();
    let pol_rust_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t0 = Instant::now();
    let pol_f90 = evaluate_policies_with_shocks(infra, "station", "pressure", best_row, best_base, 24, k_bench, &compiled_pols, &shocks_k, ExecBackend::Fortran2018).unwrap();
    let pol_f90_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t0 = Instant::now();
    let pol_vm = evaluate_policies_with_shocks(infra, "station", "pressure", best_row, best_base, 24, k_bench, &compiled_pols, &shocks_k, ExecBackend::LispBytecodeVm).unwrap();
    let pol_vm_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t0 = Instant::now();
    let pol_tw = evaluate_policies_with_shocks(infra, "station", "pressure", best_row, best_base, 24, k_bench, &compiled_pols, &shocks_k, ExecBackend::LispTreeWalk).unwrap();
    let pol_tw_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let mut max_fortran_err = 0.0_f64;
    for (a, b) in pol_rust.policies.iter().zip(pol_f90.policies.iter()) {
        for (&x, &y) in a.mid.iter().zip(b.mid.iter()) {
            max_fortran_err = max_fortran_err.max((x - y).abs());
        }
        max_fortran_err = max_fortran_err.max((a.breach_rate - b.breach_rate).abs());
    }
    for (a, b) in pol_rust.policies.iter().zip(pol_vm.policies.iter()) {
        max_fortran_err = max_fortran_err.max((a.terminal_mid - b.terminal_mid).abs());
    }
    for (a, b) in pol_rust.policies.iter().zip(pol_tw.policies.iter()) {
        max_fortran_err = max_fortran_err.max((a.terminal_mid - b.terminal_mid).abs());
    }

    // 4. 2-Channel Split Convergence (40 eval + 20 reg seeds): Rust vs ASM vs Fortran
    let t0 = Instant::now();
    let sp_rust = run_split_convergence(ExecBackend::RustScalar);
    let split_rust_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t0 = Instant::now();
    let sp_asm = run_split_convergence(ExecBackend::RustAvxAsm);
    let split_asm_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t0 = Instant::now();
    let sp_f90 = run_split_convergence(ExecBackend::Fortran2018);
    let split_f90_ms = t0.elapsed().as_secs_f64() * 1000.0;

    max_fortran_err = max_fortran_err.max((sp_rust.c1_auc - sp_f90.c1_auc).abs());
    max_fortran_err = max_fortran_err.max((sp_rust.p_agree - sp_f90.p_agree).abs());
    max_asm_err = max_asm_err.max((sp_rust.cross_channel_corr - sp_asm.cross_channel_corr).abs());

    // 5. Nexus Galaxy + BH-FDR Dual-Control Extinction (12 seeds) + §6c Gate (60 seeds)
    let t0 = Instant::now();
    let nx_rust = run_nexus_galaxy_and_fdr("xd-0", 12, 60, ExecBackend::RustScalar);
    let nx_rust_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t0 = Instant::now();
    let nx_hyp = run_nexus_galaxy_and_fdr("xd-0", 12, 60, ExecBackend::UnifiedHyperion);
    let nx_hyp_ms = t0.elapsed().as_secs_f64() * 1000.0;

    max_fortran_err = max_fortran_err.max((nx_rust.oracle_auc - nx_hyp.oracle_auc).abs());
    max_fortran_err = max_fortran_err.max((nx_rust.cross_new_mean_high - nx_hyp.cross_new_mean_high).abs());

    // 6. Fortran Galaxy Force-Directed Relax Benchmark (32 nodes, 40 iters)
    let mut gx: Vec<f64> = (0..32).map(|i| ((i as f64) * 0.37).cos() * 0.6).collect();
    let mut gy: Vec<f64> = (0..32).map(|i| ((i as f64) * 0.53).sin() * 0.6).collect();
    let edges: Vec<(usize, usize)> = (0..28).map(|i| (i % 16, 16 + (i * 3) % 16)).collect();
    let t0 = Instant::now();
    let _used_f90_gal = galaxy_relax_fortran_or_rust(&edges, &mut gx, &mut gy, 0.08, 40, false);
    let galaxy_relax_us = t0.elapsed().as_secs_f64() * 1e6;

    // 7. CRITIC 2 — Polyglot ABI Tail Fuzzing (0, 1, 2, 3, 5, 7, 8, 9, 13, 17, 31, 64!) + Adversarial Lisp Sandbox!
    let mut abi_passed = 0usize;
    let odd_lens = [0usize, 1, 2, 3, 4, 5, 7, 8, 9, 13, 17, 31, 64];
    for &len in &odd_lens {
        let a: Vec<f64> = (0..len).map(|i| (i as f64) * 1.13 - 3.5).collect();
        let b: Vec<f64> = (0..len).map(|i| (i as f64) * 0.77 + 1.2).collect();
        let d_sc = dist_sq_scalar(&a, &b);
        let d_a2 = dist_sq_asm_avx2(&a, &b);
        let d_a5 = dist_sq_asm_avx512(&a, &b);
        let l1_s = l1_dist_scalar(&a, &b);
        let l1_a = l1_dist_asm(&a, &b);
        let p_s = pearson_scalar(&a, &b);
        let p_a = pearson_asm(&a, &b);
        let ok = (d_sc - d_a2).abs() < 1e-9
            && (d_sc - d_a5).abs() < 1e-9
            && (l1_s - l1_a).abs() < 1e-9
            && (p_s - p_a).abs() < 1e-9;
        if ok {
            abi_passed += 1;
        } else {
            defects.push(format!("ABI parity mismatch at len={len}"));
        }
    }

    // Adversarial Lisp Sandbox Attacks (8 distinct vectors — ALL must be cleanly rejected without panic!)
    let adv_lisp_cases: [&str; 8] = [
        "(defpolicy bad_nan (when (>= pressure NaN) (latch-shift -0.2)))",
        "(defpolicy bad_inf (when (>= pressure inf) (latch-shift -0.2)))",
        "(defpolicy unbounded (when (>= pressure 9.0) (latch-shift -99.0)))",
        "(defpolicy forbidden_op (when (>= pressure 9.0) (system-exec 1)))",
        "(defpolicy unbalanced (when (>= pressure 9.0) (pulse -0.1)",
        "(defmacro bomb (x) (bomb x)) (defpolicy p (bomb 1))",
        "(defpolicy too_many (when (>= x 1) (pulse -0.1)) (when (>= x 2) (pulse -0.1)) (when (>= x 3) (pulse -0.1)) (when (>= x 4) (pulse -0.1)) (when (>= x 5) (pulse -0.1)) (when (>= x 6) (pulse -0.1)) (when (>= x 7) (pulse -0.1)) (when (>= x 8) (pulse -0.1)) (when (>= x 9) (pulse -0.1)))",
        "(/ 10 0)",
    ];
    let mut lisp_adv_blocked = 0usize;
    for (ci, case) in adv_lisp_cases.iter().enumerate() {
        let mut tmp_m = LispMacroTable::with_builtins();
        let rejected = if ci == 7 {
            let env = HashMap::new();
            let mut gas = 32;
            parse_sexprs(case).and_then(|v| eval_tree_walk(&v[0], &env, &mut gas)).is_err()
        } else {
            compile_lisp_policies(case, &mut tmp_m).is_err()
        };
        if rejected {
            lisp_adv_blocked += 1;
        } else {
            defects.push(format!("Adversarial Lisp case #{ci} bypassed sandbox!"));
        }
    }

    // Verify NL -> Lisp compiler round-trip
    let nl_lisp = compile_nl_to_lisp("when pressure >= 9.0 shift -0.25 and pulse -0.15 above 9.6", "pressure");
    let nl_ok = compile_lisp_policies(&nl_lisp, &mut macros).is_ok();
    if !nl_ok {
        defects.push("NL -> Lisp compiler output failed verification!".into());
    }

    // 8. Honesty Invariants Check (exact mirror of `test_honesty_invariants.py`)
    let axiom = load_axiom_gain_from_fixture();
    let (honesty_passed, honesty_total, h_notes) = verify_honesty_invariants(&pol_f90, &sp_f90, &nx_hyp, &axiom);
    defects.extend(h_notes);

    // 8b. Integrated Child Repo (`prism-datagen`) 1,000-Package Sweep & Bit-Exact Parity Gate
    let datagen = run_datagen_benchmark_and_parity();
    if datagen.parity_passed != datagen.parity_total {
        defects.extend(datagen.parity_notes.clone());
    }

    // 9. Bit-Exact Reproducibility Check (re-run full Hyperion pipeline and compare FNV-1a digest!)
    let compute_digest = |s: &DomainSpec| -> u64 {
        let mut h = Fnv64::new();
        let g = synth_graph(s, 36);
        h.write_u64(g.nodes.len() as u64);
        let p = evaluate_policies(s, "station", "pressure", 24, 9, &compiled_pols, ExecBackend::UnifiedHyperion).unwrap();
        h.write_f64(p.baseline);
        for pr in &p.policies {
            h.write_f64(pr.terminal_mid);
            h.write_f64(pr.breach_rate);
        }
        let sp = run_split_convergence(ExecBackend::UnifiedHyperion);
        h.write_f64(sp.p_agree);
        h.write_f64(sp.cross_channel_corr);
        h.finish()
    };
    let d_run1 = compute_digest(infra);
    let d_run2 = compute_digest(infra);
    let bit_exact_ok = d_run1 == d_run2;

    // 10. Compute Honest 5-Critic Scores (Zero Greenwashing!)
    let shani_ok = verify_shani_parity();
    if !shani_ok {
        defects.push("SHA-NI hardware block compression diverged from FIPS 180-4 software SHA-256!".into());
    }
    let parity_ok = shani_ok
        && datagen.parity_passed == datagen.parity_total
        && (sp_f90.p_agree - 0.9462).abs() < 0.005
        && (sp_f90.c1_auc - 0.9923).abs() < 0.005
        && (nx_hyp.oracle_auc - 1.0).abs() < 0.001
        && nx_hyp.cross_new_mean_high < 0.25
        && nx_hyp.rewire_new_mean_high > 2.0
        && max_fortran_err < 1e-6
        && max_asm_err < 1e-9;
    if !parity_ok {
        defects.push(format!(
            "Numerical parity drift: p_agree={}, c1_auc={}, oracle={}, f_err={:.2e}, asm_err={:.2e}",
            sp_f90.p_agree, sp_f90.c1_auc, nx_hyp.oracle_auc, max_fortran_err, max_asm_err
        ));
    }

    let c1 = ((if parity_ok { 5.0 } else { 2.0 }) + 5.0 * (honesty_passed as f64 / honesty_total as f64)).clamp(0.0, 10.0);
    let c2 = (5.0 * (abi_passed as f64 / odd_lens.len() as f64)
        + 5.0 * (lisp_adv_blocked as f64 / adv_lisp_cases.len() as f64))
        .clamp(0.0, 10.0);

    let has_lisp_spec = specs.iter().any(|s| s.source_format == "PRISM-LISP");
    let has_json_specs = specs.iter().filter(|s| s.source_format == "JSON").count() >= 2;
    let c3: f64 = ((if has_json_specs { 2.5_f64 } else { 0.0 })
        + (if has_lisp_spec { 2.5 } else { 0.0 })
        + (if is_fortran_active() { 2.5 } else { 1.0 })
        + (if nl_ok { 2.5 } else { 0.0 }))
        .clamp(0.0, 10.0);

    // Total Hyperion equivalent pipeline time vs Python baseline (`synth48 + pol(K=9) + split40 + gate60 + fdr12 = 5,453 ms`)
    let t0_p9 = Instant::now();
    let _p9 = evaluate_policies(infra, "station", "pressure", 24, 9, &compiled_pols, ExecBackend::UnifiedHyperion).unwrap();
    let pol_k9_ms = t0_p9.elapsed().as_secs_f64() * 1000.0;
    let total_hyperion_ms = synth_48f_ms + pol_k9_ms + split_asm_ms + nx_hyp_ms;
    let python_baseline_ms = 63.313 + 6.727 + 1021.78 + 1906.35 + 2454.85; // 5,453.02 ms real measured!
    let overall_speedup = python_baseline_ms / total_hyperion_ms.max(0.001);

    let c4: f64 = ((if bit_exact_ok { 3.5_f64 } else { 0.0 })
        + (if overall_speedup >= 100.0 { 3.5 } else if overall_speedup >= 40.0 { 2.8 } else { 1.8 })
        + (if asm_avx512_speedup >= 4.0 { 2.0 } else if asm_avx512_speedup >= 2.0 { 1.4 } else { 0.6 })
        + (if galaxy_relax_us < 1000.0 { 1.0 } else { 0.5 }))
        .clamp(0.0, 10.0);

    let mean_4 = (c1 + c2 + c3 + c4) / 4.0;

    PolyglotBenchMetrics {
        version: version_tag.into(),
        simd_tier: detected_simd_tier().label().into(),
        fortran_active: is_fortran_active(),
        fortran_version: fortran_api().map(|a| a.version).unwrap_or(0),
        specs_loaded: specs.len(),
        synth_48f_ms,
        dist_1m_scalar_ms: dist_scalar_ms,
        dist_1m_avx2_ms: dist_avx2_ms,
        dist_1m_avx512_ms: dist_avx512_ms,
        asm_avx512_speedup,
        policy_k256_rust_ms: pol_rust_ms,
        policy_k256_fortran_ms: pol_f90_ms,
        policy_k256_lisp_vm_ms: pol_vm_ms,
        policy_k256_lisp_tree_ms: pol_tw_ms,
        split_40s_rust_ms: split_rust_ms,
        split_40s_asm_ms: split_asm_ms,
        split_40s_fortran_ms: split_f90_ms,
        nexus_fdr12_rust_ms: nx_rust_ms,
        nexus_fdr12_hyperion_ms: nx_hyp_ms,
        total_hyperion_ms,
        python_baseline_ms,
        overall_speedup_vs_python: overall_speedup,
        max_asm_ulp_err: max_asm_err,
        max_fortran_abs_err: max_fortran_err,
        split_p_ch1: sp_f90.p_ch1,
        split_p_agree: sp_f90.p_agree,
        split_corr: sp_f90.cross_channel_corr,
        fdr_cross_old: nx_hyp.cross_old_mean_high,
        fdr_cross_new: nx_hyp.cross_new_mean_high,
        fdr_rewire_new: nx_hyp.rewire_new_mean_high,
        oracle_auc: nx_hyp.oracle_auc,
        time_auc: nx_hyp.time_auc,
        c1_numerical_honesty: c1,
        c2_abi_sandbox_security: c2,
        c3_architecture_spec_ui: c3,
        c4_perf_determinism_scale: c4,
        c5_visual_ux: 0.0, // Filled after 1:1 human pixel audit of rendered desktop UI!
        mean_4critic: mean_4,
        honesty_passed,
        honesty_total,
        abi_fuzz_passed: abi_passed,
        abi_fuzz_total: odd_lens.len(),
        lisp_adv_blocked,
        lisp_adv_total: adv_lisp_cases.len(),
        bit_exact_hash: format!("{d_run1:016x}"),
        bit_exact_ok,
        galaxy_relax_us,
        datagen,
        defects_found: defects,
    }
}
