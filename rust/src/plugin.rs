// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The plugin of the COMS rack for the Tap host: the route /api/coms, the signal path of each COMS output, and the
//! parameters.
//!
//! Why a separate file: the plugin contract (wbs_plugin) is one job, apart from the engine. lib.rs exports `plug`,
//! and the Tap host calls it.

use wbs_plugin::reply::loads_obj;
use wbs_plugin::{json_reply, Plugin, RouteResult};

/// The COMS plugin. Why: the host registers one object for each plugin.
struct ComsPlugin;

impl Plugin for ComsPlugin {
    wbs_plugin::endpoints!();
    /// The name of the plugin. Why: the host lists plugins by name.
    fn name(&self) -> &'static str {
        "coms"
    }

    /// Gives the devices of the rack. Why: GET /api/plugins.
    fn devices(&self) -> Vec<wbs_plugin::Device> {
        crate::devices()
    }

    /// Serves GET /api/coms. Why: the face polls it.
    fn get(&self, path: &str, _query: &str) -> Option<RouteResult> {
        match path {
            "/api/coms" => Some(Ok(json_reply(&crate::status()))),
            // Who talks to whom (talk.rs): the captioner and the ANC receivers read it some times a second.
            "/api/coms/talk" => Some(Ok(json_reply(&crate::talk::talking(&wbs_rackio::lock(crate::state()))))),
            // An endpoint's receiver (endpoint.rs): its own process reads it each 1 s.
            "/api/coms/endpoint" => Some(Ok(json_reply(&crate::endpoint::status(&wbs_plugin::reply::qs_first(_query, "slot").unwrap_or_default())))),
            _ => None,
        }
    }

    /// Serves POST /api/coms. Why: the face, IS-07, IS-12 and LOGIC change the rack through it.
    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        match path {
            "/api/coms" => Some(loads_obj(body).and_then(|d| crate::post(&d)).map(|v| json_reply(&v))),
            // An endpoint's report (endpoint.rs): its label, error, A/B leg and chain.
            "/api/coms/endpoint" => {
                let v: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
                crate::endpoint::apply(&mut wbs_rackio::lock(crate::state()), &v);
                Some(Ok(wbs_plugin::Reply::Empty(204)))
            }
            _ => None,
        }
    }
}

/// The application, as it declares itself (wbs_plugin::shape): its name, model, domain and the MXL flows it makes.
///
/// Why: the SDP and the NMOS senders tag each flow with its app, its domain and the domain's shape.
pub static APP: wbs_plugin::shape::App = wbs_plugin::shape::App { name: "COMS", model: "M451", domain: wbs_plugin::shape::Domain::Intercom, flows: &["wbs-coms-"] };

/// The second application of the COMS: the M7886 Announcer turrets, whose station and mic flows (wbs-coms-stn*,
/// wbs-coms-mic*) are theirs (the longer prefix wins over APP's).
///
/// Why: a turret is a domain of its own (TURRETS), apart from the intercom.
pub static TURRET: wbs_plugin::shape::App = wbs_plugin::shape::App { name: "TURRET", model: "M7886", domain: wbs_plugin::shape::Domain::Turrets, flows: &["wbs-coms-stn", "wbs-coms-mic"] };

/// Plugs the COMS engine into the host: the route, the signal path, the parameters, and the start of the engine
/// after 3 s.
///
/// Why: the host calls it at the start. The engine starts when the MXL engine is up.
pub fn plug() {
    wbs_plugin::shape::declare(&APP);
    wbs_plugin::shape::declare(&TURRET);
    // A worker process of a split Tap runs one endpoint only (a line, a panel or a turret, endpoint.rs): no route, no
    // parameter, no matrix. The COMS process has them.
    if let Some((kind, n)) = wbs_plugin::process::worker() {
        if crate::ENDPOINT_KINDS.contains(&kind) {
            wbs_plugin::spawn_named(&format!("coms-{kind}{n}"), move || {
                std::thread::sleep(std::time::Duration::from_secs(3));
                crate::run_endpoint(kind, n);
            });
        }
        return;
    }
    wbs_plugin::register(&ComsPlugin);
    wbs_plugin::path::provide(hop);
    wbs_plugin::params::declare(params());
    // The COMS engine starts to receive when the MXL engine is up.
    wbs_plugin::spawn_named("coms-start", || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        crate::start();
    });
}

