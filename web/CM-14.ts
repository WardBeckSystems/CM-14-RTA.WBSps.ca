/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the CM-14 Real-time Analyser (DSP (Digital Signal Processing) Modules Audit 2026-12-13, 2026|59, item
 * 2.13; XTM (Ward-Beck XTM console) issue 136): the level of any flow in 31 third-octave or 10 octave bands, to ring out
 * a PA (Public Address) zone, check an IFB (Interruptible Foldback) earpiece or match two feeds. The DSP is the rust/
 * folder of this repository (wbs-rta), the insert "CM-14" of Ward-Beck-Plugin-Core, run by the Audio Tap
 * (/api/racks) on the flow its RECEIVER picks; the audio passes through untouched.
 *
 *   `-18.2 DBFS Z`   the red screen: the overall level in DBFS (decibels relative to Full Scale), the bands' power
 *                    summed, weighted
 *   the glass        the bars (white) and the held peaks (red), on clear glass (screens-clear-glass), 60 decibels tall
 *                    from TOP
 *   `OCT`            the white key: octaves (10 bands) in place of third octaves (31)
 *   `FAST SLOW INF`  one of three: 125 milliseconds · 1 second (longer for the narrow low bands: constant confidence) ·
 *                    the mean since RESET, at most the last 5 minutes
 *   Z A C            one of three: the weighting (IEC (International Electrotechnical Commission) 61672) at each
 *                    band's centre
 *   PEAK · RESET     the held peaks shown · `INF` and the peaks start again
 *   TOP              the top of the scale, −60 … 0 decibels relative to full scale
 *   RUN              the red key: running / frozen
 *
 * Why a separate file: each module face has its own file. Used by: XTM src/views/scanalyzers-view.ts (SCANALYZERS
 * rack 3).
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel (three modules) and its centre line, millimetres. Why: 31 bars need the room. */
const WIDTH = 3 * 55.49, CENTRE = WIDTH / 2;
/** The span of the scale, decibels. */
const SPAN = 60;
/** The drawing box of the glass (SVG (Scalable Vector Graphics) units) and its plot area. */
const VIEW_WIDTH = 320, VIEW_HEIGHT = 150, X0 = 26, X1 = 316, Y0 = 6, Y1 = 132;

/** The CM-14 panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  width: WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'overall', at: [CENTRE, 187], width: 90 },
    { kind: 'html', key: 'glass', at: [CENTRE, 140], width: 158 },
    { kind: 'push', key: 'octave', label: 'OCT (lit: 10 octave bands)', at: [14, 94], diameter: 8, colour: 'white' },
    { kind: 'text', at: [14, 87], text: 'OCT', size: 2 },
    { kind: 'push', key: 'avg', value: 0, label: 'FAST (125 ms)', at: [36, 94], diameter: 8, colour: 'white' },
    { kind: 'text', at: [36, 87], text: 'FAST', size: 2 },
    { kind: 'push', key: 'avg', value: 1, label: 'SLOW (1 s; longer in the low bands)', at: [50, 94], diameter: 8, colour: 'white' },
    { kind: 'text', at: [50, 87], text: 'SLOW', size: 2 },
    { kind: 'push', key: 'avg', value: 2, label: 'INF (the mean since RESET, at most 5 minutes)', at: [64, 94], diameter: 8, colour: 'white' },
    { kind: 'text', at: [64, 87], text: 'INF', size: 2 },
    { kind: 'push', key: 'weight', value: 0, label: 'Z (no weighting)', at: [88, 94], diameter: 8, colour: 'black' },
    { kind: 'text', at: [88, 87], text: 'Z', size: 2.2 },
    { kind: 'push', key: 'weight', value: 1, label: 'A weighting', at: [102, 94], diameter: 8, colour: 'black' },
    { kind: 'text', at: [102, 87], text: 'A', size: 2.2 },
    { kind: 'push', key: 'weight', value: 2, label: 'C weighting', at: [116, 94], diameter: 8, colour: 'black' },
    { kind: 'text', at: [116, 87], text: 'C', size: 2.2 },
    { kind: 'push', key: 'peak', label: 'PEAK (lit: the held peaks shown)', at: [138, 94], diameter: 8, colour: 'white' },
    { kind: 'text', at: [138, 87], text: 'PEAK', size: 2 },
    { kind: 'push', key: 'reset', label: 'RESET (INF and the peaks start again)', at: [154, 94], diameter: 8, colour: 'yellow' },
    { kind: 'text', at: [154, 87], text: 'RESET', size: 2 },
    { kind: 'knob', key: 'top_db', label: 'TOP', at: [30, 60], diameter: 12, minimum: -60, maximum: 0, step: 1, unit: 'dBFS', ticks: 7, scale: [[-60, '-60'], [-30, '-30'], [0, '0']] },
    { kind: 'text', at: [30, 47], text: 'TOP dBFS', size: 2 },
    { kind: 'led', label: 'RUN', at: [136, 60], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [136, 60], to: [136, 50] },
    { kind: 'push', key: 'insert', label: 'RUN (lit: analysing; out: frozen)', at: [136, 50], diameter: 9, colour: 'red' },
    { kind: 'text', at: [146, 46], text: 'RUN', size: 2.4 },
  ],
};

/** The ISO (International Organization for Standardization) nominal centres of the third octaves and the octaves. Why: the legends under the bars. */
const THIRDS = ['20', '25', '31.5', '40', '50', '63', '80', '100', '125', '160', '200', '250', '315', '400', '500', '630', '800', '1k', '1.25k', '1.6k', '2k', '2.5k', '3.15k', '4k', '5k', '6.3k', '8k', '10k', '12.5k', '16k', '20k'];
const OCTAVES = ['31.5', '63', '125', '250', '500', '1k', '2k', '4k', '8k', '16k'];

