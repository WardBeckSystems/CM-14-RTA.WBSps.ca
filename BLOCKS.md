# Block diagrams: RTA.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## CM-14 Real-time Analyser

Read from: [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| INPUT | input | Planar audio of the flow, processed in place | – |
| CHAIN ON | switch | Insert off in the chain: the whole insert is bypassed, pre and post stage included | `racks/cm-14/on` |
| PRE GAIN | gain | Host pre stage (Ward-Beck-Plugin-Core): -20 to +40 dB | `racks/cm-14/pre_gain_db` |
| DRIVE IN | dynamics | Soft clip tanh(k x) / tanh(k), k = drive % / 10; none at 0 % | `racks/cm-14/pre_drive` |
| THRU | processor | The audio is not changed by the analyser | – |
| RUN | switch | Out: the readings freeze; the audio always passes | `racks/cm-14/insert` |
| BAND FILTERS | filter | 6 pole Butterworth band passes: 31 third octaves (20 Hz to 20 kHz) or 10 octaves, up to 8 channels | `racks/cm-14/octave` |
| BAND POWER | detector | Squares averaged over channels in 10 ms blocks, calibrated to the analogue band's pink noise gain | – |
| AVERAGING | processor | FAST 125 ms, SLOW 1 s or longer (100 / bandwidth), INF mean of up to 5 minutes | `racks/cm-14/avg` |
| RESET | control | Clears INF and the peaks | `racks/cm-14/reset` |
| WEIGHTING | processor | Z, A or C (IEC 61672) added at each band centre; 0 dBFS = full scale sine | `racks/cm-14/weight` |
| PEAK HOLD | detector | Highest level of each band, let go after 5 minutes or RESET | `racks/cm-14/peak` |
| BAND BARS | meter | Band levels, peaks, overall level; TOP -60 to 0 dBFS sets the screen's scale | `racks/cm-14/top_db` |
| DRIVE OUT | dynamics | The same soft clip after the module | `racks/cm-14/out_drive` |
| OUTPUT TRIM | gain | Host post stage: -20 to +20 dB | `racks/cm-14/out_db` |
| OUTPUT | output | The flow after the insert | – |
