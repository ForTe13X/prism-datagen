//! Zero-dependency dynamic C-ABI loader for the real Fortran 2018 scientific library
//! (`prism_fortran.dll` on Windows, `libprism_fortran.so`/`.dylib` on Unix), compiled by GCC 16.2 `gfortran`.
//! Includes a bit-equivalent pure-Rust fallback if the shared library is absent on a host machine.

use std::ffi::{CString, c_char, c_int, c_void};
use std::path::PathBuf;
use std::sync::OnceLock;

type FnVersion = unsafe extern "C" fn() -> c_int;
type FnSimPolicy = unsafe extern "C" fn(
    c_int, c_int, c_int, f64, f64, f64, f64, f64, f64, c_int, f64,
    *const c_int, *const f64, *const c_int, *const f64, *const f64,
    *mut f64, *mut f64, *mut f64, *mut c_int, *mut f64, *mut f64, *mut f64,
);
type FnBhFdrFisher = unsafe extern "C" fn(
    c_int, c_int, f64,
    *const f64, *const f64, *const f64,
    *const f64, *const f64, *const f64,
    *mut f64, *mut c_int,
);
type FnRocAuc = unsafe extern "C" fn(c_int, *const f64, *const c_int) -> f64;
type FnZscoreRankMb = unsafe extern "C" fn(
    c_int, c_int, c_int, c_int,
    *const f64, *const f64, *mut f64, *mut c_int, *mut c_int,
);
type FnGalaxyRelax = unsafe extern "C" fn(
    c_int, c_int, *const c_int, *const c_int, *mut f64, *mut f64, f64, c_int,
);
type FnDatagenAnomalies = unsafe extern "C" fn(
    c_int, c_int, *const f64, *mut c_int, *mut f64,
);

pub struct FortranApi {
    pub version: i32,
    pub path: String,
    sim_policy: FnSimPolicy,
    bh_fdr_fisher: FnBhFdrFisher,
    roc_auc: FnRocAuc,
    zscore_rank_mb: FnZscoreRankMb,
    galaxy_relax: FnGalaxyRelax,
    datagen_anomalies: Option<FnDatagenAnomalies>,
}

unsafe impl Send for FortranApi {}
unsafe impl Sync for FortranApi {}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(lp_lib_file_name: *const c_char) -> *mut c_void;
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const c_char) -> *mut c_void;
}

#[cfg(unix)]
unsafe extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

fn load_symbol(handle: *mut c_void, name: &str) -> Option<*mut c_void> {
    let cname = CString::new(name).ok()?;
    let ptr = unsafe {
        #[cfg(windows)]
        {
            GetProcAddress(handle, cname.as_ptr())
        }
        #[cfg(unix)]
        {
            dlsym(handle, cname.as_ptr())
        }
    };
    if ptr.is_null() { None } else { Some(ptr) }
}

fn candidate_lib_paths() -> Vec<PathBuf> {
    let lib_name = if cfg!(windows) {
        "prism_fortran.dll"
    } else if cfg!(target_os = "macos") {
        "libprism_fortran.dylib"
    } else {
        "libprism_fortran.so"
    };
    let mut out = Vec::new();
    if let Ok(p) = std::env::var("PRISM_FORTRAN_LIB") {
        out.push(PathBuf::from(p));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            out.push(dir.join(lib_name));
            if let Some(p2) = dir.parent().and_then(|d| d.parent()) {
                out.push(p2.join(lib_name));
            }
        }
    }
    out.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(lib_name));
    out.push(PathBuf::from(lib_name));
    out
}

