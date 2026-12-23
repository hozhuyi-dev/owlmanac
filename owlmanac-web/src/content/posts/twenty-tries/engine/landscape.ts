import data from "../data/landscape.json";

// Every roof the figures can test, sized beforehand (see README.md). A design is a cell of this map: a
// row for its number of bays and a column for its depth.

export const DEPTHS: number[] = data.depths;
export const BAYS: number[] = data.bays;
const STEEL: (number | null)[][] = data.steel;

export type Cell = { row: number; col: number };
/** A design that was tested. Its cost is undefined if the roof can't be built. */
export type Test = Cell & { cost?: number };

/** Per kilogram of steel, in any currency: only its ratio to a joint's price moves the best design. */
const STEEL_PRICE = 4;
/** What a joint costs in each round. The best design moves with it, so a new round is a new search. */
export const JOINT_PRICES = [150, 40, 600, 80];

export function costAt({ row, col }: Cell, jointPrice: number): number | undefined {
  const steel = STEEL[row][col];
  return steel === null ? undefined : steel * STEEL_PRICE + data.nodes[row] * jointPrice;
}

/** The design nearest to this many bays and this deep. */
export function cellOf(bays: number, depth: number): Cell {
  const col = Math.round((depth - DEPTHS[0]) / (DEPTHS[1] - DEPTHS[0]));
  return { row: Math.round(bays) - BAYS[0], col };
}

export const everyCell: Cell[] = BAYS.flatMap((_, row) => DEPTHS.map((_, col) => ({ row, col })));

export function cheapest(tests: Test[]): (Test & { cost: number }) | undefined {
  const built = tests.filter((test): test is Test & { cost: number } => test.cost !== undefined);
  return built.length ? built.reduce((best, test) => (test.cost < best.cost ? test : best)) : undefined;
}

export const bestAt = (jointPrice: number) =>
  cheapest(everyCell.map((cell) => ({ ...cell, cost: costAt(cell, jointPrice) })))!;

/** "Found it": within 1% of the best there is. */
export const NEAR = 0.01;

/** How many tests it took to get within 1% of the best, or undefined if none did. */
export function testsToBest(tests: Test[], best: number): number | undefined {
  const at = tests.findIndex((test) => test.cost !== undefined && test.cost <= best * (1 + NEAR));
  return at < 0 ? undefined : at + 1;
}
