# M451-COMS.WBSps.ca

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M451 Talkback Module

```mermaid
flowchart LR
    M451__microphones(["OPERATOR / PRODUCER"])
    M451__keys{{"TALK KEYS"}}
    M451__sum(("TALK SUM"))
    M451__detector>"PEAK DETECTOR"]
    M451__compressor["COMPRESSOR"]
    M451__level[/"TALK LEVEL"\]
    M451__slate(["SLATE TONE"])
    M451__all[["ALL KEY"]]
    M451__microphones --> M451__keys
    M451__keys --> M451__sum
    M451__sum --> M451__compressor
    M451__compressor --> M451__level
    M451__level --> M712M__crosspoints
    M451__sum --> M451__detector
    M451__detector -.-> M451__compressor
    M451__slate --> M712M__crosspoints
    M451__all -.-> M712M__crosspoints
    M712M__crosspoints["M712M · CROSSPOINTS"]:::outside
    classDef outside stroke-dasharray: 4 4
```

### M7880-M7887-M7888 Line panel, coms line and super panel (the same endpoint and matrix code)

```mermaid
flowchart LR
    M7880_M7887_M7888__receive(["LINE / PANEL RECEIVE"])
    M7880_M7887_M7888__backup(["BACKUP LEG"])
    M7880_M7887_M7888__failover{{"A / B FAILOVER"}}
    M7880_M7887_M7888__cue(["CUE INPUT"])
    M7880_M7887_M7888__transmit(["PANEL TRANSMIT"])
    M7880_M7887_M7888__receive --> M7880_M7887_M7888__failover
    M7880_M7887_M7888__backup --> M7880_M7887_M7888__failover
    M7880_M7887_M7888__failover --> M712M__crosspoints
    M7880_M7887_M7888__cue --> M712M__crosspoints
    M712M__party --> M7880_M7887_M7888__transmit
    M712M__crosspoints["M712M · CROSSPOINTS"]:::outside
    M712M__party["M712M · PARTY MIX-MINUS"]:::outside
    classDef outside stroke-dasharray: 4 4
```

### M712M Talk Matrix

```mermaid
flowchart LR
    M712M__program(["PROGRAM"])
    M712M__router(["ROUTER SOURCES"])
    M712M__meters>"SOURCE METERS"]
    M712M__crosspoints(("CROSSPOINTS"))
    M712M__party(("PARTY MIX-MINUS"))
    M712M__buses(["BUS OUT"])
    M712M__program --> M712M__crosspoints
    M712M__router --> M712M__crosspoints
    M712M__crosspoints --> M712M__party
    M712M__party --> M712M__buses
    M712M__crosspoints --> M712M__meters
```

### M7886 Announcer Turret (eight)

```mermaid
flowchart LR
    M7886__receive(["MIC RECEIVE"])
    M7886__chain["GATE EQ COMP"]
    M7886__gate["MIC / TALKBACK"]
    M7886__microphone_output(["MIC OUT"])
    M7886__dim["SPEAKER DIM"]
    M7886__speaker[/"SPEAKER LEVEL"\]
    M7886__headset[/"HEADSET L / R"\]
    M7886__output(["TURRET OUT"])
    M7886__receive --> M7886__chain
    M7886__chain --> M7886__gate
    M7886__gate --> M712M__crosspoints
    M7886__gate --> M7886__microphone_output
    M712M__party --> M7886__speaker
    M7886__speaker --> M7886__dim
    M7886__dim --> M7886__output
    M712M__party --> M7886__headset
    M7886__headset --> M7886__output
    M7886__gate -.-> M7886__dim
    M712M__crosspoints["M712M · CROSSPOINTS"]:::outside
    M712M__party["M712M · PARTY MIX-MINUS"]:::outside
    classDef outside stroke-dasharray: 4 4
```

### M7889 Headphone Interrupt (eight)

```mermaid
flowchart LR
    M7889__program(["IFB PROGRAM"])
    M7889__returns>"RETURN"]
    M7889__order{{"INTERRUPT ORDER"}}
    M7889__duck["PROGRAM DUCK"]
    M7889__sum(("IFB SUM"))
    M7889__output(["IFB SEND"])
    M7889__program --> M7889__duck
    M7889__duck --> M7889__sum
    M7889__sum --> M7889__output
    M7889__order --> M7889__sum
    M7889__order -.-> M7889__duck
    M712M__crosspoints --> M7889__sum
    M712M__crosspoints --> M7889__order
    M712M__crosspoints -.-> M7889__duck
    M712M__crosspoints["M712M · CROSSPOINTS"]:::outside
    classDef outside stroke-dasharray: 4 4
```

### M405F Test Meters

```mermaid
flowchart LR
    M405F__pick{{"TEST POINT PICKS"}}
    M405F__meter>"VU METERS"]
    M712M__meters --> M405F__meter
    M405F__pick -.-> M405F__meter
    M712M__meters["M712M · SOURCE METERS"]:::outside
    classDef outside stroke-dasharray: 4 4
```

### M755 Tally (lamp only, no audio processing)

```mermaid
flowchart LR
    M755__state[["MIC / PROGRAM STATE"]]
    M755__flick[["FLICK"]]
    M755__lamp(["LAMP"])
    M755__state -.-> M755__lamp
    M755__flick -.-> M755__lamp
    M7886__gate -.-> M755__state
    M7886__gate["M7886 · MIC / TALKBACK"]:::outside
    classDef outside stroke-dasharray: 4 4
```

### M5040R Intercom ANC Receiver (text only, no audio)

```mermaid
flowchart LR
    M5040R__log(["ANC LOG"])
    M5040R__window(["MESSAGE WINDOW"])
    M5040R__log --> M5040R__window
```

### M7003 MICROCOM III (control software on screen, no audio)

