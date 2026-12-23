// What the engine chooses about a roof, and how it wants to hear it.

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
