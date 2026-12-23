<script setup lang="ts">
import * as Plot from "@observablehq/plot";
import { computed, onMounted, ref, watch } from "vue";
import { useTask } from "@/core/async/use-task";
import { usePlot } from "@/core/plot/use-plot";
import { surface } from "../engine/client";
import { FROM, LINE, TO, realCost } from "@/core/roof/depth-line";
import ChoiceRow from "@/components/post/ChoiceRow.vue";

// Random curves that meet the tests: how the surface's doubt comes about.
const HEIGHT = 300;
const COSTS = [65_000, 125_000];
const COUNT = 40;
/** What's expected before any test: about this much, give or take. */
const [MEAN, SPREAD] = [94_000, 10_000];
/** In this order, each test lands where the curves most disagree. */
const TESTS = [2.5, 1, 4, 1.75, 3.25].map((depth) => ({ depth, cost: realCost(depth) }));
const LENGTHS = [
  { value: 0.25, name: "Near" },
  { value: 1, name: "Middling" },
  { value: 3, name: "Far" },
];

const known = ref(0);
const length = ref(1);
const tests = computed(() => TESTS.slice(0, known.value));

const draw = useTask(() => surface().curves(tests.value, MEAN, SPREAD, length.value, COUNT));
onMounted(draw.start);
watch([known, length], draw.start);

const curves = computed(() =>
  (draw.result.value ?? []).flatMap((costs, curve) => costs.map((cost, at) => ({ curve, depth: LINE[at], cost }))),
);

const count = (value: number) => (Math.round(value / 1000) * 1000).toLocaleString("en-GB");
const status = computed(() => {
  if (draw.error.value) return "The curves couldn't be drawn.";
  const drawn = draw.result.value;
  if (!drawn) return "Drawing…";
  const ranges = LINE.map((depth, at) => {
    const costs = drawn.map((curve) => curve[at]);
    return { depth, low: Math.min(...costs), high: Math.max(...costs) };
  });
  const widest = ranges.reduce((a, b) => (b.high - b.low > a.high - a.low ? b : a));
  return `They disagree most at ${widest.depth.toFixed(2)} m: from ${count(widest.low)} to ${count(widest.high)}.`;
});

const el = ref<HTMLElement | null>(null);
usePlot(
  el,
  (width) =>
    Plot.plot({
      width,
      height: HEIGHT,
      marginLeft: 44,
      marginRight: 14,
      x: { domain: [FROM, TO], label: "Depth (m)", ticks: 6 },
      y: { domain: COSTS, clamp: true, grid: true, tickFormat: (cost: number) => `${cost / 1000}k`, ticks: 6, label: "Cost" },
      marks: [
        Plot.line(curves.value, { x: "depth", y: "cost", z: "curve", stroke: "var(--accent)", strokeWidth: 1, strokeOpacity: 0.55 }),
        Plot.dot(tests.value, { x: "depth", y: "cost", r: 5, fill: "currentColor", stroke: "var(--bg)", strokeWidth: 2 }),
      ],
    }),
  [curves],
);
</script>

<template>
  <div class="chart-controls">
    <label class="tests">
      <span>Tests: {{ known }}</span>
      <input v-model.number="known" type="range" min="0" :max="TESTS.length" step="1" />
    </label>
    <div class="reach">
      <span>A test's word carries</span>
      <ChoiceRow v-model="length" label="How far a test's word carries" :options="LENGTHS" />
    </div>
  </div>
  <div ref="el" class="chart" :style="{ '--chart-height': `${HEIGHT}px` }" />
  <p class="figure-status" :class="{ failed: draw.error.value }" role="status">{{ status }}</p>
</template>

<style scoped>
.chart-controls {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 17rem), 1fr));
  gap: 0.5rem 1.5rem;
}

.tests,
.reach {
  display: grid;
  gap: 0.25rem;
}

.tests input {
  width: 100%;
  height: 2.5rem;
  margin: 0;
}

/* Room for two lines on a phone. */
.figure-status {
  min-height: 2lh;
}

@media (min-width: 40rem) {
  .figure-status {
    min-height: 1lh;
  }
}
</style>