```mermaid
flowchart LR
    M7003__screen[["MATRIX SCREEN"]]
    M7003__socket["TAP SOCKET"]
    M7003__screen --> M7003__socket
    M7003__socket --> M7003__screen
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M451 Talkback Module** | OPERATOR AND PRODUCER MICS TO THE TALK BUSES | [#coms](https://xtm.wbsps.ca/#coms) | [M451](https://github.com/WardBeckSystems/MODULES.MONITORING.M451-Talkback-Module) | [wbs-coms](https://github.com/WardBeckSystems/M451-COMS.WBSps.ca/tree/main/rust/src) |
| **M7888 Super Panel** | SIX KEYS: TALK OVER LISTEN, TWO GROUPS | [#coms](https://xtm.wbsps.ca/#coms) | new; from [M7880](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M7880-Intercom-System) | [wbs-coms](https://github.com/WardBeckSystems/M451-COMS.WBSps.ca/tree/main/rust/src) |
| **M5040R Intercom ANC Receiver** | EVERY MESSAGE OF THE INTERCOM, NEWEST LAST | [#coms](https://xtm.wbsps.ca/#coms) | new module | [wbs-anc](https://github.com/WardBeckSystems/M5040-ANC.WBSps.ca/tree/main/rust/src) |
| **M712M Talk Matrix** | EVERY SOURCE TO EVERY DESTINATION, WITH A LEVEL | [#coms-3](https://xtm.wbsps.ca/#coms-3) | new; from [M712](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M712-Intercom-Matrix-Switching-Board) | [wbs-coms](https://github.com/WardBeckSystems/M451-COMS.WBSps.ca/tree/main/rust/src) |
| **M405F Test Meters** | TWO VUS ON ANY POINT OF THE INTERCOM | [#coms-4](https://xtm.wbsps.ca/#coms-4) | [M405F](https://github.com/WardBeckSystems/MODULES.METER.M405F-Test-Meter) | [web/test-points.ts](https://github.com/WardBeckSystems/M451-COMS.WBSps.ca/blob/main/web/test-points.ts) |
| **M7003 MICROCOM III** | THE INTERCOM MATRIX SOFTWARE ON ITS SCREEN | [#coms-4](https://xtm.wbsps.ca/#coms-4) | new; from [M7000](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M7000-7000-Series-Intercom) | [wbs-microcom](https://github.com/WardBeckSystems/Microcom-Simulator/tree/main/rust/src) |
| **M7886 Announcer Turret** | MIC, TALKBACK, SPEAKER AND HEADSET OF ONE ANNOUNCER | [#coms-5](https://xtm.wbsps.ca/#coms-5) | new; from [M7880](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M7880-Intercom-System) | [wbs-coms](https://github.com/WardBeckSystems/M451-COMS.WBSps.ca/tree/main/rust/src) |
| **M755 Tally** | ONE BIG LAMP FOR THE ANNOUNCER'S MIC | [#coms-5](https://xtm.wbsps.ca/#coms-5) | [M755](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M755-Lamp-Driver-Module) | [wbs-coms](https://github.com/WardBeckSystems/M451-COMS.WBSps.ca/tree/main/rust/src) |
| **M7880 Line Panel** | NINE KEY PAIRS: TALK OVER LISTEN | [#coms-13](https://xtm.wbsps.ca/#coms-13) | [M7880](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M7880-Intercom-System) | [wbs-coms](https://github.com/WardBeckSystems/M451-COMS.WBSps.ca/tree/main/rust/src) |
| **M7887 Coms Line** | ONE LINE: TALK AND LISTEN, THREE KEYS A PAGE | [#coms-17](https://xtm.wbsps.ca/#coms-17) | new; from [M494](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M494-Remote-Line-Talkback-Cue-Module) | [wbs-coms](https://github.com/WardBeckSystems/M451-COMS.WBSps.ca/tree/main/rust/src) |
| **M7889 Headphone Interrupt** | TALK OVER THE PROGRAM, WHICH GOES DOWN | [#ifb](https://xtm.wbsps.ca/#ifb) | new; from [M7880](https://github.com/WardBeckSystems/MODULES.COMMUNICATION.M7880-Intercom-System) | [wbs-coms](https://github.com/WardBeckSystems/M451-COMS.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The **INTERCOM** of the Ward-Beck XTM: talk from anyone to anyone, over one 48 kHz matrix in the Ward-Beck Audio Tap.
It has the M451 talkback, 8 coms lines, 8 panels, 8 announcer turrets, 8 headphone interrupts (IFB) and a party bus.

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

- M451 Talkback Module
- M7888 Super Panel
- M5040R Intercom ANC Receiver
- M712M Talk Matrix
- M405F Test Meters
- M7003 MICROCOM III
- M7886 Announcer Turret
- M755 Tally
- M7880 Line Panel
- M7887 Coms Line
- M7889 Headphone Interrupt

### M451 Talkback Module

#### What it is for

The M451 is the talk station of the operator and the producer. Use it to speak to the four talkback buses, to the party line and to one coms line.

#### How it works

The two microphones go through one compressor and one level knob. The result goes to each destination whose key is in. The upper part of the face belongs to one coms line: it sets what that line gets and shows what comes back. The super panel beside it works for the same line. The Audio Tap mixes all the sound, and each bus is a flow that other modules can take.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Name screen** | Shows the name of the line in yellow, 10 characters at most. Click it to write a name. This browser keeps the name. |
| 2 | **RX** | Lights green while sound above −50 dBFS comes back. Click it to select the input. |
| 3 | **TX** | Lights red while sound above −50 dBFS goes out. |
| 4 | **TALK** | Sets the level of the talk sound that goes out, from −∞ to +10 dB. It starts at 0 dB. |
| 5 | **CUE level** | Sets the level of the cue sound that goes out, from −∞ to +10 dB. It starts at 0 dB. |
| 6 | **NDI** | Sends lines 1 to 4 out as NDI (a video network standard that also carries sound), and takes the return from NDI. NDI TX and NDI RX have the number of the line. |
| 7 | **CUE** | Sends the cue sound out. The key stays in. |
| 8 | **CUE screen** | Shows what the CUE key sends: PROGRAM, or an input that you select. Click it to select. |
| 9 | **LINE** | Shows which line this station works for. Click it for the next line. It skips the line of the other super panel. |
| 10 | **OPERATOR** | Opens the operator microphone. A tap leaves the key in; push it again to close the microphone. A hold opens the microphone only while you hold the key. |
| 11 | **PRODUCER** | Opens the producer microphone in the same way. |
| 12 | **THRESHOLD** | Sets where the compressor starts, from −40 to 0 dB. It starts at −20 dB. The ratio is 5 to 1. |
| 13 | **Compressor lamp** | Lights amber while the compressor takes away more than 0.5 dB. |
| 14 | **LEVEL** | Sets the level after the compressor, from −20 to +10 dB. It starts at 0 dB. |
| 15 | **SLATE** | Adds a 25 Hz tone at −38 dBFS. An editor can find the tone later on a recording. |
| 16 | **TB1 to TB4** | Send the talk sound to a talkback bus. A tap leaves a key in. A hold sends only while you hold the key. |
| 17 | **PARTY** | Sends the talk sound to the party line, where all members hear each other. |
| 18 | **ALL** | Sets the TB1 to TB4 keys and the PARTY key all on, or all off. A hold sets them on only while you hold the key; a key that was on before stays on. While only some are on, the lamp of ALL is lit with half cut away: partly on. |
| 19 | **RECEIVERS** | In the drawer under the bottom screw. Select the input of the line, the OPERATOR microphone and the PRODUCER microphone. The drawer also shows the name of the flow that goes out. |

#### How to talk to a talkback bus

1. Push the bottom screw to open the drawer.
2. Pick your microphone at OPERATOR.
3. Push the screw again.
4. Push TB1.
5. Push OPERATOR and speak.
6. Turn THRESHOLD until the amber lamp lights on loud words.
7. Push OPERATOR again when you are ready.

**Result:** The listeners of bus TB1 hear you, and they hear nothing after you close the microphone.

#### How to give a line its program sound

1. Click LINE until it shows the line that you want.
2. Click the CUE screen and pick PROGRAM or an input.
3. Push CUE.
4. Turn CUE level to a comfortable level.

**Result:** The person on the line hears the program, and the TX lamp lights.

#### How to put a slate on a recording

1. Push the key of the bus that goes to the recorder.
2. Push SLATE.
3. Push OPERATOR and say the title and the take.
4. Push OPERATOR and SLATE again.

**Result:** The recording has your voice with a low tone below it.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| OPERATOR is in, but nobody hears you. | No destination key is in, or no microphone is picked. | Push TB1, PARTY or another destination. Then look at OPERATOR in the drawer. |
| The CUE key is in, but the line is silent. | The CUE screen shows an input that has no sound, or the CUE level is down. | Pick PROGRAM at the CUE screen and turn the level up. |
| The face is dark, or a screen shows NO TAP. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

#### Good to know

- The microphone keys and SLATE are off at the start.
- There are two talk stations, one for each super panel.

### M7888 Super Panel

#### What it is for

The M7888 gives one line eight pairs of keys, so that one person can reach many places. Use it to talk to and listen to other lines, panels, turrets and buses.

#### How it works

Each pair of keys has a red screen that shows its target. The upper key talks to the target and the lower key listens to it. The keys work for the line that the M451 beside the panel shows at LINE. The keys are in groups, and BACK and NEXT change between the groups. You can give each key another target and each group a name.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **BACK and NEXT** | Show the other group of keys. A key lights when the other group has a key that is in. |
| 2 | **GROUP** | Shows the name of the group, 8 characters at most. Click it to write a name. It turns green while a TALK key of the group is open. |
| 3 | **Key screens** | Show the target of each pair of keys. Click a screen to give the keys another target. A name turns green while its TALK key is open. |
| 4 | **TALK** | Is the upper key of a pair. It sends the sound of your line to the target. A tap leaves the key in; a hold sends only while you hold it. |
| 5 | **LISTEN** | Is the lower key of a pair. It brings the sound of the target to your line. A tap leaves the key in; a hold works only while you hold it. |
| 6 | **PARTY** | Puts your own line on the party line. It is the upper white key. |
| 7 | **Own TALK** | Sends the talk sound of the M451 down your own line. It is the lower white key. |
| 8 | **Masking tape** | Holds your own words. Click it to write on it, to colour it or to draw on it. |

#### How to talk with another line

1. Click LINE on the M451 until it shows your line.
2. Find the screen of the other line.
3. Push the upper key below that screen and speak.
4. Push the lower key to hear the answer.
5. Push the two keys again when you are ready.

**Result:** The name of the other line is green while you talk to it.

#### How to give a key another target

1. Click the red screen of the key.
2. Pick a group, for example TURRETS.
3. Pick the target.
4. Write a word on the masking tape if you want one.

**Result:** The screen shows the new target, and the two keys below it work for that target.

#### How to find a key that you left open

1. Look at BACK and NEXT.
2. Push the one that is lit.
3. Find the green name.
4. Push its TALK key again.

**Result:** The name is no longer green and the path is closed.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| A pair of keys does nothing and the screen shows a dash. | The keys have no target. | Click the screen and pick a target. |
| The LISTEN key of a target does nothing. | The target is only a destination, for example a zone, and gives no sound. | Use its TALK key only. |
| You hear another person than the one you called. | The panel works for another line. | Look at LINE on the M451 and click it until it shows your line. |
| The face is dark, or a screen shows NO TAP. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

### M5040R Intercom ANC Receiver

#### What it is for

The M5040R shows every text message of the intercom on one screen. Use it to see who wrote what, and when.

#### How it works

Messages travel as ANC (ancillary data, which is data beside the picture and the sound). The Audio Tap receives them for all turrets and panels. The screen shows the name and the time in yellow and the words in red. The newest message is at the bottom. You write an answer at the message screen of a turret or a line panel.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Message log** | Shows the messages, the newest at the bottom. Without a message it shows how many PANELS are CONNECTED. |
| 2 | **MATRIX →** | Goes to the talk crosspoints on the M712M. |

#### How to read a message and answer it

1. Read the yellow name and the red words on the log.
2. Go to an M7886 turret or an M7880 line panel.
3. Touch its message screen.
4. Pick the group and the person.
5. Write the words in REPLY.
6. Push SEND.

**Result:** Your words show on the screen of that person and at the bottom of the log.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The log shows NO TAP. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
| The log shows UPDATE THE TAP. | The Audio Tap is too old for the messages. | Install the newest Audio Tap. |
| The log shows PANELS CONNECTED but no message. | Nobody sent a message since the start. | Send a test message from a turret. |

### M712M Talk Matrix

#### What it is for

The M712M shows every talk path of the intercom as a grid. Use it to make a path that no key has, to set its level, or to see all paths together.

#### How it works

Each row is a source and each column is a destination. The point where they meet is a crosspoint. A lit crosspoint is a path that is on, and it has its own level. The keys of the panels and the matrix set the same paths, so each shows what the other did. The matrix has two modules: the first has the talk station, the program, the lines and the panels as rows. The second has the turrets and the router outputs.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Destinations** | Are the columns: talkback buses, lines, panels, turrets, party line, IFB (interrupted foldback, program sound that talk can interrupt), AUX buses and zones. A bar at each head shows its level. |
| 2 | **Sources** | Are the rows. A bar at each head shows the level of the source. |
| 3 | **Crosspoint** | Turns a path on or off with a click. Drag it up or down, or use the wheel, to set its level from −60 to +10 dB. A double-click sets 0 dB. |
| 4 | **← PANELS** | On the second module, Turrets · Router. Goes back to the panels. |
| 5 | **PROGRAM** | In the drawer under the bottom screw of the first module. Selects the program sound of the PROGRAM row and of the CUE keys. |

#### How to make a path between two lines

1. Find the row of the line that speaks.
2. Go along the row to the column of the line that listens.
3. Click the crosspoint.

**Result:** The crosspoint lights and the second line hears the first.

#### How to make one path softer

1. Find the crosspoint of the path.
2. Put the pointer on it.
3. Turn the wheel down, 1 dB for each notch.
4. Read the level in the crosspoint.

**Result:** Only this path is softer. The other paths of the source keep their level.

#### How to send talk to a loudspeaker zone

1. Find the row TALK.
2. Go along it to the ZONE column that you want.
3. Click the crosspoint.
4. Open a microphone on the M451 and speak.
5. Click the crosspoint again when you are ready.

**Result:** Your voice comes out in that zone only.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| A crosspoint is lit but the listener hears nothing. | The source gives no sound, or the level of the crosspoint is very low. | Look at the bar of the source. Then double-click the crosspoint for 0 dB and make sure that it is lit. |
| A member of the party line does not hear the own voice. | The party line takes the own voice away for each member. | This is correct. Do nothing. |
| The face is dark, or a screen shows NO TAP. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

#### Good to know

- A path into an IFB is always heard and also lowers its program.

### M405F Test Meters

#### What it is for

The M405F puts four needles on any points of the intercom. Use it to find where a sound stops.

#### How it works

Each module has two VU meters (volume unit meters), one above the other. The screen beside a meter shows what the meter reads. You can pick a bus, a line, a panel, a turret, an IFB or a router output. Of a line, RX is what comes back and TX is what goes out. The meters only listen, so they change nothing.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Meter screens** | Show the point that each meter reads. Click a screen to pick another point. They start on TB1 to TB4. |
| 2 | **VU meters** | Show the level of the picked point. 0 VU is −18 dBFS. |

#### How to find where a voice stops

1. Click the first screen and pick the RX of the line that speaks.
2. Click the second screen and pick the TX of the line that must hear it.
3. Ask the person to speak.
4. Compare the two needles.

**Result:** If only the first needle moves, the path between the lines is off. If no needle moves, the input is silent.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| No needle moves. | The picked points are silent, or the Audio Tap does not run. | Pick PROGRAM of the M451 as a test. If its needle stays still too, start the Ward-Beck Audio Tap. |
| The needle moves, but the listener hears nothing. | The sound reaches the point, but the listener takes another flow. | Look at the input of the listener. |

#### Good to know

- This browser keeps your picks.

### M7003 MICROCOM III

#### What it is for

The M7003 is the setup program for a large intercom matrix. Use it to give each key of each panel its target, for up to 150 productions of 64 ports.

#### How it works

The screen works as a computer program of 1993: a menu bar, lists and function keys. You change a copy of the setup first. Data Transfer then puts the copy into the matrix. The matrix runs in the Audio Tap, or in this browser when there is no Tap. The status panel shows which one at Matrix Engine.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **MASTER CONTROL** | Selects the venue that the keys of the MASTER CONTROL panel reach. The list has sports, places and venues. |
| 2 | **MICROCOM III screen** | Is the program, 80 characters by 25 rows. Click it, then type. |
| 3 | **F1 to F10** | On your keyboard. Are the function keys: F1 gives help, F2 a list, F3 the attribute of a key, F9 applies one station, and F10 saves. Alt with 1 to 0 does the same. |
| 4 | **ESC** | On your keyboard. Stops what you do and goes back one step. |
| 5 | **Alt+P** | On your keyboard. Selects the production. |
| 6 | **Shift+F7** | On your keyboard. Prints: the browser downloads a text file. |

#### How to give a key a new target

1. Click the screen.
2. Push Alt+P and pick the production.
3. Open Terminal Assignments, then Assignment Edit.
4. Pick the station and move to the key.
5. Push F2 and pick the target from the list.
6. Push F3 and set talk, listen or both.
7. Push F10 to save.

**Result:** The status panel shows Pending: YES. The matrix does not have the change yet.

#### How to send your changes to the matrix

1. Make sure that the status panel shows Pending: YES.
2. Push ESC until you see the menu bar.
3. Open Data Transfer.
4. Pick Whole Production.
5. Push Enter to start the transfer.

**Result:** The panels use the new keys, and Pending no longer shows YES.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| You type, but nothing happens. | The screen does not have the keyboard. | Click the screen, then type. |
| A function key does something in the browser. | The browser takes that key first. | Use Alt with a digit: Alt+1 for F1, up to Alt+0 for F10. |
| A saved change does not work on the panels. | F10 saves the copy only. | Open Data Transfer and send the change. |

### M7886 Announcer Turret

#### What it is for

The M7886 is the desk unit of an announcer. It opens the microphone, talks to the control room and sets the levels of the loudspeaker and the headset.

#### How it works

ON opens the microphone for program and OFF closes it. TALKBACK sends the voice to the intercom only while you hold it. While the microphone is open or TALKBACK is held, the loudspeaker goes down by the value of DIM. Its sound then does not go back into the microphone. The headset does not go down. The microphone goes through the gate, the equaliser and the compressor beside the turret.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **TIMER A and TIMER B** | Show the counts of the two timers. The tape above each count holds your own words. |
| 2 | **Caption strip** | Is the remote control of the captioner. Its key turns the captions on or off, its lamp shows that they run, and its glass shows the last words. |
| 3 | **Name screen** | Shows the name of the turret in yellow, 16 characters at most. Click it to write a name. |
| 4 | **RX** | Lights green while the microphone gives sound above −50 dBFS. Click it to pick the microphone. |
| 5 | **ON** | Opens the microphone. The key stays in. |
| 6 | **OFF** | Closes the microphone. |
| 7 | **TALKBACK** | Talks to the intercom while you hold it. The space bar and Enter do the same when the key has the keyboard. |
| 8 | **DIM** | Sets how much the loudspeaker goes down while the microphone is open or TALKBACK is held, from −60 to 0 dB. It starts at −20 dB. |
| 9 | **SPEAKER LEVEL** | Sets the loudspeaker, from −∞ to +10 dB. It starts at 0 dB. |
| 10 | **HEADSET L** | Sets the left side of the headset, from −∞ to +10 dB. It starts at 0 dB. |
| 11 | **HEADSET R** | Sets the right side of the headset in the same way. |
| 12 | **Masking tape** | Holds your own words. Click it to write on it, to colour it or to draw on it. |
| 13 | **Message screen** | Shows the last message of the intercom. Touch it for the history and to write a reply. |
| 14 | **C2PA line** | Shows if the sound of the microphone has content credentials. C2PA is a standard that signs where a recording comes from. |
| 15 | **ANNOUNCER MIC** | In the drawer under the bottom screw. Selects the microphone. The drawer also shows the flow that the announcer hears. |
| 16 | **POP OUT** | In the drawer under the bottom screw. Opens the turret in its own window. |

#### How to go on air and come off

1. Click RX and pick your microphone.
2. Speak and make sure that RX lights.
3. Push ON.
4. Read your text.
5. Push OFF.

**Result:** The tally light is red while the microphone is open and green after OFF.

#### How to speak to the control room off air

1. Push OFF so that the microphone is closed.
2. Hold TALKBACK.
3. Speak.
4. Release TALKBACK.

**Result:** The control room hears you, and the tally light is yellow while you hold the key.

#### How to stop a howl from the loudspeaker

1. Turn SPEAKER LEVEL down.
2. Push ON and speak.
3. Turn DIM down until the howl is gone.
4. Turn SPEAKER LEVEL up to a comfortable level.

**Result:** The loudspeaker is soft while you speak and comes back after OFF.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| RX stays dark when you speak. | No microphone is picked, or it gives no sound. | Click RX and pick another input. |
| The microphone is closed after a restart. | The Audio Tap starts each turret with its microphone off. | Push ON again. |
| The loudspeaker gets softer by itself. | The microphone is open, so DIM works. | Push OFF, or turn DIM nearer to 0 dB. |
| The face is dark, or a screen shows NO TAP. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

### M755 Tally

#### What it is for

The M755 is the light beside an announcer. It shows if the microphone is closed, on air or on talkback, and it can blink to catch the eye.

#### How it works

The light follows the turret of the same number. The FLICK key makes the light blink in every window that shows it.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Name tape** | Shows the name of the turret until you write other words. Click it to write. |
| 2 | **Tally light** | Is green when the microphone is off. It is red when the microphone is ON or on program over NDI. It is yellow during TALKBACK. |
| 3 | **FLICK** | Makes the light blink while you hold it. A short push gives at least three blinks. It stops after 30 s. |

#### How to give an announcer a silent signal

1. Tell the announcer before the show what the signal means.
2. Find the tally with the name of the announcer.
3. Push FLICK.

**Result:** The light blinks at least three times at the announcer. No sound goes out.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The light is red, but the key ON of the turret is out. | The voice is on program over NDI. | Take the voice off program at the switcher that uses the NDI feed. |
| The light stays dark. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

### M7880 Line Panel

#### What it is for

The M7880 is a full intercom panel for one person. It has nine pairs of keys, a message screen and captions, and it can stand in its own window.

#### How it works

The panel has its own input and output. Each pair of keys has a name on a red screen: the upper key talks and the lower key listens. The pairs reach panels 1 to 8 and ALL until you give them other targets. The white pair of the own panel is different: PARTY is above and TALK is below. There are eight panels, and all controls are on the face.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **TALK level** | Sets the level of the talk sound that goes to the panel, from −∞ to +10 dB. It starts at 0 dB. |
| 2 | **CUE level** | Sets the level of the cue sound that goes out, from −∞ to +10 dB. It starts at 0 dB. |
| 3 | **RX** | Lights green while sound above −50 dBFS comes back. Click it to select the input. |
| 4 | **TX** | Lights red while sound above −50 dBFS goes out. |
| 5 | **Name screen** | Shows the name of the panel in yellow, 16 characters at most. Click it to write a name. |
| 6 | **CUE** | Sends the cue sound out. The key stays in. |
| 7 | **CUE screen** | Shows what the CUE key sends: PROGRAM, or an input that you select. Click it to select. |
| 8 | **Caption strip** | Is the remote control of the captioner. Its key turns the captions on or off, its lamp shows that they run, and its glass shows the last words. |
| 9 | **Key screens** | Show three names each. Click a name to give its keys another target. |
| 10 | **TALK** | Is the upper key of a pair. It sends the sound of this panel to the target. A tap leaves the key in; a hold sends only while you hold it. |
| 11 | **LISTEN** | Is the lower key of a pair. It brings the sound of the target to this panel. A tap leaves the key in; a hold works only while you hold it. |
| 12 | **PARTY** | Puts this panel on the party line. |
| 13 | **Own TALK** | Sends the talk sound of the M451 to this panel. |
| 14 | **Masking tape** | Holds your own words. Click it to write on it, to colour it or to draw on it. |
| 15 | **Message screen** | Shows the last message of the intercom. Touch it for the history and to write a reply. |
| 16 | **POP OUT** | Opens this panel alone in its own window with its own address. |

#### How to give a person their own panel

1. Click the yellow screen and write the name of the person.
2. Click RX and pick the microphone of the person.
3. Push POP OUT.
4. Move the new window to the screen of the person.

**Result:** The person sees only this panel, and the RX lamp lights when the person speaks.

#### How to call all panels

1. Find the name ALL.
2. Push the upper key below ALL.
3. Speak.
4. Push the key again.

**Result:** Every panel hears you while the name ALL is green.

#### How to send a text message

1. Touch the message screen.
2. Pick the group and the person.
3. Write your words in REPLY.
4. Push SEND.

**Result:** The words show on the message screen of that person.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The other person does not hear you. | RX is dark, so your microphone gives no sound. | Click RX and pick another input. |
| You still hear a panel after the call. | Its LISTEN key is in. | Push the lower key of that panel again. |
| The face is dark, or a screen shows NO TAP. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

### M7887 Coms Line

#### What it is for

The M7887 is the panel for one coms line, for example a remote site or a telephone hybrid. It sets what the line gets, shows what comes back, and connects the line to others.

#### How it works

It has three pairs of keys at a time, on three pages. The upper key of a pair talks and the lower key listens. The TALK and CUE knobs set what goes down the line. The module is narrow, so its key screen has two uses: a tap turns the page and a hold gives a key another target.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Name screen** | Shows the name of the line in yellow, 10 characters at most. Click it to write a name. This browser keeps the name. |
| 2 | **RX** | Lights green while sound above −50 dBFS comes back. Click it to select the input. |
| 3 | **TX** | Lights red while sound above −50 dBFS goes out. |
| 4 | **TALK level** | Sets the level of the talk sound that goes down the line, from −∞ to +10 dB. It starts at 0 dB. |
| 5 | **CUE level** | Sets the level of the cue sound that goes out, from −∞ to +10 dB. It starts at 0 dB. |
| 6 | **NDI** | Sends lines 1 to 4 out as NDI (a video network standard that also carries sound), and takes the return from NDI. NDI TX and NDI RX have the number of the line. |
| 7 | **CUE** | Sends the cue sound out. The key stays in. |
| 8 | **CUE screen** | Shows what the CUE key sends: PROGRAM, or an input that you select. Click it to select. |
| 9 | **BACK and NEXT** | Show the three keys before or after. A key lights when its page has a key that is in. |
| 10 | **Key screen** | Shows the names of the three pairs. Tap it for the next page. Hold a name for 0.5 s, or right-click it, to pick another target. |
| 11 | **TALK** | Is the upper key of a pair. It sends the sound of this line to the target. A tap leaves the key in; a hold sends only while you hold it. |
| 12 | **LISTEN** | Is the lower key of a pair. It brings the sound of the target to this line. A tap leaves the key in; a hold works only while you hold it. |
| 13 | **PARTY** | Puts this line on the party line. |
| 14 | **Own TALK** | Sends the talk sound of the M451 down this line. |
| 15 | **Masking tape** | Holds your own words. Click it to write on it, to colour it or to draw on it. |
| 16 | **LINE RX** | In the drawer under the bottom screw. Selects the input of the line, the same as a click on RX. |

#### How to connect a remote site

1. Click the yellow screen and write the name of the site.
2. Click RX and pick the feed that comes from the site.
3. Ask the site to speak and look at RX.
4. Push the white TALK key.
5. Open a microphone on the M451 and speak.

**Result:** RX lights when the site speaks, TX lights when you speak, and the site hears you.

#### How to let two lines hear each other

1. Push NEXT until you see the name of the other line.
2. Push the upper key below it.
3. Push the lower key below it.

**Result:** The two lines are connected in both directions.

#### How to send the program down the line

1. Click the CUE screen and pick PROGRAM.
2. Push CUE.
3. Turn CUE level until the site tells you that the level is correct.

**Result:** The site hears the program.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| NDI does not work on this line. | Only lines 1 to 4 have an NDI key. | Use one of lines 1 to 4 for the NDI feed. |
| BACK or NEXT is lit and you do not know why. | A key on that page is in. | Push the lit key, find the key that is in, and push it again. |
| The face is dark, or a screen shows NO TAP. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

### M7889 Headphone Interrupt

#### What it is for

The M7889 makes an IFB (interrupted foldback): the program in the ear of a presenter, which goes down when a director speaks. Each of the eight modules makes one IFB.

#### How it works

The program plays until talk arrives on one of the five buses of the interrupt order. The module opens the first bus that has talk above −40 dBFS and lowers the program. The program goes down in 10 ms. After the talk, the bus stays open for 0.5 s and the program comes back in 0.5 s. The result is a flow that you send to the ear of the presenter.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **INTERRUPT ORDER** | Shows five buses, the most important at the top. Click a screen to pick another bus. Only the first open bus is heard. |
| 2 | **Gate lamps** | Light green beside a bus that has talk. |
| 3 | **PROGRAM DOWN** | Sets how much the program goes down, from −40 to 0 dB. It starts at −24 dB. |
| 4 | **INTERRUPT** | Lights amber while talk interrupts the program. |
| 5 | **RET** | Lights green while the presenter gives sound on the return. |
| 6 | **IFB PROGRAM** | In the drawer under the bottom screw. Selects the program sound of the presenter. |
| 7 | **IFB RETURN** | In the drawer under the bottom screw. Selects the sound that comes back from the presenter. |

#### How to set up the ear of a presenter

1. Push the bottom screw to open the drawer.
2. Pick the program at IFB PROGRAM.
3. Read the name of the flow that goes out.
4. Push the screw again.
5. Send that flow to the earpiece of the presenter.
6. Click the first screen and pick the bus of the director.

**Result:** The presenter hears the program, and the voice of the director lowers it.

#### How to set how loud the program stays below a voice

1. Ask the director to speak.
2. Look for the amber INTERRUPT lamp.
3. Turn PROGRAM DOWN until the presenter understands each word.

**Result:** The words are clear and the presenter still hears the program.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The director speaks, but INTERRUPT stays dark. | The bus of the director is not in the order, or its level is below −40 dBFS. | Pick the bus on one of the five screens. Then make the talk louder at the M451. |
| The presenter hears one voice, but not the second. | A bus higher in the order is open. | Put the more important bus at the top. |
| The program goes down, but no lamp in the order lights. | A crosspoint of the M712M goes straight into this IFB. | Look at the IFB column of the talk matrix and turn the crosspoint off. |
| The face is dark, or a screen shows NO TAP. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M451 Talkback Module" height="420">
<img src="docs/front-m7888.png" alt="The front of the M7888 Super Panel" height="420">
<img src="docs/front-m5040r-intercom-anc-receiver.png" alt="The front of the M5040R Intercom ANC Receiver" height="420">
<img src="docs/front-m712m.png" alt="The front of the M712M Talk Matrix" width="560">
<img src="docs/front-m405f-test-meters.png" alt="The front of the M405F Test Meters" height="420">
<img src="docs/front-m7003.png" alt="The front of the M7003 MICROCOM III" width="560">
<img src="docs/front-m7886.png" alt="The front of the M7886 Announcer Turret" height="420">
<img src="docs/front-m755.png" alt="The front of the M755 Tally" height="420">
<img src="docs/front-m7880.png" alt="The front of the M7880 Line Panel" width="560">
<img src="docs/front-m7887.png" alt="The front of the M7887 Coms Line" height="420">
<img src="docs/front-m7889.png" alt="The front of the M7889 Headphone Interrupt" height="420">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: COMS in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M451 for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#coms](https://xtm.wbsps.ca/#coms), [#coms-3](https://xtm.wbsps.ca/#coms-3), [#coms-4](https://xtm.wbsps.ca/#coms-4), [#coms-5](https://xtm.wbsps.ca/#coms-5), [#coms-13](https://xtm.wbsps.ca/#coms-13), [#coms-17](https://xtm.wbsps.ca/#coms-17) and [#ifb](https://xtm.wbsps.ca/#ifb). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

The steps of each job are in the [Manual](#manual).
<!-- /made:use -->

## Button panels: Companion over Ember+

The [control card](docs/companion-control-card.md) sets up hold-to-talk buttons in Bitfocus Companion. The Tap releases such a
key when the Ember+ connection that holds it closes or stops answering.

Open **INTERCOM** in the footer. Its tabs: the two super panels (M451, eight M7888, M5040R), the MATRIX (M712M), the test meters
(M405F) with MICROCOM III (M7003), a bucket for each turret, the PANELS (M7880) and the MODULAR PANEL (M7887). The IFBs (M7889) are under
**MONITORING → IFB**.

Talk to a line, the first time:

1. On the M451, push the bottom screw. RECEIVERS opens.
2. Pick your microphone at OPERATOR MIC.
3. On the MATRIX, push the cell where TALK meets LINE 1. It lights.
4. On the M451, push OPERATOR and speak. LINE 1 hears you on the flow `wbs-coms-line1`.
5. Pick the return of LINE 1 at RX on its M7887. RX turns green when the line talks.
6. On the MATRIX, push the cell where LINE 1 meets another line or panel. That one hears LINE 1.

Good to know:

- A lit key or cell is on. A red screen is something to pick. A yellow screen is a name to write.
- In each pair of keys, the upper one talks and the lower one listens.
- After a restart, each turret microphone is off.
- Without the Tap, the modules show, but nothing lights.

## Controls

| Module | |
|---|---|
| **M451 Talkback** (1977) | OPERATOR and PRODUCER mics (MXL receivers), each heard only while its key is in (the M451's muting switches); THRESHOLD of its 5:1 compressor (1 ms attack, 1 s release), LEVEL; SLATE, the 25 Hz slating oscillator 20 dB under nominal; the routing keys TB 1 … 4, PARTY, and ALL (every bus at once). It has the super panel user's line on its face too: the line's name, RX / TX, the TALK and CUE levels, NDI, CUE with its program, and the LINE screen (a click: the next line) |
| **M7888 Super Panel** ×8 | six assignable keys a module (TALK over LISTEN), with a name screen and a tape each, in two groups (BACK / NEXT), for the line of the M451 beside them. Two super panels, each a bucket: M451, eight M7888, M5040R |
| **M5040R Intercom ANC Receiver** | every message of the intercom, newest at the foot: who, when, the words (it subscribes to every turret and panel, always: `GET /api/anc/panels?panel=all`). MATRIX → goes to the crosspoints |
| **M7887 Coms Line** ×8 | a coms line's (its own model no., not the console's M494; still addressed …/M494.n) receiver (what comes back) and transmitter (`wbs-coms-line1` …). The red screen at the top shows its name, else what it receives; a click names it on the QWERTY dot keyboard (T9 offers the lines' names and what they receive; kept in this browser; the name goes on its strips, the IFB lists and the MATRIX). Under it TALK and CUE LEVEL (the RX and TX lamps at their top right), NDI between them on LINE 1 … 4 (the NDI LINE preset, below; lit while the line's receiver is NDI RX n) and CUE (PROGRAM down the line); below, six intercom keys: one page of three of the nine cells (a cell per coms line and the ninth ALL, every other line at once), stepped by BACK and NEXT or a tap on the red name screen (KEYS 1-3, 4-6, 7-ALL, round again; the page of each line is kept in this browser). The upper key TALKs to that line, the lower LISTENs to it, the line's own cell white (PARTY above, TALK: the M451 down the line, below). BACK or NEXT glows when the page it goes to has a key that is in. A hold or a right click on a third of the red screen assigns that key. The page has a red name screen above and a masking-tape number strip under that follows the page; a click on a yellow cell writes your own label there (Enter keeps it, Escape leaves it; kept in this browser) |
| **M7880 Panel** ×8 | PANELS tabs: the wide line panel, PNL n, five modules wide, each part twice the size; its own receiver (`pnl<n>`), CUE input (`pnlcue<n>`) and transmit (`wbs-coms-pnl<n>`), with the keys of the M7887 on its own PNL n |
| **M755 Tally** ×8 | beside each turret: one big lamp (green: mic off; red: mic on; yellow: TALKBACK held) and FLICK (it blinks the lamp while held, three blinks at least). Its lamps are IS-07 tallies |
| **M7889 Headphone IFB** ×8 | the headphone interrupt, drawn in the Monitoring bucket after the M475As (`ComsView(el, { part: 'ifb' })`): a PROGRAM receiver; INTERRUPT ORDER, five inputs, each a red screen (click or right click assigns it: the buses, TALK, PROGRAM, the lines, the router's X67s) with a gate lamp lit while it is open, the first open one heard; how far the program goes DOWN while it talks (down in 10 ms, back in 0.5 s); the INTERRUPT lamp; a RETURN receiver (`ret<n>`, the talent's talkback) with its lamp. Out as `wbs-coms-ifb1` … `8`, two channels |
| **M712M Talk Matrix** ×2 (five wide each) | the 32ME's kind of screen: sources TALK, PROGRAM, LINE 1 … 8, PNL 1 … 8, STN 1 … 8 and, under ROUTER, the router's transmitters X67-1 … 6 (their keys in the API: `MXL67-1` … `MXL67-6`) down; destinations TB 1 … 4, LINE 1 … 8, PNL 1 … 8, STN 1 … 8, PARTY, IFB 1 … 8, AUX 1 … 4, ZONE 1 … 16 across, in groups; a lit cell is on, its send level in it. Click: on / off; wheel or drag: the level; double-click: 0 dB. PROGRAM's (cue) receiver under it |
| **M405F Test Meters** ×2 | two edgewise VUs each (the M466M / M467 movement), on any point of the intercom: a bus, a line's RX (what comes back) or TX (what goes down it), TALK, PROGRAM, the IFBs, the router's transmitters. The red screen over each says what it reads; a click picks (kept in this browser). 0 VU = −18 dBFS |
| **C303 Captioning** ×24 ([Captioner](https://github.com/WardBeckSystems/C303-Captioner.WBSps.ca)) | The last module of each turret's bucket, after the M466M; CC PANELS and CC LINES tabs for the panels and the lines. Each has its own Whisper and its own process. Its remote, the **C304**, is a strip on the M7886 and the M7880: CAPTION, a lamp and the last words (user, 2026-12-16) |
| **M7886 Announcer Turret** ×8, each with its mic chain | TURRETS tabs, a bucket per turret: the turret (four wide; MIC ON / OFF, TALKBACK, SPEAKER and HEADSET levels, its mic picked at the RX lamp; DIM beside MIC ON: while its patched mic is open the speaker goes down by `dim_db`, -20 dB by default, in 10 ms, the headset does not, COMS#3) then its mic's processing, the insert buckets' own modules and DSP: **M467** gate → **M462B** EQ → **M466** compressor (its **M466M** meter beside it), ids `M467.41` / `M462B.41` / `M466.41` for TURRET 1 … `.48` for TURRET 8 (user, 2026-12-10: "turret then channel of processing for the microphone"). The Tap wires them by itself (`wire_chains`: the turret's raw mic out on `wbs-coms-stnin<n>`, each module fed by the one before, `/api/racks`; a module already receiving something is left alone) and hears the turret's mic from the M466's output (`wbs-rack-m466-4n`) while the chain runs, dry while it does not; each module's IN key is its bypass. `GET /api/coms` `stn[i].chain`, `stn[i].chain_live` |
| **M7003 MICROCOM III** (four wide) | the MicroCOM III Assignment Software of [Microcom-Simulator](https://github.com/WardBeckSystems/Microcom-Simulator) (submodule `Microcom-Simulator/`, `src/mc3`) on its 80 × 25 screen; click it to type (Alt+1 … Alt+0 = F1 … F10). Its matrix engine (150 productions × 64 ports, production n is venue n) runs in the Tap ([Microcom-Simulator](https://github.com/WardBeckSystems/Microcom-Simulator) `rust/`, `/api/microcom`: the software's WebSocket carried over HTTP, open / send / poll / close); without the Tap the simulator's own engine runs in this browser. The software's status panel says which ("Matrix Engine:") |

### The TALK row: four talk groups

The TALK row has four keys. Each key talks to its own group of destinations of the matrix. The row is in the footer of
the XTM, so it is at hand in each view (`mountTalkRow(host)` in [web/talk-row.ts](web/talk-row.ts) puts it in any
element; it moves to the meter bridge when that exists).

| Part | What it does |
|---|---|
| Name (it ends in `:`) | Shows the name of the group. A push opens the sheet of the group. |
| TALK key | A tap latches the key, and a second tap lets it go. A hold talks while you hold. The key is lit while the group talks, in each window. The key of an empty group opens the sheet. |
| Sheet | NAME (12 characters at most) and a box for each destination, by family. SAVE sends the group to the Tap. A refusal stays on the sheet in the Tap's words. CANCEL changes nothing. |
| NO MIC | No microphone is picked for OPERATOR on the M451. The keys do nothing. |

- A group carries the OPERATOR microphone only, through its own compressor (the THRESHOLD and LEVEL of the M451). It has no PRODUCER and no SLATE.
- The voice reaches each destination at the level of its TALK crosspoint (0 dB when it was never set). No crosspoint changes.
- A destination in two talking groups gets the voice one time. Where OPERATOR TALK already reaches, the group adds nothing.
- The Tap keeps the names and the destinations (`talk_groups` in coms.json). It never keeps a talk key: after a restart no group talks.
- A latched group keeps the Tap awake when no page is open.
- No Tap, or a Tap from before the talk groups: there is no row.
- API: `GET /api/coms/talk-groups` gives `{"microphone", "patched", "groups": [{"number", "name", "destinations", "talk"}]}`. `POST` takes `{"number": 1, "talk": true}` or `{"number": 1, "name": "CREW", "destinations": ["TB1", "PNL3"]}` and answers with the new state. An unknown destination, or talk for an empty group, is an error and changes nothing.
- Parameters: `coms/group/<1-4>/talk` (let go when its control connection closes) and `coms/group/<1-4>/name`.
- Not built yet: the control room does not dim while a group talks. That needs the rooms of the monitor (XTM #402).

Each bus is an MXL flow (`wbs-coms-tb1` … `tb4`, `wbs-coms-party`) for the router and each receiver. The
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) does the audio (`rust/`). Rest the
pointer on a key, knob or cell to see its API call. Without the Tap, the modules show in colour with nothing lit. The
face polls and draws only while it is on screen.

After the super panels: a tab with the two halves of the MATRIX (← PANELS goes back), then one with the two test meters
and MICROCOM III.

Clone with `--recursive` (or `git submodule update --init`) for `Microcom-Simulator/`.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M451 | in | the audio that you pick on the face | – | – |
| M451 | out | `wbs-coms-tb1`, `wbs-coms-tb2`, `wbs-coms-tb3`, `wbs-coms-tb4`, `wbs-coms-party` | – | – |
| M7888 | in | the audio that you pick on the face | – | – |
| M7888 | out | `wbs-coms-line1`, `wbs-coms-line2`, `wbs-coms-line3`, `wbs-coms-line4`, `wbs-coms-line5`, `wbs-coms-line6`, `wbs-coms-line7`, `wbs-coms-line8` | – | – |
| M5040R | in | `@own` | – | – |
| M712M | in | the MXL flow that you pick, `wbs-flow-master-stereo`, `wbs-flow-ref-tone-low`, `wbs-flow-bit-spitter`, `wbs-network-ams81`, `wbs-moip-ams81` | – | – |
| M712M | out | `wbs-coms-aux1`, `wbs-coms-aux2`, `wbs-coms-aux3`, `wbs-coms-aux4`, `wbs-coms-zone1`, `wbs-coms-zone2`, `wbs-coms-zone3`, `wbs-coms-zone4`, … 12 more | – | – |
| M7886 | in | `wbs-rack-m466-<n>` | – | – |
| M7886 | out | `wbs-coms-stn1`, `wbs-coms-mic1`, `wbs-coms-stnin1`, `wbs-coms-stn2`, `wbs-coms-mic2`, `wbs-coms-stnin2`, `wbs-coms-stn3`, `wbs-coms-mic3`, … 16 more | – | – |
| M755 | in | `wbs-rack-m466-<n>` | – | – |
| M755 | out | `wbs-coms-stn1`, `wbs-coms-mic1`, `wbs-coms-stnin1`, `wbs-coms-stn2`, `wbs-coms-mic2`, `wbs-coms-stnin2`, `wbs-coms-stn3`, `wbs-coms-mic3`, … 16 more | – | – |
| M7880 | in | the audio that you pick on the face | – | – |
| M7880 | out | `wbs-coms-pnl1`, `wbs-coms-pnl2`, `wbs-coms-pnl3`, `wbs-coms-pnl4`, `wbs-coms-pnl5`, `wbs-coms-pnl6`, `wbs-coms-pnl7`, `wbs-coms-pnl8` | – | – |
| M7887 | in | the audio that you pick on the face | – | – |
| M7887 | out | `wbs-coms-line1`, `wbs-coms-line2`, `wbs-coms-line3`, `wbs-coms-line4`, `wbs-coms-line5`, `wbs-coms-line6`, `wbs-coms-line7`, `wbs-coms-line8` | – | – |
| M7889 | in | the audio that you pick on the face | – | – |
| M7889 | out | `wbs-coms-ifb1`, `wbs-coms-ifb2`, `wbs-coms-ifb3`, `wbs-coms-ifb4`, `wbs-coms-ifb5`, `wbs-coms-ifb6`, `wbs-coms-ifb7`, `wbs-coms-ifb8` | – | – |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `coms/talkback/threshold` is `GetComsTalkbackThreshold` and `SetComsTalkbackThreshold`; by OSC, the address `/coms/talkback/threshold`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. The answers below are from a Tap with no settings, cut where "…" stands. Send a body with `curl -s localhost:8467/<route> -d '<body>'`.

**`GET /api/coms`**: everything: receivers, keys, crosspoints, levels, meters, the flows

```json
{
  "sources": ["TALK", "PROGRAM", "… 30 more"],
  "dests": ["TB1", "TB2", "… 55 more"],
  "rx_slots": ["op", "prod", "… 57 more"],
  "hw_inputs": [],
  "rx": {
    "op": { "flow": "", "label": "" },
    "prod": { "flow": "", "label": "" },
    "program": { "flow": "", "label": "" },
    "line1": { "flow": "", "label": "" },
    "line2": { "flow": "", "label": "" },
    "line3": { "flow": "", "label": "" },
    "line4": { "flow": "", "label": "" },
    "line5": { "flow": "", "label": "" },
    "…": "51 more keys"
  },
  "op_talk": false,
  "prod_talk": false,
  "slate": false,
  "threshold_db": -20,
  "level_db": 0,
  "gr_db": 0,
  "xp": {
    "TALK>TB1": { "on": false, "db": 0 },
    "TALK>TB2": { "on": false, "db": 0 },
    "TALK>TB3": { "on": false, "db": 0 },
    "TALK>TB4": { "on": false, "db": 0 },
    "TALK>LINE1": { "on": false, "db": 0 },
    "TALK>LINE2": { "on": false, "db": 0 },
    "TALK>LINE3": { "on": false, "db": 0 },
    "TALK>LINE4": { "on": false, "db": 0 },
    "…": "1816 more keys"
  },
  "ifb_inputs": ["TB1", "TB2", "… 35 more"],
  "ifb": [
    {
      "n": 1,
      "bus": "TB1",
      "order": ["TB1", "TB2", "… 3 more"],
      "depth_db": -24,
      "open": [false, false, "… 3 more"],
      "…": "6 more keys"
    },
    "… 7 more"
  ],
  "…": "8 more keys"
}
```

**`POST /api/coms`**. The answer is the new state, as `GET` gives it.

```jsonc
{"threshold_db":-20}
{"op_talk":false}
```

**`GET /api/coms/talk`**

```json
{
  "stn1": { "flow": "", "to": [], "air": true },
  "stn2": { "flow": "", "to": [], "air": true },
  "stn3": { "flow": "", "to": [], "air": true },
  "stn4": { "flow": "", "to": [], "air": true },
  "stn5": { "flow": "", "to": [], "air": true },
  "stn6": { "flow": "", "to": [], "air": true },
  "stn7": { "flow": "", "to": [], "air": true },
  "stn8": { "flow": "", "to": [], "air": true }
}
```

**`GET /api/coms/endpoint`**

```json
{ "slot": "", "rx": "" }
```

**`POST /api/coms/endpoint`**

The plugin `anc` of the Tap answers here; its code is not in this repo.

**`GET /api/anc/panels?panel=stn1`**

```json
{
  "addr": "@own",
  "src": "@own",
  "src_name": "THIS TAP",
  "group": "127.0.0.1",
  "port": 5040,
  "kind": "",
  "from": "",
  "text": "",
  "error": "",
  "live": false,
  "id": "stn1",
  "sender": "15CDF083",
  "lines": [],
  "people": [],
  "…": "1 more key"
}
```

**`GET /api/anc`**

```json
{
  "gen": {
    "enable": false,
    "name": "WBS-TAP ANC",
    "caption": "WARD-BECK SYSTEMS ANC TEST",
    "song": "",
    "text": "",
    "art": false,
    "meters": false,
    "art_names": "",
    "…": "14 more keys"
  },
  "rx": {
    "enable": false,
    "src": "",
    "src_name": "",
    "group": "239.40.20.1",
    "port": 5040,
    "packets": 0,
    "anc": 0,
    "pps": 0,
    "…": "15 more keys"
  },
  "chat": {
    "enable": false,
    "name": "WBS-TAP",
    "line": "",
    "group": "239.40.20.2",
    "port": 5040,
    "addr": "239.40.20.2:5040/66B3E51E",
    "sender": "66B3E51E",
    "dest": "127.0.0.1:5040",
    "…": "14 more keys"
  },
  "sources": []
}
```

**`POST /api/anc`**. The answer is the new state, as `GET` gives it.

```jsonc
{"gen":{"enable":true}}
{"gen":{"enable":false}}
```

The plugin `microcom` of the Tap answers here; its code is not in this repo.

**`GET /api/microcom`**

```json
{
  "ok": true,
  "ports": 9600,
  "productions": 150,
  "slice": 64,
  "clients": 0,
  "routes": 0,
  "active": 0,
  "proto": 2,
  "dsp": { "venues": [], "prepared": 0, "budget": 150, "dests": 0, "audio": { "outs": [], "sources": [] } }
}
```

**`GET /api/microcom/poll`**

**`POST /api/microcom/open`**

```jsonc
{}
   → { "id": 2, "msgs": [{ "…": "4 keys" }, "… 1 more"] }
