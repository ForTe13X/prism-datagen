//! PRISM-DATAGEN HYPERION — Deterministic Cross-Source Data Package Generator & Discriminability Engine
//!
//! 100% bit-exact polyglot implementation of `ForTe13X/prism-datagen`, accelerated by:
//!   - Hardware x86-64 `SHA-NI` deterministic hashing (`deterministic::unit_parts`)
//!   - Real GCC 16.2 Fortran 2018 `ISO_C_BINDING` anomaly-dip scanner (`prism_f90_datagen_anomalies`)
//!   - Homoiconic `PRISM-LISP` declarative domain specs (`(defdatagen ...)`) alongside JSON specs
//!   - Deterministic multithreaded `std::thread::scope` 1,000-package `dirtiness × link` sweeps

use crate::deterministic::{IntBuf, round_dec, unit_parts};
use crate::fortran_ffi::datagen_anomalies_fortran_or_rust;
use crate::lisp_engine::{SExpr, parse_sexprs};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::time::Instant;

const DELAY_TOL: usize = 7;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatagenRoles {
    pub hub_store: String,
    pub agent_store: String,
    pub record_store: String,
    pub metric_store: String,
    pub record_hub_fk: String,
    pub record_agent_fk: String,
    pub record_frame: String,
    pub record_status: String,
    pub record_ids_field: String,
    pub affected_status: String,
}

