// The cover (npm run covers): twenty of the roofs the reader could try. It must not give the game away,
// so it doesn't say what they cost, and none is near the best at any price of a joint.
import fs from "node:fs";
import { ACCENT, FG, HEIGHT, WIDTH, random, svg } from "../../../../scripts/cover-kit.mjs";

const [COLS, ROWS] = [5, 4];
const MARGIN = 40;
/** Pixels per metre. */
const SCALE = 5.6;
const GROUND = -7.5;
const [TURN, TILT] = [-0.5, (14 * Math.PI) / 180];
/** As in core/roof/landscape.ts, and the prices the reader can set a joint to. */
const STEEL_PRICE = 4;
const JOINT_PRICES = Array.from({ length: 60 }, (_, at) => 10 * (at + 1));
/** A roof this close to the best, as a share of its cost, would be a hint. */
const HINT = 0.05;

const read = (name) => JSON.parse(fs.readFileSync(new URL(`../../../core/roof/data/${name}.json`, import.meta.url), "utf8"));

export default async function cover() {
  const { depths, nodes, steel } = read("landscape");
  const trusses = read("trusses");

  const prices = JOINT_PRICES.map((price) => {
    const costs = steel.map((row, at) => row.map((kg) => (kg === null ? Infinity : kg * STEEL_PRICE + nodes[at] * price)));
    return { costs, best: Math.min(...costs.flat()) };
  });
  const hidden = (row, col) => prices.every(({ costs, best }) => costs[row][col] > best * (1 + HINT) && costs[row][col] < Infinity);

  const next = random(11);
  const picked = [];
  while (picked.length < COLS * ROWS) {
    const [row, col] = [Math.floor(next() * steel.length), Math.floor(next() * depths.length)];
    if (hidden(row, col)) picked.push(draw(trusses[row], col / (depths.length - 1)));
  }

  const [w, h] = [(WIDTH - 2 * MARGIN) / COLS, (HEIGHT - 2 * MARGIN) / ROWS];
  const placed = picked.map((roof, at) => {
    const [x, y] = [MARGIN + w * ((at % COLS) + 0.5), MARGIN + h * (Math.floor(at / COLS) + 0.4)];
    return `<g transform="translate(${x.toFixed(1)} ${y.toFixed(1)})">${roof}</g>`;
  });
  return svg(`<g fill="none" stroke-linecap="round" stroke-linejoin="round">${placed.join("")}</g>`);
}

/** One roof around the origin, `share` of the way from its shallowest to its deepest. */
function draw({ shallow, deep, top, bottom, web, supports }, share) {
  const at = (index) => (shallow[index] + (deep[index] - shallow[index]) * share) / 100;
  const see = (x, y, z) => {
    const [east, north] = [x - 20, y - 15];
    const across = east * Math.cos(TURN) - north * Math.sin(TURN);
    const away = east * Math.sin(TURN) + north * Math.cos(TURN);
    return `${(across * SCALE).toFixed(1)},${((-z * Math.cos(TILT) - away * Math.sin(TILT)) * SCALE).toFixed(1)}`;
  };
  const node = (index, z = at(3 * index + 2)) => see(at(3 * index), at(3 * index + 1), z);
  const members = (ends) => ends.flatMap((end, i) => (i % 2 ? [] : `M${node(end)}L${node(ends[i + 1])}`)).join("");
  return (
    `<path d="${supports.map((end) => `M${node(end)}L${node(end, GROUND)}`).join("")}" stroke="${FG}" stroke-width="3.5"/>` +
    `<path d="${members(bottom)}${members(web)}" stroke="${ACCENT}" stroke-opacity="0.45" stroke-width="1"/>` +
    `<path d="${members(top)}" stroke="${ACCENT}" stroke-width="1.6"/>`
  );
}
