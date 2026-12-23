// The cover (npm run covers): what a test is worth everywhere on a made-up landscape, one dot for each
// place, after a few tests (white). The ring is where the engine tests next.
import fs from "node:fs";
import { ACCENT, BG, FG, HEIGHT, WIDTH, svg } from "../../../../scripts/cover-kit.mjs";
import init, { Engine } from "../../../wasm/next-guess/next_guess_wasm.js";

const GAP = 32;
const [COLS, ROWS] = [WIDTH / GAP, Math.floor(HEIGHT / GAP)];
const TESTS = [
  [0.12, 0.2],
  [0.34, 0.72],
  [0.52, 0.3],
  [0.71, 0.58],
  [0.9, 0.18],
  [0.6, 0.86],
  [0.2, 0.5],
  [0.86, 0.84],
];
const cost = ([x, y]) => 10 + 6 * ((x - 0.42) ** 2 + 1.4 * (y - 0.45) ** 2) + 0.7 * Math.sin(7 * x + 2) * Math.cos(6 * y);

export default async function cover() {
  await init({ module_or_path: fs.readFileSync(new URL("../../../wasm/next-guess/next_guess_wasm_bg.wasm", import.meta.url)) });
  const engine = new Engine([0, 1, 0, 0, 1, 0], 1, 1);
  for (const test of TESTS) engine.tell(Float64Array.from(test), cost(test));
  const places = Array.from({ length: COLS * ROWS }, (_, at) => [((at % COLS) + 0.5) / COLS, (Math.floor(at / COLS) + 0.5) / ROWS]);
  const estimates = engine.estimates(Float64Array.from(places.flat()));
  const worth = places.map((_, at) => estimates[5 * at + 4]);
  const most = Math.max(...worth);
  const top = (HEIGHT - ROWS * GAP) / 2;
  const at = ([x, y]) => `cx="${(x * WIDTH).toFixed(1)}" cy="${(top + y * ROWS * GAP).toFixed(1)}"`;
  const dots = places.map((place, index) => {
    const share = Math.sqrt(worth[index] / most);
    return `<circle ${at(place)} r="${(2 + 11 * share).toFixed(1)}" fill="${ACCENT}" fill-opacity="${(0.25 + 0.75 * share).toFixed(2)}"/>`;
  });
  const tests = TESTS.map((test) => `<circle ${at(test)} r="17" fill="${FG}" stroke="${BG}" stroke-width="9"/>`);
  const next = `<circle ${at(places[worth.indexOf(most)])} r="34" fill="none" stroke="${FG}" stroke-width="6"/>`;
  return svg(dots.join("") + tests.join("") + next);
}
