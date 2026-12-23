// What a reader can change about a roof, and how the solver wants to hear it.

export type Plan = [number, number];

export type Roof = {
  /** On plan, in metres: south-west, south-east, north-west, north-east. */
  corners: [Plan, Plan, Plan, Plan];
  /** How far the middle of each edge is pushed out: south, north, west, east. */
  bulges: [number, number, number, number];
  /** Heights at the nine pins: three from west to east along the south edge, the middle, then the north. */
  heights: number[];
  /** Where each column is: how far across the roof from the west, and from the south, 0 to 1. */
  columns: Plan[];
  /** The depth's formula. */
  depth: string;
  /** In kN/m². Roofing and maintenance are on top of these, and always the same. */
  snow: number;
  windUp: number;
  windDown: number;
  /** Per kilogram, and each. */
  steelPrice: number;
  jointPrice: number;
};

/** What the engine may choose for a letter of the depth's formula. */
export type Range = { from: number; to: number };

/** One roof under the surface: what the engine chooses. */
export type Shape = {
  bays: number;
  /** One for each letter of the formula, in alphabetical order. */
  values: number[];
};

export const BAYS: Range = { from: 4, to: 16 };

/** Depths to start from. Any formula of `u`, `v`, `s` and other letters will do. */
export const DEPTHS: { name: string; formula: string; ranges: Range[] }[] = [
  { name: "Deeper over columns", formula: "a + b*(1-s)", ranges: [{ from: 0.4, to: 4 }, { from: 0, to: 4 }] },
  { name: "The same everywhere", formula: "a", ranges: [{ from: 0.4, to: 4 }] },
  { name: "Deeper between columns", formula: "a + b*s", ranges: [{ from: 0.4, to: 4 }, { from: 0, to: 4 }] },
  { name: "Deeper in the middle", formula: "a + b*16*u*(1-u)*v*(1-v)", ranges: [{ from: 0.4, to: 4 }, { from: 0, to: 4 }] },
];

/** For a letter that isn't in any of those. */
export const ANY: Range = { from: 0, to: 4 };

/** A first guess to start from, about what you'd draw without thinking: every depth is `a` alone at first. */
export const FIRST = { bays: 10, a: 2 };

/** A round step that cuts a range into sixty or more. */
export function stepOf({ from, to }: Range): number {
  const most = (to - from) / 60;
  return [1, 0.5, 0.1, 0.05, 0.01, 0.005].find((step) => step <= most) ?? most;
}

/** Everything the engine chooses, each as its low, high and step in turn. */
export const forEngine = (ranges: Range[]) =>
  Float64Array.from([BAYS.from, BAYS.to, 1, ...ranges.flatMap((range) => [range.from, range.to, stepOf(range)])]);

const COLUMNS_IN = 0.3;
const inset: Plan[] = [
  [COLUMNS_IN, COLUMNS_IN],
  [1 - COLUMNS_IN, COLUMNS_IN],
  [COLUMNS_IN, 1 - COLUMNS_IN],
  [1 - COLUMNS_IN, 1 - COLUMNS_IN],
];

const plain: Roof = {
  corners: [
    [0, 0],
    [40, 0],
    [0, 30],
    [40, 30],
  ],
  bulges: [0, 0, 0, 0],
  heights: [0, 0, 0, 0, 0, 0, 0, 0, 0],
  columns: inset,
  depth: "a + b*(1-s)",
  snow: 0.5,
  windUp: 0.8,
  windDown: 0.4,
  steelPrice: 4,
  jointPrice: 150,
};

/** Roofs to start from. The first is the one the post talks about. */
export const ROOFS: { id: string; name: string; roof: Roof }[] = [
  { id: "canopy", name: "Canopy", roof: { ...plain, heights: [5, 2.5, 0, 2.5, 2.5, 2.5, 0, 2.5, 5] } },
  {
    id: "dome",
    name: "Dome",
    roof: {
      ...plain,
      heights: [0, 0, 0, 0, 3, 0, 0, 0, 0],
      columns: [0.1, 0.5, 0.9].flatMap((u): Plan[] => [
        [u, 0.1],
        [u, 0.9],
      ]),
    },
  },
  {
    id: "wave",
    name: "Wave",
    roof: {
      ...plain,
      bulges: [-3, -3, 0, 0],
      heights: [0, 4, 0, 1, 5, 1, 0, 4, 0],
      columns: [
        [0.08, 0.2],
        [0.92, 0.2],
        [0.08, 0.8],
        [0.92, 0.8],
        [0.5, 0.2],
        [0.5, 0.8],
      ],
    },
  },
  {
    id: "leaf",
    name: "Leaf",
    roof: {
      ...plain,
      corners: [
        [0, 12],
        [40, 6],
        [0, 18],
        [40, 24],
      ],
      bulges: [9, 9, 0, 0],
      heights: [0, 1, 4, 0, 2, 6, 0, 1, 4],
      columns: [
        [0.12, 0.5],
        [0.45, 0.2],
        [0.45, 0.8],
        [0.85, 0.5],
      ],
    },
  },
];

/** The nine pins, in the order of `heights`. */
export const PINS: Plan[] = [0, 0.5, 1].flatMap((v) => [0, 0.5, 1].map((u): Plan => [u, v]));

type Edge = [Plan, Plan, Plan, Plan];

/** An edge as a Bézier curve whose middle is `bulge` off the straight line, to the right of its direction. */
function edge([x0, y0]: Plan, [x1, y1]: Plan, bulge: number): Edge {
  const length = Math.hypot(x1 - x0, y1 - y0);
  // The middle of the curve goes three quarters of the way to its handles.
  const [outX, outY] = [((y1 - y0) / length) * (bulge / 0.75), (-(x1 - x0) / length) * (bulge / 0.75)];
  const handle = (t: number): Plan => [x0 + (x1 - x0) * t + outX, y0 + (y1 - y0) * t + outY];
  return [[x0, y0], handle(1 / 3), handle(2 / 3), [x1, y1]];
}

/** The roof as `RoofModel` takes it. */
export function forSolver({ corners: [sw, se, nw, ne], bulges, heights, ...rest }: Roof) {
  const [south, north, west, east] = bulges;
  return {
    ...rest,
    edges: [edge(sw, se, south), edge(nw, ne, -north), edge(sw, nw, -west), edge(se, ne, east)],
    pins: PINS.map(([u, v], at) => [u, v, heights[at]]),
  };
}