fn try_load_fortran() -> Option<FortranApi> {
    for path in candidate_lib_paths() {
        if !path.exists() {
            continue;
        }
        let s = path.to_string_lossy().to_string();
        let Ok(cpath) = CString::new(s.as_str()) else {
            continue;
        };
        let handle = unsafe {
            #[cfg(windows)]
            {
                LoadLibraryA(cpath.as_ptr())
            }
            #[cfg(unix)]
            {
                dlopen(cpath.as_ptr(), 2) // RTLD_NOW
            }
        };
        if handle.is_null() {
            continue;
        }
        unsafe {
            let f_ver: FnVersion = std::mem::transmute(load_symbol(handle, "prism_f90_version")?);
            let sim_policy: FnSimPolicy =
                std::mem::transmute(load_symbol(handle, "prism_f90_simulate_policy")?);
            let bh_fdr_fisher: FnBhFdrFisher =
                std::mem::transmute(load_symbol(handle, "prism_f90_bh_fdr_fisher")?);
            let roc_auc: FnRocAuc =
                std::mem::transmute(load_symbol(handle, "prism_f90_roc_auc")?);
            let zscore_rank_mb: FnZscoreRankMb =
                std::mem::transmute(load_symbol(handle, "prism_f90_zscore_rank_mb")?);
            let galaxy_relax: FnGalaxyRelax =
                std::mem::transmute(load_symbol(handle, "prism_f90_galaxy_relax")?);
            let datagen_anomalies: Option<FnDatagenAnomalies> = load_symbol(handle, "prism_f90_datagen_anomalies")
                .map(|p| std::mem::transmute(p));
            let version = f_ver();
            return Some(FortranApi {
                version,
                path: s,
                sim_policy,
                bh_fdr_fisher,
                roc_auc,
                zscore_rank_mb,
                galaxy_relax,
                datagen_anomalies,
            });
        }
    }
    None
}

static FORTRAN: OnceLock<Option<FortranApi>> = OnceLock::new();

pub fn fortran_api() -> Option<&'static FortranApi> {
    FORTRAN.get_or_init(try_load_fortran).as_ref()
}

pub fn is_fortran_active() -> bool {
    fortran_api().is_some()
}

