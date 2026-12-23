// Python, with the reader's code in it. The worker runs it in the browser, and the tests and the post's data
// run it in Node, so what's tested is what readers get.
import { loadPyodide } from "pyodide";

export type Ranged = { name: string; from: number; to: number; step: number; whole: boolean };

/** What's wrong with the reader's code, and on which line, if it's on one. */
export type Problem = { problem: string; line?: number | null };

/** What reading the code found. */
export type Opened = { ranges: Ranged[] } | Problem;

/** What one test found: nothing at all if the design can't be done. */
export type Outcome = { cost?: number; uses?: Record<string, number> };

/** One of the ready-made roofs, tested: its answer is JSON, as Python wants it. */
export type SolveRoof = (roof: string, bays: number, depth: string, letters: string) => string;

export type Python = {
  /** Fetches the packages the code imports, and runs it once. */
  load(source: string): Promise<Opened>;
  test(design: ArrayLike<number>): Outcome | Problem;
  offerRoofs(solve: SolveRoof): void;
};

/** `harness` is harness.py's text. `indexURL` is where Python itself comes from: by default, beside `pyodide`. */
export async function startPython(harness: string, indexURL?: string): Promise<Python> {
  const pyodide = await loadPyodide({ indexURL });
  const own = pyodide.toPy({ __name__: "harness" });
  pyodide.runPython(harness, { globals: own, filename: "harness.py" });
  const [load, test, offerRoofs] = ["load", "test", "offer_roofs"].map((name) => own.get(name));
  return {
    async load(source) {
      await pyodide.loadPackagesFromImports(source);
      return JSON.parse(load(source));
    },
    test: (design) => JSON.parse(test(JSON.stringify(Array.from(design)))),
    offerRoofs,
  };
}
