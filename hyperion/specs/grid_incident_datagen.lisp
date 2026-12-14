;; PRISM-DATAGEN Native Homoiconic PRISM-LISP Domain Spec
;; Zero engine code changes: declares a complete cross-source microgrid outage dataset
;; with pre-embedded causal ground truth (weather/grid event -> substation load dip -> affected feeders).

(defdatagen grid_incident_datagen
  (title "微电网故障跨源数据包 (PRISM-LISP Spec)")
  (title_en "Microgrid Outage Cross-Source Package (Lisp Spec)")
  (seed "grid_incident_datagen")
  (scenario "event_anomaly_delay")
  (params
    (hubs 3)
    (agents 4)
    (records 24)
    (frames 60)
    (news_events 8)
    (ground_truth_events 2)
    (delay_window 4))
  (regions "临空" "东港" "工业园")
  (ports "1号变电站" "2号储能站" "3号联络站")
  (hub (prefix "SUB") (id_width 3) (name_suffix "主站"))
  (agent (prefix "OP") (id_width 3) (names "华东调度" "绿能运维" "储能巡检" "电网应急"))
  (record (prefix "FDR") (id_width 4) (label "馈线") (measure_field "load_kw") (min 80) (max 950) (unit "kW"))
  (metric (name "bus_output") (min 220) (max 880))
  (status (initial "online") (affected "tripped") (settle_high "stable") (settle_low "online") (settle_threshold 0.3))
  (events "雷暴跳闸" "线路检修")
  (news
    (l1 "{kind}触发 {hub_id}({hub_name}) 保护动作;受影响{record_label}:{ids}。")
    (l2 "{kind}波及『{region}{name_suffix}』母线,多条馈线跳闸。")
    (l3 "{kind}袭{region},约第 {frame} 帧前后片区供电受限。")
    (l4 "第 {frame} 帧前后,某变电站因{kind}保护动作,母线出力骤降。")
    (l5 "{kind}逼近{port}供区,电网预计限载运行。")
    (distractor "{region}近日{kind},电网稳态运行暂未受影响。"))
  (roles
    (hub_store "substations")
    (agent_store "operators")
    (record_store "feeders")
    (metric_store "bus_output")
    (record_hub_fk "substation_id")
    (record_agent_fk "operator_id")
    (record_frame "switch_frame")
    (record_status "status")
    (record_ids_field "feeder_ids")
    (affected_status "tripped")))
