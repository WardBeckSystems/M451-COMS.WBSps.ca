// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The plugin of the COMS rack for the Tap host: the route /api/coms, the signal path of each COMS output, and the
//! parameters.
//!
//! Why a separate file: the plugin contract (wbs_plugin) is one job, apart from the engine. lib.rs exports `plug`,
//! and the Tap host calls it.

use wbs_plugin::reply::loads_object;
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
            // The four talk groups of the TALK row (talk_groups.rs): a small reply, asked each second.
            "/api/coms/talk-groups" => Some(Ok(json_reply(&crate::talk_groups_status()))),
            // Who talks to whom (talk.rs): the captioner and the ANC (Ancillary data) receivers read it some times a second.
            "/api/coms/talk" => {
                // The audio thread waits for this lock: it is given back before the text is made.
                let talk = crate::talk::talking(&wbs_rackio::lock(crate::state()));
                Some(Ok(json_reply(&talk)))
            }
            // An endpoint's receiver (endpoint.rs): its own process reads it each 1 s.
            "/api/coms/endpoint" => Some(Ok(json_reply(&crate::endpoint::status(&wbs_plugin::reply::query_value(_query, "slot").unwrap_or_default())))),
            _ => None,
        }
    }

    /// Serves POST /api/coms. Why: the face, IS-07, IS-12 and LOGIC change the rack through it.
    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        match path {
            "/api/coms" => Some(loads_object(body).and_then(|request| crate::post(&request)).map(|report| json_reply(&report))),
            "/api/coms/talk-groups" => Some(loads_object(body).and_then(|request| crate::talk_groups_post(&request)).map(|report| json_reply(&report))),
            // An endpoint's report (endpoint.rs): its label, error, A/B leg and chain.
            "/api/coms/endpoint" => {
                let report: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
                crate::endpoint::apply(&mut wbs_rackio::lock(crate::state()), &report);
                Some(Ok(wbs_plugin::Reply::Empty(204)))
            }
            _ => None,
        }
    }
}

/// The application, as it declares itself (wbs_plugin::shape): its name, model, domain and the MXL (Media eXchange Layer) flows it makes.
///
/// Why: the SDP (Session Description Protocol) and the NMOS (Networked Media Open Specifications) senders tag each flow with its app, its domain and the domain's shape.
pub static APP: wbs_plugin::shape::App = wbs_plugin::shape::App { name: "COMS", model: "M451", domain: wbs_plugin::shape::Domain::Intercom, flows: &["wbs-coms-"] };

