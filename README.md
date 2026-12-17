# CM-14 Real-time Analyser

A real-time analyser for the Ward-Beck XTM and the Ward-Beck Audio Tap: the level of any flow in **31 third-octave**
(20 Hz … 20 kHz) or **10 octave** bands (31.5 Hz … 16 kHz). On a broadcast job it rings out a PA zone, checks an IFB
earpiece, matches two feeds (one CM-14 on each). The audio passes through unchanged. CM = Code Module, software only.

To use it, pick the source at RECEIVER and read the bars: the red marks are the held peaks, and the screen shows the whole
level. To use the analyser in a program of your own, take the crate `wbs-rta`: it needs no host and no Tap
([the example](rust/examples/use_it.rs)).

From the DSP Modules Audit of 2026-12-13 (2026|59), item 2.13
([XTM.WBSps.ca#136](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/136)); it stands in the XTM's SCANALYZERS
view, bucket 3 (ANALYZERS ▸ SCANALYZERS), beside the CM-15 Transfer Function Analyser.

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
