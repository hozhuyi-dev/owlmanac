import init, { Engine, Search } from "@/wasm/next-guess/next_guess_wasm.js";
import { FROM, LINE, TO, type DepthTest } from "./depth-line";
import { BAYS, DEPTHS, cellOf, costAt, everyCell, steelIn, type Cell, type Test } from "./landscape";
import { SPREAD_OUT, type RivalId, type SurfaceId } from "./race";

// The searches themselves, and the engine's surface over the roofs. For workers only: it loads the WASM.

export const ready = init();

/** The two numbers, each as its low, high and step. */
export const ROOF = [
  [BAYS[0], BAYS.at(-1)!, 1],
  [DEPTHS[0], DEPTHS.at(-1)!, 0.05],
].flat();

/** What the surface thinks of a design. */
export type Guess = {
  cost: number;
  /** It's meant to be 95% sure the cost is between these. */
  low: number;
  high: number;
  /** The chance that it can be built, within every limit. */
  passes: number;
  /** What a test here is expected to save. Undefined until a design has passed: there's nothing to improve on. */
  saves?: number;
};

const NUMBERS = 5;

/** The guesses for these designs, their values one design after another. */
export function guessesOf(engine: Engine, designs: Float64Array): Guess[] {
  const flat = engine.estimates(designs);
  return Array.from({ length: flat.length / NUMBERS }, (_, at) => {
    const [cost, low, high, passes, saves] = flat.subarray(NUMBERS * at, NUMBERS * (at + 1));
    return { cost, low, high, passes, saves: Number.isNaN(saves) ? undefined : saves };
  });
}

const everyDesign = Float64Array.from(everyCell.flatMap(({ row, col }) => [BAYS[row], DEPTHS[col]]));
export const everyGuess = (engine: Engine) => guessesOf(engine, everyDesign);

/** The surface along the depth, at every depth of `LINE`. */
export function alongDepth(tests: DepthTest[]): Guess[] {
  const engine = new Engine([FROM, TO, 0.05], 1, 1);
  try {
    for (const { depth, cost } of tests) engine.tell(Float64Array.of(depth), cost);
    return guessesOf(engine, Float64Array.from(LINE));
  } finally {
    engine.free();
  }
}

const indexOf = ({ row, col }: Cell) => row * DEPTHS.length + col;

/** Rules that look at the engine's surface and no further: each tests the roof that scores highest. */
const RULES: Record<SurfaceId, ((guess: Guess) => number) | undefined> = {
  engine: undefined,
  cheapest: (guess) => -guess.cost,
  doubt: (guess) => guess.high - guess.low,
};

export type Conditions = {
  jointPrice: number;
  /** The most the steel may weigh, in kilograms, if there's a limit. */
  mostSteel?: number;
};

/** One step of a search that uses the engine's surface: what it saw, and the roof it chose to test. */
export type Step = {
  test: Test;
  /** Undefined for the first tests, which are only spread out, and when nobody's looking. */
  guesses?: Guess[];
  /** Whether the engine would have stopped instead. */
  settled: boolean;
};

/**
 * A search by the engine, or by a simpler rule on its surface, a step at a time. What the engine saw takes
 * longer to work out than what it chose, so it's only told on asking: `looking`.
 */
export function* steps(
  method: SurfaceId,
  seed: number,
  { jointPrice, mostSteel }: Conditions,
  looking = false,
): Generator<Step> {
  const rule = RULES[method];
  const engine = new Engine(ROOF, seed, SPREAD_OUT);
  const tested = new Set<number>();
  try {
    for (;;) {
      const looks = (looking || rule) && tested.size >= SPREAD_OUT;
      const guesses = looks ? everyGuess(engine) : undefined;
      let cell: Cell | undefined;
      if (rule && guesses) {
        const scores = guesses.map(rule);
        const left = everyCell.map((_, at) => at).filter((at) => !tested.has(at));
        cell = everyCell[left.reduce((a, b) => (scores[b] > scores[a] ? b : a))];
      } else {
        const design = engine.ask();
        cell = design && cellOf(design[0], design[1]);
      }
      if (!cell) return;
      const cost = costAt(cell, jointPrice);
      yield { test: { ...cell, cost }, guesses, settled: engine.settled() };
      const uses = mostSteel && cost !== undefined ? Float64Array.of(steelIn(cell)! / mostSteel) : undefined;
      engine.tell(Float64Array.of(BAYS[cell.row], DEPTHS[cell.col]), cost, uses);
      tested.add(indexOf(cell));
    }
  } finally {
    engine.free();
  }
}

/** The roofs one of the usual ways tests, in order. A grid needs to know how many beforehand. */
export function search(method: RivalId, seed: number, tests: number, jointPrice: number): Test[] {
  const done: Test[] = [];
  const search = new Search(method, ROOF, seed, tests);
  try {
    while (done.length < tests) {
      const design = search.ask();
      if (!design) break;
      const cell = cellOf(design[0], design[1]);
      const cost = costAt(cell, jointPrice);
      search.tell(design, cost);
      done.push({ ...cell, cost });
    }
  } finally {
    search.free();
  }
  return done;
}
