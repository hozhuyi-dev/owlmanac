import { describe, expect, it } from "vitest";
import { cheapestOf, rangeOf, say, type Test } from "./words";

const test = (cost?: number, use?: number): Test => ({ design: [], outcome: { cost, uses: use === undefined ? {} : { limit: use } } });

describe("numbers of any size", () => {
  it.each([
    [264.3568, "264.4"],
    [92147.9, "92,148"],
    [-284.85, "−284.9"],
    [0, "0"],
    [0.05, "0.05"],
    [0.0000123, "1.23e−5"],
    [3.2e12, "3.20e+12"],
  ])("says %d as %s", (value, text) => expect(say(value)).toBe(text));
});

describe("the cheapest", () => {
  it("is one that can be done, within every limit", () => {
    expect(cheapestOf([test(), test(5, 0.9), test(1, 1.2), test(4, 1)])).toBe(3);
    expect(cheapestOf([test(), test(1, 1.2)])).toBeUndefined();
  });
});

describe("the costs drawn", () => {
  it("go from the cheapest to the middle of the first designs, and stay there", () => {
    const first = [test(10), test(1000), test(20)];
    const [, top] = rangeOf(first, 3)!;
    expect(top).toBe(20);
    expect(rangeOf([...first, test(5000)], 3)![1]).toBe(20);
  });

  it("have some height even when every cost is the same", () => {
    const [low, top] = rangeOf([test(7), test(7)], 3)!;
    expect(low).toBeLessThan(top);
  });

  it("are unknown until there's a cost", () => expect(rangeOf([test()], 3)).toBeUndefined());
});
