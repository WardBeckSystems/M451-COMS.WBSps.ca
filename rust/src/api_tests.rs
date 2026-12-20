// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The tests of the typed GET /api/coms reply (types.rs) and POST body (body.rs), XTM.WBSps.ca#22.
//!
//! - `same_json_as_before`: the typed reply gives the same JSON as the `json!` reply before it, so the faces do not
//!   change.
//! - `schema_is_current`: schema/coms.schema.json is the schema of the reply now. A change to types.rs fails it until
//!   the file is written again: `WBS_SCHEMA_BLESS=1 cargo test -p wbs-coms schema_is_current`, then commit the file and
//!   run `node tools/gen-types.mjs` in the XTM.
//! - `typed_body_parses_back`, `parse_is_loose_and_post_is_whole`, `post_schema_is_current`: the same for the POST
//!   body.

use super::*;

/// Gives the reply of state `g` as the `json!` code gave it before types.rs (kept here word for word).
///
/// Why: `same_json_as_before` compares the typed reply with it.
fn json_before(g: &Coms) -> Value {
    let xp: Map<String, Value> = SOURCES
        .iter()
        .flat_map(|s| DESTS.iter().map(move |d| (*s, *d)))
        .map(|(s, d)| { let x = g.crosspoint(s, d); (format!("{s}>{d}"), json!({"on": x.on, "db": x.decibels})) })
        .collect();
    let rx: Map<String, Value> = RECEIVER_SLOTS
        .iter()
        .map(|k| (k.to_string(), json!({"flow": g.receivers.get(*k).cloned().unwrap_or_default(), "label": g.labels.get(*k).cloned().unwrap_or_default()})))
        .collect();
    let m = |p: &BTreeMap<String, f64>, keys: &[&str]| keys.iter().map(|k| (k.to_string(), json!(dbfs(*p.get(*k).unwrap_or(&0.0))))).collect::<Map<String, Value>>();
    json!({
        "sources": &SOURCES[..], "dests": &DESTS[..], "rx_slots": &RECEIVER_SLOTS[..], "hw_inputs": hw_inputs(),
        "rx": rx, "op_talk": g.operator_talk, "prod_talk": g.producer_talk, "slate": g.slate,
        "threshold_db": g.threshold_decibels, "level_db": g.level_decibels, "gr_db": (g.gain_reduction_decibels * 10.0).round() / 10.0,
        "xp": xp,
        "ifb_inputs": IFB_BUSES.iter().chain(SOURCES.iter()).collect::<Vec<_>>(),
        "ifb": g.ifb.iter().enumerate().map(|(i, f)| json!({"n": i + 1, "bus": f.order[0], "order": f.order, "depth_db": f.depth_decibels,
            "open": f.hold.iter().map(|h| *h > 0.0).collect::<Vec<_>>(), "live": f.live.map(|j| j + 1), "keyed": f.live.is_some(),
            "flow": flow_id(&format!("ifb{}", i + 1)), "dbfs": dbfs(g.ifb_peak[i]),
            "ret": g.receivers.get(&format!("ret{}", i + 1)).cloned().unwrap_or_default(), "ret_dbfs": dbfs(g.return_peak[i])})).collect::<Vec<_>>(),
        "stn": g.turrets.iter().enumerate().map(|(i, t)| json!({"n": i + 1, "mic": t.microphone_on, "talkback": t.talkback, "flick": t.flick.now(), "open": t.open(),
            "spk_db": t.speaker_decibels, "hs_l_db": t.headset_left_decibels, "hs_r_db": t.headset_right_decibels, "dim_db": t.dim_decibels, "dimmed": t.dim_gain < 0.999,
            "flow": flow_id(&format!("stn{}", i + 1)), "dbfs": dbfs(t.peak),
            "rx": g.receivers.get(&format!("stn{}", i + 1)).cloned().unwrap_or_default(), "mic_flow": flow_id(&format!("mic{}", i + 1)),
            "chain": (0..CHAIN.len()).map(|k| chain_module(i + 1, k)).collect::<Vec<_>>(), "chain_live": t.chain_live,
            "program": on_program(&flow_id(&format!("mic{}", i + 1)))})).collect::<Vec<_>>(),
        "kinds": KINDS,
        "src_dbfs": m(&g.source_peak, &SOURCES), "dst_dbfs": m(&g.destination_peak, &DESTS),
        "router": ROUTER.iter().map(|(k, f)| (k.to_string(), json!(f))).collect::<Map<String, Value>>(),
        "flows": DESTS.iter().filter(|d| own_flow(d) || d.starts_with("STN")).map(|d| (d.to_string(), json!(flow_id(d)))).collect::<Map<String, Value>>(),
        "ab": &g.ab,
        "error": g.errors.join("; "),
    })
}

