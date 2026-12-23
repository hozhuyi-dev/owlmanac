<script setup lang="ts">
import * as Plot from "@observablehq/plot";
import { computed, onMounted, ref, watch } from "vue";
import { useTask } from "@/core/async/use-task";
import { SERIES } from "@/core/plot/palette";
import { usePlot } from "@/core/plot/use-plot";
import { surface } from "../engine/client";
import { FROM, LINE, TO, realCost, type DepthTest } from "@/core/roof/depth-line";
import { MOST_TESTS, useDepthTests } from "../engine/depth";
import { bowl } from "../engine/quadratic";

// Cost against depth, with a guess drawn through the tests: a quadratic, or a Gaussian process and its doubt.
const props = defineProps<{ guess: "quadratic" | "surface" }>();

const HEIGHT = 300;
const MARGIN = { left: 44, right: 14 };
const COSTS = [75_000, 125_000];
const isSurface = props.guess === "surface";
const name = isSurface ? "Gaussian process" : "Quadratic";
const colour = isSurface ? "var(--accent)" : SERIES[1];

const { tests, full, untouched, test, startAgain } = useDepthTests();
const showReal = ref(false);
const aim = ref<number>();

type Point = { depth: number; cost: number; low?: number; high?: number };

const fit = useTask((through: DepthTest[]) => surface().along(through));
if (isSurface) {
  onMounted(() => fit.start(tests.value));
  watch(tests, (now) => fit.start(now));
}

const points = computed<Point[]>(() => {
  if (isSurface) return (fit.result.value ?? []).map((guess, at) => ({ depth: LINE[at], ...guess }));
  const height = bowl(
    tests.value.map((one) => one.depth),
    tests.value.map((one) => one.cost),
  );
  return LINE.map((depth) => ({ depth, cost: height(depth) }));
});

const real = LINE.map((depth) => ({ depth, cost: realCost(depth) }));

const count = (value: number) => (Math.round(value / 100) * 100).toLocaleString("en-GB");
const metres = (depth: number) => `${depth.toFixed(2)} m`;

const status = computed(() => {
  if (fit.error.value) return "The surface couldn't be worked out.";
  if (!points.value.length) return "Fitting…";
  const at = points.value.find((point) => point.depth === aim.value);
  const lowest = points.value.reduce((a, b) => (b.cost < a.cost ? b : a));
  const shown = at ?? lowest;
  const truth = showReal.value ? `, really ${count(realCost(shown.depth))}` : "";
  const doubt = shown.high === undefined ? "" : ` (${count(shown.low!)} to ${count(shown.high)})`;
  return `${at ? "At" : "Lowest, at"} ${metres(shown.depth)}: ${count(shown.cost)}${doubt}${truth}.`;
});

const el = ref<HTMLElement | null>(null);
usePlot(
  el,
  (width) =>
    Plot.plot({
      width,
      height: HEIGHT,
      marginLeft: MARGIN.left,
      marginRight: MARGIN.right,
      x: { domain: [FROM, TO], label: "Depth (m)", ticks: 6 },
      y: { domain: COSTS, clamp: true, grid: true, tickFormat: (cost: number) => `${cost / 1000}k`, ticks: 5, label: "Cost" },
      marks: [
        isSurface
          ? Plot.areaY(points.value, { x: "depth", y1: "low", y2: "high", fill: colour, fillOpacity: 0.18 })
          : null,
        showReal.value ? Plot.line(real, { x: "depth", y: "cost", strokeWidth: 1.5, strokeDasharray: "2 4" }) : null,
        Plot.line(points.value, { x: "depth", y: "cost", stroke: colour, strokeWidth: 2.5 }),
        aim.value === undefined ? null : Plot.ruleX([aim.value], { strokeOpacity: 0.35 }),
        Plot.dot(tests.value, { x: "depth", y: "cost", r: 5, fill: "currentColor", stroke: "var(--bg)", strokeWidth: 2 }),
      ],
    }),
  [points, tests, showReal, aim],
);

function depthAt(event: MouseEvent): number {
  const box = el.value!.getBoundingClientRect();
  const share = (event.clientX - box.left - MARGIN.left) / (box.width - MARGIN.left - MARGIN.right);
  const at = Math.round(Math.min(1, Math.max(0, share)) * (LINE.length - 1));
  return LINE[at];
}

function hover(event: PointerEvent) {
  if (event.pointerType !== "touch") aim.value = depthAt(event);
}

function press(event: MouseEvent) {
  aim.value = depthAt(event);
  test(aim.value);
}

function key(event: KeyboardEvent) {
  const at = aim.value === undefined ? Math.floor(LINE.length / 2) : LINE.indexOf(aim.value);
  const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
  if (step) aim.value = LINE[Math.min(LINE.length - 1, Math.max(0, at + step * (event.shiftKey ? 5 : 1)))];
  else if ((event.key === "Enter" || event.key === " ") && aim.value !== undefined) test(aim.value);
  else return;
  event.preventDefault();
}
</script>

<template>
  <ul class="chart-legend" aria-label="What's drawn">
    <li><span class="key dot" />Tests</li>
    <li><span class="key" :style="{ background: colour }" />{{ name }}</li>
    <li v-if="isSurface"><span class="key doubt" />95% sure</li>
    <li :class="{ hidden: !showReal }"><span class="key real" />Real costs</li>
  </ul>
  <div
    ref="el"
    class="chart"
    :class="{ open: !full }"
    :style="{ '--chart-height': `${HEIGHT}px` }"
    role="application"
    tabindex="0"
    aria-label="Cost against depth. Left and right change the depth, and Enter tests it."
    @pointermove="hover"
    @pointerleave="aim = undefined"
    @click="press"
    @keydown="key"
  />
  <p class="figure-status" :class="{ failed: fit.error.value }" role="status">{{ status }}</p>
  <div class="chart-controls">
    <button type="button" :aria-pressed="showReal" @click="showReal = !showReal">
      {{ showReal ? "Hide" : "Show" }} real costs
    </button>
    <button type="button" :disabled="untouched" @click="startAgain">Start again</button>
    <span class="tests">{{ tests.length }} of {{ MOST_TESTS }}</span>
  </div>
</template>

<style scoped>
.chart {
  touch-action: manipulation;
  user-select: none;
  -webkit-tap-highlight-color: transparent;
}

.chart.open {
  cursor: crosshair;
}

.key.dot {
  width: 0.625rem;
  height: 0.625rem;
  border-radius: 50%;
  background: var(--fg);
}

.key.doubt {
  height: 0.75rem;
  background: color-mix(in oklab, var(--accent) 22%, var(--bg));
}

.key.real {
  height: 0;
  background: none;
  border-top: 2px dotted var(--fg);
}

.hidden {
  visibility: hidden;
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

.chart-controls {
  flex-wrap: nowrap;
  gap: 0.5rem;
}

.chart-controls button {
  flex: 0 1 9.5rem;
  min-height: 2.5rem;
  padding-inline: 0.5rem;
  white-space: nowrap;
}

.tests {
  margin-left: auto;
  color: var(--muted);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
</style>
