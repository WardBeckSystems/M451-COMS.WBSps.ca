# Control card: intercom talk keys from Bitfocus Companion over Ember+

A Companion button holds a talk key of the intercom while it is down. Companion speaks Ember+ to the Ward-Beck Audio
Tap (TCP (Transmission Control Protocol) port 9000).

Status of this card: the Tap side is covered by automated tests. The card has **not yet been followed from start to end**
in Companion ([M451-COMS#7](https://github.com/WardBeckSystems/M451-COMS.WBSps.ca/issues/7)).

## Before you start

- The Tap runs, with its Ember+ module.
- Companion on another computer: the Tap must be installed with the Full node profile (`--profile full`). In the other
  profiles port 9000 answers only on the Tap's own computer.
- In the XTM: DISCOVERY, EMBER+ NODE, **CONTROL** is lit. With it off, a press is refused.
- Companion on another computer: its address is in `WBS_CONTROL_PEERS` on the Tap. Without it a press is refused.

## Set up the connection

1. In Companion, add the connection **Generic Ember Plus**.
2. TYPE the Tap's address in **Target Host**, and `9000` in **Target Port**.
3. WATCH the connection status: OK.

## Make a hold-to-talk button

1. Add a button.
2. In its **press** actions, add **Set Value Boolean**. Toggle off, **Value** ticked. Path: one from the table below.
3. In its **release** actions, add **Set Value Boolean** with the same path. Toggle off, **Value** not ticked.

| Key | Path |
|---|---|
| M451 OPERATOR TALK | `WBS Ember tree.NMOS-IS-12.coms.coms-talkback-op` |
| M451 PRODUCER TALK | `WBS Ember tree.NMOS-IS-12.coms.coms-talkback-prod` |
| M7886 turret 1 TALKBACK (2 to 8 the same way) | `WBS Ember tree.NMOS-IS-12.coms.coms-stn-1-talkback` |

The talk goes where the matrix sends it: make the crosspoints first (M451 routing keys or M712M).

## Check it

1. HOLD the button: in the XTM, INTERCOM shows the key lit.
2. LET GO: it goes out.
3. HOLD the button and disable the Companion connection: the key goes out.
4. HOLD the button and pull the network cable of the Companion computer: the key goes out within a few seconds.

## What releases the key, and what does not

The Tap releases these three kinds of key when the Ember+ connection that pressed it ends:

- the connection closes, or
- it stops answering keep-alive requests for 3 seconds (the Tap asks each second while a key is held).

The release does **not** cover:

- A button surface that loses its link to Companion (a network panel, a web button page). The Tap sees only Companion.
- A key pressed another way: the XTM, the HTTP (HyperText Transfer Protocol) API (Application Programming Interface), or
  the `Post()` function of the tree's API block. Use the parameters in the table.
- Latched keys: MIC ON, SLATE and the matrix crosspoints (the TALK keys of the line and panel modules are crosspoints).

After a reconnection the key stays off: press the button again.