pub struct PolicySimOutput {
    pub lo: Vec<f64>,
    pub mid: Vec<f64>,
    pub hi: Vec<f64>,
    pub breach_frame: Option<usize>,
    pub breach_rate: f64,
    pub terminal_mid: f64,
    pub worst_terminal: f64,
    pub used_fortran: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn simulate_policy_fortran_or_rust(
    n_rolls: usize,
    horizon: usize,
    baseline: f64,
    rate: f64,
    trend: f64,
    vol: f64,
    lo_bound: f64,
    hi_bound: f64,
    limit: Option<f64>,
    rule_ops: &[i32],
    rule_vals: &[f64],
    rule_acts: &[i32],
    rule_bys: &[f64],
    shocks: &[f64],
    force_rust: bool,
) -> PolicySimOutput {
    let n_rules = rule_ops.len();
    if !force_rust {
        if let Some(api) = fortran_api() {
            let mut out_lo = vec![0.0_f64; horizon + 1];
            let mut out_mid = vec![0.0_f64; horizon + 1];
            let mut out_hi = vec![0.0_f64; horizon + 1];
            let mut breach_f: c_int = -1;
            let mut breach_r: f64 = 0.0;
            let mut term_mid: f64 = 0.0;
            let mut worst_t: f64 = 0.0;
            let dummy_i = [0i32; 1];
            let dummy_f = [0.0f64; 1];
            unsafe {
                (api.sim_policy)(
                    n_rolls as c_int,
                    horizon as c_int,
                    n_rules as c_int,
                    baseline,
                    rate,
                    trend,
                    vol,
                    lo_bound,
                    hi_bound,
                    if limit.is_some() { 1 } else { 0 },
                    limit.unwrap_or(0.0),
                    if n_rules > 0 { rule_ops.as_ptr() } else { dummy_i.as_ptr() },
                    if n_rules > 0 { rule_vals.as_ptr() } else { dummy_f.as_ptr() },
                    if n_rules > 0 { rule_acts.as_ptr() } else { dummy_i.as_ptr() },
                    if n_rules > 0 { rule_bys.as_ptr() } else { dummy_f.as_ptr() },
                    shocks.as_ptr(),
                    out_lo.as_mut_ptr(),
                    out_mid.as_mut_ptr(),
                    out_hi.as_mut_ptr(),
                    &mut breach_f,
                    &mut breach_r,
                    &mut term_mid,
                    &mut worst_t,
                );
            }
            return PolicySimOutput {
                lo: out_lo,
                mid: out_mid,
                hi: out_hi,
                breach_frame: if breach_f >= 0 { Some(breach_f as usize) } else { None },
                breach_rate: breach_r,
                terminal_mid: term_mid,
                worst_terminal: worst_t,
                used_fortran: true,
            };
        }
    }

    // Pure-Rust bit-equivalent fallback
    let span = if (hi_bound - lo_bound).abs() < 1e-15 { 1.0 } else { hi_bound - lo_bound };
    let mut traj = vec![vec![0.0_f64; horizon + 1]; n_rolls];
    let mut breached_rolls = 0usize;
    let mut terms = Vec::with_capacity(n_rolls);

    for k in 0..n_rolls {
        let mut x = baseline;
        let r0 = (x * 1000.0).round() / 1000.0;
        traj[k][0] = r0;
        let mut fired = vec![0usize; n_rules];
        let mut rb = limit.is_some_and(|l| r0 >= l);
        for f in 1..=horizon {
            for r in 0..n_rules {
                if fired[r] == 0 {
                    let cond = match rule_ops[r] {
                        0 => x >= rule_vals[r],
                        1 => x <= rule_vals[r],
                        2 => x > rule_vals[r],
                        3 => x < rule_vals[r],
                        _ => false,
                    };
                    if cond {
                        fired[r] = f;
                    }
                }
            }
            let mut offset = 0.0;
            for r in 0..n_rules {
                if rule_acts[r] == 0 && fired[r] > 0 {
                    offset += rule_bys[r] * span;
                }
            }
            let target = baseline + offset;
            x = x + rate * (target - x) + trend + vol * shocks[(f - 1) * n_rolls + k];
            for r in 0..n_rules {
                if rule_acts[r] == 1 && fired[r] == f {
                    x += rule_bys[r] * span;
                }
            }
            x = x.clamp(lo_bound, hi_bound);
            let xr = (x * 1000.0).round() / 1000.0;
            traj[k][f] = xr;
            if limit.is_some_and(|l| xr >= l) {
                rb = true;
            }
        }
        if rb {
            breached_rolls += 1;
        }
        terms.push(traj[k][horizon]);
    }

    let mut out_lo = Vec::with_capacity(horizon + 1);
    let mut out_mid = Vec::with_capacity(horizon + 1);
    let mut out_hi = Vec::with_capacity(horizon + 1);
    let mut breach_frame = None;
    let mut col = vec![0.0_f64; n_rolls];

    for f in 0..=horizon {
        for k in 0..n_rolls {
            col[k] = traj[k][f];
        }
        col.sort_by(|a, b| a.total_cmp(b));
        let mid = if n_rolls % 2 == 1 {
            col[n_rolls / 2]
        } else {
            0.5 * (col[n_rolls / 2 - 1] + col[n_rolls / 2])
        };
        let mid_r = (mid * 1000.0).round() / 1000.0;
        out_lo.push(col[0]);
        out_mid.push(mid_r);
        out_hi.push(col[n_rolls - 1]);
        if breach_frame.is_none() && limit.is_some_and(|l| mid_r >= l) {
            breach_frame = Some(f);
        }
    }

    terms.sort_by(|a, b| a.total_cmp(b));
    let tmid = if n_rolls % 2 == 1 {
        terms[n_rolls / 2]
    } else {
        0.5 * (terms[n_rolls / 2 - 1] + terms[n_rolls / 2])
    };
    PolicySimOutput {
        lo: out_lo,
        mid: out_mid,
        hi: out_hi,
        breach_frame,
        breach_rate: if limit.is_some() && n_rolls > 0 {
            breached_rolls as f64 / n_rolls as f64
        } else {
            0.0
        },
        terminal_mid: (tmid * 1000.0).round() / 1000.0,
        worst_terminal: *terms.last().unwrap_or(&0.0),
        used_fortran: false,
    }
}

pub fn bh_fdr_fisher_fortran_or_rust(
    sh: &[f64],
    fp: &[f64],
    rl: &[f64],
    nsh: &[f64],
    nfp: &[f64],
    nrl: &[f64],
    q: f64,
    force_rust: bool,
) -> (Vec<f64>, Vec<bool>, bool) {
    let m = sh.len();
    if m == 0 {
        return (Vec::new(), Vec::new(), false);
    }
    if !force_rust {
        if let Some(api) = fortran_api() {
            let mut pcomb = vec![0.0_f64; m];
            let mut rej = vec![0i32; m];
            unsafe {
                (api.bh_fdr_fisher)(
                    m as c_int,
                    nsh.len() as c_int,
                    q,
                    sh.as_ptr(),
                    fp.as_ptr(),
                    rl.as_ptr(),
                    nsh.as_ptr(),
                    nfp.as_ptr(),
                    nrl.as_ptr(),
                    pcomb.as_mut_ptr(),
                    rej.as_mut_ptr(),
                );
            }
            return (pcomb, rej.into_iter().map(|v| v != 0).collect(), true);
        }
    }

    let right_p = |score: f64, null_s: &[f64]| -> f64 {
        if null_s.is_empty() {
            return 1.0;
        }
        let idx = null_s.partition_point(|&v| v < score);
        let ge = null_s.len() - idx;
        (1.0 + ge as f64) / (1.0 + null_s.len() as f64)
    };
    let mut pcomb = Vec::with_capacity(m);
    for i in 0..m {
        let p1 = right_p(sh[i], nsh);
        let p2 = right_p(fp[i], nfp);
        let p3 = right_p(rl[i], nrl);
        let x = -2.0 * (p1.max(1e-12).ln() + p2.max(1e-12).ln() + p3.max(1e-12).ln());
        let half = 0.5 * x;
        let pc = ((-half).exp() * (1.0 + half + 0.5 * half * half)).min(1.0);
        pcomb.push(pc);
    }
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_by(|&a, &b| pcomb[a].total_cmp(&pcomb[b]));
    let mut kmax = 0usize;
    for (rank, &idx) in order.iter().enumerate() {
        if pcomb[idx] <= ((rank + 1) as f64 / m as f64) * q {
            kmax = rank + 1;
        }
    }
    let mut rej = vec![false; m];
    for &idx in &order[..kmax] {
        rej[idx] = true;
    }
    (pcomb, rej, false)
}

pub fn roc_auc_fortran_or_rust(scores: &[f64], labels: &[i32], force_rust: bool) -> (f64, bool) {
    let n = scores.len().min(labels.len());
    if n <= 1 {
        return (0.5, false);
    }
    if !force_rust {
        if let Some(api) = fortran_api() {
            let auc = unsafe { (api.roc_auc)(n as c_int, scores.as_ptr(), labels.as_ptr()) };
            return (auc, true);
        }
    }
    let pos: usize = labels[..n].iter().filter(|&&l| l == 1).count();
    let neg = n - pos;
    if pos == 0 || neg == 0 {
        return (0.5, false);
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| scores[a].total_cmp(&scores[b]));
    let mut ranks = vec![0.0_f64; n];
    let mut i = 0;
    while i < n {
        let mut j = i;
        while j + 1 < n && scores[order[j + 1]] == scores[order[i]] {
            j += 1;
        }
        let avg = (i + j) as f64 * 0.5 + 1.0;
        for &idx in &order[i..=j] {
            ranks[idx] = avg;
        }
        i = j + 1;
    }
    let rsum: f64 = (0..n).filter(|&k| labels[k] == 1).map(|k| ranks[k]).sum();
    let auc = (rsum - (pos * (pos + 1)) as f64 * 0.5) / ((pos * neg) as f64);
    (auc, false)
}

pub fn zscore_rank_mb_fortran(
    na: usize,
    nb: usize,
    d: usize,
    mode: i32,
    mat_a: &[f64],
    mat_b: &[f64],
) -> Option<(Vec<f64>, Vec<usize>, Vec<usize>)> {
    let api = fortran_api()?;
    let mut dist = vec![0.0_f64; na * nb];
    let mut best_b = vec![0i32; na];
    let mut best_a = vec![0i32; nb];
    unsafe {
        (api.zscore_rank_mb)(
            na as c_int,
            nb as c_int,
            d as c_int,
            mode as c_int,
            mat_a.as_ptr(),
            mat_b.as_ptr(),
            dist.as_mut_ptr(),
            best_b.as_mut_ptr(),
            best_a.as_mut_ptr(),
        );
    }
    Some((
        dist,
        best_b.into_iter().map(|v| v.max(0) as usize).collect(),
        best_a.into_iter().map(|v| v.max(0) as usize).collect(),
    ))
}

pub fn galaxy_relax_fortran_or_rust(
    edges: &[(usize, usize)],
    pos_x: &mut [f64],
    pos_y: &mut [f64],
    step_scale: f64,
    iters: usize,
    force_rust: bool,
) -> bool {
    let n = pos_x.len().min(pos_y.len());
    if n <= 1 || iters == 0 {
        return false;
    }
    if !force_rust {
        if let Some(api) = fortran_api() {
            let eu: Vec<c_int> = edges.iter().map(|(u, _)| *u as c_int).collect();
            let ev: Vec<c_int> = edges.iter().map(|(_, v)| *v as c_int).collect();
            let dummy = [0i32; 1];
            unsafe {
                (api.galaxy_relax)(
                    n as c_int,
                    edges.len() as c_int,
                    if eu.is_empty() { dummy.as_ptr() } else { eu.as_ptr() },
                    if ev.is_empty() { dummy.as_ptr() } else { ev.as_ptr() },
                    pos_x.as_mut_ptr(),
                    pos_y.as_mut_ptr(),
                    step_scale,
                    iters as c_int,
                );
            }
            return true;
        }
    }

    let mut fx = vec![0.0_f64; n];
    let mut fy = vec![0.0_f64; n];
    for it in 0..iters {
        fx.fill(0.0);
        fy.fill(0.0);
        let cap = step_scale * (1.0 - 0.65 * (it as f64) / (iters.max(1) as f64));
        for i in 0..n {
            fx[i] -= 0.04 * pos_x[i];
            fy[i] -= 0.04 * pos_y[i];
            for j in (i + 1)..n {
                let dx = pos_x[i] - pos_x[j];
                let dy = pos_y[i] - pos_y[j];
                let d2 = dx * dx + dy * dy + 1e-3;
                let dist = d2.sqrt();
                let rep = 0.045 / d2;
                fx[i] += (dx / dist) * rep;
                fy[i] += (dy / dist) * rep;
                fx[j] -= (dx / dist) * rep;
                fy[j] -= (dy / dist) * rep;
            }
        }
        for &(u, v) in edges {
            if u < n && v < n && u != v {
                let dx = pos_x[u] - pos_x[v];
                let dy = pos_y[u] - pos_y[v];
                let dist = (dx * dx + dy * dy + 1e-6).sqrt();
                let att = 0.16 * (dist - 0.34);
                fx[u] -= (dx / dist) * att;
                fy[u] -= (dy / dist) * att;
                fx[v] += (dx / dist) * att;
                fy[v] += (dy / dist) * att;
            }
        }
        for i in 0..n {
            let disp = (fx[i] * fx[i] + fy[i] * fy[i] + 1e-12).sqrt();
            if disp > cap {
                pos_x[i] += (fx[i] / disp) * cap;
                pos_y[i] += (fy[i] / disp) * cap;
            } else {
                pos_x[i] += fx[i];
                pos_y[i] += fy[i];
            }
            pos_x[i] = pos_x[i].clamp(-0.92, 0.92);
            pos_y[i] = pos_y[i].clamp(-0.88, 0.88);
        }
    }
    false
}

/// Detect per-hub anomaly dip frames (`min < 0.70 * mean`) via Fortran 2018 SIMD or bit-exact Rust fallback.
/// `series_col_major` has layout `[hub_idx * n_frames + t]` (Fortran `(n_frames, n_hubs)`).
pub fn datagen_anomalies_fortran_or_rust(
    n_hubs: usize,
    n_frames: usize,
    series_col_major: &[f64],
    prefer_fortran: bool,
) -> (Vec<Option<usize>>, Vec<f64>, bool) {
    if n_hubs == 0 || n_frames == 0 {
        return (vec![None; n_hubs], vec![1.0; n_hubs], false);
    }
    if prefer_fortran {
        if let Some(api) = fortran_api() {
            if let Some(f_anom) = api.datagen_anomalies {
                let mut out_f = vec![-1 as c_int; n_hubs];
                let mut out_r = vec![1.0_f64; n_hubs];
                unsafe {
                    f_anom(
                        n_hubs as c_int,
                        n_frames as c_int,
                        series_col_major.as_ptr(),
                        out_f.as_mut_ptr(),
                        out_r.as_mut_ptr(),
                    );
                }
                let frames = out_f
                    .into_iter()
                    .map(|v| if v >= 0 { Some(v as usize) } else { None })
                    .collect();
                return (frames, out_r, true);
            }
        }
    }
    let mut frames = Vec::with_capacity(n_hubs);
    let mut ratios = Vec::with_capacity(n_hubs);
    for h in 0..n_hubs {
        let slice = &series_col_major[h * n_frames..(h + 1) * n_frames];
        let mut sum = 0.0_f64;
        let mut lo_v = slice[0];
        let mut lo_i = 0usize;
        for (t, &v) in slice.iter().enumerate() {
            sum += v;
            if v < lo_v {
                lo_v = v;
                lo_i = t;
            }
        }
        let mean = sum / (n_frames as f64);
        ratios.push(if mean > 1e-12 { lo_v / mean } else { 1.0 });
        frames.push(if lo_v < mean * 0.7 { Some(lo_i) } else { None });
    }
    (frames, ratios, false)
}
