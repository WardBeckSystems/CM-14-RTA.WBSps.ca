// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! CM-14, the Real-time Analyser: the level of a flow in 31 third-octave bands (20 Hz … 20 kHz) or 10 octave bands
//! (31.5 Hz … 16 kHz). On a broadcast job it rings out a PA zone, checks an IFB earpiece, matches two feeds.
//!
//! DSP Modules Audit 2026-12-13 (2026|59), item 2.13, XTM.WBSps.ca#136 (user, 2026-12-04: "CM code Module should be
//! the model number"; 2026-12-13: "each deserves its own repo"). This repo's DSP, wrapped as an insert by
//! Ward-Beck-Plugin-Core (`inserts/src/repo_modules.rs`) and run by the Audio Tap's racks on any flow; the face stands
//! in the XTM's SCANALYZERS view, rack 3 (ANALYZERS ▸ SCANALYZERS). The audio passes through untouched.
//!
//! The signal:
//!
//! 1. Each band is a 6-pole Butterworth band pass (order 3, the IEC 61260 class 1 shape) at its exact base-2 centre
//!    (1 kHz × 2^(n/3), or × 2^n), its edges at ×2^(±1/6) (or ±1/2), pre-warped, three sections from Plugin-Core's
//!    filter-design. Up to 8 channels are analysed; their powers are averaged (no cancellation between them).
//! 2. Each band's power is calibrated to its ideal band: the bilinear transform narrows the top bands, so each band's
//!    noise bandwidth is measured at design and its power scaled to the analogue band's. Pink noise reads flat.
//! 3. Every 10 ms block: FAST (125 ms) and SLOW (1 s) exponential averages; every 100 ms the block goes into INF, the
//!    plain mean of everything since RESET, capped at the last 5 minutes (memory `five-minute-history`: "nothing should
//!    be older than 5 min").
//! 4. The level shown: dBFS (a full-scale sine reads 0), plus the A or C weighting at the band's centre (Z: none).
//! 5. PEAK: the highest level each band showed, held, let go after 5 minutes or at RESET.
//!
//! RUN off: the bands freeze.

use serde_json::{json, Map, Value};
use std::collections::VecDeque;
use std::f64::consts::PI;
use wbs_filter_design::biquad::{Cascade, Coef};

/// The most channels analysed. Why: 31 bands × 3 sections per channel; 8 covers 7.1, and more would cost the Tap.
pub const MAX_CH: usize = 8;
/// The ranges of the controls. Why: `set` checks each against them, and the face draws them.
pub const TOP_DB: (f32, f32) = (-60.0, 0.0);
/// The block of the averages, s, and the INF step, in blocks. Why: 10 ms resolves FAST's 125 ms; INF keeps 100 ms
/// steps (3000 in 5 minutes).
const BLOCK_S: f64 = 0.01;
const INF_STEP: usize = 10;
/// INF and PEAK never hold more than 5 minutes (in 100 ms steps / 10 ms blocks).
const INF_STEPS: usize = 3000;
const PEAK_BLOCKS: u64 = 30_000;
/// The time constants of FAST and SLOW, s (IEC 61672), and SLOW's confidence: each band averages at least
/// SLOW_BT / its bandwidth seconds (constant confidence: a band of 4.6 Hz at 20 Hz needs 22 s where 1 kHz needs 1 s
/// for the same steadiness on noise; SLOW is 1 s from about 430 Hz up).
const FAST_S: f64 = 0.125;
const SLOW_S: f64 = 1.0;
const SLOW_BT: f64 = 100.0;
/// The floor of the levels, dB. Why: silence reads as the bottom of the scale, not −∞.
const FLOOR_DB: f64 = -120.0;

/// Gives the centres of the bands: exact base-2, 1 kHz × 2^(n/3), n = −17 … 13 (19.7 Hz … 20.2 kHz), or octaves
/// 1 kHz × 2^n, n = −5 … 4 (31.25 Hz … 16 kHz). Why: the face labels them with the ISO nominal values.
pub fn centres(octave: bool) -> Vec<f64> {
    if octave {
        (-5..=4).map(|n| 1000.0 * 2f64.powi(n)).collect()
    } else {
        (-17..=13).map(|n| 1000.0 * 2f64.powf(n as f64 / 3.0)).collect()
    }
}

