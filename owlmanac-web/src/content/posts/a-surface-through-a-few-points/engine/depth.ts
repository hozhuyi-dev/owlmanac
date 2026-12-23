import { computed, shallowRef } from "vue";
import { tested, type DepthTest } from "@/core/roof/depth-line";

// The tests along the depth, shared by the post's figures, so the reader's own carry over from the
// quadratic to the surface.

const START = [1, 1.75, 2.5, 3.25, 4];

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
