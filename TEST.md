# Test: INTERCOM (COMS)

The talk buses: the M451 talkback, eight M7887 coms lines, eight M7880 panels, eight M7886 turrets with their chains
and tallies, the IFBs (M7889), the MATRIX (M712M), two test meters (M405F) and MICROCOM III (M7003).

## Automated test

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

Run this command in the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repository
is a submodule):

```sh
node tools/module-test.mjs COMS.WBSps.ca
```

The command uses [test/module-test.json](test/module-test.json). It checks these items:

| Check | What it checks |
|---|---|
| Links | Each link in the Markdown and HTML of this repository goes to a file that git tracks, and each `#anchor` to a heading |
| `cargo test -p wbs-coms` | The talk groups: only the group's destinations, two groups, OPERATOR TALK on too, the party line, no allocation, an old file, the talk key is never kept. The crosspoints and the keys (no feedback through a COMS output). The IFB interrupt order. The devices list. Eight IFBs, each with a return. The M7880 and M7886 keys. Each panel its own endpoint. The mix-minus of each kind, and the own CUE inputs. The chain of each turret. The load of an old save. Each parameter reads a value and its body parses. coms.json: an interrupted save keeps the old file, and a file that does not parse is logged. The NDI LINE preset against a fake NDI bucket: on sets NDI TX n, NDI RX n and the line's receiver; off clears only what it set; a loop through our own NDI TX n is refused and NDI goes back as it was. The hold-to-talk keys (OPERATOR, PRODUCER, TALKBACK), and only those, are momentary. The A/B failover, also on real rings. The M451 while it runs: a changed receiver, a source that comes late, each talk key, the slate, and no old audio after a wake. The intercom as the Tap starts it: each turret's chain wired, line 1 on its backup leg and with no leg, turret 1 through its chain and dry again, and the sleep and the wake of the Tap. The typed reply and `POST` body against their schemas. |
| [test/check-pages.mjs](test/check-pages.mjs) | The pages of keys of the M7887 (six keys a module): BACK and NEXT loop round the three pages; BACK or NEXT glows when the page it goes to has a key that is in; the page of each line is kept across a reload |
| The XTM, headless, on INTERCOM | At least 10 modules; M451, M7887 and M712M show; no part goes out of a module; no script error |
| The XTM, headless, on MONITORING → IFB | At least 8 modules; M7889 shows; no part goes out of a module; no script error |
| `GET /api/coms`, `GET /api/microcom` (only when the Tap answers on :8467) | 200 JSON with the listed keys |

Exit 0: each part passed or was skipped. A failure tells why under the summary table; the screenshot is in the
scratch folder.

## Test by hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM.

1. Open INTERCOM. Pick the OPERATOR mic on the M451. Hold TB 1: make sure that the operator is heard on talkback
   bus 1 (its bar moves). ALL sends to each bus.
2. Push SLATE: make sure that the 25 Hz slate tone goes out 20 dB under nominal.
3. On an M7887, click the red screen, type a name on the dot keyboard and push Enter. Make sure that the name shows
   on its strips, the IFB lists and the MATRIX.
4. Push TALK in the cell of another line: make sure that the RX / TX lamps come on. LISTEN hears it.
5. On an M7887, push NEXT: the screen, the six keys and the tape show the next three places (L4 L5 L6), then L7 L8
   ALL, then back to the first. A tap on the red screen does the same; a hold (or a right click) on a third of it
   assigns that key. Put a key in, then go to another page: BACK or NEXT glows, the one that goes to the key. Reload:
   each line shows the page it had.
6. On the MATRIX, click a cell: on / off. Wheel: its level. Double-click: 0 dB.
7. Open MONITORING → IFB. Set an INTERRUPT ORDER input and talk on it. Make sure that the gate lamp and INTERRUPT
   come on and that the program goes down.
8. On a TURRETS tab, push MIC ON: make sure that the M755 lamp is red. Hold TALKBACK: the lamp is yellow.
   Follow the [Companion control card](docs/companion-control-card.md) from start to end.
9. On the tab after the MATRIX, click MICROCOM III and type (Alt+1 … Alt+0 = F1 … F10). The status panel tells which Matrix
   Engine runs.
10. NDI LINE (needs the NDI runtime and a second machine with an NDI receiver and sender): on the second machine send
    an NDI source, then pick it on NDI RX 1 (MOIP → NDI). On COMS LINE 1 push NDI: it lights, NDI TX 1 sends
    `wbs-coms-line1` with SEND on, and LINE 1's screen shows NDI RX 1. Push TALK on LINE 1 with a tone on the
    OPERATOR mic: the second machine hears it on this machine's NDI TX 1; its source is heard back on LINE 1 (RX
    lamp). Set NDI RX 1 to this machine's own NDI TX 1 and push NDI again: it is refused (would feed back) and
    nothing changes. Push NDI on a lit line: it goes out, NDI TX 1 stops.

11. TALK row (needs a real microphone on OPERATOR): in the footer, push the name of TALK 1 and set a group of a talk
    bus, a panel and an IFB; SAVE. Tap TALK 1: the key lights and each of the three hears you; the IFB's programme
    goes down. Tap again: it stops. Hold TALK 1 for a second and let go: it talks only while held, also on a touch
    screen. Latch a key, close each page, wait a minute and listen on a destination: the group still talks. Stop the
    Tap while a group talks and start it: no group talks, and the groups are kept. This step is not tested by a
    program.

Last test by hand: none recorded.

## Links

[.github/workflows/links.yml](.github/workflows/links.yml) checks each Markdown link on each push, on each pull
request and each week (two at a time; a 429 counts as a pass). For the links to other sites, add `--external` to the
command above.

## Test this repository alone

A clone of this repository is enough: the shared crates come from git. On Linux, first install `libasound2-dev libudev-dev pkg-config`.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```
