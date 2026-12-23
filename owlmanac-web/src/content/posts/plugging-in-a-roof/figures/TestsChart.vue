<script setup lang="ts">
import * as Plot from "@observablehq/plot";
import { computed, ref } from "vue";
import { usePlot } from "@/core/plot/use-plot";
import { MOST_TESTS, type Test } from "../engine/use-studio";
import { thousands } from "../engine/words";

// What each roof the engine tested costs, beside the reader's own. Tapping the chart goes back to any of them:
// over it lies a slider nobody sees, so a finger, a mouse and the arrow keys all work.
const props = defineProps<{ tests: Test[]; yours?: number; running: boolean }>();
const chosen = defineModel<number>({ required: true });

const HEIGHT = 100;
const [LEFT, RIGHT] = [36, 8];
/** The scale is set by the first cost known, so it stays put as the tests come in. */
const scale = computed(() => props.yours ?? props.tests.find((test) => test.found.cost !== undefined)?.found.cost ?? 100_000);

const el = ref<HTMLElement | null>(null);
usePlot(
  el,
  (width) => {
    const top = 1.6 * scale.value;
    let cheapest = Infinity;
    const rows = props.tests.map(({ found }, at) => {
      cheapest = Math.min(cheapest, found.cost ?? Infinity);
      return { test: at + 1, cost: found.cost ?? top, built: found.cost !== undefined, cheapest };
    });
    const low = Math.min(0.75 * scale.value, 0.97 * cheapest);
    return Plot.plot({
      width,
      height: HEIGHT,
      marginLeft: LEFT,
      marginRight: RIGHT,
      marginTop: 8,
      marginBottom: 20,
      x: { domain: [1, MOST_TESTS], ticks: [1, 20, 40, 60], tickSize: 3, tickFormat: (test: number) => (test === 1 ? "Test 1" : String(test)), label: null },
      // A dear roof stays at the top edge, and so does the line.
      y: { domain: [low, top], clamp: true, ticks: 3, tickSize: 3, tickFormat: "~s", grid: true, label: null },
      marks: [
        props.yours && Plot.ruleY([props.yours], { strokeDasharray: "4 3", strokeOpacity: 0.6 }),
        Plot.line(
          rows.filter((row) => Number.isFinite(row.cheapest)),
          { x: "test", y: "cheapest", curve: "step-after", stroke: "var(--accent)", strokeWidth: 2 },
        ),
        Plot.dot(
          rows.filter((row) => row.built),
          { x: "test", y: "cost", r: 2.5, fill: "currentColor", fillOpacity: 0.7 },
        ),
        Plot.dot(
          rows.filter((row) => !row.built),
          { x: "test", y: "cost", r: 3, symbol: "times", stroke: "var(--danger)" },
        ),
        Plot.dot(
          rows.filter((row) => row.test === chosen.value + 1),
          { x: "test", y: "cost", r: 6, stroke: "var(--accent)", strokeWidth: 2 },
        ),
        // Last, with an edge around it, as dots may lie under it.
        props.yours && Plot.text([props.yours], { y: (cost: number) => cost, frameAnchor: "right", textAnchor: "end", dy: -6, text: () => "Yours", fill: "currentColor", stroke: "var(--bg)", strokeWidth: 4 }),
      ],
    });
  },
  [() => props.tests, () => props.yours, chosen],
);

function pick(event: Event) {
  const input = event.target as HTMLInputElement;
  const test = Math.min(props.tests.length, input.valueAsNumber);
  input.valueAsNumber = test;
  if (test - 1 !== chosen.value) chosen.value = test - 1;
}
const spoken = computed(() => {
  const cost = props.tests[chosen.value]?.found.cost;
  return `Test ${chosen.value + 1}: ${cost === undefined ? "can't be built" : thousands(cost)}`;
});
</script>

<template>
  <div class="tests">
    <div ref="el" class="chart" :style="{ '--chart-height': `${HEIGHT}px` }" />
    <input
      type="range"
      min="1"
      :max="MOST_TESTS"
      :value="chosen + 1"
      :disabled="running || !tests.length"
      aria-label="Go back to a test"
      :aria-valuetext="spoken"
      :style="{ left: `${LEFT}px`, right: `${RIGHT}px` }"
      @input="pick"
    />
  </div>
</template>

<style scoped>
.tests {
  position: relative;
}

.tests:has(:focus-visible) {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
  border-radius: 0.375rem;
}

input {
  position: absolute;
  inset-block: 0;
  width: auto;
  height: 100%;
  margin: 0;
  opacity: 0;
  appearance: none;
  cursor: pointer;
}

input:disabled {
  cursor: default;
}

/* No wider than a line, so a test is right where its dot is. */
input::-webkit-slider-thumb {
  width: 1px;
  height: 100%;
  appearance: none;
}

input::-moz-range-thumb {
  width: 1px;
  height: 100%;
  border: 0;
}
</style>