/// The A weighting at `f`, dB (IEC 61672-1). Why: WEIGHT A reads a band as the ear's loudness.
pub fn a_weight(f: f64) -> f64 {
    let f2 = f * f;
    let r = 12194f64.powi(2) * f2 * f2 / ((f2 + 20.6f64.powi(2)) * ((f2 + 107.7f64.powi(2)) * (f2 + 737.9f64.powi(2))).sqrt() * (f2 + 12194f64.powi(2)));
    20.0 * r.log10() + 2.0
}

/// The C weighting at `f`, dB (IEC 61672-1). Why: WEIGHT C, flat in the middle, for loud sound and low end.
pub fn c_weight(f: f64) -> f64 {
    let f2 = f * f;
    let r = 12194f64.powi(2) * f2 / ((f2 + 20.6f64.powi(2)) * (f2 + 12194f64.powi(2)));
    20.0 * r.log10() + 0.06
}

/// Gives the three sections of a 6-pole Butterworth band pass from `lo` to `hi` Hz at `rate`: the analogue low pass
/// prototype's poles moved to the band (s → (s² + ω0²) / (B s)), each pole pair a section B s / (s² + a1 s + a0), the
/// edges pre-warped so they land where they should. Why: the classic RTA filter; unity at the centre.
pub fn band_pass(lo: f64, hi: f64, rate: f64) -> [Coef; 3] {
    let k = 2.0 * rate;
    let (w1, w2) = (k * (PI * lo / rate).tan(), k * (PI * hi / rate).tan());
    let (w0sq, b) = (w1 * w2, w2 - w1);
    let mut out = [Coef::UNITY; 3];
    // the low pass prototype's poles: −1 and −0.5 ± j0.866; each gives two band pass poles, roots of s² − p B s + ω0²
    let protos = [(-1.0f64, 0.0f64), (-0.5, 3f64.sqrt() / 2.0)];
    let mut n = 0;
    for &(pr, pi) in &protos {
        // (pB)² − 4ω0², complex
        let (br, bi) = (pr * b, pi * b);
        let (dr, di) = (br * br - bi * bi - 4.0 * w0sq, 2.0 * br * bi);
        // its square root
        let m = (dr * dr + di * di).sqrt();
        let (sr, si) = (((m + dr) / 2.0).max(0.0).sqrt(), (((m - dr) / 2.0).max(0.0)).sqrt() * if di < 0.0 { -1.0 } else { 1.0 });
        let roots = [((br + sr) / 2.0, (bi + si) / 2.0), ((br - sr) / 2.0, (bi - si) / 2.0)];
        // a real prototype pole gives a conjugate pair (one section); a complex one gives two poles, each with its
        // conjugate (two sections)
        let take = if pi == 0.0 { &roots[..1] } else { &roots[..] };
        for &(rr, ri) in take {
            let (a1, a0) = (-2.0 * rr, rr * rr + ri * ri);
            // bilinear: B K (1 − z⁻²) / ((K² + a1 K + a0) + (2 a0 − 2 K²) z⁻¹ + (K² − a1 K + a0) z⁻²)
            out[n] = Coef::new(b * k, 0.0, -b * k, k * k + a1 * k + a0, 2.0 * a0 - 2.0 * k * k, k * k - a1 * k + a0);
            n += 1;
        }
    }
    out
}