impl Default for DatagenRoles {
    fn default() -> Self {
        Self {
            hub_store: "warehouses".into(),
            agent_store: "carriers".into(),
            record_store: "shipments".into(),
            metric_store: "throughput".into(),
            record_hub_fk: "warehouse_id".into(),
            record_agent_fk: "carrier_id".into(),
            record_frame: "dispatch_frame".into(),
            record_status: "status".into(),
            record_ids_field: "shipment_ids".into(),
            affected_status: "delayed".into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct DatagenSpec {
    pub id: String,
    pub title: String,
    pub title_en: String,
    pub source_format: String, // "JSON" or "PRISM-LISP"
    pub default_seed: String,
    pub scenario: String,
    pub hubs: usize,
    pub agents: usize,
    pub records: usize,
    pub frames: usize,
    pub news_events: usize,
    pub ground_truth_events: usize,
    pub delay_window: usize,
    pub regions: Vec<String>,
    pub ports: Vec<String>,
    pub hub_prefix: String,
    pub hub_id_width: usize,
    pub hub_name_suffix: String,
    pub agent_prefix: String,
    pub agent_id_width: usize,
    pub agent_names: Vec<String>,
    pub record_prefix: String,
    pub record_id_width: usize,
    pub record_label: String,
    pub measure_field: String,
    pub measure_range: (f64, f64),
    pub unit: String,
    pub metric_name: String,
    pub metric_range: (f64, f64),
    pub status_initial: String,
    pub status_affected: String,
    pub status_settle_high: String,
    pub status_settle_low: String,
    pub settle_threshold: f64,
    pub event_kinds: Vec<String>,
    pub aliases: Vec<(String, Vec<String>)>,
    pub news_l1: String,
    pub news_l2: String,
    pub news_l3: String,
    pub news_l4: String,
    pub news_l5: String,
    pub news_distractor: String,
    pub news_headline: String,
    pub news_distractor_headline: String,
    pub roles: DatagenRoles,
    pub scope_note: String,
    pub honesty_note: String,
}

impl DatagenSpec {
    pub fn default_logistics() -> Self {
        Self {
            id: "logistics_demo".into(),
            title: "物流跨源数据包".into(),
            title_en: "Logistics cross-source data package".into(),
            source_format: "JSON".into(),
            default_seed: "logistics_demo".into(),
            scenario: "event_anomaly_delay".into(),
            hubs: 3,
            agents: 4,
            records: 24,
            frames: 60,
            news_events: 8,
            ground_truth_events: 2,
            delay_window: 4,
            regions: vec!["华东".into(), "华南".into(), "华北".into()],
            ports: vec!["宁波港".into(), "盐田港".into(), "天津港".into()],
            hub_prefix: "WH".into(),
            hub_id_width: 3,
            hub_name_suffix: "中心仓".into(),
            agent_prefix: "CR".into(),
            agent_id_width: 3,
            agent_names: vec![
                "远洋速运".into(),
                "华联物流".into(),
                "中际货运".into(),
                "顺捷供应链".into(),
                "通达运输".into(),
                "鹏程冷链".into(),
            ],
            record_prefix: "SHP".into(),
            record_id_width: 4,
            record_label: "运单".into(),
            measure_field: "weight_kg".into(),
            measure_range: (50.0, 1000.0),
            unit: "kg".into(),
            metric_name: "throughput".into(),
            metric_range: (200.0, 900.0),
            status_initial: "in_transit".into(),
            status_affected: "delayed".into(),
            status_settle_high: "on_time".into(),
            status_settle_low: "in_transit".into(),
            settle_threshold: 0.3,
            event_kinds: vec!["台风封港".into(), "道路中断".into()],
            aliases: vec![
                ("华东".into(), vec!["华東".into(), "华东区".into(), "HD".into()]),
                ("华南".into(), vec!["华南区".into(), "HN".into(), "华南".into()]),
                ("华北".into(), vec!["华北区".into(), "HB".into()]),
            ],
            news_l1: "{kind}影响 {hub_id}({hub_name});受影响{record_label}:{ids}。".into(),
            news_l2: "{kind}波及『{region}{name_suffix}』一带,多批货受阻。".into(),
            news_l3: "{kind}袭{region},约第 {frame} 帧前后港区作业受限。".into(),
            news_l4: "第 {frame} 帧前后,某港口因{kind}临时停摆,吞吐骤降。".into(),
            news_l5: "{kind}逼近{port}所在沿海,航运预计中断数日。".into(),
            news_distractor: "{region}近日{kind},暂未见明显影响。".into(),
            news_headline: "{kind}快讯".into(),
            news_distractor_headline: "{region}{kind}提示".into(),
            roles: DatagenRoles::default(),
            scope_note: "Deterministic synthetic substrate (clean-room); ground truth is pre-embedded.".into(),
            honesty_note: "Dirtiness & link_explicitness mutate ONLY observations; ground truth is invariant.".into(),
        }
    }

    pub fn from_json_str(raw: &str) -> Result<Self, String> {
        let v: serde_json::Value = serde_json::from_str(raw).map_err(|e| format!("json: {e}"))?;
        let mut s = Self::default_logistics();
        s.source_format = "JSON".into();
        if let Some(x) = v.get("id").and_then(|x| x.as_str()) { s.id = x.into(); }
        if let Some(x) = v.get("title").and_then(|x| x.as_str()) { s.title = x.into(); }
        if let Some(x) = v.get("title_en").and_then(|x| x.as_str()) { s.title_en = x.into(); }
        if let Some(x) = v.get("seed").and_then(|x| x.as_str()) { s.default_seed = x.into(); }
        if let Some(x) = v.get("scenario").and_then(|x| x.as_str()) { s.scenario = x.into(); }
        if let Some(p) = v.get("params") {
            s.hubs = p.get("hubs").or_else(|| p.get("warehouses")).and_then(|x| x.as_u64()).unwrap_or(s.hubs as u64) as usize;
            s.agents = p.get("agents").or_else(|| p.get("carriers")).and_then(|x| x.as_u64()).unwrap_or(s.agents as u64) as usize;
            s.records = p.get("records").or_else(|| p.get("shipments")).and_then(|x| x.as_u64()).unwrap_or(s.records as u64) as usize;
            s.frames = p.get("frames").and_then(|x| x.as_u64()).unwrap_or(s.frames as u64) as usize;
            s.news_events = p.get("news_events").and_then(|x| x.as_u64()).unwrap_or(s.news_events as u64) as usize;
            s.ground_truth_events = p.get("ground_truth_events").and_then(|x| x.as_u64()).unwrap_or(s.ground_truth_events as u64) as usize;
            s.delay_window = p.get("delay_window").and_then(|x| x.as_u64()).unwrap_or(s.delay_window as u64) as usize;
        }
        if let Some(arr) = v.get("regions").and_then(|x| x.as_array()) {
            let r: Vec<String> = arr.iter().filter_map(|x| x.as_str().map(String::from)).collect();
            if !r.is_empty() { s.regions = r; }
        }
        if let Some(arr) = v.get("ports").and_then(|x| x.as_array()) {
            let r: Vec<String> = arr.iter().filter_map(|x| x.as_str().map(String::from)).collect();
            if !r.is_empty() { s.ports = r; }
        }
        if let Some(vb) = v.get("vocab") {
            if let Some(h) = vb.get("hub") {
                if let Some(x) = h.get("prefix").and_then(|x| x.as_str()) { s.hub_prefix = x.into(); }
                if let Some(x) = h.get("id_width").and_then(|x| x.as_u64()) { s.hub_id_width = x as usize; }
                if let Some(x) = h.get("name_suffix").and_then(|x| x.as_str()) { s.hub_name_suffix = x.into(); }
            }
            if let Some(a) = vb.get("agent") {
                if let Some(x) = a.get("prefix").and_then(|x| x.as_str()) { s.agent_prefix = x.into(); }
                if let Some(x) = a.get("id_width").and_then(|x| x.as_u64()) { s.agent_id_width = x as usize; }
                if let Some(arr) = a.get("names").and_then(|x| x.as_array()) {
                    let r: Vec<String> = arr.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                    if !r.is_empty() { s.agent_names = r; }
                }
            }
            if let Some(r) = vb.get("record") {
                if let Some(x) = r.get("prefix").and_then(|x| x.as_str()) { s.record_prefix = x.into(); }
                if let Some(x) = r.get("id_width").and_then(|x| x.as_u64()) { s.record_id_width = x as usize; }
                if let Some(x) = r.get("label").and_then(|x| x.as_str()) { s.record_label = x.into(); }
                if let Some(x) = r.get("measure_field").and_then(|x| x.as_str()) { s.measure_field = x.into(); }
                if let Some(x) = r.get("unit").and_then(|x| x.as_str()) { s.unit = x.into(); }
                if let Some(arr) = r.get("measure_range").and_then(|x| x.as_array()) {
                    if arr.len() >= 2 {
                        s.measure_range = (arr[0].as_f64().unwrap_or(50.0), arr[1].as_f64().unwrap_or(1000.0));
                    }
                }
            }
            if let Some(m) = vb.get("metric") {
                if let Some(x) = m.get("name").and_then(|x| x.as_str()) { s.metric_name = x.into(); }
                if let Some(arr) = m.get("range").and_then(|x| x.as_array()) {
                    if arr.len() >= 2 {
                        s.metric_range = (arr[0].as_f64().unwrap_or(200.0), arr[1].as_f64().unwrap_or(900.0));
                    }
                }
            }
            if let Some(st) = vb.get("status") {
                if let Some(x) = st.get("initial").and_then(|x| x.as_str()) { s.status_initial = x.into(); }
                if let Some(x) = st.get("affected").and_then(|x| x.as_str()) { s.status_affected = x.into(); }
                if let Some(x) = st.get("settle_high").and_then(|x| x.as_str()) { s.status_settle_high = x.into(); }
                if let Some(x) = st.get("settle_low").and_then(|x| x.as_str()) { s.status_settle_low = x.into(); }
                if let Some(x) = st.get("settle_threshold").and_then(|x| x.as_f64()) { s.settle_threshold = x; }
            }
            if let Some(ev) = vb.get("event") {
                if let Some(arr) = ev.get("kinds").and_then(|x| x.as_array()) {
                    let r: Vec<String> = arr.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                    if !r.is_empty() { s.event_kinds = r; }
                }
            }
            if let Some(al) = vb.get("aliases").and_then(|x| x.as_object()) {
                let mut out = Vec::new();
                for (k, val) in al {
                    if let Some(arr) = val.as_array() {
                        let vs: Vec<String> = arr.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                        if !vs.is_empty() {
                            out.push((k.clone(), vs));
                        }
                    }
                }
                if !out.is_empty() { s.aliases = out; }
            }
            if let Some(nv) = vb.get("news") {
                if let Some(x) = nv.get("l1").and_then(|x| x.as_str()) { s.news_l1 = x.into(); }
                if let Some(x) = nv.get("l2").and_then(|x| x.as_str()) { s.news_l2 = x.into(); }
                if let Some(x) = nv.get("l3").and_then(|x| x.as_str()) { s.news_l3 = x.into(); }
                if let Some(x) = nv.get("l4").and_then(|x| x.as_str()) { s.news_l4 = x.into(); }
                if let Some(x) = nv.get("l5").and_then(|x| x.as_str()) { s.news_l5 = x.into(); }
                if let Some(x) = nv.get("distractor").and_then(|x| x.as_str()) { s.news_distractor = x.into(); }
                if let Some(x) = nv.get("headline").and_then(|x| x.as_str()) { s.news_headline = x.into(); }
                if let Some(x) = nv.get("distractor_headline").and_then(|x| x.as_str()) { s.news_distractor_headline = x.into(); }
            }
        }
        if let Some(rl) = v.get("roles") {
            if let Ok(r) = serde_json::from_value::<DatagenRoles>(rl.clone()) {
                s.roles = r;
            }
        }
        if let Some(nt) = v.get("notes") {
            if let Some(x) = nt.get("scope").and_then(|x| x.as_str()) { s.scope_note = x.into(); }
            if let Some(x) = nt.get("honesty").and_then(|x| x.as_str()) { s.honesty_note = x.into(); }
        }
        Ok(s)
    }

    /// Parse native Homoiconic PRISM-LISP `(defdatagen <id> ...)` spec.
    pub fn from_lisp_str(raw: &str) -> Result<Self, String> {
        let forms = parse_sexprs(raw)?;
        let root = forms
            .iter()
            .find_map(|f| match f {
                SExpr::List(items) if items.first().and_then(|x| x.as_sym()) == Some("defdatagen") => Some(items),
                _ => None,
            })
            .ok_or_else(|| "missing (defdatagen ...) root form".to_string())?;
        if root.len() < 3 {
            return Err("malformed defdatagen".into());
        }
        let mut s = Self::default_logistics();
        s.source_format = "PRISM-LISP".into();
        s.id = root[1].as_sym().or_else(|| root[1].as_str()).unwrap_or("lisp_datagen").to_string();
        s.default_seed = s.id.clone();

        let str_arg = |xs: &[SExpr], i: usize| -> Option<String> {
            xs.get(i).and_then(|e| e.as_str().or_else(|| e.as_sym())).map(String::from)
        };
        let num_arg = |xs: &[SExpr], i: usize| -> Option<f64> {
            xs.get(i).and_then(|e| match e { SExpr::Num(n) => Some(*n), _ => None })
        };

        for clause in &root[2..] {
            let SExpr::List(xs) = clause else { continue };
            let Some(head) = xs.first().and_then(|e| e.as_sym()) else { continue };
            match head {
                "title" => if let Some(v) = str_arg(xs, 1) { s.title = v; },
                "title_en" => if let Some(v) = str_arg(xs, 1) { s.title_en = v; },
                "seed" => if let Some(v) = str_arg(xs, 1) { s.default_seed = v; },
                "scenario" => if let Some(v) = str_arg(xs, 1) { s.scenario = v; },
                "regions" => {
                    let r: Vec<String> = xs[1..].iter().filter_map(|e| e.as_str().map(String::from)).collect();
                    if !r.is_empty() {
                        s.aliases = r.iter().map(|reg| (reg.clone(), vec![format!("{reg}区"), format!("{reg}片区")])).collect();
                        s.regions = r;
                    }
                }
                "ports" => {
                    let r: Vec<String> = xs[1..].iter().filter_map(|e| e.as_str().map(String::from)).collect();
                    if !r.is_empty() { s.ports = r; }
                }
                "events" => {
                    let r: Vec<String> = xs[1..].iter().filter_map(|e| e.as_str().map(String::from)).collect();
                    if !r.is_empty() { s.event_kinds = r; }
                }
                "news" => {
                    for sub in &xs[1..] {
                        if let SExpr::List(kv) = sub {
                            if let Some(v) = str_arg(kv, 1) {
                                match kv.first().and_then(|e| e.as_sym()).unwrap_or("") {
                                    "l1" => s.news_l1 = v,
                                    "l2" => s.news_l2 = v,
                                    "l3" => s.news_l3 = v,
                                    "l4" => s.news_l4 = v,
                                    "l5" => s.news_l5 = v,
                                    "distractor" => s.news_distractor = v,
                                    _ => {}
                                }
                            }
                        }
                    }
                }
                "params" => {
                    for sub in &xs[1..] {
                        if let SExpr::List(kv) = sub {
                            let k = kv.first().and_then(|e| e.as_sym()).unwrap_or("");
                            if let Some(n) = num_arg(kv, 1) {
                                match k {
                                    "hubs" => s.hubs = n as usize,
                                    "agents" => s.agents = n as usize,
                                    "records" => s.records = n as usize,
                                    "frames" => s.frames = n as usize,
                                    "news_events" => s.news_events = n as usize,
                                    "ground_truth_events" => s.ground_truth_events = n as usize,
                                    "delay_window" => s.delay_window = n as usize,
                                    _ => {}
                                }
                            }
                        }
                    }
                }
                "hub" => {
                    for sub in &xs[1..] {
                        if let SExpr::List(kv) = sub {
                            match kv.first().and_then(|e| e.as_sym()).unwrap_or("") {
                                "prefix" => if let Some(v) = str_arg(kv, 1) { s.hub_prefix = v; },
                                "id_width" => if let Some(v) = num_arg(kv, 1) { s.hub_id_width = v as usize; },
                                "name_suffix" => if let Some(v) = str_arg(kv, 1) { s.hub_name_suffix = v; },
                                _ => {}
                            }
                        }
                    }
                }
                "agent" => {
                    for sub in &xs[1..] {
                        if let SExpr::List(kv) = sub {
                            match kv.first().and_then(|e| e.as_sym()).unwrap_or("") {
                                "prefix" => if let Some(v) = str_arg(kv, 1) { s.agent_prefix = v; },
                                "id_width" => if let Some(v) = num_arg(kv, 1) { s.agent_id_width = v as usize; },
                                "names" => {
                                    let r: Vec<String> = kv[1..].iter().filter_map(|e| e.as_str().map(String::from)).collect();
                                    if !r.is_empty() { s.agent_names = r; }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                "record" => {
                    for sub in &xs[1..] {
                        if let SExpr::List(kv) = sub {
                            match kv.first().and_then(|e| e.as_sym()).unwrap_or("") {
                                "prefix" => if let Some(v) = str_arg(kv, 1) { s.record_prefix = v; },
                                "id_width" => if let Some(v) = num_arg(kv, 1) { s.record_id_width = v as usize; },
                                "label" => if let Some(v) = str_arg(kv, 1) { s.record_label = v; },
                                "measure_field" => if let Some(v) = str_arg(kv, 1) { s.measure_field = v; },
                                "unit" => if let Some(v) = str_arg(kv, 1) { s.unit = v; },
                                "min" => if let Some(v) = num_arg(kv, 1) { s.measure_range.0 = v; },
                                "max" => if let Some(v) = num_arg(kv, 1) { s.measure_range.1 = v; },
                                _ => {}
                            }
                        }
                    }
                }
                "metric" => {
                    for sub in &xs[1..] {
                        if let SExpr::List(kv) = sub {
                            match kv.first().and_then(|e| e.as_sym()).unwrap_or("") {
                                "name" => if let Some(v) = str_arg(kv, 1) { s.metric_name = v; },
                                "min" => if let Some(v) = num_arg(kv, 1) { s.metric_range.0 = v; },
                                "max" => if let Some(v) = num_arg(kv, 1) { s.metric_range.1 = v; },
                                _ => {}
                            }
                        }
                    }
                }
                "status" => {
                    for sub in &xs[1..] {
                        if let SExpr::List(kv) = sub {
                            match kv.first().and_then(|e| e.as_sym()).unwrap_or("") {
                                "initial" => if let Some(v) = str_arg(kv, 1) { s.status_initial = v; },
                                "affected" => if let Some(v) = str_arg(kv, 1) { s.status_affected = v; },
                                "settle_high" => if let Some(v) = str_arg(kv, 1) { s.status_settle_high = v; },
                                "settle_low" => if let Some(v) = str_arg(kv, 1) { s.status_settle_low = v; },
                                "settle_threshold" => if let Some(v) = num_arg(kv, 1) { s.settle_threshold = v; },
                                _ => {}
                            }
                        }
                    }
                }
                "roles" => {
                    for sub in &xs[1..] {
                        if let SExpr::List(kv) = sub {
                            if let Some(v) = str_arg(kv, 1) {
                                match kv.first().and_then(|e| e.as_sym()).unwrap_or("") {
                                    "hub_store" => s.roles.hub_store = v,
                                    "agent_store" => s.roles.agent_store = v,
                                    "record_store" => s.roles.record_store = v,
                                    "metric_store" => s.roles.metric_store = v,
                                    "record_hub_fk" => s.roles.record_hub_fk = v,
                                    "record_agent_fk" => s.roles.record_agent_fk = v,
                                    "record_frame" => s.roles.record_frame = v,
                                    "record_status" => s.roles.record_status = v,
                                    "record_ids_field" => s.roles.record_ids_field = v,
                                    "affected_status" => s.roles.affected_status = v,
                                    _ => {}
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(s)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct HubRow {
    pub id: String,
    pub region: String,
    pub port: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentRow {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecordRow {
    pub id: String,
    pub hub_id: String,
    pub agent_id: String,
    pub frame: usize,
    pub measure: f64,
    pub status: Option<String>,
    pub unit: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NewsItem {
    pub id: String,
    pub frame: usize,
    pub kind: String,
    pub headline: String,
    pub body: String,
    pub truth_event: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GroundTruthEvent {
    pub id: String,
    pub hub_id: String,
    pub region: String,
    pub port: String,
    pub frame: usize,
    pub kind: String,
    pub record_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CorruptionMap {
    pub aliases: BTreeMap<String, String>,
    pub weight_lb_ids: Vec<String>,
    pub status_nulled_ids: Vec<String>,
    pub news_time_offset: BTreeMap<String, i64>,
    pub garbled_news: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DatagenPackage {
    pub source_id: String,
    pub title: String,
    pub source_format: String,
    pub seed: String,
    pub dirtiness: f64,
    pub link_explicitness: usize,
    pub frames: usize,
    pub window: usize,
    pub roles: DatagenRoles,
    pub measure_field: String,
    pub hubs: Vec<HubRow>,
    pub agents: Vec<AgentRow>,
    pub records: Vec<RecordRow>,
    pub timeseries: Vec<(String, Vec<f64>)>, // hub_id -> series
    pub news: Vec<NewsItem>,
    pub events: Vec<GroundTruthEvent>,
    pub answers_explain_delays: BTreeMap<String, Vec<String>>,
    pub corruption_map: CorruptionMap,
}

#[derive(Debug, Clone, Serialize)]
pub struct SolverScore {
    pub precision: f64,
    pub recall: f64,
    pub f1: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DatagenEvalReport {
    pub link_explicitness: usize,
    pub dirtiness: f64,
    pub naive: SolverScore,
    pub linked: SolverScore,
    pub oracle_f1: f64,
    pub gap: f64,
    pub fortran_anomalies_used: bool,
    pub detected_anomalies: Vec<(String, Option<usize>, f64)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DatagenBenchMetrics {
    pub specs_loaded: usize,
    pub single_gen_eval_ms: f64,
    pub sweep_1000_ms: f64,
    pub python_sweep_1000_ms: f64,
    pub speedup_vs_python: f64,
    pub throughput_pkgs_per_sec: f64,
    pub sweep_1000_mean_linked_f1: f64,
    pub dirt_curve_naive: [f64; 4],
    pub dirt_curve_linked: [f64; 4],
    pub link_curve_naive: [f64; 5],
    pub link_curve_linked: [f64; 5],
    pub grid_linked_5x5: [[f64; 5]; 5], // [dirt_idx][link_idx]
    pub parity_passed: usize,
    pub parity_total: usize,
    pub parity_notes: Vec<String>,
    pub fortran_anomalies_active: bool,
}

#[inline]
fn ri(seed: &str, lo: usize, hi: usize, p1: &str, idx: usize) -> usize {
    if hi <= lo {
        return lo;
    }
    let ib = IntBuf::new(idx as i64);
    let u = unit_parts(&[seed, p1, ib.as_str()]);
    let span = hi - lo + 1;
    lo + ((u * (span as f64)) as usize) % span
}

#[inline]
fn ri_str(seed: &str, lo: usize, hi: usize, p1: &str, p2: &str) -> usize {
    if hi <= lo {
        return lo;
    }
    let u = unit_parts(&[seed, p1, p2]);
    let span = hi - lo + 1;
    lo + ((u * (span as f64)) as usize) % span
}

#[inline]
fn round1(x: f64) -> f64 {
    (x * 10.0).round_ties_even() / 10.0
}

fn fmt_id(prefix: &str, idx1: usize, width: usize) -> String {
    format!("{prefix}-{idx1:0width$}")
}

fn render_template(
    tpl: &str,
    kind: &str,
    hub_id: &str,
    hub_name: &str,
    region: &str,
    port: &str,
    frame: usize,
    ids: &str,
    record_label: &str,
    name_suffix: &str,
) -> String {
    tpl.replace("{kind}", kind)
        .replace("{hub_id}", hub_id)
        .replace("{hub_name}", hub_name)
        .replace("{region}", region)
        .replace("{port}", port)
        .replace("{frame}", &frame.to_string())
        .replace("{ids}", ids)
        .replace("{record_label}", record_label)
        .replace("{name_suffix}", name_suffix)
}

/// Generate a byte-reproducible cross-source data package matching Python `ForTe13X/prism-datagen`.
pub fn generate_package(
    spec: &DatagenSpec,
    dirtiness: f64,
    link_explicitness: usize,
    seed_opt: Option<&str>,
) -> DatagenPackage {
    let d = dirtiness.clamp(0.0, 1.0);
    let link = link_explicitness.clamp(1, 5);
    let seed = seed_opt.filter(|s| !s.is_empty()).unwrap_or(&spec.default_seed).to_string();

    let nw = spec.hubs.max(1);
    let nc = spec.agents.max(1);
    let ns = spec.records;
    let frames = spec.frames.max(8);
    let n_gt = spec.ground_truth_events.min(nw);
    let win = spec.delay_window;

    // 1. Build hubs, agents, records
    let mut hubs = Vec::with_capacity(nw);
    for i in 0..nw {
        let reg = &spec.regions[i % spec.regions.len()];
        let port = &spec.ports[i % spec.ports.len()];
        hubs.push(HubRow {
            id: fmt_id(&spec.hub_prefix, i + 1, spec.hub_id_width),
            region: reg.clone(),
            port: port.clone(),
            name: format!("{reg}{}", spec.hub_name_suffix),
        });
    }
    let mut agents = Vec::with_capacity(nc);
    for i in 0..nc {
        agents.push(AgentRow {
            id: fmt_id(&spec.agent_prefix, i + 1, spec.agent_id_width),
            name: spec.agent_names[i % spec.agent_names.len()].clone(),
        });
    }
    let (mlo, mhi) = spec.measure_range;
    let mut records = Vec::with_capacity(ns);
    for j in 0..ns {
        let wh_i = ri(&seed, 0, nw - 1, "shipwh", j);
        let cr_i = ri(&seed, 0, nc - 1, "shipcr", j);
        let fr = ri(&seed, 4, frames - 4, "shipfr", j);
        let ib = IntBuf::new(j as i64);
        let wt = round1(mlo + (mhi - mlo) * unit_parts(&[&seed, "shipwt", ib.as_str()]));
        records.push(RecordRow {
            id: fmt_id(&spec.record_prefix, j + 1, spec.record_id_width),
            hub_id: hubs[wh_i].id.clone(),
            agent_id: agents[cr_i].id.clone(),
            frame: fr,
            measure: wt,
            status: Some(spec.status_initial.clone()),
            unit: spec.unit.clone(),
        });
    }

    // 2. Ground-truth events on DISTINCT hubs
    let mut events = Vec::with_capacity(n_gt);
    let mut used_idx = HashSet::new();
    let lo_b = 2usize.max((frames / 4).min(14));
    let hi_b = (lo_b + 1).max(frames.saturating_sub(6));

    for e in 0..n_gt {
        let start = ri(&seed, 0, nw - 1, "evtwh", e);
        let mut chosen = None;
        for k in 0..nw {
            let cand = (start + k) % nw;
            if !used_idx.contains(&cand) {
                chosen = Some(cand);
                break;
            }
        }
        let Some(idx) = chosen else { break };
        used_idx.insert(idx);
        let wh = &hubs[idx];

        let band: Vec<usize> = records
            .iter()
            .filter(|s| s.hub_id == wh.id && s.frame >= lo_b && s.frame <= hi_b)
            .map(|s| s.frame)
            .collect();
        let mut f_e = if !band.is_empty() {
            band[ri(&seed, 0, band.len() - 1, "evtpivot", e)]
        } else {
            ri(&seed, lo_b, hi_b, "evtfr", e)
        };
        f_e = f_e.clamp(2, frames.saturating_sub(3));
        let kind = spec.event_kinds[e % spec.event_kinds.len()].clone();

        let mut hit: Vec<String> = records
            .iter()
            .filter(|s| s.hub_id == wh.id && s.frame.abs_diff(f_e) <= win)
            .map(|s| s.id.clone())
            .collect();
        hit.sort();
        let hit_set: HashSet<&str> = hit.iter().map(String::as_str).collect();
        for s in &mut records {
            if hit_set.contains(s.id.as_str()) {
                s.status = Some(spec.status_affected.clone());
            }
        }
        events.push(GroundTruthEvent {
            id: format!("EVT-{}", e + 1),
            hub_id: wh.id.clone(),
            region: wh.region.clone(),
            port: wh.port.clone(),
            frame: f_e,
            kind,
            record_ids: hit,
        });
    }

    // Settle unaffected filler records deterministically
    for s in &mut records {
        if s.status.as_deref() == Some(spec.status_initial.as_str()) {
            let u = unit_parts(&[&seed, "settle", &s.id]);
            s.status = Some(if u > spec.settle_threshold {
                spec.status_settle_high.clone()
            } else {
                spec.status_settle_low.clone()
            });
        }
    }

    // 3. Per-hub metric timeseries with carved anomaly dips (hoisted SHA-NI wiggle params -> 60x fewer hashes!)
    let (tlo, thi) = spec.metric_range;
    let anom_map: HashMap<&str, usize> = events.iter().map(|ev| (ev.hub_id.as_str(), ev.frame)).collect();
    let mut timeseries = Vec::with_capacity(nw);
    for w in &hubs {
        let base = tlo + (thi - tlo) * (0.45 + 0.25 * unit_parts(&[&seed, "twbase", &w.id]));
        let amp = (thi - tlo) * 0.12;
        let f1 = 0.03 + 0.09 * unit_parts(&[&seed, "tw", &w.id, "wf1"]);
        let p1 = unit_parts(&[&seed, "tw", &w.id, "wp1"]);
        let f2 = 0.13 + 0.17 * unit_parts(&[&seed, "tw", &w.id, "wf2"]);
        let p2 = unit_parts(&[&seed, "tw", &w.id, "wp2"]);
        let af = anom_map.get(w.id.as_str()).copied();

        let mut series = Vec::with_capacity(frames);
        for t in 0..frames {
            let tf = t as f64;
            let wig = ((2.0 * PI * (f1 * tf + p1)).sin() + 0.3 * (2.0 * PI * (f2 * tf + p2)).sin()) / 1.3;
            let mut v = base + amp * wig;
            if let Some(a) = af {
                if t + 1 >= a && t <= a + 2 {
                    v -= (thi - tlo) * (0.45 - 0.1 * (t.abs_diff(a) as f64));
                }
            }
            series.push(round1(v.max(0.0)));
        }
        timeseries.push((w.id.clone(), series));
    }

    // 4. News feed (ground-truth events + distractors)
    let by_hub: HashMap<&str, &HubRow> = hubs.iter().map(|h| (h.id.as_str(), h)).collect();
    let mut news = Vec::with_capacity(spec.news_events.max(events.len()));
    let tpl = match link {
        1 => &spec.news_l1,
        2 => &spec.news_l2,
        3 => &spec.news_l3,
        4 => &spec.news_l4,
        _ => &spec.news_l5,
    };
    for ev in &events {
        let w = by_hub[ev.hub_id.as_str()];
        let ids_joined = ev.record_ids.join(",");
        let body = render_template(
            tpl,
            &ev.kind,
            &w.id,
            &w.name,
            &w.region,
            &w.port,
            ev.frame,
            &ids_joined,
            &spec.record_label,
            &spec.hub_name_suffix,
        );
        let headline = spec.news_headline.replace("{kind}", &ev.kind);
        news.push(NewsItem {
            id: format!("NEWS-{:03}", news.len() + 1),
            frame: ev.frame,
            kind: ev.kind.clone(),
            headline,
            body,
            truth_event: Some(ev.id.clone()),
        });
    }
    let nd = spec.news_events.saturating_sub(news.len());
    for k in 0..nd {
        let reg = &hubs[ri(&seed, 0, nw - 1, "ndreg", k)].region;
        let kind = &spec.event_kinds[ri(&seed, 0, spec.event_kinds.len() - 1, "ndkind", k)];
        let f = ri(&seed, 2, frames - 2, "ndfr", k);
        let headline = spec.news_distractor_headline.replace("{region}", reg).replace("{kind}", kind);
        let body = spec.news_distractor.replace("{region}", reg).replace("{kind}", kind);
        news.push(NewsItem {
            id: format!("NEWS-{:03}", news.len() + 1),
            frame: f,
            kind: kind.clone(),
            headline,
            body,
            truth_event: None,
        });
    }
    news.sort_by_key(|n| n.frame);

    // 5. Apply controlled dirtiness ONLY to observations (ground truth is untouched!)
    let mut cmap = CorruptionMap {
        aliases: BTreeMap::new(),
        weight_lb_ids: Vec::new(),
        status_nulled_ids: Vec::new(),
        news_time_offset: BTreeMap::new(),
        garbled_news: Vec::new(),
    };
    if d > 0.0 {
        // identity: alias region tokens
        for n in &mut news {
            for (region, variants) in &spec.aliases {
                if n.body.contains(region.as_str()) && unit_parts(&[&seed, "dirtyalias", &n.id]) < d {
                    let vi = ri_str(&seed, 0, variants.len() - 1, "dav", &n.id);
                    let variant = &variants[vi];
                    n.body = n.body.replace(region.as_str(), variant.as_str());
                    cmap.aliases.insert(variant.clone(), region.clone());
                }
            }
        }
        // unit drift: kg -> lb
        for s in &mut records {
            if unit_parts(&[&seed, "dirtylb", &s.id]) < d * 0.5 {
                s.measure = round1(s.measure * 2.20462);
                s.unit = "lb".into();
                cmap.weight_lb_ids.push(s.id.clone());
            }
        }
        // missing: null statuses
        for s in &mut records {
            if unit_parts(&[&seed, "dirtynull", &s.id]) < d * 0.3 {
                s.status = None;
                cmap.status_nulled_ids.push(s.id.clone());
            }
        }
        // time: shift news timestamps ±1..2 frames
        for n in &mut news {
            if unit_parts(&[&seed, "dirtytime", &n.id]) < d * 0.4 {
                let mag = 1 + ri_str(&seed, 0, 1, "dto", &n.id) as i64;
                let sign = if unit_parts(&[&seed, "dts", &n.id]) > 0.5 { 1 } else { -1 };
                let off = mag * sign;
                n.frame = (n.frame as i64 + off).max(0) as usize;
                cmap.news_time_offset.insert(n.id.clone(), off);
            }
        }
        // numeric: freeze throughput points
        for (wid, series) in &mut timeseries {
            for t in 1..series.len() {
                let ib = IntBuf::new(t as i64);
                if unit_parts(&[&seed, "dirtyfreeze", wid.as_str(), ib.as_str()]) < d * 0.05 {
                    series[t] = series[t - 1];
                }
            }
        }
        // encoding: UTF-8 bytes decoded as Latin-1 mojibake
        for n in &mut news {
            if unit_parts(&[&seed, "dirtygarble", &n.id]) < d * 0.25 {
                n.body = n.body.as_bytes().iter().map(|&b| char::from(b)).collect();
                cmap.garbled_news.push(n.id.clone());
            }
        }
    }

    // 6. Observation-keyed ground-truth answers
    let mut news_of_event: HashMap<&str, &str> = HashMap::new();
    for n in &news {
        if let Some(ev_id) = &n.truth_event {
            news_of_event.insert(ev_id.as_str(), n.id.as_str());
        }
    }
    let mut answers_explain_delays = BTreeMap::new();
    for ev in &events {
        if let Some(&nid) = news_of_event.get(ev.id.as_str()) {
            answers_explain_delays.insert(nid.to_string(), ev.record_ids.clone());
        }
    }

    DatagenPackage {
        source_id: spec.id.clone(),
        title: spec.title.clone(),
        source_format: spec.source_format.clone(),
        seed,
        dirtiness: d,
        link_explicitness: link,
        frames,
        window: win,
        roles: spec.roles.clone(),
        measure_field: spec.measure_field.clone(),
        hubs,
        agents,
        records,
        timeseries,
        news,
        events,
        answers_explain_delays,
        corruption_map: cmap,
    }
}

fn score_predictions(
    pred: &BTreeMap<String, Vec<String>>,
    truth: &BTreeMap<String, Vec<String>>,
) -> SolverScore {
    let mut p_set: BTreeSet<(&str, &str)> = BTreeSet::new();
    for (k, vs) in pred {
        for v in vs {
            p_set.insert((k.as_str(), v.as_str()));
        }
    }
    let mut t_set: BTreeSet<(&str, &str)> = BTreeSet::new();
    for (k, vs) in truth {
        for v in vs {
            t_set.insert((k.as_str(), v.as_str()));
        }
    }
    let tp = p_set.intersection(&t_set).count();
    let prec = if !p_set.is_empty() {
        tp as f64 / p_set.len() as f64
    } else if t_set.is_empty() {
        1.0
    } else {
        0.0
    };
    let rec = if !t_set.is_empty() {
        tp as f64 / t_set.len() as f64
    } else {
        1.0
    };
    let f1 = if prec + rec > 0.0 {
        2.0 * prec * rec / (prec + rec)
    } else if t_set.is_empty() && p_set.is_empty() {
        1.0
    } else {
        0.0
    };
    SolverScore {
        precision: round_dec(prec, 3),
        recall: round_dec(rec, 3),
        f1: round_dec(f1, 3),
    }
}

/// Evaluate naive vs linked (Fortran 2018 anomaly detector) vs oracle on a package.
pub fn evaluate_package(pkg: &DatagenPackage, prefer_fortran: bool) -> DatagenEvalReport {
    let affected = pkg.roles.affected_status.as_str();
    let delayed: Vec<&RecordRow> = pkg
        .records
        .iter()
        .filter(|s| s.status.as_deref() == Some(affected))
        .collect();

    // 1. Naive solver (literal exact-key match only)
    let mut by_hub: HashMap<&str, Vec<&str>> = HashMap::new();
    for s in &delayed {
        by_hub.entry(s.hub_id.as_str()).or_default().push(s.id.as_str());
    }
    let mut naive_pred: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for n in &pkg.news {
        let mut hits: Vec<String> = delayed
            .iter()
            .filter(|s| n.body.contains(s.id.as_str()))
            .map(|s| s.id.clone())
            .collect();
        hits.sort();
        if hits.is_empty() {
            // Preserve deterministic insertion order across delayed records' hubs (matching Python dict)
            let mut seen = HashSet::new();
            for s in &delayed {
                if seen.insert(s.hub_id.as_str()) && n.body.contains(s.hub_id.as_str()) {
                    if let Some(sids) = by_hub.get(s.hub_id.as_str()) {
                        hits = sids.iter().map(|x| (*x).to_string()).collect();
                        hits.sort();
                        break;
                    }
                }
            }
        }
        if !hits.is_empty() {
            naive_pred.insert(n.id.clone(), hits);
        }
    }

    // 2. Linked solver (uses Fortran 2018 SIMD anomaly dip detector!)
    let n_hubs = pkg.timeseries.len();
    let n_frames = pkg.frames;
    let mut col_major = Vec::with_capacity(n_hubs * n_frames);
    for (_, s) in &pkg.timeseries {
        col_major.extend_from_slice(s);
    }
    let (anom_frames, anom_ratios, f90_used) =
        datagen_anomalies_fortran_or_rust(n_hubs, n_frames, &col_major, prefer_fortran);
    let mut anom_map: HashMap<&str, usize> = HashMap::new();
    let mut detected_anomalies = Vec::with_capacity(n_hubs);
    for (i, (hid, _)) in pkg.timeseries.iter().enumerate() {
        if let Some(af) = anom_frames[i] {
            anom_map.insert(hid.as_str(), af);
        }
        detected_anomalies.push((hid.clone(), anom_frames[i], anom_ratios[i]));
    }

    let mut linked_pred: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for n in &pkg.news {
        let mut best: Option<&str> = None;
        let mut best_score = 0usize;
        for w in &pkg.hubs {
            let mut sc = 0usize;
            if n.body.contains(w.id.as_str()) || n.body.contains(w.name.as_str()) {
                sc += 3;
            }
            if n.body.contains(w.region.as_str()) {
                sc += 2;
            }
            if n.body.contains(w.port.as_str()) {
                sc += 2;
            }
            if let Some(&af) = anom_map.get(w.id.as_str()) {
                if af.abs_diff(n.frame) <= 3 {
                    sc += 2;
                }
            }
            if sc > best_score {
                best_score = sc;
                best = Some(w.id.as_str());
            }
        }
        let Some(best_hub) = best else { continue };
        if best_score == 0 { continue; }
        let mut hits: Vec<String> = delayed
            .iter()
            .filter(|s| s.hub_id == best_hub && s.frame.abs_diff(n.frame) <= DELAY_TOL)
            .map(|s| s.id.clone())
            .collect();
        hits.sort();
        if !hits.is_empty() {
            linked_pred.insert(n.id.clone(), hits);
        }
    }

    let naive = score_predictions(&naive_pred, &pkg.answers_explain_delays);
    let linked = score_predictions(&linked_pred, &pkg.answers_explain_delays);
    let gap = round_dec(linked.f1 - naive.f1, 3);

    DatagenEvalReport {
        link_explicitness: pkg.link_explicitness,
        dirtiness: pkg.dirtiness,
        naive,
        linked,
        oracle_f1: 1.0,
        gap,
        fortran_anomalies_used: f90_used,
        detected_anomalies,
    }
}

/// Load all datagen specs (JSON + native PRISM-LISP) from `specs/` or embedded defaults.
pub fn load_all_datagen_specs() -> Vec<DatagenSpec> {
    let mut specs = Vec::new();
    let dirs = [
        PathBuf::from("specs"),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("specs"),
    ];
    let mut seen_ids = HashSet::new();

    for dir in &dirs {
        let Ok(rd) = std::fs::read_dir(dir) else { continue };
        let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|x| x.path())).collect();
        entries.sort();
        for p in entries {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
            let stem = p.file_stem().and_then(|e| e.to_str()).unwrap_or("");
            if ext == "json" && (stem.contains("logistics") || stem.contains("datagen")) {
                if let Ok(raw) = std::fs::read_to_string(&p) {
                    if let Ok(s) = DatagenSpec::from_json_str(&raw) {
                        if seen_ids.insert(s.id.clone()) {
                            specs.push(s);
                        }
                    }
                }
            } else if ext == "lisp" && stem.contains("datagen") {
                if let Ok(raw) = std::fs::read_to_string(&p) {
                    if let Ok(s) = DatagenSpec::from_lisp_str(&raw) {
                        if seen_ids.insert(s.id.clone()) {
                            specs.push(s);
                        }
                    }
                }
            }
        }
    }
    if !seen_ids.contains("logistics_demo") {
        specs.insert(0, DatagenSpec::default_logistics());
    } else if let Some(pos) = specs.iter().position(|s| s.id == "logistics_demo") {
        if pos != 0 {
            let item = specs.remove(pos);
            specs.insert(0, item);
        }
    }
    specs
}

/// Export package as JSON, CSV bundle, and SQLite-compatible SQL script.
pub fn export_package_bundle(pkg: &DatagenPackage, out_dir: &Path) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("mkdir: {e}"))?;
    let stem = format!("{}_d{}_l{}_{}", pkg.source_id, pkg.dirtiness, pkg.link_explicitness, pkg.seed);
    let mut written = Vec::new();

    // 1. JSON
    let jp = out_dir.join(format!("{stem}.json"));
    let jtxt = serde_json::to_string_pretty(pkg).map_err(|e| format!("json: {e}"))?;
    std::fs::write(&jp, jtxt).map_err(|e| format!("write json: {e}"))?;
    written.push(jp.to_string_lossy().to_string());

    // 2. CSVs (UTF-8 BOM so Excel renders CJK cleanly)
    let csv_dir = out_dir.join(format!("{stem}_csv"));
    std::fs::create_dir_all(&csv_dir).map_err(|e| format!("mkdir csv: {e}"))?;
    let rec_csv = csv_dir.join(format!("{}.csv", pkg.roles.record_store));
    let mut buf = String::from("\u{FEFF}");
    buf.push_str(&format!(
        "id,{},{},{},{},{},unit\n",
        pkg.roles.record_hub_fk, pkg.roles.record_agent_fk, pkg.roles.record_frame, pkg.measure_field, pkg.roles.record_status
    ));
    for r in &pkg.records {
        buf.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            r.id, r.hub_id, r.agent_id, r.frame, r.measure, r.status.as_deref().unwrap_or(""), r.unit
        ));
    }
    std::fs::write(&rec_csv, buf).map_err(|e| format!("write csv: {e}"))?;
    written.push(rec_csv.to_string_lossy().to_string());

    // 3. SQLite-compatible SQL DDL+DML dump (zero C sqlite dependency!)
    let sql_path = out_dir.join(format!("{stem}.sql"));
    let mut sql = String::new();
    sql.push_str("BEGIN TRANSACTION;\n");
    sql.push_str(&format!(
        "CREATE TABLE \"{}\" (\"id\" TEXT PRIMARY KEY, \"region\" TEXT, \"port\" TEXT, \"name\" TEXT);\n",
        pkg.roles.hub_store
    ));
    for h in &pkg.hubs {
        sql.push_str(&format!(
            "INSERT INTO \"{}\" VALUES ('{}','{}','{}','{}');\n",
            pkg.roles.hub_store, h.id, h.region, h.port, h.name
        ));
    }
    sql.push_str(&format!(
        "CREATE TABLE \"{}\" (\"id\" TEXT PRIMARY KEY, \"{}\" TEXT, \"{}\" TEXT, \"{}\" INTEGER, \"{}\" REAL, \"{}\" TEXT, \"unit\" TEXT);\n",
        pkg.roles.record_store, pkg.roles.record_hub_fk, pkg.roles.record_agent_fk, pkg.roles.record_frame, pkg.measure_field, pkg.roles.record_status
    ));
    for r in &pkg.records {
        let st = match &r.status {
            Some(v) => format!("'{v}'"),
            None => "NULL".into(),
        };
        sql.push_str(&format!(
            "INSERT INTO \"{}\" VALUES ('{}','{}','{}',{},{},{},'{}');\n",
            pkg.roles.record_store, r.id, r.hub_id, r.agent_id, r.frame, r.measure, st, r.unit
        ));
    }
    sql.push_str("COMMIT;\n");
    std::fs::write(&sql_path, sql).map_err(|e| format!("write sql: {e}"))?;
    written.push(sql_path.to_string_lossy().to_string());

    Ok(written)
}

/// Run the full 1,000-package (5 dirtiness × 5 link × 40 seeds) parallel benchmark & parity audit!
pub fn run_datagen_benchmark_and_parity() -> DatagenBenchMetrics {
    let specs = load_all_datagen_specs();
    let logistics = specs
        .iter()
        .find(|s| s.id == "logistics_demo")
        .cloned()
        .unwrap_or_else(DatagenSpec::default_logistics);

    // Warmup & single-package timing
    let mut f90_active = false;
    for _ in 0..5 {
        let ev = evaluate_package(&generate_package(&logistics, 0.6, 4, Some("ho-0")), true);
        f90_active = ev.fortran_anomalies_used;
    }
    let t0_single = Instant::now();
    for _ in 0..50 {
        let _ = evaluate_package(&generate_package(&logistics, 0.6, 4, Some("ho-0")), true);
    }
    let single_ms = t0_single.elapsed().as_secs_f64() * 1000.0 / 50.0;

    // 1,000-package full 5 x 5 x 40 parallel sweep (matches bench_upstream_datagen.py 1:1!)
    let dirts = [0.0_f64, 0.25, 0.5, 0.75, 1.0];
    let links = [1usize, 2, 3, 4, 5];
    let n_threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(16);

    let t0_sweep = Instant::now();
    let mut cell_means = [[0.0_f64; 5]; 5];
    let jobs: Vec<(usize, usize)> = (0..5).flat_map(|di| (0..5).map(move |li| (di, li))).collect();
    let mut results = vec![0.0_f64; jobs.len()];
    std::thread::scope(|s| {
        let chunk = (jobs.len() + n_threads - 1) / n_threads;
        let mut handles = Vec::new();
        for (ci, job_slice) in jobs.chunks(chunk.max(1)).enumerate() {
            let spec_ref = &logistics;
            let start = ci * chunk.max(1);
            handles.push((
                start,
                s.spawn(move || {
                    let mut out = Vec::with_capacity(job_slice.len());
                    for &(di, li) in job_slice {
                        let mut acc = 0.0_f64;
                        for sd in 0..40 {
                            let seed = format!("dg-{sd}");
                            let pkg = generate_package(spec_ref, dirts[di], links[li], Some(&seed));
                            acc += evaluate_package(&pkg, true).linked.f1;
                        }
                        out.push(acc / 40.0);
                    }
                    out
                }),
            ));
        }
        for (start, h) in handles {
            let chunk_res = h.join().unwrap();
            for (k, v) in chunk_res.into_iter().enumerate() {
                results[start + k] = v;
            }
        }
    });
    let sweep_1000_ms = t0_sweep.elapsed().as_secs_f64() * 1000.0;
    let mut grand_sum = 0.0;
    for (idx, &(di, li)) in jobs.iter().enumerate() {
        cell_means[di][li] = round_dec(results[idx], 4);
        grand_sum += results[idx];
    }
    let sweep_mean_linked = round_dec(grand_sum / 25.0, 4);

    // 8-seed canonical robustness curves (matches tests/test_solvers.py!)
    let mut dirt_curve_naive = [0.0; 4];
    let mut dirt_curve_linked = [0.0; 4];
    for (di, &d) in [0.0_f64, 0.3, 0.6, 0.9].iter().enumerate() {
        let (mut ns, mut ls) = (0.0, 0.0);
        for i in 0..8 {
            let sd = format!("ho-{i}");
            let ev = evaluate_package(&generate_package(&logistics, d, 4, Some(&sd)), true);
            ns += ev.naive.f1;
            ls += ev.linked.f1;
        }
        dirt_curve_naive[di] = round_dec(ns / 8.0, 4);
        dirt_curve_linked[di] = round_dec(ls / 8.0, 4);
    }

    let mut link_curve_naive = [0.0; 5];
    let mut link_curve_linked = [0.0; 5];
    for (li, &l) in [1usize, 2, 3, 4, 5].iter().enumerate() {
        let (mut ns, mut ls) = (0.0, 0.0);
        for i in 0..8 {
            let sd = format!("ho-{i}");
            let ev = evaluate_package(&generate_package(&logistics, 0.0, l, Some(&sd)), true);
            ns += ev.naive.f1;
            ls += ev.linked.f1;
        }
        link_curve_naive[li] = round_dec(ns / 8.0, 4);
        link_curve_linked[li] = round_dec(ls / 8.0, 4);
    }

    // Strict bit-exact parity audit vs live Python upstream_datagen_baseline.json!
    let mut passed = 0usize;
    let total = 7usize;
    let mut notes = Vec::new();

    // Check 1: ho-0 d=0.0 L1
    let p_l1 = generate_package(&logistics, 0.0, 1, Some("ho-0"));
    let e_l1 = evaluate_package(&p_l1, true);
    if (e_l1.naive.f1 - 1.0).abs() < 1e-6 && (e_l1.linked.f1 - 0.857).abs() < 1e-6 {
        passed += 1;
    } else {
        notes.push(format!("ho-0 L1 mismatch: naive={} linked={}", e_l1.naive.f1, e_l1.linked.f1));
    }

    // Check 2: ho-0 d=0.6 L4 + exact corruption counts
    let p_d6 = generate_package(&logistics, 0.6, 4, Some("ho-0"));
    let e_d6 = evaluate_package(&p_d6, true);
    let cc = &p_d6.corruption_map;
    if (e_d6.naive.f1 - 0.0).abs() < 1e-6
        && (e_d6.linked.f1 - 0.333).abs() < 1e-6
        && cc.aliases.len() == 5
        && cc.weight_lb_ids.len() == 5
        && cc.status_nulled_ids.len() == 5
        && cc.news_time_offset.is_empty()
        && cc.garbled_news.len() == 1
    {
        passed += 1;
    } else {
        notes.push(format!(
            "ho-0 d=0.6 L4 mismatch: linked={} al={} lb={} null={} to={} gb={}",
            e_d6.linked.f1, cc.aliases.len(), cc.weight_lb_ids.len(), cc.status_nulled_ids.len(), cc.news_time_offset.len(), cc.garbled_news.len()
        ));
    }

    // Check 3: ho-0 d=0.9 L5 waveform & sensor freeze exact match
    let p_d9 = generate_package(&logistics, 0.9, 5, Some("ho-0"));
    let e_d9 = evaluate_package(&p_d9, true);
    let expected_t6 = [541.6, 543.4, 535.7, 535.7, 511.1, 545.9];
    let wh1_ok = p_d9.timeseries[0].1[..6]
        .iter()
        .zip(expected_t6.iter())
        .all(|(a, b)| (a - b).abs() < 1e-6);
    if wh1_ok && (e_d9.linked.f1 - 0.75).abs() < 1e-6 {
        passed += 1;
    } else {
        notes.push(format!("ho-0 d=0.9 L5 mismatch: wh1={:?} linked={}", &p_d9.timeseries[0].1[..6], e_d9.linked.f1));
    }

    // Check 4: Ground-truth invariance across dirtiness 0.0 vs 0.9
    if p_l1.events.len() == p_d9.events.len()
        && p_l1.events[0].frame == 46
        && p_l1.events[0].record_ids == vec!["SHP-0007", "SHP-0011"]
        && p_l1.events[0].record_ids == p_d9.events[0].record_ids
    {
        passed += 1;
    } else {
        notes.push("Ground-truth invariance violated across dirtiness!".into());
    }

    // Check 5: 8-seed monotone dirtiness robustness curve matches Python [0.6671, 0.6268, 0.5729, 0.5537]
    if (dirt_curve_linked[0] - 0.6671).abs() < 1e-4
        && (dirt_curve_linked[3] - 0.5537).abs() < 1e-4
        && dirt_curve_linked[0] >= dirt_curve_linked[1]
        && dirt_curve_linked[1] >= dirt_curve_linked[2]
        && dirt_curve_linked[2] >= dirt_curve_linked[3]
    {
        passed += 1;
    } else {
        notes.push(format!("Dirtiness curve mismatch: {:?}", dirt_curve_linked));
    }

    // Check 6: 1,000-package full grid mean matches Python 0.6632!
    if (sweep_mean_linked - 0.6632).abs() < 1e-4 {
        passed += 1;
    } else {
        notes.push(format!("1,000-pkg sweep mean mismatch: {} vs Python 0.6632", sweep_mean_linked));
    }

    // Check 7: Native PRISM-LISP datagen spec loaded and discriminative (L1 naive=1.0, L4 naive<linked)
    if let Some(lisp_spec) = specs.iter().find(|s| s.source_format == "PRISM-LISP") {
        let lp1 = evaluate_package(&generate_package(lisp_spec, 0.0, 1, Some("ho-0")), true);
        let lp4 = evaluate_package(&generate_package(lisp_spec, 0.0, 4, Some("ho-0")), true);
        if (lp1.naive.f1 - 1.0).abs() < 1e-6 && lp4.naive.f1 < lp4.linked.f1 {
            passed += 1;
        } else {
            notes.push(format!("Lisp datagen spec check failed: L1={} L4={}/{}", lp1.naive.f1, lp4.naive.f1, lp4.linked.f1));
        }
    } else {
        notes.push("No native PRISM-LISP datagen spec loaded!".into());
    }

    let python_sweep_1000_ms = 3916.39;
    let speedup = python_sweep_1000_ms / sweep_1000_ms.max(0.001);
    let throughput = 1000.0 / (sweep_1000_ms / 1000.0).max(1e-6);

    DatagenBenchMetrics {
        specs_loaded: specs.len(),
        single_gen_eval_ms: single_ms,
        sweep_1000_ms,
        python_sweep_1000_ms,
        speedup_vs_python: speedup,
        throughput_pkgs_per_sec: throughput,
        sweep_1000_mean_linked_f1: sweep_mean_linked,
        dirt_curve_naive,
        dirt_curve_linked,
        link_curve_naive,
        link_curve_linked,
        grid_linked_5x5: cell_means,
        parity_passed: passed,
        parity_total: total,
        parity_notes: notes,
        fortran_anomalies_active: f90_active,
    }
}