/// Checks that the typed reply is the same JSON text (keys, order, numbers) as before, for a new state and a changed
/// one.
#[test]
fn same_json_as_before() {
    let mut g = Coms::new();
    let text = |g: &Coms| (serde_json::to_string(&g.reply(&Outside::read())).unwrap(), serde_json::to_string(&json_before(g)).unwrap());
    let (now, before) = text(&g);
    assert_eq!(now, before);
    g.receivers.insert("stn3".into(), "wbs-mic".into());
    g.labels.insert("stn3".into(), "MIC".into());
    g.receivers.insert("ret2".into(), "wbs-ret".into());
    g.crosspoints.insert(("TALK".into(), "TB3".into()), Crosspoint { on: true, decibels: -6.0 });
    g.ifb[1].live = Some(2);
    g.ifb[1].hold[2] = 10.0;
    g.ifb_peak[1] = 0.5;
    g.turrets[4].talkback = true;
    g.turrets[4].dim_gain = 0.1;
    g.source_peak.insert("TALK".into(), 0.25);
    g.destination_peak.insert("TB3".into(), 0.125);
    g.gain_reduction_decibels = -3.26;
    g.ab.insert("pnl2".into(), "B");
    g.errors = vec!["one".into(), "two".into()];
    let (now, before) = text(&g);
    assert_eq!(now, before);
}

/// Checks that schema/coms.schema.json is the JSON Schema of the reply now (`WBS_SCHEMA_BLESS=1` writes it).
///
/// Why: the XTM makes the TypeScript types of the faces from this file; a change here that is not committed would
/// leave the faces on the old types.
#[test]
fn schema_is_current() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/coms.schema.json");
    let now = serde_json::to_string_pretty(&schemars::schema_for!(types::Coms)).unwrap() + "\n";
    if std::env::var("WBS_SCHEMA_BLESS").is_ok_and(|v| v == "1") {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &now).unwrap();
        return;
    }
    let stored = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(stored == now, "{} is not the schema of the reply now: WBS_SCHEMA_BLESS=1 cargo test -p wbs-coms schema_is_current, then node tools/gen-types.mjs in the XTM", path.display());
}

/// Checks that a typed POST body with every key, as JSON, parses back to itself: every key of the schema is read by
/// `parse`.
///
/// Why: `post` applies only what `parse` gives. A key renamed in body.rs but not in `parse` (or the other way) would
/// be dropped without an error; this test fails on it.
#[test]
fn typed_body_parses_back() {
    use body::*;
    let ifb = |i| ComsPost { ifb: Some(i), ..Default::default() };
    let bodies = [
        ComsPost {
            rx: Some([("op".to_string(), "wbs-test".to_string()), ("prod".to_string(), String::new())].into_iter().collect()),
            op_talk: Some(true),
            prod_talk: Some(false),
            slate: Some(true),
            threshold_db: Some(-30.0),
            level_db: Some(5.0),
            xp: Some(XpSet { src: "TALK".into(), dst: "TB3".into(), on: Some(true), db: Some(-6.0) }),
            all: Some(false),
            ifb: Some(IfbSet { n: 8, order: Some(vec!["TB1".into(), "PARTY".into(), String::new()]), slot: Some(5), input: Some("TB4".into()), bus: Some("TB2".into()), depth_db: Some(-12.0) }),
            stn: Some(StnSet { n: 8, mic: Some(true), talkback: Some(false), flick: Some(true), spk_db: Some(-3.0), hs_l_db: Some(-4.0), hs_r_db: Some(-5.0), dim_db: Some(-9.0) }),
            ndi_line: Some(NdiLineSet { n: 2, on: true, source: Some("FAR (NDI 1)".into()) }),
        },
        ComsPost { ndi_line: Some(NdiLineSet { n: 1, on: false, source: None }), ..Default::default() },
        ifb(IfbSet { n: 1, depth_db: Some(0.0), ..Default::default() }),
        ComsPost::default(),
    ];
    for b in bodies {
        let Value::Object(d) = serde_json::to_value(&b).unwrap() else { panic!("{b:?} is not an object") };
        assert_eq!(body::parse(&d).unwrap(), b, "{d:?}");
    }
}