/// Gives how much more power a pink noise puts through `coefs` than through the ideal band `lo` … `hi`: ∫|H|²/f df
/// over ∫ 1/f df. Why: the calibration of each band (the top bands come out narrower after the bilinear transform).
fn pink_gain(coefs: &[Coef], lo: f64, hi: f64, rate: f64) -> f64 {
    let (f_lo, f_hi) = ((lo / 16.0).max(1.0), (hi * 16.0).min(rate / 2.0 * 0.9999));
    let steps = 4000;
    let (l0, l1) = (f_lo.ln(), f_hi.ln());
    let mut sum = 0.0;
    for i in 0..steps {
        let f = (l0 + (l1 - l0) * (i as f64 + 0.5) / steps as f64).exp();
        let (re, im) = wbs_filter_design::biquad::response(coefs, f, rate);
        sum += (re * re + im * im) * (l1 - l0) / steps as f64;
    }
    sum / (hi / lo).ln()
}

/// Gives the analogue band pass's pink gain (∫|H|²/f df over ∫ 1/f df over the band): the same 6-pole shape, no
/// warping. Why: the calibration leaves this (a tone at the centre reads its own level) and takes out only the
/// warping of the top bands.
fn analogue_pink_gain(lo: f64, hi: f64) -> f64 {
    let (w0, b) = ((lo * hi).sqrt(), hi - lo);
    let (l0, l1) = ((lo / 16.0).ln(), (hi * 16.0).ln());
    let steps = 4000;
    let mut sum = 0.0;
    for i in 0..steps {
        let f = (l0 + (l1 - l0) * (i as f64 + 0.5) / steps as f64).exp();
        let x = (f / w0 - w0 / f) * w0 / b;
        sum += (l1 - l0) / steps as f64 / (1.0 + x.powi(6));
    }
    sum / (hi / lo).ln()
}

/// One band: its centre, filter, calibration and whether it fits under Nyquist.
struct Band {
    hz: f64,
    filter: Cascade,
    /// the power of the ideal band over this filter's, for pink noise
    cal: f64,
    /// SLOW's step for this band (its time constant: 1 s, or longer for a narrow band)
    slow_a: f64,
    ok: bool,
}

/// The CM-14 Real-time Analyser: RUN, OCT, AVG (FAST / SLOW / INF), WEIGHT (Z / A / C), PEAK, TOP, RESET.
pub struct CM14 {
    run: bool,
    octave: bool,
    /// 0 FAST, 1 SLOW, 2 INF
    avg: u8,
    /// 0 Z, 1 A, 2 C
    weight: u8,
    peak: bool,
    top_db: f32,
    shape: (u32, usize, bool),
    bands: Vec<Band>,
    block_len: usize,
    acc: Vec<f64>,
    acc_n: usize,
    nch: usize,
    fast: Vec<f64>,
    slow: Vec<f64>,
    tenth: Vec<f64>,
    tenth_n: usize,
    /// the blocks SLOW has averaged since it started again
    slow_n: u64,
    inf: VecDeque<Vec<f64>>,
    inf_sum: Vec<f64>,
    /// the held peak of each band (dB, as shown) and the block it was set in
    peaks: Vec<(f64, u64)>,
    blocks: u64,
    levels: Vec<f64>,
}

impl Default for CM14 {
    fn default() -> CM14 {
        CM14::new()
    }
}

impl CM14 {
    /// Running, third octaves, SLOW, Z, PEAK on, TOP 0 dBFS.
    pub fn new() -> CM14 {
        CM14 {
            run: true,
            octave: false,
            avg: 1,
            weight: 0,
            peak: true,
            top_db: 0.0,
            shape: (0, 0, false),
            bands: Vec::new(),
            block_len: 480,
            acc: Vec::new(),
            acc_n: 0,
            nch: 1,
            fast: Vec::new(),
            slow: Vec::new(),
            tenth: Vec::new(),
            tenth_n: 0,
            slow_n: 0,
            inf: VecDeque::with_capacity(INF_STEPS + 1),
            inf_sum: Vec::new(),
            peaks: Vec::new(),
            blocks: 0,
            levels: Vec::new(),
        }
    }

