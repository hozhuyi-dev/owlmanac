<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import TestsChart from "@/components/post/TestsChart.vue";
import { PINS, ROOFS, type Plan } from "@/core/roof/roofs";
import type { View } from "../engine/scene";
import { placeOn, placeUnder, type Point } from "../engine/surface";
import { MOST_TESTS, useStudio } from "../engine/use-studio";
import { HIGHEST, NEAR_EDGE, WHY, mayStand, pinName, thousands } from "../engine/words";
import ColumnsPanel from "./ColumnsPanel.vue";
import DepthPanel from "./DepthPanel.vue";
import LoadsPanel from "./LoadsPanel.vue";
import PricesPanel from "./PricesPanel.vue";
import RoofScene from "./RoofScene.vue";
import ShapePanel from "./ShapePanel.vue";
import TunedPanel from "./TunedPanel.vue";

const studio = useStudio();
const { roof, problem, error, picture, found, tests, cheapest, yours, running, done, sure } = studio;
onMounted(studio.refresh);

// Which ready-made roof this is, until the reader changes it.
const from = computed({
  get: () => ROOFS.find((one) => JSON.stringify(one.roof) === JSON.stringify(roof))?.id ?? "",
  set: (id) => {
    [pin.value, column.value] = [0, 0];
    studio.start(id);
  },
});

// What the reader decides, a panel each. What the engine decides has one of its own.
const GIVENS = [
  { value: "shape", name: "Shape", panel: ShapePanel },
  { value: "columns", name: "Columns", panel: ColumnsPanel },
  { value: "loads", name: "Loads", panel: LoadsPanel },
  { value: "prices", name: "Prices", panel: PricesPanel },
  { value: "depth", name: "Depth", panel: DepthPanel },
] as const;
const panel = ref<(typeof GIVENS)[number]["value"] | "tuned">("shape");
const given = computed(() => GIVENS.find(({ value }) => value === panel.value));
const view = computed<View>(() => ({ truss: true, forces: true, sizes: true, roofing: panel.value === "shape" }));

function design() {
  panel.value = "tuned";
  studio.design();
}

const pin = ref(0);
const column = ref(0);
const handles = computed(() => {
  const surface = picture.value?.surface;
  if (!surface) return [];
  if (panel.value === "shape") return PINS.map((place, id) => ({ id, name: `${pinName(id)}, to lift`, at: placeOn(surface, place) }));
  if (panel.value === "columns") return roof.columns.map((place, id) => ({ id, name: `Column ${id + 1}, to move`, at: placeOn(surface, place) }));
  return [];
});
const chosen = computed(() => (panel.value === "shape" ? pin.value : column.value));

function choose(id: number) {
  if (panel.value === "shape") pin.value = id;
  else column.value = id;
}

function move(id: number, [x, y, z]: Point) {
  if (panel.value === "shape") {
    roof.heights[id] = Math.round(Math.min(HIGHEST, Math.max(0, z)) * 10) / 10;
    return;
  }
  const inside = (t: number) => Math.round(Math.min(1 - NEAR_EDGE, Math.max(NEAR_EDGE, t)) * 100) / 100;
  const to = placeUnder(picture.value!.surface, [x, y], roof.columns[id]).map(inside) as Plan;
  if (mayStand(roof.columns, id, to)) roof.columns[id] = to;
}

// Which of the engine's tests is on show: the latest while it works, then the cheapest, then the reader's pick.
const test = ref(0);
watch(tests, (now) => (test.value = Math.max(0, now.length - 1)));
watch(running, (now) => {
  if (!now && cheapest.value) test.value = tests.value.indexOf(cheapest.value);
});
const picked = computed({
  get: () => test.value,
  set: (at) => {
    test.value = at;
    studio.put(tests.value[at].shape);
  },
});

const bill = computed(() => {
  const now = found.value;
  if (!now || now.failure) return { cost: "–", made: "" };
  return { cost: thousands(now.cost), made: `${thousands(now.steel)} kg, ${now.joints} joints` };
});

