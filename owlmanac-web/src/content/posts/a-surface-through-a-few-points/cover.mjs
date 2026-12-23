// The cover (npm run covers): random curves that all meet the same five tests, as in the second figure.
// The tests are made up, so the cover says nothing about the roof.
import fs from "node:fs";
import { ACCENT, BG, FG, HEIGHT, WIDTH, svg } from "../../../../scripts/cover-kit.mjs";
import init, { curves } from "../../../wasm/next-guess/next_guess_wasm.js";

const COUNT = 60;
const POINTS = 161;
const LENGTH = 0.16;
const TESTS = [0.1, 0.3, 0.46, 0.74, 0.92];
const VALUES = [0.9, -0.35, -0.6, 0.5, -0.1];

export default async function cover() {
  await init({ module_or_path: fs.readFileSync(new URL("../../../wasm/next-guess/next_guess_wasm_bg.wasm", import.meta.url)) });
  const asked = Float64Array.from({ length: POINTS }, (_, at) => at / (POINTS - 1));
  const drawn = curves(0, 1, LENGTH, Float64Array.from(TESTS), Float64Array.from(VALUES), asked, COUNT, 5);
  const place = (x, height) => `${(x * WIDTH).toFixed(1)},${(HEIGHT * (0.5 - height * 0.2)).toFixed(1)}`;
  const lines = Array.from({ length: COUNT }, (_, curve) => {
    const path = [...asked].map((x, at) => place(x, drawn[curve * POINTS + at])).join("L");
    return `<path d="M${path}" fill="none" stroke="${ACCENT}" stroke-opacity="0.5" stroke-width="2.5"/>`;
  });
  const dots = TESTS.map((x, at) => {
    const [cx, cy] = place(x, VALUES[at]).split(",");
    return `<circle cx="${cx}" cy="${cy}" r="17" fill="${FG}" stroke="${BG}" stroke-width="7"/>`;
  });
  return svg(lines.join("") + dots.join(""));
}