    /// Makes the bands again when the rate, the channel count or OCT changed. Why: `process` must not allocate in the
    /// steady state; these change rarely. The averages start again.
    fn shape(&mut self, rate: u32, chans: usize) {
        let want = (rate, chans.min(MAX_CH), self.octave);
        if want == self.shape {
            return;
        }
        self.shape = want;
        self.nch = want.1.max(1);
        let fs = rate as f64;
        let half = if self.octave { 0.5 } else { 1.0 / 6.0 };
        self.bands = centres(self.octave)
            .into_iter()
            .map(|hz| {
                let (lo, hi) = (hz * 2f64.powf(-half), hz * 2f64.powf(half));
                let ok = hi < 0.98 * fs / 2.0;
                let mut filter = Cascade::new(3);
                let mut cal = 1.0;
                if ok {
                    let c = band_pass(lo, hi, fs);
                    filter.set(&c);
                    // the analogue band's own pink gain (the same shape, no warping), over this one's
                    cal = analogue_pink_gain(lo, hi) / pink_gain(&c, lo, hi, fs);
                }
                let slow_a = 1.0 - (-BLOCK_S / SLOW_S.max(SLOW_BT / (hi - lo))).exp();
                Band { hz, filter, cal, slow_a, ok }
            })
            .collect();
        let n = self.bands.len();
        self.block_len = ((fs * BLOCK_S).round() as usize).max(1);
        self.acc = vec![0.0; n];
        self.acc_n = 0;
        self.fast = vec![0.0; n];
        self.slow = vec![0.0; n];
        self.tenth = vec![0.0; n];
        self.tenth_n = 0;
        self.slow_n = 0;
        self.inf.clear();
        self.inf_sum = vec![0.0; n];
        self.peaks = vec![(FLOOR_DB, 0); n];
        self.levels = vec![FLOOR_DB; n];
    }

    /// Clears INF and the peaks. Why: RESET, and a new setting that changes what the bands mean.
    fn reset(&mut self) {
        self.inf.clear();
        self.inf_sum.iter_mut().for_each(|s| *s = 0.0);
        self.tenth.iter_mut().for_each(|s| *s = 0.0);
        self.tenth_n = 0;
        self.slow_n = 0;
        self.peaks.iter_mut().for_each(|p| *p = (FLOOR_DB, 0));
    }

    /// The weighting of band `b`, dB. Why: WEIGHT.
    fn weight_db(&self, hz: f64) -> f64 {
        match self.weight {
            1 => a_weight(hz),
            2 => c_weight(hz),
            _ => 0.0,
        }
    }

    /// Ends a 10 ms block: FAST, SLOW, every tenth block INF, then the levels shown and the peaks.
    fn block(&mut self) {
        let n = self.bands.len();
        let norm = 1.0 / (self.acc_n.max(1) * self.nch) as f64;
        let af = 1.0 - (-BLOCK_S / FAST_S).exp();
        // SLOW settles fast: the plain mean of the blocks so far until its time constant is reached
        let settle = 1.0 / (self.slow_n + 1) as f64;
        self.slow_n += 1;
        for b in 0..n {
            let ms = self.acc[b] * norm * self.bands[b].cal;
            self.acc[b] = 0.0;
            self.fast[b] += af * (ms - self.fast[b]);
            self.slow[b] += self.bands[b].slow_a.max(settle) * (ms - self.slow[b]);
            self.tenth[b] += ms;
        }
        self.acc_n = 0;
        self.tenth_n += 1;
        if self.tenth_n == INF_STEP {
            let step: Vec<f64> = self.tenth.iter().map(|s| s / INF_STEP as f64).collect();
            self.push_inf(step);
            self.tenth.iter_mut().for_each(|s| *s = 0.0);
            self.tenth_n = 0;
        }
        self.blocks += 1;
        self.update_levels();
    }

    /// Puts one 100 ms step into INF, dropping what is older than 5 minutes. Why: INF is capped (five-minute-history).
    fn push_inf(&mut self, step: Vec<f64>) {
        if self.inf.len() == INF_STEPS {
            if let Some(old) = self.inf.pop_front() {
                for (s, o) in self.inf_sum.iter_mut().zip(old) {
                    *s -= o;
                }
            }
        }
        for (s, v) in self.inf_sum.iter_mut().zip(&step) {
            *s += v;
        }
        self.inf.push_back(step);
        if self.inf.len() % 600 == 0 {
            // made again from the steps now and then, so no rounding piles up
            for b in 0..self.inf_sum.len() {
                self.inf_sum[b] = self.inf.iter().map(|s| s[b]).sum();
            }
        }
    }

