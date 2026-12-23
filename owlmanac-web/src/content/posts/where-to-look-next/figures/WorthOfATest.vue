<script setup lang="ts">
import * as Plot from "@observablehq/plot";
import { computed, onMounted, ref, shallowRef, watch } from "vue";
import { useTask } from "@/core/async/use-task";
import { usePlot } from "@/core/plot/use-plot";
import { FROM, LINE, TO, tested, type DepthTest } from "@/core/roof/depth-line";
import { SAVING } from "../engine/bands";
import { searcher } from "../engine/client";
import { saving, thousands } from "../engine/words";

// One number: the surface through a few tests, and below it what another test would be worth at each depth.
const [HEIGHT, WORTH_HEIGHT] = [280, 130];
const MARGIN = { left: 44, right: 14 };
const COSTS = [75_000, 125_000];
const START = [1, 2.3, 3.5];
const MOST_TESTS = 15;
/** How wide the bell is drawn, in metres of depth. */
const BELL = 0.45;

const tests = shallowRef<DepthTest[]>(START.map(tested));
const aim = ref<number>();

const fit = useTask(async (through: DepthTest[]) => {
  const guesses = await searcher().along(through);
  return guesses.map((guess, at) => ({ depth: LINE[at], ...guess, saves: guess.saves ?? 0 }));
});
onMounted(() => fit.start(tests.value));
watch(tests, (now) => fit.start(now));

const points = computed(() => fit.result.value ?? []);
const wasTested = (depth: number) => tests.value.some((test) => test.depth === depth);
const full = computed(() => tests.value.length >= MOST_TESTS);
const best = computed(() => Math.min(...tests.value.map((test) => test.cost)));
const peak = computed(() => {
  const left = points.value.filter((point) => !wasTested(point.depth));
  return left.length ? left.reduce((a, b) => (b.saves > a.saves ? b : a)) : undefined;
});
/** The depth looked at: the one pointed at, else where a test is worth most. */
const shown = computed(() => points.value.find((point) => point.depth === aim.value) ?? peak.value);

/** The costs a depth could turn out to have, as a bell on its side. The surface's doubt leans, so each half has its own width. */
const bell = computed(() => {
  if (!shown.value || shown.value.high <= shown.value.low) return [];
  const { depth, cost, low, high } = shown.value;
  const side = depth + BELL > TO ? -1 : 1;
  return Array.from({ length: 121 }, (_, at) => {
    const z = (at - 60) / 20;
    const spread = (z < 0 ? cost - low : high - cost) / 1.96;
    return { cost: cost + z * spread, from: depth, to: depth + side * BELL * Math.exp((-z * z) / 2) };
  });
});

function test(depth: number | undefined) {
  if (depth === undefined || full.value || wasTested(depth)) return;
  tests.value = [...tests.value, tested(depth)];
}
function testBest() {
  aim.value = undefined;
  test(peak.value?.depth);
}
function startAgain() {
  aim.value = undefined;
  tests.value = START.map(tested);
}

const status = computed(() => {
  if (fit.error.value) return "The surface couldn't be worked out.";
  if (!shown.value) return "Fitting…";
  const { depth, low, high, saves } = shown.value;
  if (wasTested(depth)) return `${depth.toFixed(2)} m has been tested, so there's nothing left to learn there.`;
  return `${depth.toFixed(2)} m: ${thousands(low)} to ${thousands(high)}. A test should save ${saving(saves)}.`;
});

const along = { domain: [FROM, TO], ticks: 6 };
const margins = { marginLeft: MARGIN.left, marginRight: MARGIN.right };

const chart = ref<HTMLElement | null>(null);
usePlot(
  chart,
  (width) =>
    points.value.length
      ? Plot.plot({
          width,
          height: HEIGHT,
          ...margins,
          x: { ...along, label: null },
          y: { domain: COSTS, clamp: true, grid: true, tickFormat: (cost: number) => `${cost / 1000}k`, ticks: 5, label: "Cost" },
          marks: [
            Plot.areaY(points.value, { x: "depth", y1: "low", y2: "high", fill: "var(--accent)", fillOpacity: 0.16 }),
            Plot.line(points.value, { x: "depth", y: "cost", stroke: "var(--accent)", strokeWidth: 2.5 }),
            Plot.ruleY([best.value], { strokeDasharray: "4 3", strokeOpacity: 0.7 }),
            Plot.areaX(bell.value, { y: "cost", x1: "from", x2: "to", fill: "currentColor", fillOpacity: 0.18 }),
            Plot.areaX(
              bell.value.filter((point) => point.cost <= best.value),
              { y: "cost", x1: "from", x2: "to", fill: SAVING, fillOpacity: 0.9 },
            ),
            shown.value ? Plot.ruleX([shown.value.depth], { strokeOpacity: 0.5 }) : null,
            Plot.dot(tests.value, { x: "depth", y: "cost", r: 5, fill: "currentColor", stroke: "var(--bg)", strokeWidth: 2 }),
          ],
        })
      : undefined,
  [points, tests, shown],
);