```

**`POST /api/microcom/send`**

```jsonc
{"id":1,"data":{"t":"getmeta","facility":0}}
   → 404 { "error": "no MicroCOM connection 1: open a new one" }
```

**`POST /api/microcom/close`**

```jsonc
{"id":1}
   → { "ok": true }
```
<!-- /made:api -->

| Call | Fields |
|---|---|
| `GET /api/coms` | Everything: the receivers, the keys, the crosspoints, the levels, the meters, the flows |
| `POST /api/coms` | `{rx: {op\|prod\|program\|line1…8\|pnl1…8\|stn1…8\|ifb1…8\|cue1…8\|pnlcue1…8\|ret1…8: flow}}` · `{op_talk\|prod_talk\|slate: bool}` · `{threshold_db: -40…0}` · `{level_db: -20…10}` · `{xp: {src, dst, on?, db?: -60…10}}` · `{all: bool}` · `{ifb: {n: 1…8, order?: [5 inputs], slot?: 1…5, input?, bus? (old form of slot 1), depth_db?: -40…0}}` · `{stn: {n: 1…8, mic?, talkback?, flick?, spk_db?\|hs_l_db?\|hs_r_db?: -60…10, dim_db?: -60…0}}` · `{ndi_line: {n: 1…4, on: bool, source?: NDI source}}` |

The Tap keeps the settings in `coms.json` beside its log. After a restart, every turret mic is OFF (its M755 lamp is green): MIC ON is saved but never restored, so a mic cannot go live with nobody at the turret. The levels, receivers and crosspoints come back as saved. A line that has no turret patched and no save keeps the default MIC ON.

A receiver refuses a flow that would feed back (COMS#2): a COMS output (`wbs-coms-…`), or for a turret's mic its own
chain's output, when it is the flow itself or anywhere up its signal path. The Tap walks the path through each of its
applications (`wbs_plugin::path::upstream`), for example a turret out on NDI TX and back in on NDI RX of this Tap.
Known limit: a loop through another machine (our NDI TX → a box elsewhere → our NDI RX) has no step on this Tap, so
the guard cannot see it; NDI connection metadata (NDI.WBSps.ca#3) can close it later.

**NDI LINE** (NDI.WBSps.ca#6, `rust/src/ndi_line.rs`): one push puts coms line n on NDI. ON: NDI TX n sends the line
(`src` = `wbs-coms-line<n>`, SEND on), NDI RX n is on (and takes `source` when it is given), and the line's receiver
takes NDI RX n (`wbs-ndi-rx<n>`). OFF: NDI TX n goes off if it still sends this line, and the line's receiver is
cleared if it still takes NDI RX n; NDI RX n keeps its source. COMS sets NDI only through the host (`/api/ndi`), so
NDI says how many slots it has (4: LINE 1 … 4). The loop guard checks the line's new receiver: when NDI RX n takes
our own NDI TX n the line would hear itself, so the POST is refused and NDI goes back as it was. An install that may
not transmit refuses it too (409 from NDI).

`GET /api/coms/endpoint?slot=<slot>` and `POST /api/coms/endpoint` are internal. The endpoint processes use them. Do
not use them from other programs.

### Parameters

Each setting of the bucket is in the Tap's parameter registry (`rust/src/plugin.rs` `params()`,
`GET /api/params?module=coms`): `coms/talkback/op`, `coms/xp/talk/tb1/on`, `coms/ifb/2/order/1`, `coms/stn/3/mic`:
about 2,700, with each MATRIX crosspoint. Each is an NMOS IS-07 tally and an IS-12 object with the same path, and the
XTM's API card names it.

`GET /api/coms/talk` tells who talks now: `{"stn3": {"flow", "to": ["pnl1"], "air": true}}`. `air` is true while the turret's
MIC is ON; TALKBACK alone is not on the air. The C303s follow it.

## Parameters

<!-- made:params -->
<details>
<summary><code>coms</code>: 202 kinds of parameter</summary>

| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `coms/talkback/op` | M451 · OPERATOR TALK | bool | true, false | – | – | get, set |
| `coms/talkback/prod` | M451 · PRODUCER TALK | bool | true, false | – | – | get, set |
| `coms/talkback/slate` | M451 · SLATE | bool | true, false | – | – | get, set |
| `coms/talkback/threshold` | M451 · THRESHOLD | number | −40 … 0 | dB | 0.5 | get, set |
| `coms/talkback/level` | M451 · LEVEL | number | −20 … 10 | dB | 0.5 | get, set |
| `coms/talkback/all/on` | M451 · ALL ON | action | – | – | – | fire |
| `coms/talkback/all/off` | M451 · ALL OFF | action | – | – | – | fire |
| `coms/xp/talk/tb<n>/on`, n = 1 … 4 | MATRIX TALK → TB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/talk/tb<n>/level`, n = 1 … 4 | MATRIX TALK → TB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/talk/line<n>/on`, n = 1 … 8 | MATRIX TALK → LINE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/talk/line<n>/level`, n = 1 … 8 | MATRIX TALK → LINE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/talk/pnl<n>/on`, n = 1 … 8 | MATRIX TALK → PNL1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/talk/pnl<n>/level`, n = 1 … 8 | MATRIX TALK → PNL1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/talk/stn<n>/on`, n = 1 … 8 | MATRIX TALK → STN1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/talk/stn<n>/level`, n = 1 … 8 | MATRIX TALK → STN1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/talk/party/on` | MATRIX TALK → PARTY · ON | bool | true, false | – | – | get, set |
| `coms/xp/talk/party/level` | MATRIX TALK → PARTY · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/talk/ifb<n>/on`, n = 1 … 8 | MATRIX TALK → IFB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/talk/ifb<n>/level`, n = 1 … 8 | MATRIX TALK → IFB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/talk/aux<n>/on`, n = 1 … 4 | MATRIX TALK → AUX1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/talk/aux<n>/level`, n = 1 … 4 | MATRIX TALK → AUX1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/talk/zone<n>/on`, n = 1 … 16 | MATRIX TALK → ZONE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/talk/zone<n>/level`, n = 1 … 16 | MATRIX TALK → ZONE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/program/tb<n>/on`, n = 1 … 4 | MATRIX PROGRAM → TB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/program/tb<n>/level`, n = 1 … 4 | MATRIX PROGRAM → TB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/program/line<n>/on`, n = 1 … 8 | MATRIX PROGRAM → LINE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/program/line<n>/level`, n = 1 … 8 | MATRIX PROGRAM → LINE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/program/pnl<n>/on`, n = 1 … 8 | MATRIX PROGRAM → PNL1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/program/pnl<n>/level`, n = 1 … 8 | MATRIX PROGRAM → PNL1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/program/stn<n>/on`, n = 1 … 8 | MATRIX PROGRAM → STN1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/program/stn<n>/level`, n = 1 … 8 | MATRIX PROGRAM → STN1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/program/party/on` | MATRIX PROGRAM → PARTY · ON | bool | true, false | – | – | get, set |
| `coms/xp/program/party/level` | MATRIX PROGRAM → PARTY · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/program/ifb<n>/on`, n = 1 … 8 | MATRIX PROGRAM → IFB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/program/ifb<n>/level`, n = 1 … 8 | MATRIX PROGRAM → IFB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/program/aux<n>/on`, n = 1 … 4 | MATRIX PROGRAM → AUX1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/program/aux<n>/level`, n = 1 … 4 | MATRIX PROGRAM → AUX1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/program/zone<n>/on`, n = 1 … 16 | MATRIX PROGRAM → ZONE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/program/zone<n>/level`, n = 1 … 16 | MATRIX PROGRAM → ZONE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/line<n>/tb<m>/on`, n = 1 … 8; m = 1 … 4 | MATRIX LINE1 → TB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/line<n>/tb<m>/level`, n = 1 … 8; m = 1 … 4 | MATRIX LINE1 → TB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/line<n>/line<m>/on`, n = 1 … 8; m = 1 … 8 | MATRIX LINE1 → LINE2 · ON | bool | true, false | – | – | get, set |
| `coms/xp/line<n>/line<m>/level`, n = 1 … 8; m = 1 … 8 | MATRIX LINE1 → LINE2 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/line<n>/pnl<m>/on`, n = 1 … 8; m = 1 … 8 | MATRIX LINE1 → PNL1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/line<n>/pnl<m>/level`, n = 1 … 8; m = 1 … 8 | MATRIX LINE1 → PNL1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/line<n>/stn<m>/on`, n = 1 … 8; m = 1 … 8 | MATRIX LINE1 → STN1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/line<n>/stn<m>/level`, n = 1 … 8; m = 1 … 8 | MATRIX LINE1 → STN1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/line<n>/party/on`, n = 1 … 8 | MATRIX LINE1 → PARTY · ON | bool | true, false | – | – | get, set |
| `coms/xp/line<n>/party/level`, n = 1 … 8 | MATRIX LINE1 → PARTY · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/line<n>/ifb<m>/on`, n = 1 … 8; m = 1 … 8 | MATRIX LINE1 → IFB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/line<n>/ifb<m>/level`, n = 1 … 8; m = 1 … 8 | MATRIX LINE1 → IFB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/line<n>/aux<m>/on`, n = 1 … 8; m = 1 … 4 | MATRIX LINE1 → AUX1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/line<n>/aux<m>/level`, n = 1 … 8; m = 1 … 4 | MATRIX LINE1 → AUX1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/line<n>/zone<m>/on`, n = 1 … 8; m = 1 … 16 | MATRIX LINE1 → ZONE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/line<n>/zone<m>/level`, n = 1 … 8; m = 1 … 16 | MATRIX LINE1 → ZONE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/pnl<n>/tb<m>/on`, n = 1 … 8; m = 1 … 4 | MATRIX PNL1 → TB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/pnl<n>/tb<m>/level`, n = 1 … 8; m = 1 … 4 | MATRIX PNL1 → TB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/pnl<n>/line<m>/on`, n = 1 … 8; m = 1 … 8 | MATRIX PNL1 → LINE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/pnl<n>/line<m>/level`, n = 1 … 8; m = 1 … 8 | MATRIX PNL1 → LINE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/pnl<n>/pnl<m>/on`, n = 1 … 8; m = 1 … 8 | MATRIX PNL1 → PNL2 · ON | bool | true, false | – | – | get, set |
| `coms/xp/pnl<n>/pnl<m>/level`, n = 1 … 8; m = 1 … 8 | MATRIX PNL1 → PNL2 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/pnl<n>/stn<m>/on`, n = 1 … 8; m = 1 … 8 | MATRIX PNL1 → STN1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/pnl<n>/stn<m>/level`, n = 1 … 8; m = 1 … 8 | MATRIX PNL1 → STN1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/pnl<n>/party/on`, n = 1 … 8 | MATRIX PNL1 → PARTY · ON | bool | true, false | – | – | get, set |
| `coms/xp/pnl<n>/party/level`, n = 1 … 8 | MATRIX PNL1 → PARTY · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/pnl<n>/ifb<m>/on`, n = 1 … 8; m = 1 … 8 | MATRIX PNL1 → IFB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/pnl<n>/ifb<m>/level`, n = 1 … 8; m = 1 … 8 | MATRIX PNL1 → IFB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/pnl<n>/aux<m>/on`, n = 1 … 8; m = 1 … 4 | MATRIX PNL1 → AUX1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/pnl<n>/aux<m>/level`, n = 1 … 8; m = 1 … 4 | MATRIX PNL1 → AUX1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/pnl<n>/zone<m>/on`, n = 1 … 8; m = 1 … 16 | MATRIX PNL1 → ZONE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/pnl<n>/zone<m>/level`, n = 1 … 8; m = 1 … 16 | MATRIX PNL1 → ZONE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/stn<n>/tb<m>/on`, n = 1 … 8; m = 1 … 4 | MATRIX STN1 → TB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/stn<n>/tb<m>/level`, n = 1 … 8; m = 1 … 4 | MATRIX STN1 → TB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/stn<n>/line<m>/on`, n = 1 … 8; m = 1 … 8 | MATRIX STN1 → LINE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/stn<n>/line<m>/level`, n = 1 … 8; m = 1 … 8 | MATRIX STN1 → LINE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/stn<n>/pnl<m>/on`, n = 1 … 8; m = 1 … 8 | MATRIX STN1 → PNL1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/stn<n>/pnl<m>/level`, n = 1 … 8; m = 1 … 8 | MATRIX STN1 → PNL1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/stn<n>/stn<m>/on`, n = 1 … 8; m = 1 … 8 | MATRIX STN1 → STN2 · ON | bool | true, false | – | – | get, set |
| `coms/xp/stn<n>/stn<m>/level`, n = 1 … 8; m = 1 … 8 | MATRIX STN1 → STN2 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/stn<n>/party/on`, n = 1 … 8 | MATRIX STN1 → PARTY · ON | bool | true, false | – | – | get, set |
| `coms/xp/stn<n>/party/level`, n = 1 … 8 | MATRIX STN1 → PARTY · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/stn<n>/ifb<m>/on`, n = 1 … 8; m = 1 … 8 | MATRIX STN1 → IFB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/stn<n>/ifb<m>/level`, n = 1 … 8; m = 1 … 8 | MATRIX STN1 → IFB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/stn<n>/aux<m>/on`, n = 1 … 8; m = 1 … 4 | MATRIX STN1 → AUX1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/stn<n>/aux<m>/level`, n = 1 … 8; m = 1 … 4 | MATRIX STN1 → AUX1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/stn<n>/zone<m>/on`, n = 1 … 8; m = 1 … 16 | MATRIX STN1 → ZONE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/stn<n>/zone<m>/level`, n = 1 … 8; m = 1 … 16 | MATRIX STN1 → ZONE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-1/tb<n>/on`, n = 1 … 4 | MATRIX MXL67-1 → TB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-1/tb<n>/level`, n = 1 … 4 | MATRIX MXL67-1 → TB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-1/line<n>/on`, n = 1 … 8 | MATRIX MXL67-1 → LINE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-1/line<n>/level`, n = 1 … 8 | MATRIX MXL67-1 → LINE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-1/pnl<n>/on`, n = 1 … 8 | MATRIX MXL67-1 → PNL1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-1/pnl<n>/level`, n = 1 … 8 | MATRIX MXL67-1 → PNL1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-1/stn<n>/on`, n = 1 … 8 | MATRIX MXL67-1 → STN1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-1/stn<n>/level`, n = 1 … 8 | MATRIX MXL67-1 → STN1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-1/party/on` | MATRIX MXL67-1 → PARTY · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-1/party/level` | MATRIX MXL67-1 → PARTY · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-1/ifb<n>/on`, n = 1 … 8 | MATRIX MXL67-1 → IFB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-1/ifb<n>/level`, n = 1 … 8 | MATRIX MXL67-1 → IFB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-1/aux<n>/on`, n = 1 … 4 | MATRIX MXL67-1 → AUX1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-1/aux<n>/level`, n = 1 … 4 | MATRIX MXL67-1 → AUX1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-1/zone<n>/on`, n = 1 … 16 | MATRIX MXL67-1 → ZONE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-1/zone<n>/level`, n = 1 … 16 | MATRIX MXL67-1 → ZONE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-2/tb<n>/on`, n = 1 … 4 | MATRIX MXL67-2 → TB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-2/tb<n>/level`, n = 1 … 4 | MATRIX MXL67-2 → TB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-2/line<n>/on`, n = 1 … 8 | MATRIX MXL67-2 → LINE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-2/line<n>/level`, n = 1 … 8 | MATRIX MXL67-2 → LINE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-2/pnl<n>/on`, n = 1 … 8 | MATRIX MXL67-2 → PNL1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-2/pnl<n>/level`, n = 1 … 8 | MATRIX MXL67-2 → PNL1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-2/stn<n>/on`, n = 1 … 8 | MATRIX MXL67-2 → STN1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-2/stn<n>/level`, n = 1 … 8 | MATRIX MXL67-2 → STN1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-2/party/on` | MATRIX MXL67-2 → PARTY · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-2/party/level` | MATRIX MXL67-2 → PARTY · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-2/ifb<n>/on`, n = 1 … 8 | MATRIX MXL67-2 → IFB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-2/ifb<n>/level`, n = 1 … 8 | MATRIX MXL67-2 → IFB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-2/aux<n>/on`, n = 1 … 4 | MATRIX MXL67-2 → AUX1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-2/aux<n>/level`, n = 1 … 4 | MATRIX MXL67-2 → AUX1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-2/zone<n>/on`, n = 1 … 16 | MATRIX MXL67-2 → ZONE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-2/zone<n>/level`, n = 1 … 16 | MATRIX MXL67-2 → ZONE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-3/tb<n>/on`, n = 1 … 4 | MATRIX MXL67-3 → TB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-3/tb<n>/level`, n = 1 … 4 | MATRIX MXL67-3 → TB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-3/line<n>/on`, n = 1 … 8 | MATRIX MXL67-3 → LINE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-3/line<n>/level`, n = 1 … 8 | MATRIX MXL67-3 → LINE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-3/pnl<n>/on`, n = 1 … 8 | MATRIX MXL67-3 → PNL1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-3/pnl<n>/level`, n = 1 … 8 | MATRIX MXL67-3 → PNL1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-3/stn<n>/on`, n = 1 … 8 | MATRIX MXL67-3 → STN1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-3/stn<n>/level`, n = 1 … 8 | MATRIX MXL67-3 → STN1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-3/party/on` | MATRIX MXL67-3 → PARTY · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-3/party/level` | MATRIX MXL67-3 → PARTY · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-3/ifb<n>/on`, n = 1 … 8 | MATRIX MXL67-3 → IFB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-3/ifb<n>/level`, n = 1 … 8 | MATRIX MXL67-3 → IFB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-3/aux<n>/on`, n = 1 … 4 | MATRIX MXL67-3 → AUX1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-3/aux<n>/level`, n = 1 … 4 | MATRIX MXL67-3 → AUX1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-3/zone<n>/on`, n = 1 … 16 | MATRIX MXL67-3 → ZONE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-3/zone<n>/level`, n = 1 … 16 | MATRIX MXL67-3 → ZONE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-4/tb<n>/on`, n = 1 … 4 | MATRIX MXL67-4 → TB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-4/tb<n>/level`, n = 1 … 4 | MATRIX MXL67-4 → TB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-4/line<n>/on`, n = 1 … 8 | MATRIX MXL67-4 → LINE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-4/line<n>/level`, n = 1 … 8 | MATRIX MXL67-4 → LINE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-4/pnl<n>/on`, n = 1 … 8 | MATRIX MXL67-4 → PNL1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-4/pnl<n>/level`, n = 1 … 8 | MATRIX MXL67-4 → PNL1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-4/stn<n>/on`, n = 1 … 8 | MATRIX MXL67-4 → STN1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-4/stn<n>/level`, n = 1 … 8 | MATRIX MXL67-4 → STN1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-4/party/on` | MATRIX MXL67-4 → PARTY · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-4/party/level` | MATRIX MXL67-4 → PARTY · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-4/ifb<n>/on`, n = 1 … 8 | MATRIX MXL67-4 → IFB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-4/ifb<n>/level`, n = 1 … 8 | MATRIX MXL67-4 → IFB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-4/aux<n>/on`, n = 1 … 4 | MATRIX MXL67-4 → AUX1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-4/aux<n>/level`, n = 1 … 4 | MATRIX MXL67-4 → AUX1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-4/zone<n>/on`, n = 1 … 16 | MATRIX MXL67-4 → ZONE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-4/zone<n>/level`, n = 1 … 16 | MATRIX MXL67-4 → ZONE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-5/tb<n>/on`, n = 1 … 4 | MATRIX MXL67-5 → TB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-5/tb<n>/level`, n = 1 … 4 | MATRIX MXL67-5 → TB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-5/line<n>/on`, n = 1 … 8 | MATRIX MXL67-5 → LINE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-5/line<n>/level`, n = 1 … 8 | MATRIX MXL67-5 → LINE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-5/pnl<n>/on`, n = 1 … 8 | MATRIX MXL67-5 → PNL1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-5/pnl<n>/level`, n = 1 … 8 | MATRIX MXL67-5 → PNL1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-5/stn<n>/on`, n = 1 … 8 | MATRIX MXL67-5 → STN1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-5/stn<n>/level`, n = 1 … 8 | MATRIX MXL67-5 → STN1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-5/party/on` | MATRIX MXL67-5 → PARTY · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-5/party/level` | MATRIX MXL67-5 → PARTY · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-5/ifb<n>/on`, n = 1 … 8 | MATRIX MXL67-5 → IFB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-5/ifb<n>/level`, n = 1 … 8 | MATRIX MXL67-5 → IFB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-5/aux<n>/on`, n = 1 … 4 | MATRIX MXL67-5 → AUX1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-5/aux<n>/level`, n = 1 … 4 | MATRIX MXL67-5 → AUX1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-5/zone<n>/on`, n = 1 … 16 | MATRIX MXL67-5 → ZONE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-5/zone<n>/level`, n = 1 … 16 | MATRIX MXL67-5 → ZONE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-6/tb<n>/on`, n = 1 … 4 | MATRIX MXL67-6 → TB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-6/tb<n>/level`, n = 1 … 4 | MATRIX MXL67-6 → TB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-6/line<n>/on`, n = 1 … 8 | MATRIX MXL67-6 → LINE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-6/line<n>/level`, n = 1 … 8 | MATRIX MXL67-6 → LINE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-6/pnl<n>/on`, n = 1 … 8 | MATRIX MXL67-6 → PNL1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-6/pnl<n>/level`, n = 1 … 8 | MATRIX MXL67-6 → PNL1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-6/stn<n>/on`, n = 1 … 8 | MATRIX MXL67-6 → STN1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-6/stn<n>/level`, n = 1 … 8 | MATRIX MXL67-6 → STN1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-6/party/on` | MATRIX MXL67-6 → PARTY · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-6/party/level` | MATRIX MXL67-6 → PARTY · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-6/ifb<n>/on`, n = 1 … 8 | MATRIX MXL67-6 → IFB1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-6/ifb<n>/level`, n = 1 … 8 | MATRIX MXL67-6 → IFB1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-6/aux<n>/on`, n = 1 … 4 | MATRIX MXL67-6 → AUX1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-6/aux<n>/level`, n = 1 … 4 | MATRIX MXL67-6 → AUX1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/xp/mxl67-6/zone<n>/on`, n = 1 … 16 | MATRIX MXL67-6 → ZONE1 · ON | bool | true, false | – | – | get, set |
| `coms/xp/mxl67-6/zone<n>/level`, n = 1 … 16 | MATRIX MXL67-6 → ZONE1 · LEVEL | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/ifb/<n>/depth`, n = 1 … 8 | IFB 1 · DEPTH | number | −40 … 0 | dB | 0.5 | get, set |
| `coms/ifb/<n>/order/<m>`, n = 1 … 8; m = 1 … 5 | IFB 1 · ORDER 1 | enum | , TB1, TB2, TB3, TB4, PARTY, TALK, PROGRAM … (38) | – | – | get, set |
| `coms/stn/<n>/mic`, n = 1 … 8 | M7886 STN 1 · MIC ON | bool | true, false | – | – | get, set |
| `coms/stn/<n>/talkback`, n = 1 … 8 | M7886 STN 1 · TALKBACK | bool | true, false | – | – | get, set |
| `coms/stn/<n>/flick`, n = 1 … 8 | M7886 STN 1 · FLICK (the M755 lamp blinks) | bool | true, false | – | – | get, set |
| `coms/stn/<n>/speaker`, n = 1 … 8 | M7886 STN 1 · SPEAKER | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/stn/<n>/headset_l`, n = 1 … 8 | M7886 STN 1 · HEADSET L | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/stn/<n>/headset_r`, n = 1 … 8 | M7886 STN 1 · HEADSET R | number | −60 … 10 | dB | 0.5 | get, set |
| `coms/stn/<n>/dim`, n = 1 … 8 | M7886 STN 1 · SPEAKER DIM | number | −60 … 0 | dB | 0.5 | get, set |
| `coms/rx/op` | COMS INPUT OP | text | – | – | – | get, set |
| `coms/rx/prod` | COMS INPUT PROD | text | – | – | – | get, set |
| `coms/rx/program` | COMS INPUT PROGRAM | text | – | – | – | get, set |
| `coms/rx/line<n>`, n = 1 … 8 | COMS INPUT LINE1 | text | – | – | – | get, set |
| `coms/rx/pnl<n>`, n = 1 … 8 | COMS INPUT PNL1 | text | – | – | – | get, set |
| `coms/rx/stn<n>`, n = 1 … 8 | COMS INPUT STN1 | text | – | – | – | get, set |
| `coms/rx/ifb<n>`, n = 1 … 8 | COMS INPUT IFB1 | text | – | – | – | get, set |
| `coms/rx/cue<n>`, n = 1 … 8 | COMS INPUT CUE1 | text | – | – | – | get, set |
| `coms/rx/pnlcue<n>`, n = 1 … 8 | COMS INPUT PNLCUE1 | text | – | – | – | get, set |
| `coms/rx/ret<n>`, n = 1 … 8 | COMS INPUT RET1 | text | – | – | – | get, set |

