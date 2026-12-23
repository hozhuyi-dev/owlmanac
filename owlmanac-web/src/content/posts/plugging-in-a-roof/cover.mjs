// The cover (npm run covers): one of the roofs to start from, as the solver sized it, every tube as thick as it
// needs to be and coloured by whether it's stretched or squashed.
import fs from "node:fs";
import { BG, HEIGHT, LINE, FG, WIDTH, svg } from "../../../../scripts/cover-kit.mjs";
import { ROOFS, forSolver } from "../../../core/roof/roofs.ts";
import init, { RoofModel } from "../../../wasm/space-truss/space_truss_wasm.js";

const { roof } = ROOFS.find(({ id }) => id === "wave");
const [BAYS, DEPTH] = [10, [0.9, 1.1]];
const [STRETCHED, SQUASHED, SLACK] = ["#5b9fd6", "#d97a52", "#8d8d8d"];
const GROUND = -9;
const SCALE = 29;
const [TURN, TILT] = [-0.62, 0.3];

const [cos, sin, up, back] = [Math.cos(TURN), Math.sin(TURN), Math.cos(TILT), Math.sin(TILT)];
/** Seen without perspective: across, down, and how far away. */
function view([x, y, z]) {
  const [east, north] = [x - 20, y - 15];
  const away = east * sin + north * cos;
  return [WIDTH / 2 + SCALE * (east * cos - north * sin), HEIGHT / 2 - 95 - SCALE * (z * up + away * back), away * up - z * back];
}

export default async function cover() {
  await init({ module_or_path: fs.readFileSync(new URL("../../../wasm/space-truss/space_truss_wasm_bg.wasm", import.meta.url)) });
  const model = new RoofModel(forSolver(roof));
  const layout = model.layout(BAYS, Float64Array.from(DEPTH));
  const sized = model.test(BAYS, Float64Array.from(DEPTH));
  const flat = layout.nodes();
  const nodes = Array.from({ length: flat.length / 3 }, (_, at) => [...flat.subarray(3 * at, 3 * at + 3)]);
  const [ends, forces, diameters] = [layout.ends(), sized.forces(), sized.diameters()];
  const line = (a, b, colour, width) => {
    const [from, to] = [view(a), view(b)];
    const markup =
      `<line x1="${from[0].toFixed(1)}" y1="${from[1].toFixed(1)}" x2="${to[0].toFixed(1)}" y2="${to[1].toFixed(1)}" ` +
      `stroke="${colour}" stroke-width="${width.toFixed(1)}" stroke-linecap="round"/>`;
    return { markup, away: (from[2] + to[2]) / 2 };
  };
  const strong = Math.max(...forces.map(Math.abs)) / 6;
  const tubes = Array.from(forces, (force, at) => {
    const colour = Math.abs(force) < strong / 6 ? SLACK : force > 0 ? STRETCHED : SQUASHED;
    return line(nodes[ends[2 * at]], nodes[ends[2 * at + 1]], colour, (diameters[at] / 1000) * SCALE * 2);
  });
  const columns = Array.from(layout.supports(), (at) => line([nodes[at][0], nodes[at][1], GROUND], nodes[at], FG, 12));
  const drawn = [...tubes, ...columns].sort((a, b) => b.away - a.away).map(({ markup }) => markup);
  const edge = model.surface(24);
  const rim = [
    ...Array.from({ length: 25 }, (_, i) => [i, 0]),
    ...Array.from({ length: 25 }, (_, i) => [24 - i, 24]),
  ].map(([i, j]) => view([edge[3 * (25 * i + j)], edge[3 * (25 * i + j) + 1], GROUND]));
  const ground = `<path d="M${rim.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join("L")}Z" fill="${BG}" stroke="${LINE}" stroke-width="3"/>`;
  return svg(ground + drawn.join(""));
}
