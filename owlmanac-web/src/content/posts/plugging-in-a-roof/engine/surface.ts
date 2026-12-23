import type { Plan } from "@/core/roof/roofs";

// The roof's surface as the solver hands it over: a grid of points, straight between them. Fine enough to
// draw, and to tell where on the roof a finger is.

/** The grid has one more point than this each way. */
export const STEPS = 24;

export type Point = [number, number, number];
/** x, y and z in turn, northwards first, then eastwards. */
export type Surface = Float32Array;

export const pointAt = (surface: Surface, i: number, j: number): Point => {
  const at = 3 * (i * (STEPS + 1) + j);
  return [surface[at], surface[at + 1], surface[at + 2]];
};

/** The place `u` of the way across the roof from the west, and `v` from the south. */
export function placeOn(surface: Surface, [u, v]: Plan): Point {
  const cell = (t: number) => Math.min(STEPS - 1, Math.max(0, Math.floor(t * STEPS)));
  const [i, j] = [cell(u), cell(v)];
  const [s, t] = [u * STEPS - i, v * STEPS - j];
  const corners = [pointAt(surface, i, j), pointAt(surface, i + 1, j), pointAt(surface, i, j + 1), pointAt(surface, i + 1, j + 1)];
  const weights = [(1 - s) * (1 - t), s * (1 - t), (1 - s) * t, s * t];
  return [0, 1, 2].map((axis) => corners.reduce((sum, corner, at) => sum + weights[at] * corner[axis], 0)) as Point;
}

/** Which place is at this x and y, as `u` and `v`, looking from `near`. Off the roof, the nearest edge or so. */
export function placeUnder(surface: Surface, [x, y]: Plan, near: Plan): Plan {
  const clamp = (t: number) => Math.min(1, Math.max(0, t));
  const TINY = 1e-3;
  let [u, v] = near;
  for (let round = 0; round < 20; round++) {
    const here = placeOn(surface, [u, v]);
    // How the point moves with each of `u` and `v`, measured inwards from an edge.
    const [du, dv] = [u > 0.5 ? -TINY : TINY, v > 0.5 ? -TINY : TINY];
    const east = placeOn(surface, [u + du, v]).map((value, axis) => (value - here[axis]) / du);
    const north = placeOn(surface, [u, v + dv]).map((value, axis) => (value - here[axis]) / dv);
    const determinant = east[0] * north[1] - east[1] * north[0];
    if (Math.abs(determinant) < 1e-6) break;
    const [dx, dy] = [x - here[0], y - here[1]];
    const next: Plan = [
      clamp(u + (dx * north[1] - dy * north[0]) / determinant),
      clamp(v + (dy * east[0] - dx * east[1]) / determinant),
    ];
    const moved = Math.hypot(next[0] - u, next[1] - v);
    [u, v] = next;
    if (moved < 1e-5) break;
  }
  return [u, v];
}