/// Checks that `parse` stays as loose as `post` was (switches truthy, levels clamped, names in capitals) and that a
/// body with a bad key changes nothing.
///
/// Why: the parameters of IS-07, IS-12 and LOGIC send 1 / 0; before, a bad `stn` left the `xp` of the same body done.
#[test]
fn parse_is_loose_and_post_is_whole() {
    use body::*;
    let p = |v: Value| body::parse(v.as_object().unwrap());
    let b = p(json!({"slate": 1, "level_db": 99, "xp": {"src": "line2", "dst": "party", "on": "on"}, "stn": {"n": 2, "dim_db": 5}})).unwrap();
    assert_eq!(b.slate, Some(true));
    assert_eq!(b.level_db, Some(10.0));
    assert_eq!(b.xp, Some(XpSet { src: "LINE2".into(), dst: "PARTY".into(), on: Some(true), db: None }));
    assert_eq!(b.stn.unwrap().dim_db, Some(0.0));
    assert!(p(json!({"rx": {"nowhere": "x"}})).unwrap_err().starts_with("no receiver 'nowhere'"));
    assert_eq!(p(json!({"ifb": {"n": 9}})).unwrap_err(), format!("ifb.n must be 1 … {IFBS}"));
    assert_eq!(p(json!({"ifb": {"n": 1, "input": "TB1"}})).unwrap_err(), format!("ifb.slot must be 1 … {IFB_ORDER}"));
    assert_eq!(p(json!({"stn": {"n": 1, "spk_db": "loud"}})).unwrap_err(), "spk_db must be a number");
    assert!(p(json!({"ndi_line": {"n": 2}, "rx": {"line2": "x"}})).unwrap_err().contains("send it alone"));
    // A bad stn in the same body: the crosspoint is not set.
    let mut d = Map::new();
    d.insert("xp".into(), json!({"src": "LINE7", "dst": "LINE6", "on": true}));
    d.insert("stn".into(), json!({"n": 0}));
    assert!(post(&d).is_err());
    assert!(!lock(state()).crosspoint("LINE7", "LINE6").on);
}

/// Checks that schema/coms-post.schema.json is the JSON Schema of the POST body now (`WBS_SCHEMA_BLESS=1` writes it).
///
/// Why: the XTM makes the TypeScript type of the faces' `set` from this file.
#[test]
fn post_schema_is_current() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/coms-post.schema.json");
    // A key not sent is no change, and null is not a value: an Option is its type alone, not [T, null].
    let gen = schemars::gen::SchemaSettings::draft07().with(|s| s.option_add_null_type = false).into_generator();
    let now = serde_json::to_string_pretty(&gen.into_root_schema_for::<body::ComsPost>()).unwrap() + "\n";
    if std::env::var("WBS_SCHEMA_BLESS").is_ok_and(|v| v == "1") {
        std::fs::write(&path, &now).unwrap();
        return;
    }
    let stored = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(stored == now, "{} is not the schema of the POST body now: WBS_SCHEMA_BLESS=1 cargo test -p wbs-coms post_schema_is_current, then node tools/gen-types.mjs in the XTM", path.display());
}
