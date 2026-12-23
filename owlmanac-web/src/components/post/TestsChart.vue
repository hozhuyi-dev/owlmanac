<script lang="ts">
/** A test's cost, if it has one, and whether it's a design that can be used. */
export type Charted = { cost?: number; passes: boolean };
</script>

<script setup lang="ts">
import * as Plot from "@observablehq/plot";
import { computed, ref } from "vue";
import { usePlot } from "@/core/plot/use-plot";

// What each test of a search costs, as they come in, and the cheapest so far. Tapping the chart goes back to
// any of them: over it lies a slider nobody sees, so a finger, a mouse and the arrow keys all work.
const props = defineProps<{
  tests: Charted[];
  /** How many tests there's room for. */
  most: number;
  /** The costs it shows. Anything outside stays at the edge. Without it, there's no scale. */
  range?: [number, number];
  /** What the reader's own design costs. */
  yours?: number;
  running: boolean;
}>();
const chosen = defineModel<number>({ required: true });

const HEIGHT = 100;
const [LEFT, RIGHT] = [36, 8];
const short = new Intl.NumberFormat("en", { notation: "compact", maximumSignificantDigits: 3 });
const long = new Intl.NumberFormat("en", { maximumSignificantDigits: 5 });

const el = ref<HTMLElement | null>(null);
usePlot(
  el,
  (width) => {
    const [low, top] = props.range ?? [0, 1];
    let cheapest = Infinity;
    const rows = props.tests.map(({ cost, passes }, at) => {
      if (passes) cheapest = Math.min(cheapest, cost ?? Infinity);
      return { test: at + 1, cost: cost ?? top, passes, cheapest };
    });
    return Plot.plot({
      width,
      height: HEIGHT,
      marginLeft: LEFT,
      marginRight: RIGHT,
      marginTop: 8,
      marginBottom: 20,
      x: {
        domain: [1, props.most],
        ticks: [1, ...Array.from({ length: Math.floor(props.most / 20) }, (_, at) => 20 * (at + 1))],
        tickSize: 3,
        tickFormat: (test: number) => (test === 1 ? "Test 1" : String(test)),
        label: null,
      },
      // A dear design stays at the top edge, and so does the line.
      y: { domain: [low, top], clamp: true, ticks: props.range ? 3 : [], tickSize: 3, tickFormat: (cost: number) => short.format(cost), grid: true, label: null },
      marks: [
        props.yours && Plot.ruleY([props.yours], { strokeDasharray: "4 3", strokeOpacity: 0.6 }),
        Plot.line(
          rows.filter((row) => Number.isFinite(row.cheapest)),
          { x: "test", y: "cheapest", curve: "step-after", stroke: "var(--accent)", strokeWidth: 2 },
        ),
        Plot.dot(
          rows.filter((row) => row.passes),
          { x: "test", y: "cost", r: 2.5, fill: "currentColor", fillOpacity: 0.7 },
        ),
        Plot.dot(
          rows.filter((row) => !row.passes),
          { x: "test", y: "cost", r: 3, symbol: "times", stroke: "var(--danger)" },
        ),
        Plot.dot(
          rows.filter((row) => row.test === chosen.value + 1),
          { x: "test", y: "cost", r: 6, stroke: "var(--accent)", strokeWidth: 2 },
        ),
        // Last, with an edge around it, as dots may lie under it.
        props.yours &&
          Plot.text([props.yours], {
            y: (cost: number) => cost,
            frameAnchor: "right",
            textAnchor: "end",
            dy: -6,
            text: () => "Yours",
            fill: "currentColor",
            stroke: "var(--bg)",
            strokeWidth: 4,
          }),
      ],
    });
  },
  [() => props.tests, () => props.range, () => props.most, () => props.yours, chosen],
);

function pick(event: Event) {
  const input = event.target as HTMLInputElement;
  const test = Math.min(props.tests.length, input.valueAsNumber);
  input.valueAsNumber = test;
  if (test - 1 !== chosen.value) chosen.value = test - 1;
}
const spoken = computed(() => {
  const test = props.tests[chosen.value];
  const cost = test?.cost === undefined ? "can't be done" : long.format(test.cost);
  return `Test ${chosen.value + 1}: ${cost}${test?.cost !== undefined && !test.passes ? ", over a limit" : ""}`;
});
</script>

<template>
  <div class="tests">
    <div ref="el" class="chart" :style="{ '--chart-height': `${HEIGHT}px` }" />
    <input
      type="range"
      min="1"
      :max="most"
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
