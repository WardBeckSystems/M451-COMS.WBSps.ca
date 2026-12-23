// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The tests of the typed GET /api/coms reply (types.rs) and POST body (body.rs), XTM.WBSps.ca#22.
//!
//! - `same_json_as_before`: the typed reply gives the same JSON (JavaScript Object Notation) as the `json!` reply before it, so the faces do not
//!   change.
//! - `schema_is_current`: schema/coms.schema.json is the schema of the reply now. A change to types.rs fails it until
//!   the file is written again: `WBS_SCHEMA_BLESS=1 cargo test -p wbs-coms schema_is_current`, then commit the file and
//!   run `node tools/gen-types.mjs` in the XTM (Ward-Beck XTM console).
//! - `typed_body_parses_back`, `parse_is_loose_and_post_is_whole`, `post_schema_is_current`: the same for the POST
//!   body.

use super::*;

/// Gives the reply of state `g` as the `json!` code gave it before types.rs (kept here word for word).
///
/// Why: `same_json_as_before` compares the typed reply with it.
fn json_before(coms: &Coms) -> Value {
    let crosspoints: Map<String, Value> = SOURCES
        .iter()
        .flat_map(|source| DESTINATIONS.iter().map(move |destination| (*source, *destination)))
        .map(|(source, destination)| { let crosspoint = coms.crosspoint(source, destination); (format!("{source}>{destination}"), json!({"on": crosspoint.on, "db": crosspoint.decibels})) })
        .collect();
    let receivers: Map<String, Value> = RECEIVER_SLOTS
        .iter()
        .map(|slot| (slot.to_string(), json!({"flow": coms.receivers.get(*slot).cloned().unwrap_or_default(), "label": coms.labels.get(*slot).cloned().unwrap_or_default()})))
        .collect();
    let meter_levels = |peaks: &BTreeMap<String, f64>, keys: &[&str]| keys.iter().map(|slot| (slot.to_string(), json!(dbfs(*peaks.get(*slot).unwrap_or(&0.0))))).collect::<Map<String, Value>>();
    json!({
        "sources": &SOURCES[..], "dests": &DESTINATIONS[..], "rx_slots": &RECEIVER_SLOTS[..], "hw_inputs": sound_card_inputs(),
        "rx": receivers, "op_talk": coms.operator_talk, "prod_talk": coms.producer_talk, "slate": coms.slate,
        "threshold_db": coms.threshold_decibels, "level_db": coms.level_decibels, "gr_db": (coms.gain_reduction_decibels * 10.0).round() / 10.0,
        "xp": crosspoints,
        "ifb_inputs": IFB_BUSES.iter().chain(SOURCES.iter()).collect::<Vec<_>>(),
        "ifb": coms.ifb.iter().enumerate().map(|(index, ifb)| json!({"n": index + 1, "bus": ifb.order[0], "order": ifb.order, "depth_db": ifb.depth_decibels,
            "open": ifb.hold.iter().map(|hold| *hold > 0.0).collect::<Vec<_>>(), "live": ifb.live.map(|inner_index| inner_index + 1), "keyed": ifb.live.is_some(),
            "flow": flow_id(&format!("ifb{}", index + 1)), "dbfs": dbfs(coms.ifb_peak[index]),
            "ret": coms.receivers.get(&format!("ret{}", index + 1)).cloned().unwrap_or_default(), "ret_dbfs": dbfs(coms.return_peak[index])})).collect::<Vec<_>>(),
        "stn": coms.turrets.iter().enumerate().map(|(index, turret)| json!({"n": index + 1, "mic": turret.microphone_on, "talkback": turret.talkback, "flick": turret.flick.now(), "open": turret.open(),
            "spk_db": turret.speaker_decibels, "hs_l_db": turret.headset_left_decibels, "hs_r_db": turret.headset_right_decibels, "dim_db": turret.dim_decibels, "dimmed": turret.dim_gain < 0.999,
            "flow": flow_id(&format!("stn{}", index + 1)), "dbfs": dbfs(turret.peak),
            "rx": coms.receivers.get(&format!("stn{}", index + 1)).cloned().unwrap_or_default(), "mic_flow": flow_id(&format!("mic{}", index + 1)),
            "chain": (0..CHAIN.len()).map(|slot| chain_module(index + 1, slot)).collect::<Vec<_>>(), "chain_live": turret.chain_live,
            "program": on_program(&flow_id(&format!("mic{}", index + 1)))})).collect::<Vec<_>>(),
        "kinds": KINDS,
        "src_dbfs": meter_levels(&coms.source_peak, &SOURCES), "dst_dbfs": meter_levels(&coms.destination_peak, &DESTINATIONS),
        "router": ROUTER.iter().map(|(slot, ifb)| (slot.to_string(), json!(ifb))).collect::<Map<String, Value>>(),
        "flows": DESTINATIONS.iter().filter(|destination| own_flow(destination) || destination.starts_with("STN")).map(|destination| (destination.to_string(), json!(flow_id(destination)))).collect::<Map<String, Value>>(),
        "ab": &coms.ab,
        "error": coms.errors.join("; "),
    })
}

