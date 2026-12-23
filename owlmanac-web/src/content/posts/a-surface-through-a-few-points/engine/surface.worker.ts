import { expose } from "comlink";
import { Engine, curves } from "@/wasm/next-guess/next_guess_wasm.js";
import { FROM, LINE, TO, type DepthTest } from "@/core/roof/depth-line";
import { BAYS, DEPTHS, JOINT_PRICE, bestAt, cellOf, costAt, everyCell, type Test } from "@/core/roof/landscape";
import { median } from "@/core/roof/race";
import { ROOF, alongDepth, everyGuess, ready, type Guess } from "@/core/roof/searches";
import { DISH_TERMS, dish } from "./quadratic";

/** Tests this many spread-out roofs, and gives the surface through them. */
function spreadOut(engine: Engine, count: number): Test[] {
  const tests: Test[] = [];
  while (tests.length < count) {
    const design = engine.ask();
    if (!design) break;
    const cell = cellOf(design[0], design[1]);
    const cost = costAt(cell, JOINT_PRICE);
    engine.tell(design, cost);
    tests.push({ ...cell, cost });
  }
  return tests;
}

/**
 * A quadratic through the same tests, given the same help the surface gets: costs above the middle one
 * are squeezed, or the dearest few roofs would bend it out of all use.
 */
function quadraticGuesses(tests: Test[]): number[] | undefined {
  const built = tests.filter((test): test is Test & { cost: number } => test.cost !== undefined);
  if (built.length < DISH_TERMS) return undefined;
  const costs = built.map((test) => test.cost).toSorted((a, b) => a - b);
  const middle = costs[Math.floor(costs.length / 2)];
  const unit = middle - costs[0] || 1;
  const squeeze = (cost: number) => (cost > middle ? Math.log1p((cost - middle) / unit) : (cost - middle) / unit);
  const release = (height: number) => middle + unit * (height > 0 ? Math.expm1(height) : height);
  const across = (value: number, count: number) => (2 * value) / (count - 1) - 1;
  const at = ({ row, col }: { row: number; col: number }): [number, number] => [
    across(row, BAYS.length),
    across(col, DEPTHS.length),
  ];
  const guess = dish(
    built.map(at),
    built.map((test) => squeeze(test.cost)),
  );
  return everyCell.map((cell) => release(guess(...at(cell))));
}

/** How good each picture is after this many tests, over many sets of them. Shares of the real cost. */
export type Accuracy = {
  tests: number;
  /** How far off a typical guess is. */
  surface: number;
  quadratic: number;
  /** How far over the best the roof that looks cheapest really is. */
  surfacePick: number;
  quadraticPick: number;
  /** The share of roofs whose cost is where the surface was 95% sure it would be. */
  within: number;
};

const api = {
  /** The surface along the depth, at every depth of `LINE`. */
  async along(tests: DepthTest[]): Promise<Guess[]> {
    await ready;
    return alongDepth(tests);
  },

  /** Random curves along the depth that meet the tests. `length` is how far a test's word carries, in metres. */
  async curves(tests: DepthTest[], mean: number, spread: number, length: number, count: number): Promise<number[][]> {
    await ready;
    const scale = (depth: number) => (depth - FROM) / (TO - FROM);
    const flat = curves(
      mean,
      spread,
      length / (TO - FROM),
      Float64Array.from(tests, (test) => scale(test.depth)),
      Float64Array.from(tests, (test) => test.cost),
      Float64Array.from(LINE, scale),
      count,
      1,
    );
    return Array.from({ length: count }, (_, at) => [...flat.subarray(at * LINE.length, (at + 1) * LINE.length)]);
  },

  /** The surface over every roof, through the first `count` of `most` spread-out tests. */
  async picture(count: number, most: number, seed: number): Promise<{ tests: Test[]; guesses: Guess[] }> {
    await ready;
    const engine = new Engine(ROOF, seed, most);
    try {
      const tests = spreadOut(engine, count);
      return { tests, guesses: everyGuess(engine) };
    } finally {
      engine.free();
    }
  },

  async accuracy(count: number, sets: number): Promise<Accuracy> {
    await ready;
    const best = bestAt(JOINT_PRICE).cost;
    const real = everyCell.map((cell) => costAt(cell, JOINT_PRICE));
    const built = real.flatMap((cost, at) => (cost === undefined ? [] : [at]));
    const off = (costs: number[]) => median(built.map((at) => Math.abs(costs[at] / real[at]! - 1)));
    const pick = (costs: number[]) => real[built.reduce((a, b) => (costs[b] < costs[a] ? b : a))]! / best - 1;

    const each = Array.from({ length: sets }, (_, seed) => {
      const engine = new Engine(ROOF, seed, count);
      const tests = spreadOut(engine, count);
      const surface = everyGuess(engine);
      engine.free();
      const costs = surface.map((guess) => guess.cost);
      const quadratic = quadraticGuesses(tests);
      return {
        surface: off(costs),
        surfacePick: pick(costs),
        quadratic: quadratic && off(quadratic),
        quadraticPick: quadratic && pick(quadratic),
        within: built.filter((at) => real[at]! >= surface[at].low && real[at]! <= surface[at].high).length / built.length,
      };
    });
    const typical = (key: keyof (typeof each)[number]) =>
      median(each.map((one) => one[key]).filter((value) => value !== undefined));
    return {
      tests: count,
      surface: typical("surface"),
      quadratic: typical("quadratic"),
      surfacePick: typical("surfacePick"),
      quadraticPick: typical("quadraticPick"),
      within: typical("within"),
    };
  },
};

export type SurfaceApi = typeof api;

expose(api);