const charted = computed(() => tests.value.map(({ found: { cost } }) => ({ cost, passes: cost !== undefined })));
/** Set by the first cost known, so it stays put as the tests come in. */
const scale = computed((): [number, number] => {
  const size = yours.value ?? tests.value.find((test) => test.found.cost !== undefined)?.found.cost ?? 100_000;
  return [Math.min(0.75 * size, 0.97 * (cheapest.value?.found.cost ?? Infinity)), 1.6 * size];
});

const status = computed(() => {
  if (error.value) return "The solver stopped with an error.";
  if (problem.value) return `That formula doesn't work: ${problem.value}.`;
  if (!found.value) return "Working out the roof…";
  const best = cheapest.value?.found.cost;
  if (running.value) return `Test ${tests.value.length}. ${best ? `Cheapest so far: ${thousands(best)}.` : "None can be built yet."}`;
  if (done.value) {
    const count = `${tests.value.length} ${tests.value.length === 1 ? "test" : "tests"}`;
    if (!best) return `${count}, and none could be built.`;
    const saved = yours.value === undefined ? undefined : 1 - best / yours.value;
    if (saved !== undefined && saved <= 0) return `${count}, and none beat yours.`;
    const result = saved === undefined ? `the cheapest costs ${thousands(best)}` : `${(saved * 100).toFixed(1)}% less than yours`;
    return `${count}: ${result}. ${sure.value === undefined ? "It isn't sure yet." : `It was sure after ${sure.value}.`}`;
  }
  return found.value.failure ? `Can't be built. ${WHY[found.value.failure]}` : "This truss is a first guess. Can the engine beat it?";
});
</script>

<template>
  <div class="studio">
    <div class="layout">
      <RoofScene
        class="view"
        :picture="picture"
        :view="view"
        :handles="running ? [] : handles"
        :chosen="chosen"
        :moves="panel === 'columns' ? 'plan' : 'height'"
        :tilt="panel === 'columns' ? 0.95 : 0.36"
        :inset="36"
        label="Your roof."
        @choose="choose"
        @move="move"
      >
        <select v-model="from" class="start" aria-label="Roof to start from">
          <option v-for="one in ROOFS" :key="one.id" :value="one.id">{{ one.name }}</option>
          <option value="" disabled>Your own</option>
        </select>
        <p class="bill">
          Cost <b>{{ bill.cost }}</b><br />{{ bill.made }}
        </p>
        <ul class="chart-legend">
          <li><span class="key stretched" />Stretched</li>
          <li><span class="key squashed" />Squashed</li>
        </ul>
      </RoofScene>
      <div class="controls">
        <div class="groups">
          <div class="givens">
            <p id="you-set">You set</p>
            <div class="tabs" role="group" aria-labelledby="you-set">
              <button v-for="one in GIVENS" :key="one.value" type="button" :aria-pressed="panel === one.value" @click="panel = one.value">
                {{ one.name }}
              </button>
            </div>
          </div>
          <div class="tuned">
            <p id="engine-tunes">Engine tunes</p>
            <div class="tabs" role="group" aria-labelledby="engine-tunes">
              <button type="button" :aria-pressed="panel === 'tuned'" @click="panel = 'tuned'">Truss</button>
            </div>
          </div>
        </div>
        <fieldset class="panel" :disabled="running">
          <legend class="visually-hidden">{{ given?.name ?? "What the engine tunes" }}</legend>
          <ShapePanel v-if="panel === 'shape'" v-model:chosen="pin" :studio="studio" />
          <ColumnsPanel v-else-if="panel === 'columns'" v-model:chosen="column" :studio="studio" />
          <component :is="given.panel" v-else-if="given" :studio="studio" />
          <TunedPanel v-else :studio="studio" />
        </fieldset>
        <TestsChart
          v-if="panel === 'tuned'"
          v-model="picked"
          :tests="charted"
          :most="MOST_TESTS"
          :range="scale"
          :yours="yours"
          :running="running"
        />
        <div class="go">
          <button v-if="running" type="button" @click="studio.stop">Stop</button>
          <button v-else type="button" class="main" :disabled="!!problem || !picture" @click="design">Design it</button>
          <p class="figure-status" :class="{ failed: error }" role="status">{{ status }}</p>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.studio {
  /* A slider's row: a thumb's size where there's a thumb. */
  --row: 2.5rem;
  container-type: inline-size;
  font-size: 0.875rem;
}