/// Checks that the typed reply is the same JSON text (keys, order, numbers) as before, for a new state and a changed
/// one.
#[test]
fn same_json_as_before() {
    let mut coms = Coms::new();
    let text = |coms: &Coms| (serde_json::to_string(&coms.reply(&Outside::read())).unwrap(), serde_json::to_string(&json_before(coms)).unwrap());
    let (now, before) = text(&coms);
    assert_eq!(now, before);
    coms.receivers.insert("stn3".into(), "wbs-mic".into());
    coms.labels.insert("stn3".into(), "MIC".into());
    coms.receivers.insert("ret2".into(), "wbs-ret".into());
    coms.crosspoints.insert(("TALK".into(), "TB3".into()), Crosspoint { on: true, decibels: -6.0 });
    coms.ifb[1].live = Some(2);
    coms.ifb[1].hold[2] = 10.0;
    coms.ifb_peak[1] = 0.5;
    coms.turrets[4].talkback = true;
    coms.turrets[4].dim_gain = 0.1;
    coms.source_peak.insert("TALK".into(), 0.25);
    coms.destination_peak.insert("TB3".into(), 0.125);
    coms.gain_reduction_decibels = -3.26;
    coms.ab.insert("pnl2".into(), "B");
    coms.errors = vec!["one".into(), "two".into()];
    let (now, before) = text(&coms);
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
    if std::env::var("WBS_SCHEMA_BLESS").is_ok_and(|value| value == "1") {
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
    let ifb = |ifb_change| ComsPost { ifb: Some(ifb_change), ..Default::default() };
    let bodies = [
        ComsPost {
            receivers: Some([("op".to_string(), "wbs-test".to_string()), ("prod".to_string(), String::new())].into_iter().collect()),
            operator_talk: Some(true),
            producer_talk: Some(false),
            slate: Some(true),
            threshold_decibels: Some(-30.0),
            level_decibels: Some(5.0),
            crosspoint: Some(CrosspointSet { source: "TALK".into(), destination: "TB3".into(), on: Some(true), decibels: Some(-6.0) }),
            all: Some(false),
            ifb: Some(IfbSet { number: 8, order: Some(vec!["TB1".into(), "PARTY".into(), String::new()]), slot: Some(5), input: Some("TB4".into()), bus: Some("TB2".into()), depth_decibels: Some(-12.0) }),
            turret: Some(TurretSet { number: 8, microphone: Some(true), talkback: Some(false), flick: Some(true), speaker_decibels: Some(-3.0), headset_left_decibels: Some(-4.0), headset_right_decibels: Some(-5.0), dim_decibels: Some(-9.0) }),
            ndi_line: Some(NdiLineSet { number: 2, on: true, source: Some("FAR (NDI 1)".into()) }),
        },
        ComsPost { ndi_line: Some(NdiLineSet { number: 1, on: false, source: None }), ..Default::default() },
        ifb(IfbSet { number: 1, depth_decibels: Some(0.0), ..Default::default() }),
        ComsPost::default(),
    ];
    for change in bodies {
        let Value::Object(body) = serde_json::to_value(&change).unwrap() else { panic!("{change:?} is not an object") };
        assert_eq!(body::parse(&body).unwrap(), change, "{body:?}");
    }
}

/// Checks that `parse` stays as loose as `post` was (switches truthy, levels clamped, names in capitals) and that a
/// body with a bad key changes nothing.
///
/// Why: the parameters of IS-07, IS-12 and LOGIC send 1 / 0; before, a bad `stn` left the `xp` of the same body done.
#[test]
fn parse_is_loose_and_post_is_whole() {
    use body::*;
    let parse_value = |value: Value| body::parse(value.as_object().unwrap());
    let change = parse_value(json!({"slate": 1, "level_db": 99, "xp": {"src": "line2", "dst": "party", "on": "on"}, "stn": {"n": 2, "dim_db": 5}})).unwrap();
    assert_eq!(change.slate, Some(true));
    assert_eq!(change.level_decibels, Some(10.0));
    assert_eq!(change.crosspoint, Some(CrosspointSet { source: "LINE2".into(), destination: "PARTY".into(), on: Some(true), decibels: None }));
    assert_eq!(change.turret.unwrap().dim_decibels, Some(0.0));
    assert!(parse_value(json!({"rx": {"nowhere": "x"}})).unwrap_err().starts_with("no receiver 'nowhere'"));
    assert_eq!(parse_value(json!({"ifb": {"n": 9}})).unwrap_err(), format!("ifb.n must be 1 … {IFBS}"));
    assert_eq!(parse_value(json!({"ifb": {"n": 1, "input": "TB1"}})).unwrap_err(), format!("ifb.slot must be 1 … {IFB_ORDER}"));
    assert_eq!(parse_value(json!({"stn": {"n": 1, "spk_db": "loud"}})).unwrap_err(), "spk_db must be a number");
    assert!(parse_value(json!({"ndi_line": {"n": 2}, "rx": {"line2": "x"}})).unwrap_err().contains("send it alone"));
    // A bad `stn` in the same body: the crosspoint is not set.
    let mut request_body = Map::new();
    request_body.insert("xp".into(), json!({"src": "LINE7", "dst": "LINE6", "on": true}));
    request_body.insert("stn".into(), json!({"n": 0}));
    assert!(post(&request_body).is_err());
    assert!(!lock(state()).crosspoint("LINE7", "LINE6").on);
}

/// Checks that schema/coms-post.schema.json is the JSON Schema of the POST body now (`WBS_SCHEMA_BLESS=1` writes it).
///
/// Why: the XTM makes the TypeScript type of the faces' `set` from this file.
#[test]
fn post_schema_is_current() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/coms-post.schema.json");
    // A key not sent is no change, and null is not a value: an Option is its type alone, not [T, null].
    let generator = schemars::gen::SchemaSettings::draft07().with(|settings| settings.option_add_null_type = false).into_generator();
    let now = serde_json::to_string_pretty(&generator.into_root_schema_for::<body::ComsPost>()).unwrap() + "\n";
    if std::env::var("WBS_SCHEMA_BLESS").is_ok_and(|value| value == "1") {
        std::fs::write(&path, &now).unwrap();
        return;
    }
    let stored = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(stored == now, "{} is not the schema of the POST body now: WBS_SCHEMA_BLESS=1 cargo test -p wbs-coms post_schema_is_current, then node tools/gen-types.mjs in the XTM", path.display());
}