</details>

| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `anc/gen/enable` | M5040G · SEND | bool | true, false | – | – | get, set |
| `anc/gen/meta` | M5040G · META | bool | true, false | – | – | get, set |
| `anc/gen/caption` | M5040G · CAPTION | text | – | – | – | get, set |
| `anc/gen/text` | M5040G · METADATA (typed; empty = the song) | text | – | – | – | get, set |
| `anc/gen/art` | M5040G · ART (moving ASCII art) | bool | true, false | – | – | get, set |
| `anc/gen/meters` | M5040G · METERS (the main meters' L and R) | bool | true, false | – | – | get, set |
| `anc/rx/enable` | M5040R · RECEIVE | bool | true, false | – | – | get, set |
| `anc/rx/src` | M5040R · SOURCE | text | – | – | – | get, set |
| `anc/chat/enable` | M5040T · CHAT ON | bool | true, false | – | – | get, set |
| `anc/chat/name` | M5040T · MY NAME | text | – | – | – | get, set |
| `anc/chat/line` | M5040T · SAY (a chat line) | text | – | – | – | get, set |
| `anc/chat/mxl` | M5040T · MXL (each talker's lines as an MXL data flow) | bool | true, false | – | – | get, set |
| `anc/panel/stn<n>/source`, n = 1 … 8 | TURRET 1 · ANC RECEIVER | text | – | – | – | get, set |
| `anc/panel/pnl<n>/source`, n = 1 … 8 | PANEL 1 · ANC RECEIVER | text | – | – | – | get, set |

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-coms`](https://github.com/WardBeckSystems/M451-COMS.WBSps.ca/tree/main/rust/src)

<details>
<summary>37 public items</summary>

| Public item | What it does |
|---|---|
| `const CHAIN: [&str; 3] = ["M467", "M462B", "M466"]` | The modules of a turret's microphone chain, in the order of the signal: gate, equaliser, compressor. |
| `fn chain_module(turret_number: usize, place: usize) -> String` | Gives the bucket module at place `place` of the chain of turret `turret_number` (1-based): M467.41, M462B.41, M466.41 for `STN` 1 … .48. |
| `fn rack_out(id: &str) -> String` | Gives the output flow of a bucket module (the name that apps/racks gives it). |
| `fn chain_source(turret_number: usize, place: usize) -> String` | Gives the source of place `place` of the chain of turret `turret_number`: the turret's microphone send, then the output of the module before. |
| `const ENDPOINT_KINDS: [&str; 3] = ["line", "pnl", "stn"]` | The kinds of endpoint, as their receiver slots name them (line1 …, pnl1 …, stn1 …). |
| `fn receive_flow(slot: &str) -> String` | Gives the flow id of the endpoint `slot`'s receive: `wbs-coms-<slot>rx`. |
| `fn run(kind: &str, number: u32)` | Runs the endpoint `kind` `number` until the Tap stops. |
| `fn start()` | Starts the engine once: it loads coms.json, starts the worker and wires the turrets' chains after 2 s. |
| `fn sound_card_inputs() -> Vec<Value>` | Gives the sound card inputs of this machine (the PipeWire / PulseAudio sources that are not monitors or the Tap's own), as receiver values `hw:<name>` with … |
| `fn plug()` | Plugs the COMS engine into the host: the route, the signal path, the parameters, and the start of the engine after 3 s. |
| `struct Receiver` (`types`) | A receiver slot: the flow that it takes ("" for none) and the label of that flow. |
| `struct SoundCardInput` (`types`) | A sound card input of this machine, as a receiver value. |
| `struct CrosspointState` (`types`) | One crosspoint of the matrix. |
| `struct Ifb` (`types`) | An IFB (Interruptible Foldback): its INTERRUPT ORDER (five inputs, each a gate; the first open one is heard) and how far the program goes down. |
| `struct TurretState` (`types`) | An M7886 announcer turret, `STN n`: its microphone latched (`MIC ON` / `OFF`) or held (TALKBACK), and its listening levels. |
| `struct Coms` (`types`) | The GET /api/coms reply. |
| `struct CrosspointSet` (`body`) | A change to one crosspoint of the MATRIX. |
| `struct IfbSet` (`body`) | A change to one IFB (Interruptible Foldback). |
| `struct TurretSet` (`body`) | A change to one turret (M7886 station). |
| `struct NdiLineSet` (`body`) | The NDI (Network Device Interface) LINE preset of one coms line (ndi_line.rs, NDI.WBSps.ca#6). |
| `struct ComsPost` (`body`) | The POST /api/coms body: each key that is there changes. |
| `fn parse(body: &Map<String, Value>) -> Result<ComsPost, String>` (`body`) | Reads a POST /api/coms body into its typed form, with the errors that `post` gives. |
| `const RATE: u32 = 48000` | The sample rate of the engine and of each flow, in hertz. |
| `const KINDS: [&str; 3] = ["LINE", "PNL", "STN"]` | The three kinds of panel, eight of each: the M7887 lines, the M7880 panels, the M7886 turrets. |
| `const SOURCES: [&str; 40] = ["TALK", "PROGRAM",` | The sources of the matrix (the rows): TALK, PROGRAM, each panel, and the router's transmitters. |
| `fn panel(endpoint_name: &str) -> Option<(&'static str, usize)>` | Gives the kind and the number of a panel endpoint (LINE n, `PNL n`, `STN n`). |
| `const ROUTER: [(&str, &str); 14]` | The router's transmitters, which are sources on the matrix too, with the flows that they write. |
| `const DESTINATIONS: [&str; 57] = ["TB1", "TB2", "TB3", "TB4",` | The destinations of the matrix (the columns): the talk buses, each panel, PARTY, the eight IFBs, `AUX` 1 … 4 and ZONE 1 … 16. |
| `const RECEIVER_SLOTS: [&str; 59] = ["op", "prod", "program",` | The receivers: the two microphones of the M451, the cue feed, each panel's own receive, the programs of the eight IFBs, each panel's own CUE input, and each IFB's RETURN. |
| `const IFBS: usize = 8` | The number of IFBs. |
| `const LINES: usize = 8` | The number of panels of each kind (8 lines, 8 panels, 8 turrets). |
| `const IFB_ORDER: usize = 5` | The number of inputs of an IFB's INTERRUPT ORDER: each input is a gate that is open while it carries talk, and the first open one in the order is heard. |
| `const IFB_BUSES: [&str; 5] = ["TB1", "TB2", "TB3", "TB4", "PARTY"]` | The buses that an IFB input can take, besides the sources. |
| `fn flow_id(destination: &str) -> String` | Gives the MXL flow id of a COMS output (wbs-coms-&lt;name>). |
| `fn status() -> Value` | Gives the GET /api/coms reply. |
| `fn devices() -> Vec<wbs_plugin::Device>` | Gives the devices of the COMS engine (GET /api/plugins): the M451 master, the eight M7887 lines, the eight M7880 panels, the eight M7886 turrets, the eight … |
| `fn post(request_body: &Map<String, Value>) -> Result<Value, String>` | Applies a POST /api/coms body to the state, saves it and gives the new GET reply. |

</details>

Crate [`wbs-anc`](https://github.com/WardBeckSystems/M5040-ANC.WBSps.ca/tree/main/rust/src)

| Public item | What it does |
|---|---|
| `const W: usize = 16` (`art`) | The number of columns in a row. |
| `const METERS: usize = 5` (`art`) | The METERS piece (the L and R of the main meters). |
| `const NAMES: [&str; 11] = ["FISH", "BALL", "TRAIN", "WAVE", "ROCKET", "METERS" …` (`art`) | The names of the pieces. |
| `const DANCE: usize = 10` (`art`) | The DANCE piece: a string of dancers that moves around. |
| `fn cells_for(db: f64) -> usize` (`art`) | Gives the number of cells lit on a METERS row for `db` dBFS: 3 dB a cell, 14 cells from −42 to 0 dBFS. |
| `fn frame(p: usize, t: u64, lr: Option<(f64, f64)>) -> String` (`art`) | Gives piece `p` at step `t`: 32 characters, row one then row two. |
| `fn piece_at(secs: u64, lane: u64) -> usize` (`art`) | Gives the piece that plays at `secs` (seconds since the epoch, or any clock). |
| `fn chat_group() -> Ipv4Addr` | Gives 239.40.&lt;host octet 4>.2: the room's group, beside the M5040G's .1. |
| `fn gen_sdp() -> String` | Gives the generator's SDP (ST 2110-40 / RFC 8331: smpte291/90000, its DID_SDID pairs, 100 frames a second). |
| `fn tc100(n: u64) -> wbs_generators::ltc::Tc` | Gives the timecode of TC100 frame `n` of the UTC day, as the TCG labels it. |
| `fn plug()` (`plugin`) | Registers the ANC plugin and declares its parameters. |
| `fn params() -> Vec<wbs_plugin::params::Param>` (`plugin`) | Gives the ANC parameters for the registry: anc/…. |
| `fn sdp_dest(sdp: &str) -> Option<(Ipv4Addr, u16)>` | Gives the (group, port) of the first m= line of an SDP. |
| `fn sdp_fps(sdp: &str) -> Option<u64>` | Gives the exactframerate of an SDP, rounded to whole frames (30000/1001 → 30). |
| `const TC_NAME: &str = "TC100 UTC"` | The name of the timecode on the face and in the SDP. |
| `fn default_group() -> Ipv4Addr` | Gives 239.40.&lt;host octet 4>.1: the "40" of ST 2110-40, and a group that is special to this machine. |
| `fn tc_of(frames_today: u64, r: Rate) -> Tc` | Gives the timecode of a frame count since UTC midnight, at rate `r`. |
| `fn status() -> Value` | Gives the reply of GET /api/anc: the generator, the receiver and the ST 2110-40 sources that Discovery heard. |
| `fn devices() -> Vec<wbs_plugin::Device>` | Gives the generator and the receiver as devices of the plugin (GET /api/plugins): their group:port, and what the receiver takes. |
| `fn announce()` | Makes the announcements of the generator and the chat room current (none while off or refused). |
| `fn would_start(o: &Map<String, Value>) -> bool` | Tells if this POST /api/anc body starts a sender: the generator on (`gen.enable: true`), the chat room on (`chat.enable: true`) or a chat line (which turns the room on). |
| `fn post(o: &Map<String, Value>) -> Result<Value, String>` | Applies POST /api/anc to the generator and the receiver, saves the settings and gives the new status. |
| `fn start()` | Loads the saved settings, then starts the generator, receiver, chat room, song and SAP threads. |

Crate [`wbs-microcom`](https://github.com/WardBeckSystems/Microcom-Simulator/tree/main/rust/src)

<details>
<summary>222 public items</summary>

| Public item | What it does |
|---|---|
| `const RATE: u32 = 48000` (`audio`) | The rate of every intercom flow, in Hz. |
| `const PASS: Duration = Duration::from_millis(5)` (`audio`) | The pause between two passes of the mix thread. |
| `const RETRY: Duration = Duration::from_secs(2)` (`audio`) | The time after which the ticker builds the plan again with no change, to open flows that came since. |
| `fn out_id(gid: i64) -> String` (`audio`) | Gives the flow id of the output of port `gid`. |
| `fn rx_id(gid: i64) -> String` (`audio`) | Gives the flow id of the input (mic) of port `gid`. |
| `struct Want` (`audio`) | What the engine wants carried: each destination (port, flow label, sources with gains) and the ports fed by the sweep. |
| `struct Src` (`audio`) | One source of the plan: a port and the flow channel that carries its audio (None: no such flow yet: silence). |
| `struct Out` (`audio`) | One output of the plan: a port, its flow and its sources (index into `Plan::srcs`) with gains. |
| `struct Plan` (`audio`) | What the mix thread runs: built beside the audio, read by the thread. |
| `fn json(&self) -> Value` (`audio`, `Plan`) | Gives the plan as JSON for GET /api/microcom: the outputs, and each source with its flow and whether it is open. |
| `fn sweep_of(bitspitters: &Value) -> Option<(String, usize)>` (`audio`) | Gives the Bit Spitter flow and channel (0-based) that plays SWEEP DN, from GET /api/bitspitters: the first pair at 48 kHz with the pattern `sweepdown`, its … |
| `fn build(want: &Want, sweep: Option<&(String, usize)>, open: impl Fn(&str) -> Option<Reader>, mut make: impl FnMut(i64, &str) -> Arc<MxlFlow>) -> Plan` (`audio`) | Builds the plan for `want`: one source per port that a route takes, one output per destination. |
| `struct Scratch` (`audio`) | The buffers of the mix thread, kept from pass to pass. |
| `fn step(plan: &Plan, live: &[bool], sc: &mut Scratch, start: u64, n: usize)` (`audio`) | Mixes and writes one block of `n` frames that starts at absolute sample `start`: reads each live source at that position, sums each output's sources at their … |
| `fn status() -> Value` (`audio`) | Gives the plan as JSON (outputs and sources). |
| `fn publish(want: &Want)` (`audio`) | Builds the plan for `want` and swaps it in, then starts the mix thread when the plan has an output. |
| `const GROW: f64 = 1.5` (`chunks`) | The factor of the pool: prepared chunks = in use × GROW. |
| `const FLOOR: usize = 2` (`chunks`) | The smallest pool when a venue is active. |
| `const IDLE_S: f64 = 300.0` (`chunks`) | The time with no live key before a venue gives its chunk back, in seconds. |
| `enum Claim` (`chunks`) | The answer to a claim. |
| `struct Chunks` (`chunks`) | The chunks of the venues. |
| `fn target(in_use: usize) -> usize` (`chunks`) | Gives the pool size for `in_use` chunks: max(FLOOR, ⌈in_use × GROW⌉), and 0 when none is in use. |
| `fn new(budget: usize) -> Chunks` (`chunks`, `Chunks`) | Makes an empty pool with a budget of `budget` chunks. |
| `fn claim(&mut self, f: usize, now: f64) -> Claim` (`chunks`, `Chunks`) | Asks for a chunk for production `f` at time `now`. |
| `fn release_idle(&mut self, now: f64, live: impl Fn(usize) -> bool) -> Vec<usize>` (`chunks`, `Chunks`) | Gives back the chunks of the venues idle for `IDLE_S` at `now`. |
| `fn holds(&self, f: usize) -> bool` (`chunks`, `Chunks`) | Gives true when production `f` holds a chunk. |
| `fn in_use(&self) -> Vec<usize>` (`chunks`, `Chunks`) | Gives the active productions, in order. |
| `fn prepared(&self) -> usize` (`chunks`, `Chunks`) | Gives the number of chunks prepared (in use + spare). |
| `fn budget(&self) -> usize` (`chunks`, `Chunks`) | Gives the most chunks the engine may hold. |
| `const EMPTY: i64 = 0xff` (`config`) | The value of an empty entry in the MicroCOM tables. |
| `fn terminal(t: &str) -> Option<(usize, usize, usize, &'static str)>` (`config`) | Gives the shape of a terminal type: (keys A, key offset K, blocks B, name) (spec 05 §6.10 and spec 02). |
| `fn key_labels(t: &str) -> Option<Vec<String>>` (`config`) | Gives the physical key label of each slot for a terminal type (spec 04 §2.2), or None for an unknown type. |
| `fn phantom_name(attr: i64, code: i64) -> Option<String>` (`config`) | Gives the name of a phantom code from its family (attr byte -> prefix, digits), for example `GRP1`. |
| `struct Epc` (`config`) | One row of the EPC (pegboard) table: input, output, type, external trigger and comment. |
| `fn json(&self) -> Value` (`config`, `Epc`) | Gives the row as JSON. |
| `struct FacilityConfig` (`config`) | The configuration of one production. |
| `const FIELDS: [&str; 21]` (`config`) | The fields of a configuration, in FacilityJson order. |
| `const MAPS: [&str; 7] = ["mnemonic", "attr", "term", "desc", "overlay" …` (`config`) | The fields that are maps {bus: value}. |
| `const LISTS: [&str; 11] =` (`config`) | The fields that are lists. |
| `const SCALARS: [&str; 3] = ["size", "ifb_mode", "pgm_limit"]` (`config`) | The fields that are numbers. |
| `fn to_json(&self) -> Value` (`config`, `FacilityConfig`) | Gives the configuration as JSON in FacilityJson order. |
| `fn from_json(d: &Map<String, Value>) -> FacilityConfig` (`config`, `FacilityConfig`) | Makes a configuration from its saved JSON. |
| `fn set_field(&mut self, field: &str, val: &Value, merge: bool) -> Result<(), String>` (`config`, `FacilityConfig`) | Sets one field from JSON. - Maps take {bus: value}. |
| `fn mask_bit(&self, relay: usize, bus: i64) -> bool` (`config`, `FacilityConfig`) | Gives true when bus `bus` is set in the input mask of relay `relay`. |
| `fn ifb_number_of(&self, bus: i64) -> i64` (`config`, `FacilityConfig`) | Gives the IFB number from an 'IFnn' mnemonic (spec 03), else 0. |
| `fn slice<T>(v: &[T], a: usize, b: usize) -> &[T]` (`config`) | Gives `list.slice(a, b)` and never panics. |
| `type Demo = (Vec<FacilityConfig>, BTreeMap<i64, Vec<ExtKey>>, BTreeMap<i64, String>)` (`demo`) | The demo: (configurations, extended keys by port, panel models by port). |
| `fn build(profile: &Profile) -> Demo` (`demo`) | Gives the demo programming for the profile. |
| `fn build_venues(profile: &Profile) -> Demo` (`demo`) | Gives the programming of the venues' matrix. |
| `fn mcr_keys(profile: &Profile, facs: &[FacilityConfig], f: usize) -> Vec<ExtKey>` (`demo`) | Gives the extended keys of MASTER CONTROL onto production `f`: one key for each port 1-32 (its panels and talent), named by mnemonic. |
| `fn diff(now: &Value, base: &Value) -> Option<Value>` (`diff`) | Gives the patch that changes `base` into `now`, or None when they are equal. |
| `fn apply(base: &Value, patch: &Value) -> Value` (`diff`) | Gives `base` with `patch` applied. |
| `fn merge<'a>(patches: impl IntoIterator<Item = &'a Value>) -> Value` (`diff`) | Gives one patch from patches of disjoint parts of a state: the entries of each top-level field are put together. |
| `fn facilities_keyed(state: &Value) -> Value` (`diff`) | Gives the state with `facilities` as {"&lt;index>": facility}. |
| `fn facilities_listed(state: &Value, n: usize) -> Value` (`diff`) | Gives the state with `facilities` as a list of `n` again. |
| `fn panel_capacity(model: &str) -> Option<i64>` (`engine`) | Gives the number of keys of a matrix panel model. |
| `const DELTA_MAX: usize = 16` (`engine`) | The most productions whose configuration a tick sends as `cfgdelta` messages; more changed productions send one whole snapshot. |
| `fn now() -> f64` (`engine`) | Gives the time in seconds since 1970. |
| `struct Talent` (`engine`) | The state of a talent microphone: MIC on and COUGH. |
| `struct LogEntry` (`engine`) | One entry of the event log. |
| `fn json(&self) -> Value` (`engine`, `LogEntry`) | Gives the entry as JSON. |
| `struct Engine` (`engine`) | The matrix engine. |
| `fn ext_keys_of(v: &Value, ports: i64) -> Result<Vec<ExtKey>, String>` (`engine`) | Reads a list of extended keys from JSON (`{label, targets, talk?, listen?}` each). |
| `fn new(profile: Profile, state: Option<&Value>) -> Engine` (`engine`, `Engine`) | Makes an engine from the saved state, if there is one. |
| `fn load(&mut self, d: &Value)` (`engine`, `Engine`) | Loads a saved state into the engine. |
| `fn changed_production(&mut self, f: usize)` (`engine`, `Engine`) | Marks production `f` as changed for the save. |
| `fn changed_all(&mut self)` (`engine`, `Engine`) | Marks every production as changed for the save. |
| `fn production_state(&self, f: usize) -> Value` (`engine`, `Engine`) | Gives the saved state of production `f` alone: `facilities` is its configuration (or null), `facMeta` its place, and the port maps hold only its ports. |
| `fn state(&self) -> Value` (`engine`, `Engine`) | Gives the state to save (microcom.json). |
| `fn set_talent_state(&mut self, t: Option<&Value>)` (`engine`, `Engine`) | Sets the talent MIC and COUGH from a saved state. |
| `fn set_mcr_venue(&mut self, f: i64) -> Result<(), String>` (`engine`, `Engine`) | Points the panel of MASTER CONTROL at production `f` (the venues' matrix): new extended keys and facMeta.controls. |
| `fn configured(&self, f: usize) -> bool` (`engine`, `Engine`) | Gives true when production `f` has a configuration. |
| `fn log(&mut self, kind: &str, text: &str, facility: Option<i64>)` (`engine`, `Engine`) | Adds an entry to the event log and publishes it. |
| `fn publish(&mut self, msg: Value)` (`engine`, `Engine`) | Puts a message in the outbox. |
| `fn changed_config(&mut self, f: usize)` (`engine`, `Engine`) | Marks the configuration of production `f` as changed. |
| `fn flush(&mut self) -> bool` (`engine`, `Engine`) | Sends the collected configuration broadcast (the first half of a tick): it recomputes the routes, then sends a `cfgdelta` of each changed production, or one … |
| `fn tick(&mut self) -> bool` (`engine`, `Engine`) | Runs one ticker step (each 0.15 s). |
| `fn key(&mut self, gid: i64, slot: i64, action: &str) -> Result<(), String>` (`engine`, `Engine`) | Presses, latches or releases key `slot` of panel `gid`. |
| `fn set_xt(&mut self, f: i64, n: i64, on: bool)` (`engine`, `Engine`) | Sets external trigger `n` of production `f` on or off. |
| `fn visit(&mut self, f: usize)` (`engine`, `Engine`) | Marks production `f` as visited: it asks for its DSP chunk, or marks it used. |
| `fn release_idle(&mut self, t: f64)` (`engine`, `Engine`) | Gives back the DSP chunks of the venues with no live key for `chunks::IDLE_S` at time `t`. |
| `fn clear(&mut self)` (`engine`, `Engine`) | Releases all the keys and triggers. |
| `fn set_ext_keys(&mut self, gid: i64, keys: Vec<ExtKey>) -> Result<(), String>` (`engine`, `Engine`) | Sets the extended keys of panel `gid`. |
| `fn set_panel_model(&mut self, gid: i64, model: Option<String>) -> Result<(), String>` (`engine`, `Engine`) | Sets the matrix panel model of port `gid`, or removes it. |
| `fn talent_state(&self, gid: i64) -> Talent` (`engine`, `Engine`) | Gives the talent state of port `gid` (default: MIC on, no COUGH). |
| `fn set_talent(&mut self, gid: i64, mic: Option<bool>, cough: Option<bool>) -> Result<(), String>` (`engine`, `Engine`) | Sets MIC and COUGH of a talent port. |
| `fn set_meta(&mut self, gid: i64, meta: &Value) -> Result<(), String>` (`engine`, `Engine`) | Sets the person and place of port `gid`. |
| `fn set_fac_meta(&mut self, f: i64, meta: &Value) -> Result<(), String>` (`engine`, `Engine`) | Sets the place of production `f`. |
| `fn get_config(&self, f: i64) -> Result<Value, String>` (`engine`, `Engine`) | Gives the configuration of production `f` as JSON. |
| `fn set_config(&mut self, f: i64, changes: &Value) -> Result<(), String>` (`engine`, `Engine`) | Merges changes into the configuration of a production. - Maps take {bus: value} (null deletes). |
| `fn recompute(&mut self, log: bool)` (`engine`, `Engine`) | Computes the routes and relays again and publishes them (and logs the change when `log`). |
| `fn counts(e: &Engine) -> (usize, usize)` (`engine`) | Gives (route count, live-key count) for the status route. |
| `const PROTOCOL: i64 = 2` (`host`) | The version of the message set, sent in 'hello' (PROTOCOL in the simulator's src/matrix/types.ts). |
| `const IDLE: Duration = Duration::from_secs(150)` (`host`) | The engine drops a connection that gets no poll and no send for this time. |
| `const QUEUE_CAP: usize = 500` (`host`) | The maximum length of the queue of a connection. |
| `const NOT_PORTED: [&str; 6] = ["history", "heard", "near", "panellink" …` (`host`) | The requests of the browser engine that this engine does not do (proximity, history, the serial FacilityLink, MCOM file import, panel links). |
| `struct Role` (`host`) | The role of a client: an operator (admin) or one panel (gid). |
| `const ADMIN: Role = Role` (`host`) | The operator role. |
| `fn view_scope(engine: &Engine, gid: i64) -> HashSet<i64>` (`host`) | Gives the ports that a panel can see: its own port, or its whole production for a producer panel. |
| `fn station_view(msg: &Value, gid: i64, scope: &HashSet<i64>) -> Option<Value>` (`host`) | Gives the part of a message that a panel-link client can see, or None for nothing. |
| `struct Host` (`host`) | The engine with its connections and its state file. |
| `struct SaveJob` (`host`) | A save to write: the text of microcom.json, its path and its order number. |
| `fn write(self)` (`host`, `SaveJob`) | Writes microcom.json: a new file, then a rename into place. |
| `const BASE: &str = "venues-1"` (`host`) | The name of the base of the patch in microcom.json: this version of the venues' programming. |
| `fn new(store: Option<PathBuf>) -> Host` (`host`, `Host`) | Makes the engine: the venues' programming (built again at each start) with the changes from `store` (microcom.json: {"base": BASE, "layout": "venue", "patch" … |
| `fn with_profile(store: Option<PathBuf>, profile: Profile) -> Host` (`host`, `Host`) | Makes the engine with a given profile. |
| `fn saved(&mut self) -> Value` (`host`, `Host`) | Gives the changes from the venues' programming (microcom.json, the .WBS): {"base", "layout", "patch"}, keyed by venue (stable.rs). |
| `fn saved_full(&self) -> Value` (`host`, `Host`) | Gives the same as `saved`, from the whole state at once. |
| `fn save_job(&mut self) -> Option<SaveJob>` (`host`, `Host`) | Gives the save of the changes to microcom.json, to write with `SaveJob::write` (None: no state file). |
| `fn save(&mut self)` (`host`, `Host`) | Saves the changes to microcom.json at once. |
| `fn handle(&mut self, role: Role, msg: &Value) -> Result<Option<Value>, String>` (`host`, `Host`) | Handles one request (server.py handle()) and gives the direct reply, if there is one. |
| `fn request(&mut self, msg: &Value) -> Option<Value>` (`host`, `Host`) | Calls handle() and gives an error as the {t:'error', message} reply that the client sees. |
| `fn distribute(&mut self)` (`host`, `Host`) | Puts each message that the engine published into the queue of each connection. |
| `fn tick_job(&mut self) -> Option<SaveJob>` (`host`, `Host`) | Runs one tick (150 ms): configuration broadcasts, the delayed save, and the drop of idle connections. |
| `fn tick(&mut self)` (`host`, `Host`) | Runs one tick and writes the save that is due at once. |
| `fn open(&mut self) -> (u64, Vec<Value>)` (`host`, `Host`) | Opens an operator connection and gives its id, and hello + snapshot. |
| `fn send(&mut self, id: u64, data: &Value) -> Option<Vec<Value>>` (`host`, `Host`) | Handles a client message on connection `id` and gives the direct reply first, then its queue (None: no such id). |
| `fn poll(&mut self, id: u64) -> Option<Vec<Value>>` (`host`, `Host`) | Gives the queue of connection `id` (None: no such id). |
| `fn close(&mut self, id: u64) -> bool` (`host`, `Host`) | Closes connection `id`. |
| `fn device(&self) -> wbs_plugin::Device` (`host`, `Host`) | Gives the matrix as a device (GET /api/plugins): its ports, productions, routes and clients. |
| `fn status(&self) -> Value` (`host`, `Host`) | Gives the status of the engine. |
| `fn dsp(&self) -> Value` (`host`, `Host`) | Gives the DSP chunks: the active venues (0-based), the chunks prepared, the budget, the mix's destinations, and the flows that carry it (`audio`: outputs and sources). |
| `fn audio_want(&self) -> crate::audio::Want` (`host`, `Host`) | Gives what the intercom mix must carry now: each destination of the mix table with its flow label and sources, and the ports fed by the sweep (SUB MIC, AUX of … |
| `fn idle_device() -> wbs_plugin::Device` (`host`) | Gives the MicroCOM III matrix engine as a device that does not run yet. |
| `fn num(x: f64) -> Value` (`js`) | Gives a number as JSON.stringify writes it: a whole number has no ".0". |
| `fn norm(v: Value) -> Value` (`js`) | Gives a client's value with each whole float as an integer (3.0 reads back as 3, as in JavaScript). |
| `fn truthy(v: &Value) -> bool` (`js`) | Gives JavaScript truthiness (`!!x`). |
| `fn js_string(v: &Value) -> String` (`js`) | Gives JavaScript String(x) for a JSON value. |
| `fn py_str(v: &Value) -> String` (`js`) | Gives Python str(v) for the JSON value types that a client can send. |
| `fn py_int(x: &Value) -> Result<i64, String>` (`js`) | Gives Python int(x) for JSON keys and values (strings of digits, or numbers). |
| `fn py_int_key(k: &str) -> Result<i64, String>` (`js`) | Gives Python int() of an object key. |
| `fn host_num(x: &Value) -> Result<i64, String>` (`js`) | Gives the host's num(): a number, or a string of digits, truncated to an integer. |
| `const KEY: &str = "microcom.venues"` (`kept`) | The STATEBASE key of the active venues. |
| `const WAIT: Duration = Duration::from_secs(60)` (`kept`) | The longest wait for the STATEBASE at the start. |
| `fn venues_of(statebase: &Value, n: usize) -> Vec<usize>` (`kept`) | Gives the saved venues from a GET /api/statebase answer ({rev, values}): the numbers below `n`, in order, once. |
| `fn body(venues: &[usize]) -> Value` (`kept`) | Gives the body of the save. |
| `fn save(venues: &[usize]) -> bool` (`kept`) | Saves the active venues in the STATEBASE. |
| `fn restore_later()` (`kept`) | Starts the restore thread: it asks the STATEBASE for the saved venues and visits each one. |
| `struct Dest` (`mix`) | One destination of the mix and its sources with their gains. |
| `struct MixTable` (`mix`) | The mix table of the active venues. |
| `fn build(profile: &Profile, routes: &Routes, chunks: &Chunks) -> MixTable` (`mix`, `MixTable`) | Makes the table from the routes: each route whose destination is in an active venue, in port order. |
| `fn dest(&self, gid: i64) -> Option<&Dest>` (`mix`, `MixTable`) | Gives the entry of destination `gid`, if the mix feeds it. |
| `fn mix<'a>(&self, input: impl Fn(i64) -> Option<&'a [f32]>, out: &mut [f32])` (`mix`, `Dest`) | Mixes one block into `out`: the sum of each source × its gain. |
| `fn feeds(profile: &Profile, chunks: &Chunks) -> Vec<(i64, &'static str)>` (`mix`) | Gives the test feeds of the active venues: (port, Bit Spitter pattern) for SUB MIC and AUX of each. |
| `struct OMap<K, V>` (`omap`) | The ordered map. |
| `fn new() -> Self` (`omap`, `OMap`) | Makes an empty map. |
| `fn len(&self) -> usize` (`omap`, `OMap`) | Gives the number of keys. |
| `fn is_empty(&self) -> bool` (`omap`, `OMap`) | Gives true when the map has no keys. |
| `fn contains_key(&self, k: &K) -> bool` (`omap`, `OMap`) | Gives true when the map has the key. |
| `fn get(&self, k: &K) -> Option<&V>` (`omap`, `OMap`) | Gives the value of a key. |
| `fn get_mut(&mut self, k: &K) -> Option<&mut V>` (`omap`, `OMap`) | Gives the value of a key to change it. |
| `fn set(&mut self, k: K, v: V)` (`omap`, `OMap`) | Sets the value of a key. |
| `fn remove(&mut self, k: &K) -> Option<V>` (`omap`, `OMap`) | Removes a key and gives its value. |
| `fn clear(&mut self)` (`omap`, `OMap`) | Removes all the keys. |
| `fn iter(&self) -> impl Iterator<Item = (&K, &V)>` (`omap`, `OMap`) | Gives the entries in order. |
| `fn values(&self) -> impl Iterator<Item = &V>` (`omap`, `OMap`) | Gives the values in order. |
| `fn values_mut(&mut self) -> impl Iterator<Item = &mut V>` (`omap`, `OMap`) | Gives the values in order, to change them. |
| `fn keys(&self) -> impl Iterator<Item = &K>` (`omap`, `OMap`) | Gives the keys in order. |
| `type Meta = BTreeMap<i64, Map<String, Value>>` (`people`) | The people or places: port (or production) -> JSON object. |
| `fn build_meta(profile: &Profile, facs: &[FacilityConfig]) -> (Meta, Meta)` (`people`) | Gives the people of each port and the places of each production. |
| `fn plug()` (`plugin`) | Plugs the MicroCOM matrix engine into the host. |
| `struct Section` (`profile`) | One section of a production: its port kind, its number of ports and its label. |
| `struct Port` (`profile`) | One port of the matrix: global id, production, local bus number, kind and label. |
| `struct Profile` (`profile`) | The shape of the matrix and the list of all its ports. |
| `const VENUE_PRODUCTIONS: i64 = 150` (`profile`) | The number of productions in the venues' matrix. |
| `fn pad2(n: i64) -> String` (`profile`) | Gives a number with 2 digits (`07`). |
| `fn pad3(n: i64) -> String` (`profile`) | Gives a number with 3 digits (`007`). |
| `fn new() -> Self` (`profile`, `Profile`) | Gives the default profile: the venues' matrix, 150 productions of 64 ports. |
| `fn classic() -> Self` (`profile`, `Profile`) | Gives the profile of MicroCOM II: 2048 ports in 32 productions. |
| `fn fname(&self, f: i64) -> String` (`profile`, `Profile`) | Gives the name of production `f` (0-based), for example `PROD01`. |
| `fn port(&self, gid: i64) -> Result<&Port, String>` (`profile`, `Profile`) | Gives the port with global id `gid`, or an error when it is out of range. |
| `fn gid(&self, facility: i64, local: i64) -> Option<i64>` (`profile`, `Profile`) | Gives the global port of a MicroCOM bus number in a production, or None outside the slice. |
| `fn describe(&self) -> Value` (`profile`, `Profile`) | Gives the profile as JSON for the hello message. |
| `const TALK_KINDS: [&str; 10] = ["talk", "grp", "call", "cam", "iso", "conf" …` (`routing`) | The key kinds that talk. |
| `const LISTEN_KINDS: [&str; 2] = ["listen", "listen-lm"]` (`routing`) | The key kinds that listen. |
| `fn is_talk(kind: &str) -> bool` (`routing`) | Gives true for a talk kind. |
| `struct Route` (`routing`) | One crosspoint: source port, destination port, kind, a name of its cause, and gain. |
| `fn json(&self) -> Value` (`routing`, `Route`) | Gives the route as [src, dst, kind, gain, via]. |
| `struct ExtKey` (`routing`) | A matrix-level extended key (cross-production). |
| `fn json(&self) -> Value` (`routing`, `ExtKey`) | Gives the key as JSON, without the empty fields. |
| `type Active = OMap<(i64, i64), &'static str>` (`routing`) | The live keys: (gid, slot) -> "latch" \| "press". |
| `type Routes = OMap<(i64, i64), Route>` (`routing`) | The routes, keyed (src, dst). |
| `type Relays = OMap<(i64, i64), bool>` (`routing`) | The relays: (facility, relay 1-12) -> closed. |
| `fn compute(profile: &Profile, facilities: &[FacilityConfig], active: &Active, xt: &HashSet<(i64, i64)>, ext_keys: &BTreeMap<i64, Vec<ExtKey>>, talent_muted: &HashSet<i64>) -> (Routes, Relays)` (`routing`) | Gives the routes and relays for the configuration and the live state. |
| `const LAYOUT: &str = "venue"` (`stable`) | The `layout` of microcom.json when the patch is keyed by venue. |
| `fn production_keys(n: usize, venues: &[String]) -> Vec<String>` (`stable`) | Gives the key of each of `n` productions: the venue key, then "spare.&lt;n>". |
| `fn venue_keys() -> Vec<String>` (`stable`) | Gives the venue keys ("&lt;bucket>.&lt;key>") of data/venues.json, in production order. |
| `fn keyed(state: &Value, venues: &[String], slice: i64) -> Value` (`stable`) | Gives the state keyed by venue. |
| `fn keyed_production(part: &Value, f: usize, keys: &[String], slice: i64) -> Value` (`stable`) | Gives the saved state of one production (`Engine::production_state`) keyed by venue, as `keyed` gives it for the whole state. |
| `fn split(state: &Value, keys: &[String]) -> Vec<Value>` (`stable`) | Splits a state keyed by venue into one part for each production of `keys`: each part has every field of the state, with only the entries of its production. |
| `fn listed(state: &Value, venues: &[String], slice: i64, n: usize) -> Value` (`stable`) | Gives the state with `n` productions for the venue list `venues` again. |
| `struct Venue` (`venues`) | One venue: its key, name, bucket, ports and keys. |
| `const SUB_MIC: i64 = 33` (`venues`) | SUB MIC: the first default input of each venue, on the first remote port. |
| `const AUX: i64 = 34` (`venues`) | AUX: the second default input of each venue, on the second remote port. |
| `const INPUT_SOURCE: &str = "SWEEP DN"` (`venues`) | The source of SUB MIC and AUX: the descending sweep of the Bit Spitter (SWEEP DN). |
| `const SWEEP_PATTERN: &str = "sweepdown"` (`venues`) | The Bit Spitter pattern of SWEEP DN (apps/mxl/src/spitters.rs `PATTERNS`). |
| `const MASTER_CONTROL: &str = "mastercontrol"` (`venues`) | The key of the venue with MASTER CONTROL on panel 1. |
| `fn all() -> &'static [Venue]` (`venues`) | Gives all the venues, in order. |
| `fn master_control() -> Option<usize>` (`venues`) | Gives the production (0-based) of MASTER CONTROL, if a venue has it. |
| `fn key_label(&self, gid: i64, slot: i64) -> String` (`views`, `Engine`) | Gives the label of key `slot` of panel `gid`. |
| `fn describe_key(&self, f: usize, code: i64, attr: i64) -> Map<String, Value>` (`views`, `Engine`) | Gives what a key code points at: empty, a phantom, or a bus with its mode (T/L/M). |
| `fn station(&self, gid: i64) -> Result<Value, String>` (`views`, `Engine`) | Gives the view of one station: its keys, model, talent state and groups. |
| `fn ports_json(&self) -> Value` (`views`, `Engine`) | Gives all the ports as [gid, kind, label, mnemonic, overlay, term, has keys]. |
| `fn facilities_json(&self) -> Value` (`views`, `Engine`) | Gives the summary of each production. |
| `fn cfg_delta(&self, f: usize) -> Value` (`views`, `Engine`) | Gives the configuration broadcast of production `f` alone: its ports, its summary, and the extended keys and panel models of its ports (whole: a port not … |
| `fn routes_json(&self) -> Value` (`views`, `Engine`) | Gives the routes. |
| `fn relay_json(&self) -> Value` (`views`, `Engine`) | Gives the relays as [f, relay, closed], sorted. |
| `fn active_json(&self) -> Value` (`views`, `Engine`) | Gives the live keys as [gid, slot, mode]. |
| `fn xt_json(&self) -> Value` (`views`, `Engine`) | Gives the external triggers that are on, as [f, n], sorted. |
| `fn talent_json(&self) -> Value` (`views`, `Engine`) | Gives the talent state by port. |
| `fn ext_keys_json(&self) -> Value` (`views`, `Engine`) | Gives the extended keys by port. |
| `fn panel_models_json(&self) -> Value` (`views`, `Engine`) | Gives the panel models by port. |
| `fn meta_json(&self) -> Value` (`views`, `Engine`) | Gives the people by port. |
| `fn meta_of(&self, f: i64) -> Value` (`views`, `Engine`) | Gives the people of the ports of production `f`, keyed by port. |
| `fn fac_meta_json(&self) -> Value` (`views`, `Engine`) | Gives the places by production. |
| `fn snapshot(&self) -> Value` (`views`, `Engine`) | Gives the whole state as one snapshot, with the last 300 events. |
| `fn snapshot_with(&self, people: bool) -> Value` (`views`, `Engine`) | Gives the snapshot; with `people` false, `meta` is empty and `metaOnDemand` is true: the client asks for the people of a production with `getmeta`. |
| `const TICK: Duration = Duration::from_millis(150)` | The tick of the engine. |
| `fn store_path() -> PathBuf` | Gives the path of the state file, `microcom.json` beside the log. |
| `fn devices() -> Vec<wbs_plugin::Device>` | Gives the engine as a device for GET /api/plugins. |
| `fn host() -> MutexGuard<'static, Host>` | Gives the one engine of this Tap. |
| `fn start()` | Starts the engine, the restore of the kept venues, and the ticker thread. |

</details>

### Face

<details>
<summary>50 exports</summary>

| Export | File | What it is |
|---|---|---|
| `rowsOf(text, columns)` | [web/anc-log.ts](web/anc-log.ts) | Cuts a text into rows of COLUMNS characters, between words (a longer word is cut). |
| `const ancLogHtml` | [web/anc-log.ts](web/anc-log.ts) | Gives the window of the log on a face. |
| `const ancLog` | [web/anc-log.ts](web/anc-log.ts) | The one client of the transcript. |
| `const ancScreen` | [web/anc-screen.ts](web/anc-screen.ts) | Gives the window on a face for receiver `id` (stn1 … 8, pnl1 … 8), `columns` characters wide. |
| `const ancPanels` | [web/anc-screen.ts](web/anc-screen.ts) | The one client of the receivers. |
| `openAnc(screen, name)` | [web/anc-screen.ts](web/anc-screen.ts) | Opens the overlay over the module of `screen`: the group (its stream and who is in it), the history, and the reply. |
| `const LINES` | [web/coms.ts](web/coms.ts) | The numbers of the panels of each kind: eight. |
| `const KINDS` | [web/coms.ts](web/coms.ts) | The three kinds of panel: LINE n (the M494), `PNL n` (the M7880), `STN n` (the M7886). |
| `const SOURCES` | [web/coms.ts](web/coms.ts) | The sources of the matrix (the rows), in the Tap's order. |
| `const IFBS` | [web/coms.ts](web/coms.ts) | The numbers of the IFBs, each with a RETURN ("Each `IFB` needs a return"). |
| `const DESTINATIONS` | [web/coms.ts](web/coms.ts) | The destinations of the matrix (the columns): the talk buses, each panel, PARTY, the eight IFBs, the faders' `AUX` 1-4 and ZONE 1-16. |
| `const RECEIVER_SLOTS` | [web/coms.ts](web/coms.ts) | Each receiver slot, in the Tap's order. |
| `const coms` | [web/coms.ts](web/coms.ts) | The one client of the COMS engine. |
| `screen(left, top, right, bottom, cells, title, width, ink, rows)` | [web/panels/panel-parts.ts](web/panels/panel-parts.ts) | Gives a dot-matrix window: `cells` names side by side (one per column), or one line of text. |
| `class ComsView` | [web/index.ts](web/index.ts) | The view of the COMS bucket (or of the IFBs): it draws the modules, follows the Tap, and sends the user's changes. |
| `const keyTarget` | [web/keys.ts](web/keys.ts) | Gives what cell `cell` of `panel` (LINE3, PNL3) is assigned to, or undefined for its default. |
| `const setKeyTarget` | [web/keys.ts](web/keys.ts) | Assigns cell `cell` of `panel` to `target`; '' gives it back its default. |
| `const keyTargets` | [web/keys.ts](web/keys.ts) | Gives every target assigned on `panel`. |
| `const PAGES` | [web/keys.ts](web/keys.ts) | The number of pages, and of cells on a page. |
| `const keyPage` | [web/keys.ts](web/keys.ts) | Gives the page that `panel` (LINE3) shows; 0 when none was kept or the kept one is not a page. |
| `const setKeyPage` | [web/keys.ts](web/keys.ts) | Keeps the page that `panel` shows. |
| `const pageStep` | [web/keys.ts](web/keys.ts) | Gives the page one step in `direction` from `page`, round the ring (BACK on the first gives the last). |
| `const hiddenLive` | [web/keys.ts](web/keys.ts) | Gives which of BACK and NEXT glow: the page that each goes to has a key that is live (`live[cell]`: a key of that cell is in). |
| `class TapSocket` | [web/mc3-socket.ts](web/mc3-socket.ts) | The engine's WebSocket over the Tap's HTTP. |
| `tapHasEngine()` | [web/mc3-socket.ts](web/mc3-socket.ts) | Tells if the Tap has the MICROCOM engine (wait at most 1.5 s). |
| `mountMc3(glass)` | [web/mc3.ts](web/mc3.ts) | Puts the screen into a module's glass (`[data-mc3]`). |
| `productionOf(rack, key)` | [web/mc3.ts](web/mc3.ts) | Gives the production of a place (production n is venue n, data/venues.json), or -1. |
| `showVenue(rack, key)` | [web/mc3.ts](web/mc3.ts) | Shows the production of the picked place on the screen. |
| `masterControlVenue()` | [web/mc3.ts](web/mc3.ts) | Gives the venue that MASTER CONTROL controls: the engine's facMeta `controls` when the software has the engine's snapshot. |
| `venuePickerHtml()` | [web/mc3.ts](web/mc3.ts) | Gives the VENUE picker of the module: each venue, by its bucket (a &lt;select>; the bucket draws it as a dot-matrix screen). |
| `setMasterControlVenue(venue)` | [web/mc3.ts](web/mc3.ts) | Sets the venue that MASTER CONTROL controls: the extended keys of its panel go to the panels and the talent of that production, through the engine that the screen uses. |
| `const escapeHtml` | [web/names.ts](web/names.ts) | Escapes a value for HTML (HyperText Markup Language). |
| `const BUSES` | [web/names.ts](web/names.ts) | The buses: the four talk buses and the party bus. |
| `const names` | [web/names.ts](web/names.ts) | The names that the user gave, by endpoint. |
| `const setName` | [web/names.ts](web/names.ts) | Sets or clears (empty) the name of an endpoint and keeps it in this browser. |
| `const nice` | [web/names.ts](web/names.ts) | Gives the name to show for an endpoint: the user's name, else the zone's name, else "LINE 3". |
| `const zonesNow` | [web/names.ts](web/names.ts) | Gives the zone names of the place, as loudspeakers.ts keeps them. |
| `const kindOf` | [web/names.ts](web/names.ts) | Gives the kind and number of a panel endpoint (LINE n, `PNL n`, `STN n`), else null. |
| `const whatIs` | [web/names.ts](web/names.ts) | Gives what a destination is, for its title: the module of a panel, the faders' `AUX` bus, the IFB or the zone. |
| `const ROUTER_NAME` | [web/names.ts](web/names.ts) | The names of the router's transmitters on the matrix (the router's names, WebRouter SHORT_OUT). |
| `const routerNo` | [web/names.ts](web/names.ts) | Gives the number to show for a router source: its key MXL67-n is the X67-n. |
| `const SOURCE_GROUPS` | [web/names.ts](web/names.ts) | The rows of the MATRIX in sections: the M451's two, then each kind of panel, then the router. |
| `const DESTINATION_GROUPS` | [web/names.ts](web/names.ts) | The columns of the MATRIX, in groups under a header row. |
| `const GROUP_START` | [web/names.ts](web/names.ts) | The first column of each group. |
| `const decibelsText` | [web/names.ts](web/names.ts) | Gives a level as text: −∞ at −60 decibels and below, else a sign and the value. |
| `const testOn` | [web/test-points.ts](web/test-points.ts) | The point of each of the four VUs (kind:name, for example `dst:TB1`). |
| `const setTest` | [web/test-points.ts](web/test-points.ts) | Sets the point of VU i and keeps it in this browser. |
| `const testDbfs` | [web/test-points.ts](web/test-points.ts) | Gives the level of a test point, in dBFS. |
| `const testName` | [web/test-points.ts](web/test-points.ts) | Gives the short name of a test point for the VU's screen. |
| `const testChoices` | [web/test-points.ts](web/test-points.ts) | Gives each test point as a choice, in groups. |

</details>

`data-*` handles (the code looks for them): `data-anc-back`, `data-anc-to`, `data-coms`, `data-coms-anc`, `data-coms-anc-cols`, `data-coms-anclog`, `data-coms-assign`, `data-coms-chain`, `data-coms-jump`, `data-coms-lamps`, `data-coms-max`, `data-coms-name`, `data-coms-order`, `data-coms-page`, `data-coms-pick`, `data-coms-popout`, `data-coms-rx`, `data-coms-super`, `data-coms-test`, `data-coms-timer`, `data-count`, `data-db`, `data-dst`, `data-dst-bar`, `data-ir-key`, `data-ir-lamp`, `data-ir-mod`, `data-ir-vu`, `data-mc3`, `data-mc3-venue`, `data-mtape`, `data-shown`, `data-src`, `data-src-bar`, `data-wired`, `data-xp`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-dm-rows`, `data-dst-head`, `data-rack-break`, `data-rack-grow`, `data-rack-units`, `data-src-head`, `data-title`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
The crate `wbs-coms` is a member of the workspace of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap), where this repo is `modules/COMS.WBSps.ca`. It builds there, not alone. Another crate of the workspace uses it with:

```toml
[dependencies]
wbs-coms = { path = "../../COMS.WBSps.ca/rust" }
```

The example [rust/src/lib.rs](rust/src/lib.rs):

```rust
use wbs_coms::{body, flow_id};

let request_body = serde_json::json!({"xp": {"src": "TALK", "dst": "TB1", "on": true, "db": -6}});
let change = body::parse(request_body.as_object().unwrap()).unwrap();
let crosspoint = change.crosspoint.unwrap();
assert_eq!((crosspoint.source.as_str(), crosspoint.on, crosspoint.decibels), ("TALK", Some(true), Some(-6.0)));
assert_eq!(flow_id(&crosspoint.destination), "wbs-coms-tb1");

let bad = serde_json::json!({"xp": {"src": "TALK", "dst": "NOWHERE"}});
assert!(body::parse(bad.as_object().unwrap()).is_err());
```

Build and test:

```sh
git clone --recurse-submodules https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap && cd Ward-Beck-Audio-Tap
cargo test -p wbs-coms

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

The crate `wbs-coms` reads and checks a change with no engine and no Tap:

```rust
use wbs_coms::{body, flow_id};

let d = serde_json::json!({"xp": {"src": "TALK", "dst": "TB1", "on": true, "db": -6}});
let change = body::parse(d.as_object().unwrap()).unwrap();
let xp = change.xp.unwrap();
assert_eq!((xp.src.as_str(), xp.on, xp.db), ("TALK", Some(true), Some(-6.0)));
assert_eq!(flow_id(&xp.dst), "wbs-coms-tb1");
```

The same example is the documentation test at the top of `rust/src/lib.rs`. The crate uses the workspace of the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap), so build it there:

```sh
cargo test -p wbs-coms
```

## Reuse it

<!-- made:reuse -->
- **As a Tap plugin**: `wbs-coms` plugs into the Audio Tap. Put it in the dependencies of `host/`; the host finds its `plug()`. Leave it out, and the Tap runs without it.
- **As a crate**: the DSP is [`wbs-anc`](https://github.com/WardBeckSystems/M5040-ANC.WBSps.ca/tree/main/rust/src) and [`wbs-microcom`](https://github.com/WardBeckSystems/Microcom-Simulator/tree/main/rust/src), in repos of their own.
- **Its engine** is the plugin `anc` of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap): use it through the routes above.
- **Its engine** is the plugin `microcom` of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap): use it through the routes above.
- **As a face**: the XTM mounts this repo as `COMS.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/app.ts`):

  ```ts
  mountLazy(comsStageElement, () => import('../COMS.WBSps.ca/web'), (loaded, element) => new loaded.ComsView(element).build());
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- **From any program**: send `POST /api/coms` to the Tap. Each key, knob and crosspoint has a field (see API).
- **As a sound source**: each bus, line, panel, turret and IFB is an MXL flow with a fixed name (`wbs-coms-…`). Any
  receiver on the machine can take it.
- **In a Tap of your own**: add the crate to `[dependencies]` of `host/Cargo.toml`. The build finds its `plug()`, which
  registers the route, the devices and the parameters.
- **As a face**: `ComsView` in `web/index.ts` draws the bucket into one element: `new ComsView(element).build()`,
  or `new ComsView(element, { part: 'ifb' }).build()` for the IFBs. It needs the XTM around it (`src/modules`, `src/views/xtm/lib`).

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs COMS.WBSps.ca
```
<!-- /made:test -->

## Files

The face and the engine are in one repository. `web/` is the XTM face, mounted in
[XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca) as `COMS.WBSps.ca/`. `rust/` is the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) plugin (crate `wbs-coms`, `/api/coms`),
mounted in the Tap as `modules/COMS.WBSps.ca/` and built in its workspace (it plugs into the Tap's `plugin/`
contract).

| File | Job |
|---|---|
| `rust/src/lib.rs` | The names of the matrix, the bucket's state, `GET`/`POST /api/coms` and the devices list |
| `rust/src/body.rs`, `rust/src/types.rs` | The typed `POST` body and `GET` reply; their JSON (JavaScript Object Notation) Schemas are in `rust/schema/` |
| `rust/src/talk.rs` | `GET /api/coms/talk`: who talks now |
| `rust/src/turret.rs` | The output of a turret: speaker and headset levels, speaker DIM |
| `rust/src/failover.rs` | The A/B select of each endpoint: the raw receive or its WebRTC (Web Real-Time Communication) backup |
| `rust/src/engine.rs` | The 48 kHz engine: the M451, the matrix, the turrets, the IFBs and the output flows |
| `rust/src/endpoint.rs` | The 24 endpoints (LINE 1-8, PANEL 1-8, TURRET 1-8): each one's receiver, A/B failover and turret mic chain, written to `wbs-coms-<slot>rx`. In a split Tap (`WBS_PROCESSES=racks`) each is its own process (`ward-beck-turret-3`, `ward-beck-panel-1`, `ward-beck-line-8`); in one process each is a thread `coms-<slot>`. Why: user, 2026-12-13: "Each turret and each panel ... should be a process". The matrix stays in one process: each mix needs all sources. |
| `rust/src/inputs.rs` | The receivers: an MXL flow or a sound card input (parec) |
| `rust/src/ndi_line.rs` | The NDI LINE preset: a line out on NDI TX n and back on NDI RX n, over `/api/ndi` |
| `rust/src/chain.rs` | The turrets' processing chains: their modules, their wiring over `/api/racks`, their output |
| `rust/src/store.rs` | The settings in `coms.json`, and the load of an old layout |
| `rust/src/plugin.rs` | The plugin for the Tap host: the route, the signal path and the parameters |
| `rust/build.rs` | Writes the plugin's endpoint catalogue |
| `web/index.ts` | The view: what it listens to |
| `web/panels/` | The face: one file for each panel of the bucket |
| `web/view/` | The view in layers: the draw of the rack, the lamps, the lists, the keys and knobs, the API (Application Programming Interface) card |
| `web/coms.ts` | The face's state: the poll of `GET /api/coms` and the `POST`s |
| `web/names.ts` | The names on the faces: the user's names, the zone names, the matrix groups |
| `web/api-types.ts` | GENERATED types of the reply and the body; do not edit |
| `web/keys.ts` | The key assignments and the pages of keys |
| `web/anc-log.ts`, `web/anc-screen.ts` | The messages of the intercom and their window on a face |
| `web/test-points.ts` | The points that the TEST VUs read |
| `web/mc3.ts` | MICROCOM III: the screen and the venues |
| `web/mc3-socket.ts` | The WebSocket of the MICROCOM engine over the Tap's HTTP |
| `web/coms.css` | The face's styles: the MATRIX, the strips and the screen |
| `test/module-test.json` | The checks for `tools/module-test.mjs` (see [TEST.md](TEST.md)) |

The panel parts come from the XTM's `src/modules/insert-rack.ts`; the screens and the keyboard from its
`src/views/xtm/lib/` dot matrix; the chain faces (M462B, M466, M466M, M467) through the shell's
`src/modules/insert-faces.ts`.

## Install

The Audio Tap contains the plugin of this module. The XTM contains the face. You do not install the module alone.

```sh
git clone --recursive https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap.git
bash Ward-Beck-Audio-Tap/linux/install.sh
```

The installer asks for a profile and shows each change before it starts.

## MIDI (Musical Instrument Digital Interface) 2.0

The draft profile is in [midi/README.md](midi/README.md) and [midi/profile.json](midi/profile.json).
`midi2_profiles.py` writes these files. Do not edit them.

## Test this repository alone

A clone of this repository is enough: the shared crates come from git. On Linux, first install `libasound2-dev libudev-dev pkg-config`.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```

## Licence

Licensed under the Apache License 2.0 (see LICENSE and NOTICE). © 2016 Tony Kuzub, contributor and maintainer.

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
