// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The work of the intercom that is not for its audio threads: the labels and the errors of the receivers, their sound
//! cards, and the reports of the endpoints. Each clerk runs on the opener thread (wbs_rackio opener.rs) of its audio
//! thread: one for the matrix (engine.rs), one for each endpoint (endpoint.rs).
//!
//! Why a separate file: the audio loops open no file, start no thread and allocate nothing
//! (WardBeckSystems/WBSps.ca-Site-building-tools#64).

use crate::endpoint::{report, wanted, Link};
use crate::inputs::{on_helper, sound_card_inputs, InputShare, Opened, SoundCard};
use crate::{lock, state, RATE, RECEIVER_SLOTS};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use wbs_mxl::CommitWatch;
use wbs_rackio::opener::{Clerk, Tried};
use wbs_rackio::{Reader, MAXIMUM_CHANNELS};

/// How long the keeper waits after a refusal before it tries a sound card again.
const TRY_AGAIN: Duration = Duration::from_secs(1);

/// Keeps the sound card of one receiver: it opens it on a helper thread, and closes it when the receiver changes.
pub(crate) struct CardKeeper {
    /// The receiver slot, for the log.
    slot: String,
    /// The sound card that is wanted ("": none).
    device: String,
    card: Option<SoundCard>,
    /// The sound card that a helper thread is opening. Why: `pactl` and parec can wait, and the other receivers of this
    /// opener thread must not wait with them.
    opening: Option<Receiver<Opened>>,
    tried: Option<Instant>,
    /// The description of the sound card, as the face shows it; its name until the helper has read it.
    pub(crate) label: String,
    /// Why the last try failed; empty when it did not.
    pub(crate) refusal: String,
    share: Arc<InputShare>,
}

impl CardKeeper {
    pub(crate) fn new(slot: &str, share: &Arc<InputShare>) -> CardKeeper {
        CardKeeper { slot: slot.into(), device: String::new(), card: None, opening: None, tried: None, label: String::new(), refusal: String::new(), share: share.clone() }
    }

    /// Follows the receiver `source`: a sound card (`hw:<device>`) is opened, and another one is closed.
    pub(crate) fn follow(&mut self, source: &str, now: Instant) {
        let device = source.strip_prefix("hw:").unwrap_or("");
        if self.device != device {
            *lock(&self.share.card) = None;
            (self.card, self.opening, self.tried) = (None, None, None);
            (self.device, self.label) = (device.into(), device.into());
            self.refusal.clear();
        }
        self.poll();
        let is_due = self.tried.is_none_or(|tried| now.saturating_duration_since(tried) >= TRY_AGAIN);
        if self.device.is_empty() || self.card.is_some() || self.opening.is_some() || !is_due {
            return;
        }
        self.tried = Some(now);
        let (device, slot) = (self.device.clone(), self.slot.clone());
        self.opening = Some(on_helper(move || {
            let card = SoundCard::open(&device, &slot);
            let wanted = format!("hw:{device}");
            let label = sound_card_inputs().iter().find(|sound_card| sound_card["id"] == wanted.as_str()).and_then(|sound_card| sound_card["label"].as_str().map(String::from)).unwrap_or(device);
            (card, label)
        }));
    }

    /// Takes over the sound card that the helper thread opened, if it is done, and hands its queue to the audio thread.
    fn poll(&mut self) {
        let Some(opening) = &self.opening else { return };
        match opening.try_recv() {
            Ok((card, label)) => {
                self.label = label;
                match card {
                    Ok(card) => {
                        *lock(&self.share.card) = Some((format!("hw:{}", self.device), card.queue()));
                        self.card = Some(card);
                        self.refusal.clear();
                    }
                    Err(refusal) => self.refusal = refusal,
                }
                self.opening = None;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => self.opening = None,
        }
    }
}

/// Takes out the reader of a flow with more channels than an input takes. Gives what is wrong with it.
///
/// Why: a flow of another program can have 1024 channels, and the buffers of an input are kept for all of them.
fn refuse_wide(entry: &mut Tried) -> Option<String> {
    let channel_count = entry.reader.as_ref()?.channels();
    if (1..=MAXIMUM_CHANNELS).contains(&channel_count) {
        return None;
    }
    entry.reader = None;
    Some(format!("{}: {channel_count} channels (1 … {MAXIMUM_CHANNELS})", entry.source))
}

/// The clerk of the matrix. Its opener has a place for each receiver slot, then the returns, whose misses are silence.
pub(crate) struct MatrixClerk {
    /// For each receiver slot: its source, what is wrong with it, and its sound card.
    sources: Vec<String>,
    problems: Vec<String>,
    cards: Vec<CardKeeper>,
    /// The slots of the panels: their endpoints open those (endpoint.rs).
    is_panel: Vec<bool>,
    /// For each place of the opener.
    shares: Vec<Arc<InputShare>>,
}

impl MatrixClerk {
    /// `shares` has one for each place of the opener.
    pub(crate) fn new(shares: &[Arc<InputShare>]) -> MatrixClerk {
        MatrixClerk {
            sources: vec![String::new(); RECEIVER_SLOTS.len()],
            problems: vec![String::new(); RECEIVER_SLOTS.len()],
            cards: RECEIVER_SLOTS.iter().zip(shares).map(|(slot, share)| CardKeeper::new(slot, share)).collect(),
            is_panel: RECEIVER_SLOTS.iter().map(|slot| crate::panel(&slot.to_ascii_uppercase()).is_some()).collect(),
            shares: shares.to_vec(),
        }
    }

