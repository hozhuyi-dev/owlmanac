import data from "@/core/roof/data/trusses.json";
import { DEPTHS } from "@/core/roof/landscape";

// The trusses the solver analysed, node for node (see core/roof), to draw rather than to calculate.

export type Point = [x: number, y: number, z: number];

/** In metres. The roof's edge is at a height of 0. */
export const LENGTH = 40;
export const WIDTH = 30;

export type Truss = {
  nodes: Point[];
  /** Members of each layer, as the nodes they join, two by two. */
  top: number[];
  bottom: number[];
  web: number[];
  /** The nodes that stand on a column. */
  supports: number[];
};

/** The truss for a row of the landscape, this deep: every node is on a line from its shallowest place to its deepest. */
export function trussOf(row: number, depth: number): Truss {
  const { shallow, deep, top, bottom, web, supports } = data[row];
  const share = (depth - DEPTHS[0]) / (DEPTHS.at(-1)! - DEPTHS[0]);
  const at = (index: number) => (shallow[index] + (deep[index] - shallow[index]) * share) / 100;
  const nodes = Array.from({ length: shallow.length / 3 }, (_, node): Point => [at(3 * node), at(3 * node + 1), at(3 * node + 2)]);
  return { nodes, top, bottom, web, supports };
}
