//! Domain-agnostic Semantic Spec model (`UI = f(spec)`) supporting BOTH
//! upstream JSON specs (`infra_monitoring.json`, `library_catalog.json`) AND
//! native PRISM-LISP S-expression specs (`energy_grid.lisp`), plus exact
//! deterministic SHA-256 data & graph synthesis matching Python `data_synth.py`.

use crate::deterministic::{IntBuf, round_dec, unit_parts};
use crate::lisp_engine::{SExpr, parse_sexprs};
use serde::Deserialize;
use std::collections::HashMap;
use std::f64::consts::TAU;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub struct ThresholdSpec {
    pub warn: Option<f64>,
    pub limit: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DynamicsSpec {
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default = "default_rate")]
    pub rate: f64,
    #[serde(default)]
    pub trend: f64,
    #[serde(default = "default_vol")]
    pub volatility: f64,
}

fn default_model() -> String { "mean_revert".into() }
fn default_rate() -> f64 { 0.15 }
fn default_vol() -> f64 { 0.12 }

impl Default for DynamicsSpec {
    fn default() -> Self {
        Self { model: default_model(), rate: default_rate(), trend: 0.0, volatility: default_vol() }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct AttrSpec {
    pub name: String,
    pub label: String,
    #[serde(default)]
    pub label_en: Option<String>,
    pub semantic_type: String,
    #[serde(default)]
    pub prefix: Option<String>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub values: Vec<String>,
    #[serde(default)]
    pub range: Option<[f64; 2]>,
    #[serde(default)]
    pub points: Option<usize>,
    #[serde(default)]
    pub threshold: Option<ThresholdSpec>,
    #[serde(default)]
    pub evolves: bool,
    #[serde(default)]
    pub drift: Option<f64>,
    #[serde(default)]
    pub dynamics: Option<DynamicsSpec>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EntitySpec {
    #[serde(rename = "type")]
    pub etype: String,
    pub label: String,
    #[serde(default)]
    pub label_en: Option<String>,
    #[serde(default)]
    pub icon: String,
    #[serde(default = "default_count")]
    pub count: usize,
    pub attributes: Vec<AttrSpec>,
}

fn default_count() -> usize { 5 }

#[derive(Debug, Clone, Deserialize)]
pub struct RelationSpec {
    pub from: String,
    pub predicate: String,
    pub to: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ViewSpec {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub title_en: Option<String>,
    pub entity: String,
    pub layout: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TemporalSpec {
    #[serde(default = "default_frames")]
    pub frames: usize,
    #[serde(default)]
    pub now: usize,
    #[serde(default = "default_step")]
    pub step: String,
}

fn default_frames() -> usize { 1 }
fn default_step() -> String { "frame".into() }

impl Default for TemporalSpec {
    fn default() -> Self {
        Self { frames: 1, now: 0, step: "frame".into() }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct DomainSpec {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub title_en: Option<String>,
    #[serde(default)]
    pub version: String,
    #[serde(default = "default_accent")]
    pub accent: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub temporal: TemporalSpec,
    pub entities: Vec<EntitySpec>,
    #[serde(default)]
    pub relations: Vec<RelationSpec>,
    #[serde(default)]
    pub views: Vec<ViewSpec>,
    #[serde(skip)]
    pub source_format: String,
}

fn default_accent() -> String { "#2f7d9a".into() }

impl DomainSpec {
    pub fn from_json_str(s: &str) -> Result<Self, String> {
        let mut spec: Self = serde_json::from_str(s).map_err(|e| format!("JSON spec error: {e}"))?;
        spec.source_format = "JSON".into();
        Ok(spec)
    }

    pub fn from_lisp_str(src: &str) -> Result<Self, String> {
        let forms = parse_sexprs(src)?;
        let root = forms.first().and_then(SExpr::as_list).ok_or("missing (defspec ...)")?;
        if root.len() < 2 || root[0].as_sym() != Some("defspec") {
            return Err("Lisp spec must start with (defspec <id> ...)".into());
        }
        let id = root[1].as_str().ok_or("spec id must be symbol/string")?.to_string();
        let mut spec = DomainSpec {
            id,
            title: String::new(),
            title_en: None,
            version: "1.0.0".into(),
            accent: "#10b981".into(),
            description: String::new(),
            temporal: TemporalSpec::default(),
            entities: Vec::new(),
            relations: Vec::new(),
            views: Vec::new(),
            source_format: "PRISM-LISP".into(),
        };

        for clause in &root[2..] {
            let Some(cl) = clause.as_list() else { continue };
            let Some(tag) = cl.first().and_then(SExpr::as_sym) else { continue };
            match tag {
                "title" => spec.title = cl.get(1).and_then(SExpr::as_str).unwrap_or("").into(),
                "title-en" => spec.title_en = cl.get(1).and_then(SExpr::as_str).map(str::to_string),
                "version" => spec.version = cl.get(1).and_then(SExpr::as_str).unwrap_or("1.0").into(),
                "accent" => spec.accent = cl.get(1).and_then(SExpr::as_str).unwrap_or("#10b981").into(),
                "description" => spec.description = cl.get(1).and_then(SExpr::as_str).unwrap_or("").into(),
                "temporal" => {
                    for sub in &cl[1..] {
                        if let Some(sl) = sub.as_list() {
                            match sl.first().and_then(SExpr::as_sym) {
                                Some("frames") => spec.temporal.frames = sl.get(1).and_then(SExpr::as_num).unwrap_or(1.0) as usize,
                                Some("now") => spec.temporal.now = sl.get(1).and_then(SExpr::as_num).unwrap_or(0.0) as usize,
                                Some("step") => spec.temporal.step = sl.get(1).and_then(SExpr::as_str).unwrap_or("frame").into(),
                                _ => {}
                            }
                        }
                    }
                }
                "entity" => spec.entities.push(parse_lisp_entity(cl)?),
                "relation" if cl.len() == 4 => {
                    spec.relations.push(RelationSpec {
                        from: cl[1].as_str().unwrap_or("").into(),
                        predicate: cl[2].as_str().unwrap_or("related_to").into(),
                        to: cl[3].as_str().unwrap_or("").into(),
                    });
                }
                "view" if cl.len() >= 2 => {
                    let mut v = ViewSpec {
                        id: cl[1].as_str().unwrap_or("view").into(),
                        title: String::new(),
                        title_en: None,
                        entity: String::new(),
                        layout: "cards".into(),
                    };
                    for sub in &cl[2..] {
                        if let Some(sl) = sub.as_list() {
                            match sl.first().and_then(SExpr::as_sym) {
                                Some("title") => v.title = sl.get(1).and_then(SExpr::as_str).unwrap_or("").into(),
                                Some("title-en") => v.title_en = sl.get(1).and_then(SExpr::as_str).map(str::to_string),
                                Some("entity") => v.entity = sl.get(1).and_then(SExpr::as_str).unwrap_or("").into(),
                                Some("layout") => v.layout = sl.get(1).and_then(SExpr::as_str).unwrap_or("cards").into(),
                                _ => {}
                            }
                        }
                    }
                    spec.views.push(v);
                }
                _ => {}
            }
        }
        Ok(spec)
    }

    pub fn accent_rgb(&self) -> [u8; 3] {
        let hex = self.accent.trim_start_matches('#');
        if hex.len() == 6 {
            if let (Ok(r), Ok(g), Ok(b)) = (
                u8::from_str_radix(&hex[0..2], 16),
                u8::from_str_radix(&hex[2..4], 16),
                u8::from_str_radix(&hex[4..6], 16),
            ) {
                return [r, g, b];
            }
        }
        [47, 125, 154]
    }
}

fn parse_lisp_entity(cl: &[SExpr]) -> Result<EntitySpec, String> {
    let etype = cl.get(1).and_then(SExpr::as_str).ok_or("entity missing type")?.to_string();
    let mut e = EntitySpec {
        etype,
        label: String::new(),
        label_en: None,
        icon: "●".into(),
        count: 5,
        attributes: Vec::new(),
    };
    for sub in &cl[2..] {
        let Some(sl) = sub.as_list() else { continue };
        match sl.first().and_then(SExpr::as_sym) {
            Some("label") => e.label = sl.get(1).and_then(SExpr::as_str).unwrap_or("").into(),
            Some("label-en") => e.label_en = sl.get(1).and_then(SExpr::as_str).map(str::to_string),
            Some("icon") => e.icon = sl.get(1).and_then(SExpr::as_str).unwrap_or("●").into(),
            Some("count") => e.count = sl.get(1).and_then(SExpr::as_num).unwrap_or(5.0) as usize,
            Some("attr") => e.attributes.push(parse_lisp_attr(sl)?),
            _ => {}
        }
    }
    Ok(e)
}

fn parse_lisp_attr(sl: &[SExpr]) -> Result<AttrSpec, String> {
    let name = sl.get(1).and_then(SExpr::as_str).ok_or("attr missing name")?.to_string();
    let mut a = AttrSpec {
        name,
        label: String::new(),
        label_en: None,
        semantic_type: "metric".into(),
        prefix: None,
        unit: None,
        values: Vec::new(),
        range: None,
        points: None,
        threshold: None,
        evolves: false,
        drift: None,
        dynamics: None,
    };
    for sub in &sl[2..] {
        let Some(p) = sub.as_list() else { continue };
        match p.first().and_then(SExpr::as_sym) {
            Some("label") => a.label = p.get(1).and_then(SExpr::as_str).unwrap_or("").into(),
            Some("label-en") => a.label_en = p.get(1).and_then(SExpr::as_str).map(str::to_string),
            Some("type") => a.semantic_type = p.get(1).and_then(SExpr::as_str).unwrap_or("metric").into(),
            Some("prefix") => a.prefix = p.get(1).and_then(SExpr::as_str).map(str::to_string),
            Some("unit") => a.unit = p.get(1).and_then(SExpr::as_str).map(str::to_string),
            Some("values") => {
                if let Some(vs) = p.get(1).and_then(SExpr::as_list) {
                    a.values = vs.iter().filter_map(SExpr::as_str).map(str::to_string).collect();
                }
            }
            Some("range") if p.len() >= 3 => {
                a.range = Some([p[1].as_num().unwrap_or(0.0), p[2].as_num().unwrap_or(100.0)]);
            }
            Some("points") => a.points = p.get(1).and_then(SExpr::as_num).map(|v| v as usize),
            Some("evolves") => a.evolves = p.get(1).and_then(SExpr::as_bool).unwrap_or(true),
            Some("drift") => a.drift = p.get(1).and_then(SExpr::as_num),
            Some("threshold") => {
                let mut th = ThresholdSpec { warn: None, limit: None };
                for ts in &p[1..] {
                    if let Some(tl) = ts.as_list() {
                        match tl.first().and_then(SExpr::as_sym) {
                            Some("warn") => th.warn = tl.get(1).and_then(SExpr::as_num),
                            Some("limit") => th.limit = tl.get(1).and_then(SExpr::as_num),
                            _ => {}
                        }
                    }
                }
                a.threshold = Some(th);
            }
            Some("dynamics") => {
                let mut d = DynamicsSpec::default();
                for ds in &p[1..] {
                    if let Some(dl) = ds.as_list() {
                        match dl.first().and_then(SExpr::as_sym) {
                            Some("model") => d.model = dl.get(1).and_then(SExpr::as_str).unwrap_or("mean_revert").into(),
                            Some("rate") => d.rate = dl.get(1).and_then(SExpr::as_num).unwrap_or(0.15),
                            Some("trend") => d.trend = dl.get(1).and_then(SExpr::as_num).unwrap_or(0.0),
                            Some("volatility") => d.volatility = dl.get(1).and_then(SExpr::as_num).unwrap_or(0.12),
                            _ => {}
                        }
                    }
                }
                a.dynamics = Some(d);
            }
            _ => {}
        }
    }
    Ok(a)
}

pub fn load_all_specs() -> Vec<DomainSpec> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("specs");
    let mut specs = Vec::new();
    for fname in ["infra_monitoring.json", "library_catalog.json", "energy_grid.lisp"] {
        let p = base.join(fname);
        if let Ok(txt) = std::fs::read_to_string(&p) {
            let parsed = if fname.ends_with(".lisp") {
                DomainSpec::from_lisp_str(&txt)
            } else {
                DomainSpec::from_json_str(&txt)
            };
            if let Ok(sp) = parsed {
                specs.push(sp);
            }
        }
    }
    specs
}

// ============================================================================
// Exact Deterministic Synthesis (Byte-Identical to Python `data_synth.py`)
// ============================================================================
#[derive(Debug, Clone)]
pub enum SynthValue {
    Text(String),
    Number(f64),
    Series(Vec<f64>),
}

impl SynthValue {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            SynthValue::Number(v) => Some(*v),
            SynthValue::Series(xs) => xs.last().copied(),
            _ => None,
        }
    }
    pub fn as_display(&self) -> String {
        match self {
            SynthValue::Text(s) => s.clone(),
            SynthValue::Number(v) => format!("{v:.2}"),
            SynthValue::Series(xs) => {
                if let Some(last) = xs.last() {
                    format!("{last:.2}")
                } else {
                    "—".into()
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct EntityRow {
    pub id: String,
    pub entity_type: String,
    pub values: HashMap<String, SynthValue>,
}

#[derive(Debug, Clone)]
pub struct GraphEdge {
    pub from: String,
    pub to: String,
    pub predicate: String,
}

#[derive(Debug, Clone)]
pub struct SynthGraph {
    pub nodes: Vec<EntityRow>,
    pub edges: Vec<GraphEdge>,
}

fn attr_drift(attr: &AttrSpec) -> f64 {
    if !attr.evolves {
        return 0.0;
    }
    if let Some(d) = attr.drift {
        return d.clamp(0.0, 1.0);
    }
    match attr.semantic_type.as_str() {
        "status" | "category" => 0.8,
        "text" => 1.0,
        _ => 0.3,
    }
}

fn wiggle(frame: i64, spec_id: &str, etype: &str, idx_s: &str, aname: &str) -> f64 {
    let f1 = 0.03 + 0.09 * unit_parts(&[spec_id, etype, idx_s, aname, "wf1"]);
    let p1 = unit_parts(&[spec_id, etype, idx_s, aname, "wp1"]);
    let f2 = 0.13 + 0.17 * unit_parts(&[spec_id, etype, idx_s, aname, "wf2"]);
    let p2 = unit_parts(&[spec_id, etype, idx_s, aname, "wp2"]);
    let main = (TAU * (f1 * frame as f64 + p1)).sin();
    let ripple = 0.3 * (TAU * (f2 * frame as f64 + p2)).sin();
    (main + ripple) / 1.3
}

fn evolve_unit(frame: i64, drift: f64, spec_id: &str, etype: &str, idx_s: &str, aname: &str) -> f64 {
    let base = unit_parts(&[spec_id, etype, idx_s, aname]);
    if drift <= 0.0 {
        return base;
    }
    let centered = 0.5 + (base - 0.5) * (1.0 - drift);
    (centered + drift * wiggle(frame, spec_id, etype, idx_s, aname)).clamp(0.0, 1.0)
}

pub fn synth_value(attr: &AttrSpec, spec_id: &str, etype: &str, idx: usize, frame: i64) -> SynthValue {
    let idx_buf = IntBuf::new(idx as i64);
    let idx_s = idx_buf.as_str();
    let drift = attr_drift(attr);

    match attr.semantic_type.as_str() {
        "identifier" => {
            let pfx = attr.prefix.as_deref().unwrap_or("E");
            SynthValue::Text(format!("{pfx}-{:03}", idx + 1))
        }
        "category" | "status" => {
            if attr.values.is_empty() {
                return SynthValue::Text("—".into());
            }
            let u = evolve_unit(frame, drift, spec_id, etype, idx_s, &attr.name);
            let k = ((u * attr.values.len() as f64) as usize) % attr.values.len();
            SynthValue::Text(attr.values[k].clone())
        }
        "metric" | "gauge" => {
            let [lo, hi] = attr.range.unwrap_or([0.0, 100.0]);
            let u = evolve_unit(frame, drift, spec_id, etype, idx_s, &attr.name);
            SynthValue::Number(round_dec(lo + (hi - lo) * u, 2))
        }
        "timeseries" => {
            let [lo, hi] = attr.range.unwrap_or([0.0, 100.0]);
            let points = attr.points.unwrap_or(24);
            let base = lo + (hi - lo) * (0.3 + 0.4 * unit_parts(&[spec_id, etype, idx_s, &attr.name, "base"]));
            let amp = (hi - lo) * 0.22 * (0.5 + unit_parts(&[spec_id, etype, idx_s, &attr.name, "amp"]));
            let period = (points / 3).max(2) as f64;
            let end = if drift > 0.0 { frame } else { points as i64 - 1 };
            let mut series = Vec::with_capacity(points);
            for t in (end - points as i64 + 1)..=end {
                let tb = IntBuf::new(t);
                let wave = base + amp * (TAU * (t as f64) / period).sin();
                let jitter = (hi - lo) * 0.08 * (unit_parts(&[spec_id, etype, idx_s, &attr.name, tb.as_str()]) - 0.5);
                series.push(round_dec((wave + jitter).clamp(lo, hi), 2));
            }
            SynthValue::Series(series)
        }
        "text" => {
            let phrases = ["巡检正常", "待复核", "已校准", "信号偶发抖动", "等待备件"];
            let u = evolve_unit(frame, drift, spec_id, etype, idx_s, &attr.name);
            let k = ((u * phrases.len() as f64) as usize) % phrases.len();
            SynthValue::Text(phrases[k].to_string())
        }
        _ => SynthValue::Text("—".into()),
    }
}

pub fn synth_entity_rows(entity: &EntitySpec, spec_id: &str, frame: i64) -> Vec<EntityRow> {
    let mut rows = Vec::with_capacity(entity.count);
    for idx in 0..entity.count {
        let mut values = HashMap::with_capacity(entity.attributes.len());
        for attr in &entity.attributes {
            values.insert(attr.name.clone(), synth_value(attr, spec_id, &entity.etype, idx, frame));
        }
        rows.push(EntityRow {
            id: format!("{}-{:03}", entity.etype, idx + 1),
            entity_type: entity.etype.clone(),
            values,
        });
    }
    rows
}

pub fn synth_graph(spec: &DomainSpec, frame: i64) -> SynthGraph {
    let mut by_type: HashMap<String, Vec<EntityRow>> = HashMap::new();
    let mut nodes = Vec::new();
    for entity in &spec.entities {
        let rows = synth_entity_rows(entity, &spec.id, frame);
        nodes.extend(rows.iter().cloned());
        by_type.insert(entity.etype.clone(), rows);
    }
    let mut edges = Vec::new();
    for rel in &spec.relations {
        let (Some(from_rows), Some(to_rows)) = (by_type.get(&rel.from), by_type.get(&rel.to)) else {
            continue;
        };
        if to_rows.is_empty() {
            continue;
        }
        for fr in from_rows {
            let u = unit_parts(&[&spec.id, "edge", &rel.predicate, &fr.id]);
            let j = ((u * to_rows.len() as f64) as usize) % to_rows.len();
            edges.push(GraphEdge {
                from: fr.id.clone(),
                to: to_rows[j].id.clone(),
                predicate: rel.predicate.clone(),
            });
        }
    }
    SynthGraph { nodes, edges }
}
