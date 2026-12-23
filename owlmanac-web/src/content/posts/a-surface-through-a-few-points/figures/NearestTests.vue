<script setup lang="ts">
import * as Plot from "@observablehq/plot";
import { computed, ref } from "vue";
import ChoiceRow from "@/components/post/ChoiceRow.vue";
import { usePlot } from "@/core/plot/use-plot";
import { FROM, LINE, TO } from "@/core/roof/depth-line";
import { SPEEDS, START, guessAt, tells } from "../engine/nearby";

// One untested depth, guessed from the tests: above, the costs, and below, how much each test tells us about it.
const [HEIGHT, TELLS_HEIGHT] = [170, 120];
const COSTS = [80_000, 125_000];

/** It opens on a depth whose guess lies between its neighbours' costs, as the prose says. */
const at = ref(LINE.findIndex((depth) => depth > 3.59));
const depth = computed(() => LINE[at.value]);
const length = ref(1);

const tests = computed(() => START.map((test) => ({ ...test, tells: tells(test.depth - depth.value, length.value) })));
const hump = computed(() => LINE.map((other) => ({ depth: other, tells: tells(other - depth.value, length.value) })));
const guess = computed(() => guessAt(depth.value, START, length.value));

const metres = (value: number) => `${value.toFixed(2)} m`;
const percent = (share: number) => `${Math.round(share * 100)}%`;
const status = computed(() => {
  const most = tests.value.reduce((a, b) => (b.tells > a.tells ? b : a));
  const cost = (Math.round(guess.value / 100) * 100).toLocaleString("en-GB");
  if (most.depth === depth.value) return `${metres(depth.value)} has been tested: it costs ${cost}.`;
  return `Our guess for ${metres(depth.value)}: ${cost}. The test at ${metres(most.depth)} tells us the most (${percent(most.tells)}).`;
});

const frame = { marginLeft: 44, marginRight: 14 };
const here = () => Plot.ruleX([depth.value], { strokeOpacity: 0.35 });

const costs = ref<HTMLElement | null>(null);
usePlot(
  costs,
  (width) =>
    Plot.plot({
      ...frame,
      width,
      height: HEIGHT,
      x: { domain: [FROM, TO], ticks: 6, tickFormat: () => "", label: null },
      y: { domain: COSTS, clamp: true, grid: true, tickFormat: (cost: number) => `${cost / 1000}k`, ticks: 4, label: "Cost" },
      marks: [
        here(),
        Plot.dot(tests.value, {
          x: "depth",
          y: "cost",
          r: 5,
          fill: "currentColor",
          fillOpacity: (test: { tells: number }) => 0.25 + 0.75 * test.tells,
        }),
        Plot.text([guess.value], {
          x: depth.value,
          y: (cost: number) => cost,
          text: () => "Our guess",
          dy: -16,
          textAnchor: depth.value < 1.3 ? "start" : depth.value > 3.7 ? "end" : "middle",
          fill: "currentColor",
          stroke: "var(--bg)",
          strokeWidth: 5,
        }),
        Plot.dot([guess.value], { x: depth.value, y: (cost: number) => cost, r: 6, fill: "var(--bg)", stroke: "var(--accent)", strokeWidth: 2.5 }),
      ],
    }),
  [depth, length],
);

const told = ref<HTMLElement | null>(null);
usePlot(
  told,
  (width) =>
    Plot.plot({
      ...frame,
      width,
      height: TELLS_HEIGHT,
      marginTop: 26,
      x: { domain: [FROM, TO], ticks: 6, label: "Depth (m)" },
      y: { domain: [0, 1.15], ticks: [0, 0.5, 1], tickFormat: "%", grid: true, label: "How much a test there tells us" },
      marks: [
        Plot.areaY(hump.value, { x: "depth", y: "tells", fill: "var(--accent)", fillOpacity: 0.18 }),
        Plot.line(hump.value, { x: "depth", y: "tells", stroke: "var(--accent)", strokeWidth: 2 }),
        here(),
        Plot.ruleX(tests.value, { x: "depth", y1: 0, y2: "tells", strokeWidth: 1.5 }),
        Plot.dot(tests.value, { x: "depth", y: "tells", r: 4, fill: "currentColor" }),
      ],
    }),
  [depth, length],
);
</script>

<template>
  <div class="chart-controls">
    <label class="setting">
      <span>Guess for: {{ metres(depth) }}</span>
      <input v-model.number="at" type="range" min="0" :max="LINE.length - 1" step="1" :aria-valuetext="metres(depth)" />
    </label>
    <div class="setting">
      <span>How fast the cost can change</span>
      <ChoiceRow v-model="length" label="How fast the cost can change" :options="SPEEDS" />
    </div>
  </div>
  <div ref="costs" class="chart" :style="{ '--chart-height': `${HEIGHT}px` }" />
  <div ref="told" class="chart" :style="{ '--chart-height': `${TELLS_HEIGHT}px` }" />
  <p class="figure-status" role="status">{{ status }}</p>
</template>

<style scoped>
.chart-controls {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 17rem), 1fr));
  gap: 0.5rem 1.5rem;
}

.setting {
  display: grid;
  gap: 0.25rem;
}

.setting input {
  width: 100%;
  height: 2.5rem;
  margin: 0;
}

.setting span {
  font-variant-numeric: tabular-nums;
}

/* Room for two lines on a phone. */
.figure-status {
  min-height: 2lh;
  font-variant-numeric: tabular-nums;
}

@media (min-width: 40rem) {
  .figure-status {
    min-height: 1lh;
  }
}
</style>
