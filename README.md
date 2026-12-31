# CM-14 Real-time Analyser

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### CM-14 Real-time Analyser

```mermaid
flowchart LR
    CM_14__input(["INPUT"])
    CM_14__chain_on{{"CHAIN ON"}}
    CM_14__pre_gain[/"PRE GAIN"\]
    CM_14__drive_in["DRIVE IN"]
    CM_14__through["THRU"]
    CM_14__run{{"RUN"}}
    CM_14__bands["BAND FILTERS"]
    CM_14__power>"BAND POWER"]
    CM_14__average["AVERAGING"]
    CM_14__reset[["RESET"]]
    CM_14__weighting["WEIGHTING"]
    CM_14__peak>"PEAK HOLD"]
    CM_14__meter>"BAND BARS"]
    CM_14__drive_out["DRIVE OUT"]
    CM_14__trim_out[/"OUTPUT TRIM"\]
    CM_14__output(["OUTPUT"])
    CM_14__input --> CM_14__chain_on
    CM_14__chain_on --> CM_14__pre_gain
    CM_14__pre_gain --> CM_14__drive_in
    CM_14__run --> CM_14__bands
    CM_14__bands --> CM_14__power
    CM_14__power --> CM_14__average
    CM_14__average --> CM_14__weighting
    CM_14__weighting --> CM_14__meter
    CM_14__weighting --> CM_14__peak
    CM_14__peak --> CM_14__meter
    CM_14__reset -.-> CM_14__average
    CM_14__reset -.-> CM_14__peak
    CM_14__drive_out --> CM_14__trim_out
    CM_14__trim_out --> CM_14__output
    CM_14__chain_on --> CM_14__output
    CM_14__drive_in --> CM_14__through
    CM_14__through --> CM_14__drive_out
    CM_14__through --> CM_14__run
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **CM-14 Real-time Analyser** | LEVEL IN 31 OR 10 BANDS | [#scanalyzers-3](https://xtm.wbsps.ca/#scanalyzers-3) | new module | [wbs-rta](https://github.com/WardBeckSystems/CM-14-RTA.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

A real-time analyser for the Ward-Beck XTM and the Ward-Beck Audio Tap: the level of any flow in **31 third-octave**
(20 Hz … 20 kHz) or **10 octave** bands (31.5 Hz … 16 kHz). On a broadcast job it rings out a PA zone, checks an IFB
earpiece, matches two feeds (one CM-14 on each). The audio passes through unchanged. CM = Code Module, software only.

To use it, pick the source at RECEIVER and read the bars: the red marks are the held peaks, and the screen shows the whole
level. To use the analyser in a program of your own, take the crate `wbs-rta`: it needs no host and no Tap
([the example](rust/examples/use_it.rs)).

From the DSP Modules Audit of 2026-12-13 (2026|59), item 2.13
([XTM.WBSps.ca#136](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/136)); it stands in the XTM's SCANALYZERS
view, bucket 3 (ANALYZERS ▸ SCANALYZERS), beside the CM-15 Transfer Function Analyser.

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### CM-14 Real-time Analyser

#### What it is for

The CM-14 shows the level of a flow in 31 bands. Use it to ring out a loudspeaker system, to check an earpiece feed or to compare two feeds.

#### How it works

The Audio Tap runs the CM-14 as an insert on one flow of 1 to 64 channels. The sound goes through without a change, into a new flow with .Analyzed at the end of its name. The bars show the level of each band on a scale 60 dB high, below the level that TOP sets. The red marks keep the peaks. It works also when no page looks at it.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module analyses. |
| 2 | **Level screen** | Shows the sum of all bands in dBFS, with the letter of the weighting. |
| 3 | **Bars** | Show the level of each band, from 20 Hz at the left to 20 kHz at the right. The red marks are the held peaks. |
| 4 | **OCT** | Lit: ten wide bands of one octave. Out: 31 bands of a third of an octave. It starts out. |
| 5 | **FAST, SLOW and INF** | Select the average. FAST is 125 ms. SLOW is 1 s, and longer for the low bands. INF is the mean since RESET, five minutes at most. It starts at SLOW. |
| 6 | **Z, A and C** | Select the weighting. Z leaves all bands as they are. A and C follow the ear at low and at high levels. It starts at Z. |
| 7 | **PEAK** | Lit: the red marks show the peak of each band, for five minutes at most. It starts lit. |
| 8 | **RESET** | Starts INF and the peaks again. |
| 9 | **TOP** | Sets the level at the top of the scale, from −60 to 0 dBFS. It starts at 0 dBFS. |
| 10 | **RUN lamp** | Lights while the module analyses. |
| 11 | **RUN** | Lit: the module analyses. Out: the bars stay as they are. The sound always goes through. |

#### How to find the frequencies that ring in a room

1. Push the bottom screw, pick the measurement microphone at RECEIVER, then push the screw again.
2. Push RUN until it lights.
3. Push FAST and make sure that PEAK is lit.
4. Push RESET.
5. Turn the loudspeakers up slowly until one tone starts to ring.
6. Read the band with the highest red mark, then turn the loudspeakers down.

**Result:** You know which band to cut in the equalizer of the loudspeakers.

#### How to compare two feeds

1. Set the first of the two CM-14 modules to one feed at RECEIVER.
2. Set the second module to the other feed.
3. Push INF and RESET on both modules.
4. Play the programme for a minute and compare the bars.

**Result:** A band that is higher in one module shows the difference between the feeds.

#### How to read a quiet signal

1. Turn TOP down until the bars fill the screen.
2. Push SLOW for steady bars.

**Result:** The scale shows the 60 dB below the level of TOP.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The bars do not move. | RUN is out, or no flow is selected. | Push RUN until it lights, and pick a flow at RECEIVER. |
| All bars are at the top. | TOP is too low for this level. | Turn TOP up to 0 dBFS. |
| The bars react slowly after a change. | INF still counts the old sound. | Push RESET, or select SLOW or FAST. |
| The face is dark. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the CM-14 Real-time Analyser" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: SCANALYZERS in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number CM-14 for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#scanalyzers-3](https://xtm.wbsps.ca/#scanalyzers-3). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. PUSH FAST, SLOW or INF for the average.
5. PUSH OCT for ten wide bands.
6. TURN TOP until the bars fit.
7. WATCH the bars. The red marks are peaks.
<!-- /made:use -->

## Controls

| Control          | Range              | What it does |
|------------------|--------------------|--------------|
| RECEIVER         | any flow of the Tap| the source; the bottom screw opens it |
| RUN              | on / off           | off: the bars freeze |
| OCT              | on / off           | octave bands in place of third octaves |
| FAST / SLOW / INF| one of three       | 125 ms · 1 s (longer for the narrow low bands: each band averages at least 100 / its bandwidth seconds, so every band is as steady on noise) · the plain mean since RESET, at most the last 5 minutes |
| Z / A / C        | one of three       | the weighting (IEC 61672) at each band's centre |
| PEAK             | on / off           | the held peaks shown (red); each held at most 5 minutes |
| RESET            | push               | INF and the peaks start again |
| TOP              | −60 … 0 dBFS       | the top of the 60 dB scale |

Meters: `bands` and `peaks` (dB, a full-scale sine reads 0 dBFS; null where a band does not fit under Nyquist),
`overall_db` (the bands' power summed), `n`, `inf_s`.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| CM-14 | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| CM-14 | out | `wbs-rack-cm-14`, named `<source>.Analyzed` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/cm-14/avg` is `GetRacksCm14Avg` and `SetRacksCm14Avg`; by OSC, the address `/racks/cm-14/avg`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `CM-14.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "CM-14",
  "module": "CM-14",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "octave": false,
    "avg": 1,
    "weight": 0,
    "peak": true,
    "top_db": 0,
    "reset": false,
    "pre_gain_db": 0,
    "…": "3 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"CM-14","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"CM-14","settings":{"avg":1}}'
curl -s localhost:8467/api/racks -d '{"id":"CM-14","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/cm-14/on` | CM-14 · IN | bool | true, false | – | – | get, set |
| `racks/cm-14/insert` | CM-14 · INSERT | bool | true, false | – | – | get, set |
| `racks/cm-14/octave` | CM-14 · OCT | bool | true, false | – | – | get, set |
| `racks/cm-14/avg` | CM-14 · AVG (0 FAST, 1 SLOW, 2 INF) | number | 0 … 2 | – | 1 | get, set |
| `racks/cm-14/weight` | CM-14 · WEIGHT (0 Z, 1 A, 2 C) | number | 0 … 2 | – | 1 | get, set |
| `racks/cm-14/peak` | CM-14 · PEAK | bool | true, false | – | – | get, set |
| `racks/cm-14/top_db` | CM-14 · TOP | number | −60 … 0 | dBFS | 1 | get, set |
| `racks/cm-14/reset` | CM-14 · RESET | action | – | – | – | fire |
| `racks/cm-14/pre_gain_db` | CM-14 · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/cm-14/pre_drive` | CM-14 · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/cm-14/out_drive` | CM-14 · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/cm-14/out_db` | CM-14 · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-rta`](https://github.com/WardBeckSystems/CM-14-RTA.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const MAXIMUM_CHANNELS: usize = 8` | The most channels analysed. |
| `const TOP_RANGE_DECIBELS: (f32, f32) = (-60.0, 0.0)` | The range of TOP, decibels relative to full scale. |
| `fn centres(octave: bool) -> Vec<f64>` | Gives the centres of the bands: exact base-2, 1 kilohertz × 2^(n/3), n = −17 … 13 (19.7 hertz … 20.2 kilohertz), or octaves 1 kilohertz × 2^n, n = −5 … 4 … |
| `fn a_weight(frequency: f64) -> f64` | The A weighting at `frequency`, decibels (IEC 61672-1). |
| `fn c_weight(frequency: f64) -> f64` | The C weighting at `frequency`, decibels (IEC 61672-1). |
| `fn band_pass(low_edge: f64, high_edge: f64, sample_rate: f64) -> [Coef; 3]` | Gives the three sections of a 6-pole Butterworth band pass from `low_edge` to `high_edge` hertz at `sample_rate`: the analogue low pass prototype's poles moved … |
| `struct CM14` | The CM-14 Real-time Analyser: RUN, `OCT`, `AVG` (FAST / SLOW / `INF`), WEIGHT (Z / A / C), PEAK, TOP, RESET. |
| `fn new() -> CM14` (`CM14`) | Running, third octaves, SLOW, Z, PEAK on, TOP 0 decibels relative to full scale. |
| `fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]])` (`CM14`) | Analyses `channels` (planar); the audio is not changed. |
| `fn levels(&self) -> &[f64]` (`CM14`) | The level of each band now, decibels (weighted, the average picked). |
| `fn settings(&self) -> Value` (`CM14`) | The controls as JSON (JavaScript Object Notation); the keys are the insert's wire names. |
| `fn set(&mut self, controls: &Map<String, Value>) -> Result<(), String>` (`CM14`) | Changes the controls named in `controls`, each checked; nothing changes when one is wrong. |
| `fn meters(&self) -> Value` (`CM14`) | The meters: RUN lamp, the band levels (decibels, 0.1) and peaks, the overall level (the bands' power summed), the band centres (hertz) and which fit under … |

Insert id: `CM-14`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `lamp`, `bands`, `peaks`, `overall_db`, `n`, `inf_s`.

### Face

| Export | File | What it is |
|---|---|---|
| `cm14(id, rackBreak)` | [web/CM-14.ts](web/CM-14.ts) | Makes a CM-14 face with id `id`. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `octave`, `avg`, `weight`, `peak`, `reset`, `top_db`, `insert`.

`data-*` handles (the code looks for them): `data-b`, `data-p`, `data-top`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-ir-cols`, `data-ir-screen`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-rta = { git = "https://github.com/WardBeckSystems/CM-14-RTA.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! Reads a 1 kilohertz tone at −20 decibels relative to full scale with the CM-14, in third octaves. Run: cargo run --example use_it
use serde_json::json;
use wbs_rta::{centres, CM14};

fn main() {
    let mut rta = CM14::new();
    rta.set(json!({"avg": 0}).as_object().unwrap()).unwrap(); // 0 = FAST
    let mut tone: Vec<f32> = (0..48_000).map(|sample_index| 0.1 * (sample_index as f32 * 1000.0 * std::f32::consts::TAU / 48_000.0).sin()).collect();
    rta.process(48_000, &mut [&mut tone[..]]); // one slice for each channel; the audio is not changed
    let (band, decibels) = rta.levels().iter().enumerate().max_by(|first, second| first.1.total_cmp(second.1)).unwrap();
    println!("loudest band: {:.0} Hz, {decibels:.1} dBFS", centres(false)[band]);
    assert!((decibels + 20.0).abs() < 0.3);
}
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-rta` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `CM-14` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a face**: the XTM mounts this repo as `RTA.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/scanalyzers-view.ts`):

  ```ts
  import { cm14 } from '../../RTA.WBSps.ca/web/CM-14';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs RTA.WBSps.ca
```
<!-- /made:test -->

## MIDI 2.0

MIDI (Musical Instrument Digital Interface) 2.0: see [midi/README.md](midi/README.md) and
[midi/profile.json](midi/profile.json). The profile is a draft. It lists the parameters of the full `racks` plugin,
not only those of the CM-14 (the paths that start with `racks/cm-14/`).

## Install and deploy

1. The CM-14 has no program of its own. The Ward-Beck Audio Tap runs its DSP (Digital Signal Processing), and the
   XTM (Ward-Beck XTM console) draws its face.
2. Build the Tap with `cargo build --release`.
3. Install the Tap on Linux with `bash linux/install.sh`, on macOS with `bash macos/install.sh`.
4. Build the XTM face with `npm install` and then `npm run build`.

## How it works

1. Each band is a 6-pole Butterworth band pass (the IEC 61260 class 1 shape) at its exact base-2 centre, edges at
   ×2^(±1/6) (or ±1/2) pre-warped, three sections from Ward-Beck-Plugin-Core's `filter-design`. Up to 8 channels are
   analysed; their powers are averaged.
2. Each band's power is calibrated against the analogue band of the same shape: the bilinear transform narrows the top
   bands, so pink noise would otherwise read low there.
3. Every 10 ms: FAST and SLOW (SLOW settles fast: the plain mean until its time constant is reached); every 100 ms a
   step into INF (at most 3000 steps: 5 minutes).

## Layout

- `rust/`: the DSP, crate `wbs-rta` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `CM-14`; the Audio Tap runs it in its buckets (`/api/racks`, ids `CM-14`, `CM-14.2`) on the flow its RECEIVER
  picks; the audio passes through (`<source>.Analyzed`).
- `web/CM-14.ts`, `web/rta.css`: the face, for the XTM's SCANALYZERS view (`src/views/scanalyzers-view.ts` in the XTM).
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
