// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The NDI (Network Device Interface) LINE preset: an M7887 coms line patched to NDI `RX n` and back out on NDI `TX n` (NDI.WBSps.ca#6).
//!
//! Why: a coms line to a far end over NDI took three settings in two racks (the line's receiver, the transmitter's
//! input, the receiver's source). The NDI key on the line's face does them in one push. POST /api/coms
//! `{"ndi_line": {"n": 1, "on": true, "source": "<NDI source name>"}}`:
//! - ON: NDI `TX n` sends the line (`src` wbs-coms-line<n>, SEND on); NDI `RX n` takes `source` when it is given (else it
//!   keeps its source) and is on; the line's receiver takes NDI `RX n` (wbs-ndi-rx<n>).
//! - OFF: only what the preset set goes: NDI `TX n` goes off when it still sends this line, and the line's receiver
//!   is cleared when it still takes NDI `RX n`. NDI `RX n` keeps its source (another receiver may take it).
//!
//! The loop guard (COMS.WBSps.ca#2) checks the line's new receiver after NDI is set. When it refuses (NDI `RX n` takes
//! our own NDI `TX n`, so the line would hear itself), NDI goes back to what it was, and the POST changes nothing.
//!
//! COMS does not depend on NDI (DOCUMENTATION.md section 4): it talks to it only through the host (/api/ndi), and
//! NDI says which slots it has. Call these without the COMS state lock: NDI's own guard walks the signal path, which
//! reads the COMS status.

use serde_json::{json, Value};
use wbs_plugin::reply::Reply;

/// Gives the MXL (Media eXchange Layer) flow id of `NDI RX` `number`: "wbs-ndi-rx<n>". Why: the line's receiver takes it (NDI.WBSps.ca rx_flow_id).
pub fn ndi_receiver_flow(number: usize) -> String {
    format!("wbs-ndi-rx{number}")
}

/// Gives the text of a JSON (JavaScript Object Notation) reply that is not 200: its "error" or "refused", else the body. Why: `ndi` errors.
fn why(body: &[u8]) -> String {
    let value: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
    value["error"].as_str().or(value["refused"].as_str()).map(str::to_string).unwrap_or_else(|| String::from_utf8_lossy(body).into_owned())
}

/// Sends `body` to POST /api/ndi through the host and gives the NDI rack after it.
///
/// Why: the preset changes NDI `TX n` and `RX n`. An install that may not transmit answers 409 {"refused"}: an error.
fn ndi(body: Value) -> Result<Value, String> {
    match wbs_plugin::route_post("/api/ndi", &body.to_string()) {
        Some(Ok(Reply::Json(200, reply_body))) => serde_json::from_slice(&reply_body).map_err(|error| format!("NDI: {error}")),
        Some(Ok(Reply::Json(_, reply_body))) => Err(format!("NDI: {}", why(&reply_body))),
        Some(Ok(_)) => Err("NDI: the answer is not JSON".into()),
        Some(Err(error)) => Err(format!("NDI: {error}")),
        None => Err("there is no NDI in this Tap".into()),
    }
}

/// Gives the NDI rack now (GET /api/ndi), or None. Why: the preset reads NDI `TX n` and `RX n` before it changes them.
fn ndi_status() -> Option<Value> {
    let Some(Ok(Reply::Json(200, reply_body))) = wbs_plugin::route_get("/api/ndi", "") else { return None };
    serde_json::from_slice(&reply_body).ok()
}

/// Gives the POST bodies that put NDI `TX n` and `RX n` back as they are in `ndi_rack` (the GET /api/ndi reply).
///
/// Why: when the loop guard refuses the line's receiver, NDI must not stay changed.
fn restore_bodies(ndi_rack: &Value, number: usize) -> [Value; 2] {
    let (transmitter, receiver) = (&ndi_rack["tx"][number - 1], &ndi_rack["rx"][number - 1]);
    [
        json!({"tx": {"n": number, "enable": transmitter["enable"].as_bool().unwrap_or(false), "src": transmitter["src"].as_str().unwrap_or("")}}),
        json!({"rx": {"n": number, "enable": receiver["enable"].as_bool().unwrap_or(false), "source": receiver["source"].as_str().unwrap_or("")}}),
    ]
}

/// Sets NDI for the NDI LINE preset of line `number` and gives the flow that the line's receiver must take (`current`: what
/// it takes now; "" when the preset goes off and it took NDI `RX n`). `guard` is the COMS loop guard for line<n>.
///
/// Why: lib.rs `post` calls it before the state lock, and then sets the receiver with the rest of the body.
pub fn apply(number: usize, on: bool, source: Option<&str>, current: &str, guard: impl Fn(&str) -> Result<(), String>) -> Result<String, String> {
    let line = crate::flow_id(&format!("line{number}"));
    let ndi_rack = ndi_status().ok_or("there is no NDI in this Tap")?;
    let slots = ndi_rack["tx"].as_array().map_or(0, Vec::len);
    if !(1..=slots).contains(&number) {
        return Err(format!("NDI LINE: NDI has {slots} transmitters, so only LINE 1 … {slots}"));
    }
    if !on {
        if ndi_rack["tx"][number - 1]["src"].as_str() == Some(&line) {
            ndi(json!({"tx": {"n": number, "enable": false, "src": ""}}))?;
        }
        return Ok(if current == ndi_receiver_flow(number) { String::new() } else { current.to_string() });
    }
    ndi(json!({"tx": {"n": number, "enable": true, "src": line}}))?;
    let receiver_body = match source.map(str::trim).filter(|source_name| !source_name.is_empty()) {
        Some(source_name) => json!({"rx": {"n": number, "enable": true, "source": source_name}}),
        None => json!({"rx": {"n": number, "enable": true}}),
    };
    let checked = ndi(receiver_body).and_then(|_| guard(&ndi_receiver_flow(number)));
    if let Err(error) = checked {
        // NDI goes back as it was, so that a refused POST changes nothing.
        for body in restore_bodies(&ndi_rack, number) {
            if let Err(restore_error) = ndi(body) {
                wbs_log::warn("coms", &format!("NDI LINE {number}: NDI not put back: {restore_error}"));
            }
        }
        return Err(error);
    }
    Ok(ndi_receiver_flow(number))
}

