import { computed, shallowRef } from "vue";
import { DEPTHS, JOINT_PRICE, cellOf, costAt } from "@/core/roof/landscape";

// The roof with one number left to choose: 7 bays, and any depth from 1 m. Its tests are shared by the
// post's figures, so the reader's own carry over from the quadratic to the surface.

const BAYS_FIXED = 7;
export const FROM = 1;
export const TO = DEPTHS.at(-1)!;

export const LINE = DEPTHS.filter((depth) => depth >= FROM);
export const realCost = (depth: number) => costAt(cellOf(BAYS_FIXED, depth), JOINT_PRICE)!;

export type DepthTest = { depth: number; cost: number };

const START = [1, 1.75, 2.5, 3.25, 4];
const tested = (depth: number): DepthTest => ({ depth, cost: realCost(depth) });

export const MOST_TESTS = 20;
const tests = shallowRef<DepthTest[]>(START.map(tested));

export function useDepthTests() {
  return {
    tests,
    full: computed(() => tests.value.length >= MOST_TESTS),
    untouched: computed(() => tests.value.length === START.length),
    test(depth: number) {
      if (tests.value.length >= MOST_TESTS || tests.value.some((test) => test.depth === depth)) return;
      tests.value = [...tests.value, tested(depth)];
    },
    startAgain() {
      tests.value = START.map(tested);
    },
  };
}