/** Draws the glass: the grid, the legends and an empty bar and peak for each band. Why: `draw` only moves them. */
function glass(octave: boolean, top: number): string {
  const names = octave ? OCTAVES : THIRDS;
  const bandCount = names.length, barWidth = (X1 - X0) / bandCount;
  let markup = '';
  for (let decibelsDown = 0; decibelsDown <= SPAN; decibelsDown += 10) {
    const vertical = Y0 + (decibelsDown / SPAN) * (Y1 - Y0);
    markup += `<line class="rta-grid" x1="${X0}" x2="${X1}" y1="${vertical.toFixed(1)}" y2="${vertical.toFixed(1)}"/><text class="rta-db" x="${X0 - 3}" y="${(vertical + 2.5).toFixed(1)}">${top - decibelsDown}</text>`;
  }
  names.forEach((name, bandIndex) => {
    const horizontal = X0 + bandIndex * barWidth;
    markup += `<rect class="rta-bar" data-b="${bandIndex}" x="${(horizontal + barWidth * 0.12).toFixed(1)}" width="${(barWidth * 0.76).toFixed(1)}" y="${Y1}" height="0"/>`
      + `<rect class="rta-pk" data-p="${bandIndex}" x="${(horizontal + barWidth * 0.12).toFixed(1)}" width="${(barWidth * 0.76).toFixed(1)}" y="${Y1}" height="1.2" style="display:none"/>`;
    // every third-octave legend would crowd: the octaves' only
    if (octave || bandIndex % 3 === 2) markup += `<text class="rta-hz" x="${(horizontal + barWidth / 2).toFixed(1)}" y="${VIEW_HEIGHT - 5}">${name}</text>`;
  });
  return `<svg class="rta-glass" data-top="${top}" viewBox="0 0 ${VIEW_WIDTH} ${VIEW_HEIGHT}" role="img" aria-label="${bandCount} bands, ${top} to ${top - SPAN} dBFS">${markup}</svg>`;
}

/** Gives the height of `decibels` on the glass (clamped to the plot). */
const verticalOf = (decibels: number, top: number) => Y0 + Math.min(1, Math.max(0, (top - decibels) / SPAN)) * (Y1 - Y0);

/** Gives the overall level as the screen shows it (`-18.2 DBFS A`), blank with no Tap. */
const overall = (meters: Record<string, unknown> | null, weighting: string) => (typeof meters?.overall_db === 'number' && meters.overall_db > -120 ? `${meters.overall_db.toFixed(1)} DBFS ${weighting}` : '');

/** Makes a CM-14 face with id `id`. Why: the SCANALYZERS view puts two in its third rack. */
export function cm14(id: string, rackBreak = false): InsertFace {
  let weight = 'Z';
  return {
    id, label: 'RTA', groups: [], panel: PANEL, units: 3, rackBreak,
    html: (settings: Record<string, Setting>) => {
      weight = ['Z', 'A', 'C'][+(settings.weight ?? 0)] ?? 'Z';
      return {
        overall: dotName('', 14, 'rta-dm').replace('<span class="dm-name', '<span data-ir-screen="overall" data-ir-cols="14" class="dm-name'),
        glass: glass(!!settings.octave, +(settings.top_db ?? 0)),
      };
    },
    screens: (meters) => ({ overall: overall(meters, weight) }),
    draw: (face, meters) => {
      const svg = face.querySelector<SVGSVGElement>('svg.rta-glass');
      if (!svg) return;
      const top = +(svg.dataset.top ?? 0);
      const bands = (meters?.bands as (number | null)[] | undefined) ?? [];
      const peaks = (meters?.peaks as (number | null)[] | undefined) ?? [];
      svg.querySelectorAll<SVGRectElement>('rect.rta-bar').forEach((bar) => {
        const level = bands[+bar.dataset.b!];
        const vertical = typeof level === 'number' ? verticalOf(level, top) : Y1;
        bar.setAttribute('y', vertical.toFixed(1));
        bar.setAttribute('height', (Y1 - vertical).toFixed(1));
      });
      svg.querySelectorAll<SVGRectElement>('rect.rta-pk').forEach((peak) => {
        const level = peaks[+peak.dataset.p!];
        if (typeof level !== 'number' || level <= top - SPAN) { peak.style.display = 'none'; return; }
        peak.style.display = '';
        peak.setAttribute('y', (verticalOf(level, top) - 0.6).toFixed(1));
      });
    },
  };
}
