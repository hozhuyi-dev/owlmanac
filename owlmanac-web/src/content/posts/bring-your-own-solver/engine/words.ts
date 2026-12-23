import type { Outcome, Problem } from "./python";

/** One test: the design, and what became of it. */
export type Test = { design: number[]; outcome: Outcome };

const exact = new Intl.NumberFormat("en", { maximumSignificantDigits: 4 });
const whole = new Intl.NumberFormat("en", { maximumFractionDigits: 0 });

/** A number of any size, in about four digits, with a proper minus. */
export function say(value: number): string {
  const size = Math.abs(value);
  const text = size >= 1000 && size < 1e9 ? whole.format(value) : size && (size >= 1e9 || size < 1e-3) ? value.toExponential(2) : exact.format(value);
  return text.replace("-", "−");
}

export const passes = ({ outcome: { cost, uses = {} } }: Test) => cost !== undefined && Object.values(uses).every((use) => use <= 1);

export function cheapestOf(tests: Test[]): number | undefined {
  let best: number | undefined;
  tests.forEach((test, at) => {
    if (passes(test) && (best === undefined || test.outcome.cost! < tests[best].outcome.cost!)) best = at;
  });
  return best;
}

/**
 * The costs worth drawing: from the cheapest to the middle one of the `spread` designs that came first, which
 * were tested before the engine knew anything. The top stays put once those are done.
 */
export function rangeOf(tests: Test[], spread: number): [number, number] | undefined {
  const costs = (some: Test[]) => some.flatMap(({ outcome: { cost } }) => cost ?? []);
  const known = costs(tests);
  if (!known.length) return undefined;
  const first = costs(tests.slice(0, spread)).sort((a, b) => a - b);
  const cheapest = cheapestOf(tests);
  const low = cheapest === undefined ? Math.min(...known) : tests[cheapest].outcome.cost!;
  const middle = first.length ? first[Math.floor(first.length / 2)] : Math.max(...known);
  const size = middle > low ? middle - low : Math.abs(low) / 10 || 1;
  return [low - 0.15 * size, low + size];
}

export const sayProblem = ({ problem, line }: Problem) => `${line ? `Line ${line}: ` : ""}${problem}`;
