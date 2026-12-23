import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import startEngine, { Engine } from "@/wasm/next-guess/next_guess_wasm.js";
import { EXAMPLES } from "./examples";
import harness from "./harness.py?raw";
import { startPython, type Outcome, type Python } from "./python";
import { cheapestOf, type Test } from "./words";

let python: Python;
beforeAll(async () => {
  python = await startPython(harness);
  await startEngine({ module_or_path: readFileSync("src/wasm/next-guess/next_guess_wasm_bg.wasm") });
}, 60_000);

const code = (cost: string, ranges = '{"x": (0, 1)}') => `ranges = ${ranges}\n\ndef cost(x):\n    ${cost}\n`;

describe("reading the code", () => {
  it("answers with each number's range", async () => {
    expect(await python.load(code("return x", '{"x": (1, 9, 2)}'))).toEqual({ ranges: [{ name: "x", from: 1, to: 9, step: 2, whole: true }] });
  });

  it.each([
    ["ranges = {", /never closed/, 1],
    ["x = 1", /no ranges/, undefined],
    ['ranges = {"x": (0, 1)}', /no function called cost/, undefined],
    [code("return x", '{"y": (0, 1)}'), /cost doesn't take the numbers in ranges/, undefined],
    [code("return x", '{"x": (1, 0)}'), /to a larger one/, undefined],
    [code("return x", '{"x": 5}'), /should be \(from, to\)/, undefined],
    [code("return x", '{"x": (0, 1, 5)}'), /step/, undefined],
    ["\nimport nothing_like_it", /No module named/, 2],
  ])("says what's wrong with %j", async (source, problem, line) => {
    const read = (await python.load(source)) as { problem: string; line?: number | null };
    expect(read.problem).toMatch(problem);
    expect(read.line ?? undefined).toBe(line);
  });
});

describe("one test", () => {
  const test = async (source: string, design: number[]) => {
    expect(await python.load(source)).toHaveProperty("ranges");
    return python.test(design);
  };

  it("takes a cost alone, or with how much of each limit it uses", async () => {
    expect(await test(code("return 2 * x"), [0.5])).toEqual({ cost: 1, uses: {} });
    expect(await test(code('return x, {"sag": 0.8}'), [0.5])).toEqual({ cost: 0.5, uses: { sag: 0.8 } });
    expect(await test(code("return x, [0.8, 2]"), [0.5])).toEqual({ cost: 0.5, uses: { "limit 1": 0.8, "limit 2": 2 } });
  });

  it("takes None, and a cost that isn't a number, as a design that can't be done", async () => {
    expect(await test(code("return None"), [0.5])).toEqual({});
    expect(await test(code('return float("nan")'), [0.5])).toEqual({});
  });

  it("gives whole numbers as whole, and others without the last digits' noise", async () => {
    expect(await test(code('return len("a" * x)', '{"x": (1, 9, 1)}'), [3])).toMatchObject({ cost: 3 });
    expect(await test(code("return x"), [0.1 + 0.2])).toMatchObject({ cost: 0.3 });
  });

  it("says where the code broke, or what it shouldn't have returned", async () => {
    expect(await test(code("return 1 / (x - x)"), [0.5])).toMatchObject({ problem: "ZeroDivisionError: division by zero", line: 4 });
    expect(await test(code('return "dear"'), [0.5])).toMatchObject({ problem: "The cost should be a number, and it's a str." });
  });

  it("wants the same limits every time", async () => {
    await test(code('return x, {"a" if x > 0.5 else "b": 1}'), [0.7]);
    expect(python.test([0.2])).toMatchObject({ problem: expect.stringMatching(/same limits/) });
  });

  it("can ask for a roof", async () => {
    python.offerRoofs((roof, bays, depth, letters) => JSON.stringify({ steel: bays, roof, depth, letters: JSON.parse(letters) }));
    const roof = 'from roofs import truss\nranges = {"x": (1, 9, 1)}\ncost = lambda x: truss("dome", x, "a", a=2)["steel"]';
    expect(await test(roof, [7])).toMatchObject({ cost: 7 });
  });
});

describe("the examples", () => {
  // By hand: a can as tall as it's wide. By trying all 11,041: 114 loaves at 4.70. By SciPy: 28.6352.
  it.each([
    ["can", 20, 3 * Math.cbrt(2 * Math.PI * 330 ** 2), 0.0001],
    ["bakery", 20, -284.8474, 0.0001],
    ["bracket", 60, 28.6352, 0.01],
    ["yours", 20, 7, 0.001],
  ])("%s: the engine finds its best within %i tests", async (id, most, best, close) => {
    const opened = await python.load(EXAMPLES.find((example) => example.id === id)!.source);
    if ("problem" in opened) throw new Error(opened.problem);
    const engine = new Engine(Float64Array.from(opened.ranges.flatMap(({ from, to, step }) => [from, to, step])), 0, 2 * opened.ranges.length + 1);
    const tests: Test[] = [];
    while (tests.length < most) {
      const design = engine.ask()!;
      const outcome = python.test(design) as Outcome;
      engine.tell(design, outcome.cost, Float64Array.from(Object.values(outcome.uses!)));
      tests.push({ design: [...design], outcome });
    }
    const found = tests[cheapestOf(tests)!].outcome.cost!;
    expect(found).toBeGreaterThan(best - 0.0001 * Math.abs(best));
    expect(found).toBeLessThan(best + close * Math.abs(best));
  }, 60_000);
});