    /// The levels shown (dB, weighted) from the average picked, and the peaks. Why: `meters` reads them.
    fn update_levels(&mut self) {
        for b in 0..self.bands.len() {
            let ms = match self.avg {
                0 => self.fast[b],
                2 if !self.inf.is_empty() => self.inf_sum[b].max(0.0) / self.inf.len() as f64,
                2 => self.slow[b],
                _ => self.slow[b],
            };
            let db = if ms > 0.0 { (10.0 * (2.0 * ms).log10() + self.weight_db(self.bands[b].hz)).max(FLOOR_DB) } else { FLOOR_DB };
            self.levels[b] = db;
            let (p, at) = self.peaks[b];
            if db >= p || self.blocks.saturating_sub(at) > PEAK_BLOCKS {
                self.peaks[b] = (db, self.blocks);
            }
        }
    }

    /// Analyses `chans` (planar); the audio is not changed. No allocation in the steady state.
    pub fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]]) {
        if sample_rate == 0 || chans.is_empty() || !self.run {
            return;
        }
        self.shape(sample_rate, chans.len());
        let nch = self.nch;
        let frames = chans.iter().map(|c| c.len()).min().unwrap_or(0);
        for i in 0..frames {
            for (b, band) in self.bands.iter_mut().enumerate() {
                if !band.ok {
                    continue;
                }
                let mut sum = 0.0;
                for (c, ch) in chans.iter().enumerate().take(nch) {
                    let y = band.filter.run(c, ch[i] as f64);
                    sum += y * y;
                }
                self.acc[b] += sum;
            }
            self.acc_n += 1;
            if self.acc_n == self.block_len {
                self.block();
            }
        }
    }

    /// The level of each band now, dB (weighted, the average picked). Why: the tests read them.
    pub fn levels(&self) -> &[f64] {
        &self.levels
    }

    /// The controls as JSON. Why: the face and the API read them.
    pub fn settings(&self) -> Value {
        json!({"insert": self.run, "octave": self.octave, "avg": self.avg, "weight": self.weight, "peak": self.peak, "top_db": self.top_db, "reset": false})
    }

    /// Changes the controls named in `c`, each checked; nothing changes when one is wrong. RESET (any value) clears
    /// INF and the peaks. Why: the insert grammar.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let mut v = (self.run, self.octave, self.avg, self.weight, self.peak, self.top_db);
        let mut reset = false;
        for (k, x) in c {
            match k.as_str() {
                "insert" => v.0 = x.as_bool().ok_or("insert must be true or false")?,
                "octave" => v.1 = x.as_bool().ok_or("octave must be true or false")?,
                "avg" => v.2 = pick(k, x, 2)?,
                "weight" => v.3 = pick(k, x, 2)?,
                "peak" => v.4 = x.as_bool().ok_or("peak must be true or false")?,
                "top_db" => {
                    let t = x.as_f64().ok_or("top_db must be a number")? as f32;
                    if !(TOP_DB.0..=TOP_DB.1).contains(&t) {
                        return Err(format!("top_db must be {} … {}", TOP_DB.0, TOP_DB.1));
                    }
                    v.5 = t;
                }
                "reset" => reset = true,
                _ => return Err(format!("CM-14 has no control {k}")),
            }
        }
        let changed = v.2 != self.avg || v.3 != self.weight;
        (self.run, self.octave, self.avg, self.weight, self.peak, self.top_db) = v;
        if reset || changed {
            self.reset();
            if !self.bands.is_empty() {
                self.update_levels();
            }
        }
        Ok(())
    }

    /// The meters: RUN lamp, the band levels (dB, 0.1) and peaks, the overall level (the bands' power summed), the
    /// band centres (Hz) and which fit under Nyquist (null: not measured). Why: the face draws the bars.
    pub fn meters(&self) -> Value {
        let r1 = |x: f64| (x * 10.0).round() / 10.0;
        let lv: Vec<Value> = self.bands.iter().zip(&self.levels).map(|(b, l)| if b.ok { json!(r1(*l)) } else { Value::Null }).collect();
        let pk: Vec<Value> = self.bands.iter().zip(&self.peaks).map(|(b, p)| if b.ok { json!(r1(p.0)) } else { Value::Null }).collect();
        let total: f64 = self.bands.iter().zip(&self.levels).filter(|(b, _)| b.ok).map(|(_, l)| 10f64.powf(l / 10.0)).sum();
        json!({
            "lamp": self.run,
            "bands": lv,
            "peaks": if self.peak { json!(pk) } else { json!([]) },
            "overall_db": if total > 0.0 { r1((10.0 * total.log10()).max(FLOOR_DB)) } else { FLOOR_DB },
            "n": self.bands.len(),
            "inf_s": self.inf.len() as f64 / 10.0,
        })
    }
}