/// Gives the signal path of an intercom output (wbs_plugin::path): the matrix crosspoints onto it, or the IFB's
/// program and its interrupt.
///
/// Why: the XTM shows where the audio of each flow comes from.
fn hop(flow: &str) -> Option<wbs_plugin::path::Hop> {
    use wbs_plugin::path::Hop;
    if flow.starts_with("hw:") {
        return crate::inputs::hw_hop(flow);
    }
    let dst = flow.strip_prefix("wbs-coms-")?.to_ascii_uppercase();
    let st = crate::status();
    let rx = |k: &str| st["rx"][k]["flow"].as_str().unwrap_or("").to_string();
    // A matrix source: what feeds it.
    let source = |h: Hop, s: &str| -> Hop {
        match s {
            "TALK" => h.flow(rx("op")).flow(rx("prod")),
            "PROGRAM" => h.flow(rx("program")),
            // The own receive of a line, a panel or a turret (line<n>, pnl<n>, stn<n>).
            s if crate::panel(s).is_some() => h.flow(rx(&s.to_ascii_lowercase())),
            s => h.flow(crate::ROUTER.iter().find(|(k, _)| *k == s).map(|(_, f)| *f).unwrap_or("")),
        }
    };
    // A turret's mic: the raw receive out to its chain (STNIN n), and the mic after the chain (MIC n). Why: both are
    // flows of their own, so each needs a hop back to the turret's receive (the signal map, XTM #25).
    if let Some(n) = dst.strip_prefix("STNIN").and_then(|n| n.parse::<usize>().ok()) {
        let h = Hop::new().flow(rx(&format!("stn{n}"))).step(format!("M7886 Announcer {n} Mic Send: the raw receive, out to its GATE, EQ and COMPRESSOR"));
        return Some(idle_if_unfed(h));
    }
    if let Some(n) = dst.strip_prefix("MIC").and_then(|n| n.parse::<usize>().ok()).filter(|n| (1..=crate::LINES).contains(n)) {
        let t = &st["stn"][n - 1];
        let live = t["chain_live"].as_bool().unwrap_or(false);
        let from = if live { crate::chain::rack_out(&crate::chain::chain_module(n, crate::chain::CHAIN.len() - 1)) } else { rx(&format!("stn{n}")) };
        let h = Hop::new().flow(from).step(format!(
            "M7886 Announcer {n} Mic: {}, gated by MIC ON / TALKBACK",
            if live { "after its GATE, EQ and COMPRESSOR" } else { "the raw receive (the chain does not run)" }
        ));
        return Some(idle_if_unfed(h));
    }
    // The receive of a line, a panel or a turret, as its endpoint makes it (endpoint.rs): wbs-coms-<slot>rx.
    if let Some((kind, n)) = dst.strip_suffix("RX").and_then(crate::panel) {
        let slot = format!("{}{n}", kind.to_ascii_lowercase());
        let what = match kind {
            "STN" => format!("M7886 Announcer {n} Receive: its mic (A/B failover), after its GATE, EQ and COMPRESSOR when they run"),
            "PNL" => format!("M7880 Panel {n} Receive (A/B failover)"),
            _ => format!("M7887 Line {n} Receive (A/B failover)"),
        };
        return Some(idle_if_unfed(Hop::new().flow(rx(&slot)).step(what)));
    }
    if let Some(n) = dst.strip_prefix("IFB").and_then(|n| n.parse::<usize>().ok()) {
        let f = &st["ifb"][n - 1];
        let order: Vec<&str> = f["order"].as_array()?.iter().filter_map(|v| v.as_str()).filter(|s| !s.is_empty()).collect();
        let mut h = Hop::new().flow(rx(&format!("ifb{n}")));
        for b in &order {
            if crate::SOURCES.contains(b) {
                h = source(h, b);
            }
        }
        let h = h.step(format!(
            "IFB {n}: program, interrupted by {} in that order, program ducked {:.0} dB while talk is heard",
            order.join(" then "),
            f["depth_db"].as_f64().unwrap_or(0.0).abs()
        ));
        return Some(idle_if_unfed(h));
    }
    if !crate::DESTS.contains(&dst.as_str()) {
        return None;
    }
    let mut h = Hop::new();
    let mut on = Vec::new();
    for s in crate::SOURCES {
        let x = &st["xp"][format!("{s}>{dst}")];
        if x["on"].as_bool().unwrap_or(false) {
            h = source(h, s);
            on.push(format!("{s} {:+.1} dB", x["db"].as_f64().unwrap_or(0.0)));
        }
    }
    let talk = on.iter().any(|s| s.starts_with("TALK"));
    if talk {
        h = h.step(format!(
            "M451 talk: OPERATOR {}, PRODUCER {}, mic compressor threshold {:.0} dB, level {:+.1} dB",
            if st["op_talk"].as_bool().unwrap_or(false) { "keyed" } else { "off" },
            if st["prod_talk"].as_bool().unwrap_or(false) { "keyed" } else { "off" },
            st["threshold_db"].as_f64().unwrap_or(0.0),
            st["level_db"].as_f64().unwrap_or(0.0)
        ));
    }
    let what = if on.is_empty() { "no crosspoint made".to_string() } else { on.join(", ") };
    Some(idle_if_unfed(h.step(format!("Intercom matrix onto {dst}: {what}, summed"))))
}

