;; ============================================================================
;; Domain C: Microgrid & Energy Storage Cockpit — Authored Natively in PRISM-LISP!
;; Demonstrates zero-code UI = f(spec) refraction from Homoiconic S-Expressions,
;; unified with upstream JSON specs (infra_monitoring.json, library_catalog.json).
;; ============================================================================

(defspec energy_grid
  (title "微电网储能驾驶舱")
  (title-en "Microgrid & Storage Cockpit (Lisp Spec)")
  (version "2.0.0")
  (accent "#10b981")
  (description "领域 C（PRISM-LISP 原生 spec）：分布式微电网与飞轮储能。与 JSON 领域共享同一套 UI=f(spec) 引擎。")
  (temporal (frames 40) (now 28) (step "15min"))

  (entity substation
    (label "变电站")
    (label-en "Substation")
    (icon "⚡")
    (count 7)
    (attr code (label "编号") (type identifier) (prefix "GRID"))
    (attr zone (label "片区") (type category) (values ("北区" "东港" "临空" "工业园")))
    (attr load_mw (label "母线负荷") (type metric) (unit "MW") (range 15 140) (evolves true) (drift 0.32))
    (attr thermal_c (label "绕组温升") (type gauge) (unit "°C") (range 25 115)
          (threshold (warn 82) (limit 95))
          (evolves true) (drift 0.36)
          (dynamics (model mean_revert) (rate 0.22) (trend 0.018) (volatility 0.09)))
    (attr state (label "运行态") (type status) (values ("normal" "warning" "critical")) (evolves true))
    (attr freq_hz (label "电网频偏") (type timeseries) (unit "mHz") (range -120 120) (points 24) (threshold (limit 80)) (evolves true)))

  (entity inverter
    (label "逆变器")
    (label-en "Inverter")
    (icon "🔋")
    (count 12)
    (attr unit_id (label "机组") (type identifier) (prefix "INV"))
    (attr mode (label "模式") (type category) (values ("构网" "跟网" "调频" "黑启动")))
    (attr health (label "状态") (type status) (values ("ok" "degraded" "fault")) (evolves true))
    (attr soc_pct (label "荷电状态") (type metric) (unit "%") (range 10 100) (evolves true) (drift 0.35))
    (attr note (label "巡检记录") (type text) (evolves true)))

  (relation inverter feeds substation)

  (view substations (title "变电站总览") (title-en "Substations") (entity substation) (layout cards))
  (view inverters   (title "储能逆变器") (title-en "Inverters")   (entity inverter)   (layout table)))