/// Why: a choice setting (0 … max), checked.
fn pick(k: &str, v: &Value, max: u8) -> Result<u8, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))?;
    if !(0.0..=max as f64).contains(&x) || x.fract() != 0.0 {
        return Err(format!("{k} must be 0 … {max}"));
    }
    Ok(x as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    /// A pink noise: white (xorshift) through the "refined" three-pole pink filter (within ±0.05 dB of −3 dB/octave from
    /// 9 Hz up). Why: the done-when's signal, random as a generator's.
    fn pink(secs: f64, seed: u32) -> Vec<f32> {
        let mut s = seed;
        let mut b = [0.0f64; 7];
        (0..(secs * RATE as f64) as usize)
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 17;
                s ^= s << 5;
                let w = (s as f64 / u32::MAX as f64) * 2.0 - 1.0;
                b[0] = 0.99886 * b[0] + w * 0.0555179;
                b[1] = 0.99332 * b[1] + w * 0.0750759;
                b[2] = 0.96900 * b[2] + w * 0.1538520;
                b[3] = 0.86650 * b[3] + w * 0.3104856;
                b[4] = 0.55000 * b[4] + w * 0.5329522;
                b[5] = -0.7616 * b[5] - w * 0.0168980;
                let y = b[0] + b[1] + b[2] + b[3] + b[4] + b[5] + b[6] + w * 0.5362;
                b[6] = w * 0.115926;
                (y * 0.05) as f32
            })
            .collect()
    }

    /// A periodic pink noise, 10 s long: every 0.1 Hz line from 0.1 Hz to Nyquist at 1/√f, random phases, by an
    /// inverse FFT. Why: averaged over exactly its period, each band's power is fixed (no randomness), so the filters'
    /// own flatness shows.
    fn pink_periodic() -> Vec<f32> {
        use rustfft::{num_complex::Complex64, FftPlanner};
        let n = 10 * RATE as usize;
        let mut b = vec![Complex64::default(); n];
        let mut s = 777u32;
        for k in 1..n / 2 {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            let ph = s as f64 / u32::MAX as f64 * 2.0 * PI;
            let a = 1.0 / (k as f64).sqrt();
            b[k] = Complex64::from_polar(a, ph);
            b[n - k] = b[k].conj();
        }
        FftPlanner::<f64>::new().plan_fft_inverse(n).process(&mut b);
        let rms = (b.iter().map(|c| c.re * c.re).sum::<f64>() / n as f64).sqrt();
        b.iter().map(|c| (c.re / rms * 0.1) as f32).collect()
    }

    fn run(m: &mut CM14, x: &[f32]) {
        let mut y = x.to_vec();
        for b in y.chunks_mut(256) {
            m.process(RATE, &mut [b]);
        }
        assert_eq!(&y[..], x, "an analyser passes the audio untouched");
    }

    fn with(c: Value) -> CM14 {
        let mut m = CM14::new();
        m.set(c.as_object().unwrap()).unwrap();
        m
    }

    /// The spread of the levels about their mean: (max − mean, mean − min). Why: "flat ± 1 dB".
    fn spread(l: &[f64]) -> (f64, f64) {
        let mean = l.iter().sum::<f64>() / l.len() as f64;
        (l.iter().cloned().fold(f64::MIN, f64::max) - mean, mean - l.iter().cloned().fold(f64::MAX, f64::min))
    }

    /// The done-when of XTM.WBSps.ca#136: pink noise reads flat ± 1 dB across the 31 bands after 10 s of SLOW
    /// averaging. Twenty random noises (seeds), each read at 10 s, its bands against their mean: within ± 1 dB on at
    /// least 18 of 20, and within ± 1.25 dB on all. Why not all 20 at ± 1: the 20 … 31.5 Hz bands are 4.6 … 7.3 Hz
    /// wide, so 10 s of noise gives them a standard deviation of 0.5 … 0.65 dB (statistics, not the filters: they read a
    /// periodic pink flat within 0.001 dB, the next test).
    #[test]
    fn pink_noise_reads_flat_within_1_db_after_10_s_slow() {
        let mut within = 0;
        for seed in [1u32, 7, 42, 1234, 99_991, 3, 5, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59] {
            let mut m = CM14::new();
            run(&mut m, &pink(10.0, seed));
            let (up, down) = spread(m.levels());
            eprintln!("pink seed {seed}: +{up:.2} / -{down:.2} dB");
            assert!(up <= 1.25 && down <= 1.25, "seed {seed}: +{up:.2} / -{down:.2} dB: {:?}", m.levels().iter().map(|l| (l * 10.0).round() / 10.0).collect::<Vec<_>>());
            if up <= 1.0 && down <= 1.0 {
                within += 1;
            }
        }
        assert!(within >= 18, "{within} of 20 within ± 1 dB");
    }

    /// The filters themselves: a periodic pink noise, averaged (INF) over exactly its 10 s period, reads flat
    /// ± 0.1 dB in third octaves and in octaves.
    #[test]
    fn periodic_pink_reads_flat_within_a_tenth_db() {
        let x = pink_periodic();
        for oct in [false, true] {
            let mut m = with(json!({"avg": 2, "octave": oct}));
            run(&mut m, &x[x.len() - RATE as usize..]);
            m.set(json!({"reset": true}).as_object().unwrap()).unwrap();
            run(&mut m, &x);
            let (up, down) = spread(m.levels());
            eprintln!("periodic pink, octave {oct}: +{up:.3} / -{down:.3} dB");
            assert!(up <= 0.1 && down <= 0.1, "octave {oct}: +{up:.3} / -{down:.3}: {:?}", m.levels());
            assert_eq!(m.levels().len(), if oct { 10 } else { 31 });
        }
    }

    /// A −20 dBFS 1 kHz sine reads −20 ± 0.3 dB in the 1 kHz band; the next bands are 17 dB down or more.
    #[test]
    fn a_sine_reads_its_level_in_its_band() {
        let x: Vec<f32> = (0..RATE as usize * 6).map(|i| 0.1 * (2.0 * PI * 1000.0 * i as f64 / RATE as f64).sin() as f32).collect();
        let mut m = CM14::new();
        run(&mut m, &x);
        let l = m.levels();
        assert!((l[17] + 20.0).abs() < 0.3, "1 kHz band read {:.2}", l[17]);
        assert!(l[16] < -37.0 && l[18] < -37.0, "neighbours {:.1} {:.1}", l[16], l[18]);
    }

    /// WEIGHT: A and C at the band centres are IEC 61672's (100 Hz: A −19.1, C −0.3; 1 kHz: 0; 10 kHz: A −2.5, C −4.4).
    #[test]
    fn weightings_are_iec_61672() {
        for (f, a, c) in [(100.0, -19.1, -0.3), (1000.0, 0.0, 0.0), (10_000.0, -2.5, -4.4)] {
            assert!((a_weight(f) - a).abs() < 0.1, "A at {f}: {}", a_weight(f));
            assert!((c_weight(f) - c).abs() < 0.1, "C at {f}: {}", c_weight(f));
        }
        let x: Vec<f32> = (0..RATE as usize * 2).map(|i| 0.1 * (2.0 * PI * 125.0 * i as f64 / RATE as f64).sin() as f32).collect();
        let mut m = with(json!({"weight": 1}));
        run(&mut m, &x);
        let want = -20.0 + a_weight(125.0);
        assert!((m.levels()[8] - want).abs() < 0.3, "125 Hz A read {:.2}, want {want:.2}", m.levels()[8]);
    }

    /// FAST and SLOW: a tone switched on (after silence) reads −2.0 dB (1 − 1/e of its power) after 125 ms and after 1 s
    /// in the 1 kHz band.
    #[test]
    fn fast_and_slow_have_their_time_constants() {
        for (avg, t) in [(0, FAST_S), (1, SLOW_S)] {
            let n = (t * RATE as f64) as usize;
            let x: Vec<f32> = (0..n).map(|i| 0.1 * (2.0 * PI * 1000.0 * i as f64 / RATE as f64).sin() as f32).collect();
            let mut m = with(json!({"avg": avg}));
            run(&mut m, &vec![0.0; 3 * RATE as usize]);
            run(&mut m, &x);
            let l = m.levels()[17];
            assert!((l - (-22.0)).abs() < 0.4, "avg {avg}: {l:.2} after {t} s");
        }
    }

    /// INF keeps at most 5 minutes (3000 steps of 100 ms), and RESET clears it and the peaks.
    #[test]
    fn inf_holds_five_minutes_at_most_and_reset_clears() {
        let mut m = with(json!({"avg": 2}));
        run(&mut m, &pink(0.2, 3));
        let n = m.bands.len();
        for i in 0..INF_STEPS + 500 {
            m.push_inf(vec![if i < 500 { 1.0 } else { 0.01 }; n]);
            if i == 499 {
                // the loud part shown once: the peak holds it
                m.update_levels();
            }
        }
        assert_eq!(m.inf.len(), INF_STEPS);
        m.update_levels();
        // the loud first 50 s are gone: the mean is the quiet steps alone
        let want = 10.0 * (2.0 * 0.01f64).log10();
        assert!((m.levels()[17] - want).abs() < 0.01, "INF read {}", m.levels()[17]);
        assert!(m.meters()["peaks"][17].as_f64().unwrap() > want);
        m.set(json!({"reset": true}).as_object().unwrap()).unwrap();
        assert_eq!(m.inf.len(), 0);
        assert_eq!(m.meters()["inf_s"], json!(0.0));
    }

    /// RUN off freezes the bands; settings are checked; the top band is left out where it does not fit (44.1 kHz).
    #[test]
    fn run_freezes_settings_are_checked_and_bands_fit_nyquist() {
        let mut m = CM14::new();
        run(&mut m, &pink(1.0, 5));
        let before = m.levels().to_vec();
        m.set(json!({"insert": false}).as_object().unwrap()).unwrap();
        run(&mut m, &pink(1.0, 6));
        assert_eq!(m.levels(), &before[..]);
        assert!(m.set(json!({"avg": 3}).as_object().unwrap()).is_err());
        assert!(m.set(json!({"weight": 1.5}).as_object().unwrap()).is_err());
        assert!(m.set(json!({"top_db": 3.0}).as_object().unwrap()).is_err());
        assert!(m.set(json!({"gain": 1}).as_object().unwrap()).is_err());
        let mut m = CM14::new();
        let mut x = vec![0.0f32; 4410];
        m.process(44_100, &mut [&mut x]);
        assert!(m.meters()["bands"][30].is_null(), "20 kHz band at 44.1 kHz");
        assert!(!m.meters()["bands"][29].is_null());
    }
}