/// The second application of the COMS: the M7886 Announcer turrets, whose station and microphone flows (wbs-coms-stn*,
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
    if let Some((kind, number)) = wbs_plugin::process::worker() {
        if crate::ENDPOINT_KINDS.contains(&kind) {
            wbs_plugin::spawn_named(&format!("coms-{kind}{number}"), move || {
                std::thread::sleep(std::time::Duration::from_secs(3));
                crate::run_endpoint(kind, number);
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

/// Gives the signal path of an intercom output (wbs_plugin::path): the matrix crosspoints onto it, or the IFB (Interruptible Foldback)'s
/// program and its interrupt.
///
/// Why: the XTM (Ward-Beck XTM console) shows where the audio of each flow comes from.
fn hop(flow: &str) -> Option<wbs_plugin::path::Hop> {
    use wbs_plugin::path::Hop;
    if flow.starts_with("hw:") {
        return crate::inputs::sound_card_hop(flow);
    }
    let destination = flow.strip_prefix("wbs-coms-")?.to_ascii_uppercase();
    let status = crate::status();
    let receiver = |slot: &str| status["rx"][slot]["flow"].as_str().unwrap_or("").to_string();
    // A matrix source: what feeds it.
    let source = |hop: Hop, source_name: &str| -> Hop {
        match source_name {
            "TALK" => hop.flow(receiver("op")).flow(receiver("prod")),
            "PROGRAM" => hop.flow(receiver("program")),
            // The own receive of a line, a panel or a turret (`line<n>`, `pnl<n>`, `stn<n>`).
            source_name if crate::panel(source_name).is_some() => hop.flow(receiver(&source_name.to_ascii_lowercase())),
            source_name => hop.flow(crate::ROUTER.iter().find(|(slot, _)| *slot == source_name).map(|(_, feed)| *feed).unwrap_or("")),
        }
    };
    // A turret's microphone: the raw receive out to its chain (`STNIN n`), and the microphone after the chain (`MIC n`). Why: both are
    // flows of their own, so each needs a hop back to the turret's receive (the signal map, XTM #25).
    if let Some(number) = destination.strip_prefix("STNIN").and_then(|number| number.parse::<usize>().ok()) {
        let hop = Hop::new().flow(receiver(&format!("stn{number}"))).step(format!("M7886 Announcer {number} Mic Send: the raw receive, out to its GATE, EQ and COMPRESSOR"));
        return Some(idle_if_unfed(hop));
    }
    if let Some(number) = destination.strip_prefix("MIC").and_then(|number| number.parse::<usize>().ok()).filter(|number| (1..=crate::LINES).contains(number)) {
        let turret = &status["stn"][number - 1];
        let live = turret["chain_live"].as_bool().unwrap_or(false);
        let from = if live { crate::chain::rack_out(&crate::chain::chain_module(number, crate::chain::CHAIN.len() - 1)) } else { receiver(&format!("stn{number}")) };
        let hop = Hop::new().flow(from).step(format!(
            "M7886 Announcer {number} Mic: {}, gated by MIC ON / TALKBACK",
            if live { "after its GATE, EQ and COMPRESSOR" } else { "the raw receive (the chain does not run)" }
        ));
        return Some(idle_if_unfed(hop));
    }
    // The receive of a line, a panel or a turret, as its endpoint makes it (endpoint.rs): `wbs-coms-<slot>rx`.
    if let Some((kind, number)) = destination.strip_suffix("RX").and_then(crate::panel) {
        let slot = format!("{}{number}", kind.to_ascii_lowercase());
        let what = match kind {
            "STN" => format!("M7886 Announcer {number} Receive: its mic (A/B failover), after its GATE, EQ and COMPRESSOR when they run"),
            "PNL" => format!("M7880 Panel {number} Receive (A/B failover)"),
            _ => format!("M7887 Line {number} Receive (A/B failover)"),
        };
        return Some(idle_if_unfed(Hop::new().flow(receiver(&slot)).step(what)));
    }
    if let Some(number) = destination.strip_prefix("IFB").and_then(|number| number.parse::<usize>().ok()) {
        let feed = &status["ifb"][number - 1];
        let order: Vec<&str> = feed["order"].as_array()?.iter().filter_map(|value| value.as_str()).filter(|source_name| !source_name.is_empty()).collect();
        let mut hop = Hop::new().flow(receiver(&format!("ifb{number}")));
        for input in &order {
            if crate::SOURCES.contains(input) {
                hop = source(hop, input);
            }
        }
        let hop = hop.step(format!(
            "IFB {number}: program, interrupted by {} in that order, program ducked {:.0} dB while talk is heard",
            order.join(" then "),
            feed["depth_db"].as_f64().unwrap_or(0.0).abs()
        ));
        return Some(idle_if_unfed(hop));
    }
    if !crate::DESTINATIONS.contains(&destination.as_str()) {
        return None;
    }
    let mut hop = Hop::new();
    let mut on = Vec::new();
    for source_name in crate::SOURCES {
        let crosspoint = &status["xp"][format!("{source_name}>{destination}")];
        if crosspoint["on"].as_bool().unwrap_or(false) {
            hop = source(hop, source_name);
            on.push(format!("{source_name} {:+.1} dB", crosspoint["db"].as_f64().unwrap_or(0.0)));
        }
    }
    // A talking group (talk_groups.rs): the OPERATOR microphone is an input of this output only while the group talks.
    if wbs_rackio::lock(crate::state()).talk_groups.reaches(&destination) {
        hop = hop.flow(receiver("op"));
        on.push("TALK GROUP (the OPERATOR microphone)".to_string());
    }
    let talk = on.iter().any(|source_name| source_name.starts_with("TALK"));
    if talk {
        hop = hop.step(format!(
            "M451 talk: OPERATOR {}, PRODUCER {}, mic compressor threshold {:.0} dB, level {:+.1} dB",
            if status["op_talk"].as_bool().unwrap_or(false) { "keyed" } else { "off" },
            if status["prod_talk"].as_bool().unwrap_or(false) { "keyed" } else { "off" },
            status["threshold_db"].as_f64().unwrap_or(0.0),
            status["level_db"].as_f64().unwrap_or(0.0)
        ));
    }
    let what = if on.is_empty() { "no crosspoint made".to_string() } else { on.join(", ") };
    Some(idle_if_unfed(hop.step(format!("Intercom matrix onto {destination}: {what}, summed"))))
}

/// Marks a hop idle when nothing feeds it (no receive, no crosspoint made). Why: an intercom output that waits for a
/// crosspoint carries nothing by design, so the signal map (XTM #25) must not count it as an island or a fault.
fn idle_if_unfed(hop: wbs_plugin::path::Hop) -> wbs_plugin::path::Hop {
    if hop.inputs.is_empty() {
        hop.idle()
    } else {
        hop
    }
}

/// Gives each parameter of the rack: the M451 (coms/talkback/…), each MATRIX crosspoint (coms/xp/<src>/<dst>/on|level),
/// the IFBs (coms/ifb/<n>/…), the turrets (coms/stn/<n>/…) and the input of each receiver (coms/rx/<slot>).
///
/// Why: the registry (`wbs_plugin::params`) gives them to IS-07, IS-12, the API (Application Programming Interface) card and LOGIC.
pub fn params() -> Vec<wbs_plugin::params::Parameter> {
    use wbs_plugin::params::Parameter;
    const MODULE: &str = "coms";
    const ROUTE: &str = "/api/coms";
    let mut parameters = vec![
        Parameter::boolean(MODULE, "coms/talkback/op", "M451 · OPERATOR TALK").read(ROUTE, "/op_talk").write(ROUTE, r#"{"op_talk": $v}"#).on_air().momentary(),
        Parameter::boolean(MODULE, "coms/talkback/prod", "M451 · PRODUCER TALK").read(ROUTE, "/prod_talk").write(ROUTE, r#"{"prod_talk": $v}"#).on_air().momentary(),
        Parameter::boolean(MODULE, "coms/talkback/slate", "M451 · SLATE").read(ROUTE, "/slate").write(ROUTE, r#"{"slate": $v}"#).on_air(),
        Parameter::number(MODULE, "coms/talkback/threshold", "M451 · THRESHOLD", -40.0, 0.0, "dB", 0.5).read(ROUTE, "/threshold_db").write(ROUTE, r#"{"threshold_db": $v}"#),
        Parameter::number(MODULE, "coms/talkback/level", "M451 · LEVEL", -20.0, 10.0, "dB", 0.5).read(ROUTE, "/level_db").write(ROUTE, r#"{"level_db": $v}"#),
        Parameter::action(MODULE, "coms/talkback/all/on", "M451 · ALL ON").write(ROUTE, r#"{"all": true}"#).on_air(),
        Parameter::action(MODULE, "coms/talkback/all/off", "M451 · ALL OFF").write(ROUTE, r#"{"all": false}"#),
    ];
    for source in crate::SOURCES {
        for destination in crate::DESTINATIONS {
            if source == destination {
                continue;
            }
            let (path, label, pointer) = (format!("coms/xp/{}/{}", source.to_lowercase(), destination.to_lowercase()), format!("MATRIX {source} → {destination}"), format!("/xp/{source}>{destination}"));
            let air = destination.starts_with("AUX") || destination.starts_with("IFB") || destination.starts_with("ZONE");
            let on = Parameter::boolean(MODULE, format!("{path}/on"), format!("{label} · ON")).read(ROUTE, format!("{pointer}/on")).write(ROUTE, format!(r#"{{"xp": {{"src": "{source}", "dst": "{destination}", "on": $v}}}}"#));
            parameters.push(if air { on.on_air() } else { on });
            parameters.push(Parameter::number(MODULE, format!("{path}/level"), format!("{label} · LEVEL"), -60.0, 10.0, "dB", 0.5).read(ROUTE, format!("{pointer}/db")).write(ROUTE, format!(r#"{{"xp": {{"src": "{source}", "dst": "{destination}", "db": $v}}}}"#)));
        }
    }
    // The talk groups of the TALK row: the key (held or latched, let go when its control connection closes) and the name.
    const GROUPS: &str = "/api/coms/talk-groups";
    for number in 1..=crate::talk_groups::TALK_GROUPS {
        let index = number - 1;
        parameters.push(Parameter::boolean(MODULE, format!("coms/group/{number}/talk"), format!("TALK GROUP {number} · TALK")).read(GROUPS, format!("/groups/{index}/talk")).write(GROUPS, format!(r#"{{"number": {number}, "talk": $v}}"#)).on_air().momentary());
        parameters.push(Parameter::text(MODULE, format!("coms/group/{number}/name"), format!("TALK GROUP {number} · NAME")).read(GROUPS, format!("/groups/{index}/name")).write(GROUPS, format!(r#"{{"number": {number}, "name": $v}}"#)));
    }
    let inputs: Vec<&str> = std::iter::once("").chain(crate::IFB_BUSES).chain(crate::SOURCES).collect();
    for number in 1..=8 {
        let (index, path, label) = (number - 1, format!("coms/ifb/{number}"), format!("IFB {number}"));
        parameters.push(Parameter::number(MODULE, format!("{path}/depth"), format!("{label} · DEPTH"), -40.0, 0.0, "dB", 0.5).read(ROUTE, format!("/ifb/{index}/depth_db")).write(ROUTE, format!(r#"{{"ifb": {{"n": {number}, "depth_db": $v}}}}"#)).on_air());
        for slot in 1..=5 {
            parameters.push(Parameter::options(MODULE, format!("{path}/order/{slot}"), format!("{label} · ORDER {slot}"), &inputs).read(ROUTE, format!("/ifb/{index}/order/{}", slot - 1))
                .write(ROUTE, format!(r#"{{"ifb": {{"n": {number}, "slot": {slot}, "input": $v}}}}"#)).on_air());
        }
        let (path, label) = (format!("coms/stn/{number}"), format!("M7886 STN {number}"));
        let turret_body = |key: &str| format!(r#"{{"stn": {{"n": {number}, "{key}": $v}}}}"#);
        parameters.push(Parameter::boolean(MODULE, format!("{path}/mic"), format!("{label} · MIC ON")).read(ROUTE, format!("/stn/{index}/mic")).write(ROUTE, turret_body("mic")).on_air());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/talkback"), format!("{label} · TALKBACK")).read(ROUTE, format!("/stn/{index}/talkback")).write(ROUTE, turret_body("talkback")).on_air().momentary());
        parameters.push(Parameter::boolean(MODULE, format!("{path}/flick"), format!("{label} · FLICK (the M755 lamp blinks)")).read(ROUTE, format!("/stn/{index}/flick")).write(ROUTE, turret_body("flick")));
        for (key, name, what) in [("spk_db", "speaker", "SPEAKER"), ("hs_l_db", "headset_l", "HEADSET L"), ("hs_r_db", "headset_r", "HEADSET R")] {
            parameters.push(Parameter::number(MODULE, format!("{path}/{name}"), format!("{label} · {what}"), -60.0, 10.0, "dB", 0.5).read(ROUTE, format!("/stn/{index}/{key}")).write(ROUTE, turret_body(key)));
        }
        // The speaker dim while the microphone is open (COMS#3).
        parameters.push(Parameter::number(MODULE, format!("{path}/dim"), format!("{label} · SPEAKER DIM"), -60.0, 0.0, "dB", 0.5).read(ROUTE, format!("/stn/{index}/dim_db")).write(ROUTE, turret_body("dim_db")));
    }
    for slot in crate::RECEIVER_SLOTS {
        parameters.push(Parameter::text(MODULE, format!("coms/rx/{slot}"), format!("COMS INPUT {}", slot.to_uppercase())).read(ROUTE, format!("/rx/{slot}/flow")).write(ROUTE, format!(r#"{{"rx": {{"{slot}": $v}}}}"#)).on_air());
    }
    parameters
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
        let (status, groups) = (crate::status(), crate::talk_groups_status());
        for parameter in super::params() {
            if let Some((route, pointer)) = &parameter.get {
                let reply = if route == "/api/coms/talk-groups" { &groups } else { &status };
                assert!(reply.pointer(pointer).is_some(), "{} reads nothing at {pointer}", parameter.path);
            }
            let probe = match &parameter.kind {
                wbs_plugin::params::Kind::Text | wbs_plugin::params::Kind::Enum(_) => serde_json::json!(""),
                _ => serde_json::json!(0),
            };
            parameter.body(&probe).unwrap_or_else(|error| panic!("{error}"));
        }
    }

    /// The hold-to-talk keys, and only those, are momentary: Ember+ releases them when the connection that holds one
    /// closes. `MIC ON`, SLATE and the crosspoints are latched. The body that releases a key must parse.
    #[test]
    fn the_hold_to_talk_keys_are_momentary() {
        let parameters = super::params();
        let momentary: Vec<&str> = parameters.iter().filter(|parameter| parameter.momentary).map(|parameter| parameter.path.as_str()).collect();
        let mut expected = vec!["coms/talkback/op".to_string(), "coms/talkback/prod".to_string()];
        expected.extend((1..=4).map(|number| format!("coms/group/{number}/talk")));
        expected.extend((1..=8).map(|number| format!("coms/stn/{number}/talkback")));
        assert_eq!(momentary, expected);
        for parameter in parameters.iter().filter(|parameter| parameter.momentary) {
            let (route, body) = parameter.body(&serde_json::json!(false)).unwrap();
            if route == "/api/coms/talk-groups" {
                // The key of a talk group: the body lets the key go, and the route takes it.
                assert_eq!(body["talk"], serde_json::json!(false), "{}", parameter.path);
                crate::talk_groups_post(body.as_object().unwrap()).unwrap();
                continue;
            }
            assert_eq!(route, "/api/coms");
            let change = crate::body::parse(body.as_object().unwrap()).unwrap();
            let released = [change.operator_talk, change.producer_talk, change.turret.and_then(|turret| turret.talkback)];
            assert_eq!(released.into_iter().flatten().collect::<Vec<_>>(), [false], "{}", parameter.path);
        }
    }

    #[test]
    fn declares_itself() {
        wbs_plugin::shape::declare(&super::APP);
        wbs_plugin::shape::declare(&super::TURRET);
        let application = wbs_plugin::shape::app_of("wbs-coms-tb1").expect("wbs-coms-tb1 has its app");
        assert_eq!((application.name, application.domain), ("COMS", wbs_plugin::shape::Domain::Intercom));
        let application = wbs_plugin::shape::app_of("wbs-coms-stnin3").expect("wbs-coms-stnin3 has its app");
        assert_eq!((application.name, application.domain), ("TURRET", wbs_plugin::shape::Domain::Turrets));
    }
}