@media (pointer: fine) {
  .studio {
    --row: 2.125rem;
  }
}

.layout {
  display: grid;
  gap: 0.5rem;
}

/* The drawing takes the height the controls leave, so both are on screen at once, down to a small phone. */
.view {
  height: clamp(8.75rem, 100svh - 26.25rem, 20rem);
}

.start {
  position: absolute;
  top: 0;
  left: 0;
  height: 2.25rem;
}

.bill {
  position: absolute;
  top: 0;
  right: 0;
  margin: 0;
  color: var(--muted);
  font-size: 0.75rem;
  font-variant-numeric: tabular-nums;
  line-height: 1.4;
  text-align: right;
  pointer-events: none;
}

.bill b {
  color: var(--fg);
  font-size: 0.9375rem;
  font-weight: 600;
}

.chart-legend {
  position: absolute;
  bottom: 0;
  left: 0;
  margin: 0;
  font-size: 0.75rem;
  line-height: 1.4;
  pointer-events: none;
}

.stretched {
  background: var(--stretched);
}

.squashed {
  background: var(--squashed);
}

.controls {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.groups {
  display: flex;
  gap: 0.5rem;
}

.groups p {
  margin: 0;
  color: var(--muted);
  font-size: 0.75rem;
  line-height: 1.125rem;
  white-space: nowrap;
}

.givens {
  flex: 1;
}

.studio :deep(button),
.studio :deep(select) {
  border: 1px solid var(--line);
  border-radius: 0.375rem;
  background: var(--surface);
  color: var(--fg);
  font: inherit;
  cursor: pointer;
}

.studio :deep(button:disabled) {
  cursor: default;
  opacity: 0.6;
}

.studio :deep(select) {
  padding: 0 0.5rem;
}

/* The handles are buttons too, but only their rings show. */
.studio :deep(button.handle) {
  border: 0;
  background: none;
}

.tabs {
  display: flex;
}

.tabs button {
  flex: 1 1 auto;
  height: 2.5rem;
  padding: 0 0.125rem;
  border-radius: 0;
  font-size: 0.8125rem;
}

.tabs button + button {
  border-left: 0;
}

.tabs button:first-child {
  border-radius: 0.375rem 0 0 0.375rem;
}

.tabs button:last-child {
  border-radius: 0 0.375rem 0.375rem 0;
}

.tabs button[aria-pressed="true"] {
  background: var(--fg);
  color: var(--bg);
}

/* What's the engine's is in the accent colour: this tab, its sliders and its button. */
.groups .tuned p {
  color: var(--accent);
}

.tuned .tabs button {
  border-color: var(--accent);
  border-radius: 0.375rem;
  color: var(--accent);
}

.tuned .tabs button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--bg);
}

@container (max-width: 20rem) {
  .groups {
    gap: 0.25rem;
  }

  .tabs button {
    padding: 0;
    font-size: 0.75rem;
  }
}

/* As tall whichever panel is open, so what's below never moves: the engine's has the chart as well. */
.panel {
  box-sizing: border-box;
  flex: 1;
  min-width: 0;
  min-height: calc(3 * var(--row) + 0.5rem + 100px);
  margin: 0;
  padding: 0.375rem 0 0.125rem;
  border: 0;
}

.panel:has(+ .tests) {
  flex: none;
  min-height: 0;
}

.panel :deep(.hint) {
  margin: 0.375rem 0 0;
  color: var(--muted);
  font-size: 0.8125rem;
  line-height: 1.45;
}

.go {
  display: grid;
  grid-template-columns: 6.5rem 1fr;
  gap: 0.75rem;
  align-items: center;
  margin-top: 0.375rem;
}

.go button {
  height: 2.75rem;
}

.go .main {
  border-color: var(--accent);
  background: var(--accent);
  color: var(--bg);
  font-weight: 600;
}

/* Room for three short lines, so a longer message moves nothing. */
.figure-status {
  display: grid;
  align-content: center;
  height: 3.25rem;
  margin: 0;
  font-size: 0.8125rem;
  line-height: 1.3;
}
</style>