    /// Notes what is wrong with a receiver that was tried. Gives its label.
    fn settle_receiver(&mut self, entry: &Tried) -> Option<String> {
        let slot = RECEIVER_SLOTS[entry.place];
        let Some(reader) = &entry.reader else {
            self.problems[entry.place] = format!("{slot}: {} not found", entry.source);
            return None;
        };
        self.problems[entry.place] = if reader.rate() == RATE { String::new() } else { format!("{slot}: {} Hz (COMS runs at {RATE})", reader.rate()) };
        Some(reader.label())
    }
}

impl Clerk for MatrixClerk {
    fn settle(&mut self, tried: &mut [Tried]) {
        let receivers = lock(state()).receivers.clone();
        let mut labels = Vec::new();
        for place in (0..RECEIVER_SLOTS.len()).filter(|place| !self.is_panel[*place]) {
            let source = receivers.get(RECEIVER_SLOTS[place]).map_or("", String::as_str);
            if self.sources[place] != source {
                self.sources[place] = source.into();
                self.problems[place].clear();
            }
            self.cards[place].follow(source, Instant::now());
            if source.starts_with("hw:") {
                self.problems[place].clone_from(&self.cards[place].refusal);
                labels.push((place, self.cards[place].label.clone()));
            }
        }
        for entry in tried.iter_mut().filter(|entry| entry.is_new) {
            let refusal = refuse_wide(entry);
            if let Some(reader) = &entry.reader {
                self.shares[entry.place].make_room(reader.channels());
            }
            if self.sources.get(entry.place) != Some(&entry.source) {
                continue; // a return, or a source that is wanted no more
            }
            let label = self.settle_receiver(entry);
            if let Some(refusal) = refusal {
                self.problems[entry.place] = format!("{}: {refusal}", RECEIVER_SLOTS[entry.place]);
            }
            labels.extend(label.map(|label| (entry.place, label)));
        }
        let mut coms = lock(state());
        coms.errors = self.problems.iter().filter(|problem| !problem.is_empty()).cloned().collect();
        // Only for a receiver that still wants that source: a change meanwhile removed its label.
        for (place, label) in labels {
            if coms.receivers.get(RECEIVER_SLOTS[place]) == Some(&self.sources[place]) {
                coms.labels.insert(RECEIVER_SLOTS[place].to_string(), label);
            }
        }
    }
}

/// What the audio thread of an endpoint and its clerk share.
#[derive(Default)]
pub(crate) struct EndpointNews {
    /// The commits of the receiver (Tap #30). Why here: a watch is a map of a file, so the clerk opens it and closes it.
    pub(crate) watch: Mutex<Option<Arc<CommitWatch>>>,
    /// The leg that is heard, as its place in `LEGS`.
    pub(crate) leg: AtomicU8,
    /// The microphone of a turret comes through its chain.
    pub(crate) is_live: AtomicBool,
    /// For each place of the opener.
    pub(crate) shares: [Arc<InputShare>; ENDPOINT_PLACES],
}

/// The names of the legs in a report ("": no backup leg is open).
pub(crate) const LEGS: [&str; 4] = ["", "A", "B", "DEAD"];

/// The places of an endpoint in its opener: its receiver, the return of a turret's chain, and the WebRTC backup leg. Only a
/// missing receiver is told.
pub(crate) const RECEIVER: usize = 0;
pub(crate) const CHAIN_RETURN: usize = 1;
pub(crate) const BACKUP: usize = 2;
pub(crate) const ENDPOINT_PLACES: usize = 3;

/// The clerk of one endpoint.
pub(crate) struct EndpointClerk {
    slot: String,
    is_turret: bool,
    /// None: this process holds the state.
    link: Option<Arc<Link>>,
    news: Arc<EndpointNews>,
    card: CardKeeper,
    source: String,
    label: String,
    error: String,
    /// The last report, sent again only when it changes (and each 10 s, for a COMS process that restarted).
    said: Value,
    said_at: Instant,
}

impl EndpointClerk {
    pub(crate) fn new(slot: &str, is_turret: bool, link: Option<Arc<Link>>, news: &Arc<EndpointNews>) -> EndpointClerk {
        let card = CardKeeper::new(slot, &news.shares[RECEIVER]);
        EndpointClerk { slot: slot.into(), is_turret, link, news: news.clone(), card, source: String::new(), label: String::new(), error: String::new(), said: Value::Null, said_at: Instant::now() }
    }