const worth = ref<HTMLElement | null>(null);
usePlot(
  worth,
  (width) =>
    points.value.length
      ? Plot.plot({
          width,
          height: WORTH_HEIGHT,
          ...margins,
          x: { ...along, label: "Depth (m)" },
          y: { domain: [0, Math.max(10, 1.1 * (peak.value?.saves ?? 0))], grid: true, ticks: 3, label: "Expected to save" },
          marks: [
            Plot.areaY(points.value, { x: "depth", y: "saves", fill: SAVING, fillOpacity: 0.35 }),
            Plot.line(points.value, { x: "depth", y: "saves", stroke: SAVING, strokeWidth: 2 }),
            shown.value ? Plot.ruleX([shown.value.depth], { strokeOpacity: 0.5 }) : null,
            shown.value ? Plot.dot([shown.value], { x: "depth", y: "saves", r: 4.5, fill: SAVING, stroke: "var(--bg)", strokeWidth: 2 }) : null,
          ],
        })
      : undefined,
  [points, shown],
);

const both = ref<HTMLElement | null>(null);
function depthAt(event: MouseEvent): number {
  const box = both.value!.getBoundingClientRect();
  const share = (event.clientX - box.left - MARGIN.left) / (box.width - MARGIN.left - MARGIN.right);
  return LINE[Math.round(Math.min(1, Math.max(0, share)) * (LINE.length - 1))];
}
function hover(event: PointerEvent) {
  if (event.pointerType !== "touch") aim.value = depthAt(event);
}
function press(event: MouseEvent) {
  aim.value = depthAt(event);
  test(aim.value);
}
function key(event: KeyboardEvent) {
  const at = LINE.indexOf(aim.value ?? shown.value?.depth ?? FROM);
  const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
  if (step) aim.value = LINE[Math.min(LINE.length - 1, Math.max(0, at + step * (event.shiftKey ? 5 : 1)))];
  else if (event.key === "Enter" || event.key === " ") test(aim.value);
  else return;
  event.preventDefault();
}
</script>

<template>
  <ul class="chart-legend" aria-label="What's drawn">
    <li><span class="key dot" />Tests</li>
    <li><span class="key surface" />Our guess</li>
    <li><span class="key best" />Cheapest so far</li>
    <li><span class="key could" />Could cost</li>
    <li><span class="key saves" />Would save</li>
  </ul>
  <div
    ref="both"
    class="both"
    :class="{ open: !full }"
    role="application"
    tabindex="0"
    aria-label="Cost against depth, and what a test is worth. Left and right change the depth, and Enter tests it."
    @pointermove="hover"
    @pointerleave="aim = undefined"
    @click="press"
    @keydown="key"
  >
    <div ref="chart" class="chart" :style="{ '--chart-height': `${HEIGHT}px` }" />
    <div ref="worth" class="chart worth" :style="{ '--chart-height': `${WORTH_HEIGHT}px` }" />
  </div>
  <p class="figure-status" :class="{ failed: fit.error.value }" role="status">{{ status }}</p>
  <div class="chart-controls">
    <button type="button" :disabled="full || !peak" @click="testBest">Test the best place</button>
    <button type="button" :disabled="tests.length === START.length" @click="startAgain">Start again</button>
    <span class="tests">{{ tests.length }} of {{ MOST_TESTS }}</span>
  </div>
</template>

<style scoped>
.both {
  touch-action: manipulation;
  user-select: none;
  -webkit-tap-highlight-color: transparent;
}

.both.open {
  cursor: crosshair;
}

/* One owl while they wait is enough. */
.worth:empty::before,
.worth:empty::after {
  content: none;
}

.key.dot {
  width: 0.625rem;
  height: 0.625rem;
  border-radius: 50%;
  background: var(--fg);
}

.key.surface {
  background: var(--accent);
}

.key.best {
  height: 0;
  background: none;
  border-top: 2px dashed var(--fg);
}

.key.could,
.key.saves {
  height: 0.75rem;
  background: color-mix(in oklab, var(--fg) 25%, var(--bg));
}

.key.saves {
  background: v-bind(SAVING);
}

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
  flex: 0 1 10.5rem;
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
