// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Reads a 1 kHz tone at −20 dBFS with the CM-14, in third octaves. Run: cargo run --example use_it
use serde_json::json;
use wbs_rta::{centres, CM14};

fn main() {
    let mut rta = CM14::new();
    rta.set(json!({"avg": 0}).as_object().unwrap()).unwrap(); // 0 = FAST
    let mut tone: Vec<f32> = (0..48_000).map(|i| 0.1 * (i as f32 * 1000.0 * std::f32::consts::TAU / 48_000.0).sin()).collect();
    rta.process(48_000, &mut [&mut tone[..]]); // one slice for each channel; the audio is not changed
    let (band, db) = rta.levels().iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap();
    println!("loudest band: {:.0} Hz, {db:.1} dBFS", centres(false)[band]);
    assert!((db + 20.0).abs() < 0.3);
}
