// The cover (npm run covers): what each roof cost in a search for the best canopy, as a cable. It thrashes about
// while the engine knows nothing, settles as it learns, and ends in a plug, just short of its socket.
import fs from "node:fs";
import { BG, FG, HEIGHT, INK, svg } from "../../../../scripts/cover-kit.mjs";
import { ROOFS, forSolver } from "../../../core/roof/roofs.ts";
import startEngine, { Engine } from "../../../wasm/next-guess/next_guess_wasm.js";
import startSolver, { RoofModel } from "../../../wasm/space-truss/space_truss_wasm.js";

const TESTS = 20;
const SEED = 4;
const [LEFT, PLUG, SOCKET] = [-40, 1120, 1330];
const LEVEL = HEIGHT / 2;
const wasm = (path) => ({ module_or_path: fs.readFileSync(new URL(`../../../wasm/${path}_bg.wasm`, import.meta.url)) });

export default async function cover() {
  await Promise.all([startEngine(wasm("next-guess/next_guess_wasm")), startSolver(wasm("space-truss/space_truss_wasm"))]);
  const solver = new RoofModel(forSolver(ROOFS[0].roof));
  const engine = new Engine([4, 16, 1, 0.4, 4, 0.05, 0, 4, 0.05], SEED, 7);
  const costs = Array.from({ length: TESTS }, () => {
    const design = engine.ask();
    const cost = solver.test(design[0], design.slice(1)).cost();
    engine.tell(design, cost);
    return cost;
  }).filter((cost) => cost !== undefined);
  // Each cost swings the cable away from its level, one up and the next down.
  const best = Math.min(...costs);
  const most = Math.max(...costs) / best - 1;
  const points = costs.map((cost, at) => {
    const swing = 330 * Math.sqrt((cost / best - 1) / most);
    return [LEFT + ((PLUG - 150 - LEFT) * at) / (costs.length - 1), LEVEL + (at % 2 ? 1 : -1) * swing];
  });
  points.push([PLUG, LEVEL]);
  const path = points.slice(1).reduce((line, [x, y], at) => {
    const [px, py] = points[at];
    const half = (x - px) / 2;
    return `${line}C${(px + half).toFixed(1)},${py.toFixed(1)} ${(x - half).toFixed(1)},${y.toFixed(1)} ${x.toFixed(1)},${y.toFixed(1)}`;
  }, `M${points[0].map((v) => v.toFixed(1)).join(",")}`);
  const cable = `<path d="${path}" fill="none" stroke="${INK}" stroke-width="13" stroke-linecap="round" stroke-linejoin="round"/>`;
  const box = (x, y, width, height, round, fill) => `<rect x="${x}" y="${y}" width="${width}" height="${height}" rx="${round}" fill="${fill}"/>`;
  const plug =
    box(PLUG - 6, LEVEL - 16, 44, 32, 8, INK) +
    box(PLUG + 30, LEVEL - 64, 92, 128, 22, INK) +
    [-34, 18].map((off) => box(PLUG + 122, LEVEL + off, 56, 16, 5, INK)).join("");
  const socket =
    box(SOCKET, LEVEL - 110, 420, 220, 30, FG) + [-37, 15].map((off) => box(SOCKET - 2, LEVEL + off, 66, 22, 4, BG)).join("");
  return svg(cable + plug + socket);
}
