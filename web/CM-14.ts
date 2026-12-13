/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the CM-14 Real-time Analyser (DSP Modules Audit 2026-12-13, 2026|59, item 2.13; XTM.WBSps.ca#136): the
 * level of any flow in 31 third-octave or 10 octave bands, to ring out a PA zone, check an IFB earpiece or match two
 * feeds. The DSP is this repo's rust/ (wbs-rta), the insert "CM-14" of Ward-Beck-Plugin-Core, run by the Audio Tap
 * (/api/racks) on the flow its RECEIVER picks; the audio passes through untouched.
 *
 *   -18.2 DBFS Z     the red screen: the overall level (the bands' power summed, weighted)
 *   the glass        the bars (white) and the held peaks (red), on clear glass (screens-clear-glass), 60 dB tall from TOP
 *   OCT              the white key: octaves (10 bands) in place of third octaves (31)
 *   FAST SLOW INF    one of three: 125 ms · 1 s (longer for the narrow low bands: constant confidence) · the mean since
 *                    RESET, at most the last 5 minutes
 *   Z A C            one of three: the weighting (IEC 61672) at each band's centre
 *   PEAK · RESET     the held peaks shown · INF and the peaks start again
 *   TOP              the top of the scale, −60 … 0 dBFS
 *   RUN              the red key: running / frozen
 *
 * Why a separate file: each module face has its own file. Used by: XTM src/views/scanalyzers-view.ts (SCANALYZERS
 * rack 3).
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel (three modules) and its centre line, mm. Why: 31 bars need the room. */
const W = 3 * 55.49, C = W / 2;
/** The span of the scale, dB. */
const SPAN = 60;
/** The glass's drawing box (SVG units) and its plot area. */
const VW = 320, VH = 150, X0 = 26, X1 = 316, Y0 = 6, Y1 = 132;

/** The CM-14 panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  w: W, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'overall', at: [C, 187], w: 90 },
    { kind: 'html', key: 'glass', at: [C, 140], w: 158 },
    { kind: 'push', key: 'octave', label: 'OCT (lit: 10 octave bands)', at: [14, 94], d: 8, colour: 'white' },
    { kind: 'text', at: [14, 87], s: 'OCT', size: 2 },
    { kind: 'push', key: 'avg', value: 0, label: 'FAST (125 ms)', at: [36, 94], d: 8, colour: 'white' },
    { kind: 'text', at: [36, 87], s: 'FAST', size: 2 },
    { kind: 'push', key: 'avg', value: 1, label: 'SLOW (1 s; longer in the low bands)', at: [50, 94], d: 8, colour: 'white' },
    { kind: 'text', at: [50, 87], s: 'SLOW', size: 2 },
    { kind: 'push', key: 'avg', value: 2, label: 'INF (the mean since RESET, at most 5 minutes)', at: [64, 94], d: 8, colour: 'white' },
    { kind: 'text', at: [64, 87], s: 'INF', size: 2 },
    { kind: 'push', key: 'weight', value: 0, label: 'Z (no weighting)', at: [88, 94], d: 8, colour: 'black' },
    { kind: 'text', at: [88, 87], s: 'Z', size: 2.2 },
    { kind: 'push', key: 'weight', value: 1, label: 'A weighting', at: [102, 94], d: 8, colour: 'black' },
    { kind: 'text', at: [102, 87], s: 'A', size: 2.2 },
    { kind: 'push', key: 'weight', value: 2, label: 'C weighting', at: [116, 94], d: 8, colour: 'black' },
    { kind: 'text', at: [116, 87], s: 'C', size: 2.2 },
    { kind: 'push', key: 'peak', label: 'PEAK (lit: the held peaks shown)', at: [138, 94], d: 8, colour: 'white' },
    { kind: 'text', at: [138, 87], s: 'PEAK', size: 2 },
    { kind: 'push', key: 'reset', label: 'RESET (INF and the peaks start again)', at: [154, 94], d: 8, colour: 'yellow' },
    { kind: 'text', at: [154, 87], s: 'RESET', size: 2 },
    { kind: 'knob', key: 'top_db', label: 'TOP', at: [30, 60], d: 12, min: -60, max: 0, step: 1, unit: 'dBFS', ticks: 7, scale: [[-60, '-60'], [-30, '-30'], [0, '0']] },
    { kind: 'text', at: [30, 47], s: 'TOP dBFS', size: 2 },
    { kind: 'led', label: 'RUN', at: [136, 60], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [136, 60], to: [136, 50] },
    { kind: 'push', key: 'insert', label: 'RUN (lit: analysing; out: frozen)', at: [136, 50], d: 9, colour: 'red' },
    { kind: 'text', at: [146, 46], s: 'RUN', size: 2.4 },
  ],
};

/** The ISO nominal centres of the third octaves and the octaves. Why: the legends under the bars. */
const THIRDS = ['20', '25', '31.5', '40', '50', '63', '80', '100', '125', '160', '200', '250', '315', '400', '500', '630', '800', '1k', '1.25k', '1.6k', '2k', '2.5k', '3.15k', '4k', '5k', '6.3k', '8k', '10k', '12.5k', '16k', '20k'];
const OCTAVES = ['31.5', '63', '125', '250', '500', '1k', '2k', '4k', '8k', '16k'];

/** Draws the glass: the grid, the legends and an empty bar and peak for each band. Why: `draw` only moves them. */
function glass(octave: boolean, top: number): string {
  const names = octave ? OCTAVES : THIRDS;
  const n = names.length, bw = (X1 - X0) / n;
  let g = '';
  for (let d = 0; d <= SPAN; d += 10) {
    const y = Y0 + (d / SPAN) * (Y1 - Y0);
    g += `<line class="rta-grid" x1="${X0}" x2="${X1}" y1="${y.toFixed(1)}" y2="${y.toFixed(1)}"/><text class="rta-db" x="${X0 - 3}" y="${(y + 2.5).toFixed(1)}">${top - d}</text>`;
  }
  names.forEach((s, i) => {
    const x = X0 + i * bw;
    g += `<rect class="rta-bar" data-b="${i}" x="${(x + bw * 0.12).toFixed(1)}" width="${(bw * 0.76).toFixed(1)}" y="${Y1}" height="0"/>`
      + `<rect class="rta-pk" data-p="${i}" x="${(x + bw * 0.12).toFixed(1)}" width="${(bw * 0.76).toFixed(1)}" y="${Y1}" height="1.2" style="display:none"/>`;
    // every third-octave legend would crowd: the octaves' (and 20 k) only
    if (octave || i % 3 === 2 || i === n - 1) g += `<text class="rta-hz" x="${(x + bw / 2).toFixed(1)}" y="${VH - 5}">${s}</text>`;
  });
  return `<svg class="rta-glass" data-top="${top}" viewBox="0 0 ${VW} ${VH}" role="img" aria-label="${n} bands, ${top} to ${top - SPAN} dBFS">${g}</svg>`;
}

/** Gives the y of `db` on the glass (clamped to the plot). */
const yOf = (db: number, top: number) => Y0 + Math.min(1, Math.max(0, (top - db) / SPAN)) * (Y1 - Y0);

/** Gives the overall level as the screen shows it (-18.2 DBFS A), blank with no Tap. */
const overall = (m: Record<string, unknown> | null, w: string) => (typeof m?.overall_db === 'number' && m.overall_db > -120 ? `${m.overall_db.toFixed(1)} DBFS ${w}` : '');

/** Makes a CM-14 face with id `id`. Why: the SCANALYZERS view puts two in its third rack. */
export function cm14(id: string, rackBreak = false): InsertFace {
  let weight = 'Z';
  return {
    id, label: 'RTA', groups: [], panel: PANEL, units: 3, rackBreak,
    html: (s: Record<string, Setting>) => {
      weight = ['Z', 'A', 'C'][+(s.weight ?? 0)] ?? 'Z';
      return {
        overall: dotName('', 14, 'rta-dm').replace('<span class="dm-name', '<span data-ir-screen="overall" data-ir-cols="14" class="dm-name'),
        glass: glass(!!s.octave, +(s.top_db ?? 0)),
      };
    },
    screens: (m) => ({ overall: overall(m, weight) }),
    draw: (mod, m) => {
      const svg = mod.querySelector<SVGSVGElement>('svg.rta-glass');
      if (!svg) return;
      const top = +(svg.dataset.top ?? 0);
      const bands = (m?.bands as (number | null)[] | undefined) ?? [];
      const peaks = (m?.peaks as (number | null)[] | undefined) ?? [];
      svg.querySelectorAll<SVGRectElement>('rect.rta-bar').forEach((r) => {
        const v = bands[+r.dataset.b!];
        const y = typeof v === 'number' ? yOf(v, top) : Y1;
        r.setAttribute('y', y.toFixed(1));
        r.setAttribute('height', (Y1 - y).toFixed(1));
      });
      svg.querySelectorAll<SVGRectElement>('rect.rta-pk').forEach((r) => {
        const v = peaks[+r.dataset.p!];
        if (typeof v !== 'number' || v <= top - SPAN) { r.style.display = 'none'; return; }
        r.style.display = '';
        r.setAttribute('y', (yOf(v, top) - 0.6).toFixed(1));
      });
    },
  };
}
