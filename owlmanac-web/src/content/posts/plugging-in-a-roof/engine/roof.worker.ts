import { expose } from "comlink";
import startEngine, { Engine } from "@/wasm/next-guess/next_guess_wasm.js";
import { forSolver, type Roof } from "@/core/roof/roofs";
import { forEngine, type Range, type Shape } from "./roof";
import { STEPS } from "./surface";
import startSolver, { RoofModel, type Tested } from "@/wasm/space-truss/space_truss_wasm.js";

// Where the two meet: an engine that has never heard of roofs, and a solver that has never heard of engines.
const ready = Promise.all([startEngine(), startSolver()]);

/** The truss before anyone knows what tubes it needs. */
export type Truss = {
  /** x, y and z in turn, in metres. */
  nodes: Float32Array;
  /** The two nodes each member joins. */
  ends: Uint32Array;
  /** Each member's layer: 0 top, 1 bottom, 2 web. */
  layers: Uint8Array;
  /** The node on each column. */
  supports: Uint32Array;
};

export type Failure = "folds" | "weak" | "sags" | "crowded" | "depthless" | "unsettled";

/** What a test found. */
export type Found =
  | {
      cost: number;
      /** In kilograms. */
      steel: number;
      joints: number;
      /** How many times the truss was analysed. */
      analyses: number;
      /** Each member's tube, in millimetres across. */
      diameters: Float32Array;
      /** Each member's largest force in kN, positive when it's stretched. */
      forces: Float32Array;
      failure?: undefined;
    }
  | { cost?: undefined; failure: Failure; weakMember?: number };

/** A roof as it stands, before a test. `problem` says what's wrong with its formula, if anything is. */
export type Look = { surface: Float32Array; letters: string; truss?: Truss } | { problem: string };

/** One test of a search. `settled` is whether the engine would sooner have stopped. */
export type SearchStep = { shape: Shape; truss?: Truss; found: Found; settled: boolean };

/** The most letters a formula may have: with more, the engine needs more tests than anyone would watch. */
const MOST_LETTERS = 4;

function layout(model: RoofModel, { bays, values }: Shape): Truss | undefined {
  const truss = model.layout(bays, Float64Array.from(values));
  if (!truss) return undefined;
  try {
    return { nodes: truss.nodes(), ends: truss.ends(), layers: truss.layers(), supports: truss.supports() };
  } finally {
    truss.free();
  }
}

function read(tested: Tested): Found {
  try {
    const cost = tested.cost();
    if (cost === undefined) return { failure: tested.failure() as Failure, weakMember: tested.weakMember() };
    return {
      cost,
      steel: tested.steel()!,
      joints: tested.joints()!,
      analyses: tested.analyses()!,
      diameters: tested.diameters(),
      forces: tested.forces(),
    };
  } finally {
    tested.free();
  }
}

const api = {
  /** The roof and one truss under it, quick enough to follow a finger. Letters without a value get 0. */
  async look(roof: Roof, { bays, values }: Shape): Promise<Look> {
    await ready;
    let model: RoofModel;
    try {
      model = new RoofModel(forSolver(roof));
    } catch (error) {
      return { problem: error instanceof Error ? error.message : String(error) };
    }
    try {
      const letters = model.letters();
      if (letters.length > MOST_LETTERS) return { problem: `it can have ${MOST_LETTERS} letters to choose at most` };
      const all = Array.from(letters, (_, at) => values[at] ?? 0);
      return { surface: model.surface(STEPS), letters, truss: layout(model, { bays, values: all }) };
    } finally {
      model.free();
    }
  },

  /** One test: size every member and add up the bill. */
  async test(roof: Roof, { bays, values }: Shape): Promise<Found> {
    await ready;
    const model = new RoofModel(forSolver(roof));
    try {
      return read(model.test(bays, Float64Array.from(values)));
    } finally {
      model.free();
    }
  },

  /**
   * The whole search. It starts by testing the reader's own shape, so it can't end up with anything worse.
   * `report` hears of every test after that, and answers whether to go on.
   */
  async search(
    roof: Roof,
    ranges: Range[],
    yours: Shape,
    seed: number,
    most: number,
    report: (step: SearchStep) => Promise<boolean>,
  ): Promise<void> {
    await ready;
    const solver = new RoofModel(forSolver(roof));
    const engine = new Engine(forEngine(ranges), seed, 2 * (ranges.length + 1) + 1);
    const test = ({ bays, values }: Shape) => {
      const found = read(solver.test(bays, Float64Array.from(values)));
      engine.tell(Float64Array.of(bays, ...values), found.cost);
      return found;
    };
    try {
      test(yours);
      for (let tests = 0; tests < most; tests++) {
        const design = engine.ask();
        if (!design) return;
        const settled = engine.settled();
        const [bays, ...values] = design;
        const shape = { bays, values };
        if (!(await report({ shape, found: test(shape), truss: layout(solver, shape), settled }))) return;
      }
    } finally {
      engine.free();
      solver.free();
    }
  },
};

export type RoofApi = typeof api;

expose(api);