    /// Notes the label of the receiver that was tried, or what is wrong with it.
    fn settle_receiver(&mut self, entry: &Tried) {
        let slot = &self.slot;
        let Some(reader) = &entry.reader else {
            self.error = format!("{slot}: {} not found", entry.source);
            return;
        };
        self.error = if reader.rate() == RATE { String::new() } else { format!("{slot}: {} Hz (COMS runs at {RATE})", reader.rate()) };
        self.label = reader.label();
        // A flow with no ring has no header to watch. The reader is a want, so its ring comes now.
        if let Reader::Own(flow) = reader {
            flow.birth();
        }
        let watch = reader.watch().map(Arc::new);
        *lock(&self.news.watch) = watch;
    }

    /// Tells the state what changed.
    fn tell(&mut self) {
        let leg = LEGS[usize::from(self.news.leg.load(Ordering::Acquire))];
        let is_live = self.is_turret.then(|| self.news.is_live.load(Ordering::Acquire));
        let now = json!({"slot": self.slot, "label": self.label, "error": self.error, "ab": leg, "chain_live": is_live});
        if (now != self.said || self.said_at.elapsed() >= Duration::from_secs(10)) && report(&now, self.link.as_deref()) {
            (self.said, self.said_at) = (now, Instant::now());
        }
    }
}

impl Clerk for EndpointClerk {
    fn settle(&mut self, tried: &mut [Tried]) {
        if let Some(source) = wanted(&self.slot, self.link.as_deref()).filter(|source| *source != self.source) {
            self.source = source;
            self.label.clear();
            self.error.clear();
        }
        self.card.follow(&self.source, Instant::now());
        if self.source.starts_with("hw:") {
            self.error.clone_from(&self.card.refusal);
            self.label.clone_from(&self.card.label);
        }
        for entry in tried.iter_mut().filter(|entry| entry.is_new) {
            let refusal = refuse_wide(entry);
            if let Some(reader) = &entry.reader {
                self.news.shares[entry.place].make_room(reader.channels());
            }
            if entry.place == RECEIVER && entry.source == self.source {
                self.settle_receiver(entry);
                if let Some(refusal) = refusal {
                    self.error = format!("{}: {refusal}", self.slot);
                }
            }
        }
        self.tell();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flow of 65 channels is refused with its reason; one of 64 channels is kept.
    #[test]
    fn a_flow_with_too_many_channels_is_refused() {
        let base = std::env::temp_dir().join(format!("wbs-coms-wide-{}", std::process::id()));
        let tried = |channel_count: usize| {
            let flow = wbs_mxl::MxlFlow::new(&base.to_string_lossy(), "dom", "wbs-flow-wide", "WIDE", RATE, channel_count, 4800, 256, "generator");
            Tried { place: 0, source: "wbs-flow-wide".into(), is_new: true, reader: Some(Reader::Own(Arc::new(flow))), problem: String::new() }
        };
        let mut wide = tried(MAXIMUM_CHANNELS + 1);
        assert_eq!(refuse_wide(&mut wide).as_deref(), Some("wbs-flow-wide: 65 channels (1 … 64)"));
        assert!(wide.reader.is_none());
        let mut fitting = tried(MAXIMUM_CHANNELS);
        assert_eq!(refuse_wide(&mut fitting), None);
        assert!(fitting.reader.is_some());

        let news = Arc::new(EndpointNews::default());
        let mut clerk = EndpointClerk::new("no-slot", false, None, &news);
        clerk.source = wanted("no-slot", None).unwrap_or_default();
        let mut tried = [Tried { source: clerk.source.clone(), ..tried(MAXIMUM_CHANNELS + 1) }];
        clerk.settle(&mut tried);
        assert!(tried[0].reader.is_none(), "the audio thread gets no reader");
        assert!(clerk.error.contains("65 channels"), "{}", clerk.error);
    }
}