/// Tests the preset against a fake NDI rack (/api/ndi) in the host's registry.
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use wbs_plugin::reply::{json_reply, RouteResult};
    use wbs_plugin::Plugin;

    /// The fake NDI rack: four transmitters and four receivers, as GET /api/ndi gives them.
    static FAKE: Mutex<Option<Value>> = Mutex::new(None);

    /// A fake NDI plugin that answers GET and POST /api/ndi from FAKE, as NDI.WBSps.ca does.
    struct FakeNdi;
    impl Plugin for FakeNdi {
        fn name(&self) -> &'static str {
            "coms-test-ndi"
        }
        fn get(&self, path: &str, _query: &str) -> Option<RouteResult> {
            (path == "/api/ndi").then(|| Ok(json_reply(FAKE.lock().unwrap().as_ref().unwrap())))
        }
        fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
            (path == "/api/ndi").then(|| {
                let request: Value = serde_json::from_str(body).unwrap();
                let mut guard = FAKE.lock().unwrap();
                let ndi_rack = guard.as_mut().unwrap();
                for side in ["tx", "rx"] {
                    if let Some(fields) = request[side].as_object() {
                        let number = fields["n"].as_u64().unwrap() as usize;
                        for (field, value) in fields.iter().filter(|(field, _)| *field != "n") {
                            ndi_rack[side][number - 1][field] = value.clone();
                        }
                    }
                }
                Ok(json_reply(ndi_rack))
            })
        }
    }

    /// Puts the fake NDI rack in the registry (once) with every slot off. Why: the test starts from it.
    fn fake_ndi() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| wbs_plugin::register(&FakeNdi));
        let off = |key: &str| json!({"enable": false, key: ""});
        *FAKE.lock().unwrap() = Some(json!({"tx": vec![off("src"); 4], "rx": vec![off("source"); 4]}));
    }

    /// Gives slot `number` of kind `side` of the fake NDI rack. Why: the test reads what the preset set.
    fn fake(side: &str, number: usize) -> Value {
        FAKE.lock().unwrap().as_ref().unwrap()[side][number - 1].clone()
    }

    /// Sends `ndi_line` alone to POST /api/coms and gives the line's receiver after it.
    fn preset(line: Value) -> Result<String, String> {
        let number = line["n"].as_u64().unwrap_or(0);
        let mut request_body = serde_json::Map::new();
        request_body.insert("ndi_line".into(), line);
        crate::post(&request_body).map(|reply| reply["rx"][format!("line{number}")]["flow"].as_str().unwrap_or("").to_string())
    }

    /// Checks the preset on LINE 3 (on, then off) and the loop guard on LINE 4: NDI `RX 4` takes our own NDI `TX 4`, so
    /// LINE 4 would hear itself; the POST is refused and NDI goes back as it was. Lines 3 and 4: the other tests use
    /// lines 1 and 2.
    #[test]
    fn ndi_line_sets_both_sides() {
        fake_ndi();
        // NDI `RX 4` is fed by what NDI `TX 4` sends (our own transmitter), as NDI's hop says.
        wbs_plugin::path::provide(|flow| (flow == "wbs-ndi-rx4").then(|| wbs_plugin::path::Hop::new().flow(fake("tx", 4)["src"].as_str().unwrap_or(""))));
        assert_eq!(preset(json!({"n": 3, "on": true, "source": " FAR (LINE) "})).unwrap(), "wbs-ndi-rx3");
        assert_eq!(fake("tx", 3), json!({"enable": true, "src": "wbs-coms-line3"}));
        assert_eq!(fake("rx", 3), json!({"enable": true, "source": "FAR (LINE)"}));
        assert_eq!(preset(json!({"n": 3, "on": false})).unwrap(), "", "off: the receiver goes");
        assert_eq!(fake("tx", 3), json!({"enable": false, "src": ""}), "off: the transmitter goes");
        assert_eq!(fake("rx", 3)["source"], json!("FAR (LINE)"), "off: the receiver keeps its source");
        let error = preset(json!({"n": 4, "on": true})).unwrap_err();
        assert!(error.contains("would feed back through wbs-coms-line4"), "{error}");
        assert_eq!(fake("tx", 4), json!({"enable": false, "src": ""}), "refused: NDI TX 4 as it was");
        assert_eq!(fake("rx", 4), json!({"enable": false, "source": ""}), "refused: NDI RX 4 as it was");
        assert!(preset(json!({"n": 5, "on": true})).unwrap_err().contains("only LINE 1 … 4"));
    }

    #[test]
    fn restore_bodies_give_back_each_side() {
        let ndi_rack = json!({"tx": [{"enable": true, "src": "a"}], "rx": [{"enable": false, "source": "B (C)"}]});
        assert_eq!(restore_bodies(&ndi_rack, 1), [json!({"tx": {"n": 1, "enable": true, "src": "a"}}), json!({"rx": {"n": 1, "enable": false, "source": "B (C)"}})]);
    }

    #[test]
    fn why_reads_error_and_refused() {
        assert_eq!(why(br#"{"refused": "no transmit"}"#), "no transmit");
        assert_eq!(why(br#"{"error": "bad"}"#), "bad");
        assert_eq!(why(b"plain"), "plain");
    }
}
