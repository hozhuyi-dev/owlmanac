import type { Plan } from "@/core/roof/roofs";
import type { Failure } from "./roof.worker";

// What the haunt calls things and says about them, and where a column may stand.

export const thousands = (value: number) => Math.round(value).toLocaleString("en-GB");

/** In metres. */
export const HIGHEST = 8;

/** Which corner or edge a pin is on, if either: the middle one is on neither. Pins are three to a row. */
export function pinParts(pin: number): { corner?: number; edge?: number } {
  const corner = [0, 2, 6, 8].indexOf(pin);
  const edge = [1, 7, 3, 5].indexOf(pin);
  return { corner: corner < 0 ? undefined : corner, edge: edge < 0 ? undefined : edge };
}

export function pinName(pin: number): string {
  const { corner, edge } = pinParts(pin);
  if (corner !== undefined) return `Corner ${corner + 1}`;
  return edge === undefined ? "The middle" : `Edge ${edge + 1}`;
}

export const MOST_COLUMNS = 8;
/** Columns keep this far from the roof's edge, as a share of the roof. */
export const NEAR_EDGE = 0.03;
/** ... and this far from each other: the roof is about 40 by 30 m, so about 2 m. */
const APART = 0.06;

const away = (a: Plan, b: Plan) => Math.hypot(a[0] - b[0], a[1] - b[1]);

export const mayStand = (columns: Plan[], column: number, to: Plan) =>
  columns.every((other, at) => at === column || away(other, to) >= APART);

/** The place furthest from every column, and from the edges, for a new one. */
export function roomiest(columns: Plan[]): Plan {
  const shares = Array.from({ length: 19 }, (_, at) => 0.05 * (at + 1));
  const room = (place: Plan) => Math.min(...columns.map((column) => away(column, place)), ...place.flatMap((t) => [2 * t, 2 * (1 - t)]));
  return shares.flatMap((u) => shares.map((v): Plan => [u, v])).reduce((best, place) => (room(place) > room(best) ? place : best));
}

export const WHY: Record<Failure, string> = {
  folds: "It folds up: it needs three columns, not all in a line.",
  weak: "No tube is strong enough for the red one.",
  sags: "It sags too far, however thick its tubes.",
  crowded: "It has fewer joints than columns: try more bays.",
  depthless: "Somewhere, the formula gives no number.",
  unsettled: "Its tubes never settle on a size.",
};
