# Test: CM-14 Real-time Analyser

## Automated

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

DSP (`rust/`, its own workspace; in the Audio Tap it is `modules/RTA.WBSps.ca`): `cargo test` in `rust/`, or
`cargo test -p wbs-rta` from a workspace that patches it in. Known answers, at 48 kHz in 256-frame blocks:

- **pink_noise_reads_flat_within_1_decibel_after_10_seconds_slow** (the done-when of XTM.WBSps.ca#136): twenty random pink
  noises, each read after 10 s of SLOW, the 31 bands against their mean: within ±1 dB on at least 18 of the 20 (18 do),
  within ±1.25 dB on all. The misses are statistics, not the filters: the 20 … 31.5 Hz bands are 4.6 … 7.3 Hz wide, so
  10 s of noise leaves them a standard deviation of 0.5 … 0.65 dB.
- **periodic_pink_reads_flat_within_one_tenth_decibel**: a periodic pink noise (every 0.1 Hz line at 1/√f) averaged over its
  10 s period reads flat within ±0.001 dB, third octaves and octaves (allowed ±0.1).
- **sine_reads_its_level_in_its_band**: −20 dBFS at 1 kHz reads −20 ± 0.3 dB; the next bands 17 dB down or more.
- **weightings_match_the_standard**: A and C at 100 Hz, 1 kHz, 10 kHz; a 125 Hz tone with A reads its weighted level.
- **fast_and_slow_have_their_time_constants**: a tone switched on reads −2.0 dB after 125 ms (FAST) and 1 s (SLOW).
- **infinite_average_holds_five_minutes_at_most_and_reset_clears**, **run_freezes_settings_are_checked_and_bands_fit_nyquist**.

The insert wrapper and its golden file (`tests/golden/CM-14.json`): `cargo test -p wbs-inserts` in
Ward-Beck-Plugin-Core.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs RTA.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the XTM opened headless on ANALYZERS ▸
SCANALYZERS (the CM-14s in bucket 3), and `/api/racks` when the Tap answers.

## By hand

Start the Audio Tap and open the XTM, ANALYZERS ▸ SCANALYZERS, bucket 3.

1. On a CM-14 pick a flow on the RECEIVER; play pink noise from the Generators into it: the bars sit level (SLOW).
2. FAST: they dance; INF: they settle more each second; RESET starts INF again.
3. A: the low bands drop (100 Hz by 19 dB); C: nearly flat.
4. OCT: ten wide bars.
5. A tone: one bar, its level on the overall screen.
6. RUN off: the bars freeze.

Last test by hand: none recorded.