/// Marks a hop idle when nothing feeds it (no receive, no crosspoint made). Why: an intercom output that waits for a
/// crosspoint carries nothing by design, so the signal map (XTM #25) must not count it as an island or a fault.
fn idle_if_unfed(h: wbs_plugin::path::Hop) -> wbs_plugin::path::Hop {
    if h.inputs.is_empty() {
        h.idle()
    } else {
        h
    }
}

/// Gives each parameter of the rack: the M451 (coms/talkback/…), each MATRIX crosspoint (coms/xp/<src>/<dst>/on|level),
/// the IFBs (coms/ifb/<n>/…), the turrets (coms/stn/<n>/…) and the input of each receiver (coms/rx/<slot>).
///
/// Why: the registry (wbs_plugin::params) gives them to IS-07, IS-12, the API card and LOGIC.
pub fn params() -> Vec<wbs_plugin::params::Param> {
    use wbs_plugin::params::Param;
    const M: &str = "coms";
    const A: &str = "/api/coms";
    let mut v = vec![
        Param::boolean(M, "coms/talkback/op", "M451 · OPERATOR TALK").read(A, "/op_talk").write(A, r#"{"op_talk": $v}"#).on_air(),
        Param::boolean(M, "coms/talkback/prod", "M451 · PRODUCER TALK").read(A, "/prod_talk").write(A, r#"{"prod_talk": $v}"#).on_air(),
        Param::boolean(M, "coms/talkback/slate", "M451 · SLATE").read(A, "/slate").write(A, r#"{"slate": $v}"#).on_air(),
        Param::number(M, "coms/talkback/threshold", "M451 · THRESHOLD", -40.0, 0.0, "dB", 0.5).read(A, "/threshold_db").write(A, r#"{"threshold_db": $v}"#),
        Param::number(M, "coms/talkback/level", "M451 · LEVEL", -20.0, 10.0, "dB", 0.5).read(A, "/level_db").write(A, r#"{"level_db": $v}"#),
        Param::action(M, "coms/talkback/all/on", "M451 · ALL ON").write(A, r#"{"all": true}"#).on_air(),
        Param::action(M, "coms/talkback/all/off", "M451 · ALL OFF").write(A, r#"{"all": false}"#),
    ];
    for s in crate::SOURCES {
        for d in crate::DESTS {
            if s == d {
                continue;
            }
            let (p, l, r) = (format!("coms/xp/{}/{}", s.to_lowercase(), d.to_lowercase()), format!("MATRIX {s} → {d}"), format!("/xp/{s}>{d}"));
            let air = d.starts_with("AUX") || d.starts_with("IFB") || d.starts_with("ZONE");
            let on = Param::boolean(M, format!("{p}/on"), format!("{l} · ON")).read(A, format!("{r}/on")).write(A, format!(r#"{{"xp": {{"src": "{s}", "dst": "{d}", "on": $v}}}}"#));
            v.push(if air { on.on_air() } else { on });
            v.push(Param::number(M, format!("{p}/level"), format!("{l} · LEVEL"), -60.0, 10.0, "dB", 0.5).read(A, format!("{r}/db")).write(A, format!(r#"{{"xp": {{"src": "{s}", "dst": "{d}", "db": $v}}}}"#)));
        }
    }
    let inputs: Vec<&str> = std::iter::once("").chain(crate::IFB_BUSES).chain(crate::SOURCES).collect();
    for n in 1..=8 {
        let (i, p, l) = (n - 1, format!("coms/ifb/{n}"), format!("IFB {n}"));
        v.push(Param::number(M, format!("{p}/depth"), format!("{l} · DEPTH"), -40.0, 0.0, "dB", 0.5).read(A, format!("/ifb/{i}/depth_db")).write(A, format!(r#"{{"ifb": {{"n": {n}, "depth_db": $v}}}}"#)).on_air());
        for slot in 1..=5 {
            v.push(Param::options(M, format!("{p}/order/{slot}"), format!("{l} · ORDER {slot}"), &inputs).read(A, format!("/ifb/{i}/order/{}", slot - 1))
                .write(A, format!(r#"{{"ifb": {{"n": {n}, "slot": {slot}, "input": $v}}}}"#)).on_air());
        }
        let (p, l) = (format!("coms/stn/{n}"), format!("M7886 STN {n}"));
        let stn = |key: &str| format!(r#"{{"stn": {{"n": {n}, "{key}": $v}}}}"#);
        v.push(Param::boolean(M, format!("{p}/mic"), format!("{l} · MIC ON")).read(A, format!("/stn/{i}/mic")).write(A, stn("mic")).on_air());
        v.push(Param::boolean(M, format!("{p}/talkback"), format!("{l} · TALKBACK")).read(A, format!("/stn/{i}/talkback")).write(A, stn("talkback")).on_air());
        v.push(Param::boolean(M, format!("{p}/flick"), format!("{l} · FLICK (the M755 lamp blinks)")).read(A, format!("/stn/{i}/flick")).write(A, stn("flick")));
        for (key, name, what) in [("spk_db", "speaker", "SPEAKER"), ("hs_l_db", "headset_l", "HEADSET L"), ("hs_r_db", "headset_r", "HEADSET R")] {
            v.push(Param::number(M, format!("{p}/{name}"), format!("{l} · {what}"), -60.0, 10.0, "dB", 0.5).read(A, format!("/stn/{i}/{key}")).write(A, stn(key)));
        }
        // The speaker dim while the mic is open (COMS#3).
        v.push(Param::number(M, format!("{p}/dim"), format!("{l} · SPEAKER DIM"), -60.0, 0.0, "dB", 0.5).read(A, format!("/stn/{i}/dim_db")).write(A, stn("dim_db")));
    }
    for k in crate::RECEIVER_SLOTS {
        v.push(Param::text(M, format!("coms/rx/{k}"), format!("COMS INPUT {}", k.to_uppercase())).read(A, format!("/rx/{k}/flow")).write(A, format!(r#"{{"rx": {{"{k}": $v}}}}"#)).on_air());
    }
    v
}

/// Tests the parameters. Why: each parameter must read a value of GET, and its POST body must parse.
#[cfg(test)]
mod tests {
    /// The path of a matrix output follows its crosspoints (the SDP contract, host/tests/sdp_paths.rs): a source put
    /// on AUX4 shows as an input of its hop, a second one adds to it, and both taken leave the hop idle again. The
    /// state is set in memory (no POST, so coms.json is not touched). Why: the SDP and NMOS print this path.
    /// AUX4 only: no other test makes a crosspoint onto it.
    #[test]
    fn the_path_follows_what_is_added_and_taken() {
        use wbs_plugin::path::Input;
        let set = |source: &str, on: bool, decibels: f64| {
            wbs_rackio::lock(crate::state()).crosspoints.insert((source.to_string(), "AUX4".to_string()), crate::Crosspoint { on, decibels });
        };
        let flow = crate::flow_id("AUX4");
        let empty = super::hop(&flow).expect("COMS makes wbs-coms-aux4");
        assert!(empty.inputs.is_empty() && empty.idle, "nothing on AUX4: idle ({empty:?})");
        assert!(empty.steps[0].contains("no crosspoint made"));

        set("MXL67-2", true, -6.0);
        let one = super::hop(&flow).unwrap();
        assert_eq!(one.inputs, vec![Input::Flow("wbs-flow-ref-tone".into())]);
        assert!(!one.idle && one.steps[0].contains("MXL67-2 -6.0 dB"), "{one:?}");

        set("A3", true, 0.0);
        let two = super::hop(&flow).unwrap();
        assert_eq!(two.inputs, vec![Input::Flow("wbs-flow-ref-tone".into()), Input::Flow("wbs-faders-a3".into())]);
        assert_ne!(two, one, "the hop must change when a source is added");

        set("MXL67-2", false, -6.0);
        let less = super::hop(&flow).unwrap();
        assert_eq!(less.inputs, vec![Input::Flow("wbs-faders-a3".into())], "the source taken leaves the path");

        set("A3", false, 0.0);
        let taken = super::hop(&flow).unwrap();
        assert!(taken.inputs.is_empty() && taken.idle, "all taken: idle again ({taken:?})");
        assert!(super::hop("wbs-other").is_none());
        let mut state = wbs_rackio::lock(crate::state());
        state.crosspoints.remove(&("MXL67-2".to_string(), "AUX4".to_string()));
        state.crosspoints.remove(&("A3".to_string(), "AUX4".to_string()));
    }

    #[test]
    fn every_parameter_reads_a_value_and_its_body_parses() {
        let st = crate::status();
        for p in super::params() {
            if let Some((_, ptr)) = &p.get {
                assert!(st.pointer(ptr).is_some(), "{} reads nothing at {ptr}", p.path);
            }
            let probe = match &p.kind {
                wbs_plugin::params::Kind::Text | wbs_plugin::params::Kind::Enum(_) => serde_json::json!(""),
                _ => serde_json::json!(0),
            };
            p.body(&probe).unwrap_or_else(|e| panic!("{e}"));
        }
    }

    #[test]
    fn declares_itself() {
        wbs_plugin::shape::declare(&super::APP);
        wbs_plugin::shape::declare(&super::TURRET);
        let a = wbs_plugin::shape::app_of("wbs-coms-tb1").expect("wbs-coms-tb1 has its app");
        assert_eq!((a.name, a.domain), ("COMS", wbs_plugin::shape::Domain::Intercom));
        let a = wbs_plugin::shape::app_of("wbs-coms-stnin3").expect("wbs-coms-stnin3 has its app");
        assert_eq!((a.name, a.domain), ("TURRET", wbs_plugin::shape::Domain::Turrets));
    }
}
