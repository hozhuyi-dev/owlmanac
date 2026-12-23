<script setup lang="ts">
import * as Plot from "@observablehq/plot";
import { computed, onMounted, ref, shallowRef } from "vue";
import { SERIES } from "@/core/plot/palette";
import { usePlot } from "@/core/plot/use-plot";
import { surface } from "../engine/client";
import type { Accuracy } from "../engine/surface.worker";

const HEIGHT = 260;
const SETS = 60;
const COUNTS = [8, 10, 15, 20, 30, 40];
const LINES = [
  { key: "quadratic", name: "Quadratic", colour: SERIES[1] },
  { key: "surface", name: "Gaussian process", colour: "var(--accent)" },
] as const;

const done = shallowRef<Accuracy[]>([]);
const failed = ref(false);

onMounted(async () => {
  try {
    for (const count of COUNTS) done.value = [...done.value, await surface().accuracy(count, SETS)];
  } catch {
    failed.value = true;
  }
});

const status = computed(() => {
  if (failed.value) return "The surfaces couldn't be worked out.";
  if (done.value.length < COUNTS.length) return `Fitting ${SETS} surfaces to ${COUNTS[done.value.length]} tests each…`;
  return `${SETS * COUNTS.length} surfaces, fitted in your browser.`;
});

const percent = (share: number, digits = 1) => `${(share * 100).toFixed(digits)}%`;

const el = ref<HTMLElement | null>(null);
usePlot(
  el,
  (width) => {
    const rows = LINES.flatMap(({ key, name }) => done.value.map((one) => ({ name, tests: one.tests, off: one[key] })));
    return Plot.plot({
      width,
      height: HEIGHT,
      x: { domain: [COUNTS[0], COUNTS.at(-1)!], label: "Tests" },
      y: { domain: [0, 0.1], grid: true, tickFormat: "%", ticks: 5, label: "A typical guess is off by" },
      color: { type: "ordinal", domain: LINES.map(({ name }) => name), range: LINES.map(({ colour }) => colour) },
      marks: [
        Plot.line(rows, { x: "tests", y: "off", z: "name", stroke: "name", strokeWidth: 2 }),
        Plot.dot(rows, { x: "tests", y: "off", fill: "name", r: 4, stroke: "var(--bg)", strokeWidth: 2 }),
        Plot.tip(
          rows,
          Plot.pointer({
            x: "tests",
            y: "off",
            channels: { Guess: "name", "Off by": (row: { off: number }) => percent(row.off) },
            format: { x: true, y: false, stroke: false, fill: false },
          }),
        ),
      ],
    });
  },
  [done],
);

const SHOWN = [10, 20, 40];
const at = (tests: number) => done.value.find((one) => one.tests === tests);
const table = computed(() => [
  { name: "Quadratic's pick is over the best by", cells: SHOWN.map((tests) => at(tests)?.quadraticPick), digits: 1 },
  { name: "Gaussian process's pick is over the best by", cells: SHOWN.map((tests) => at(tests)?.surfacePick), digits: 1 },
  { name: "Real costs inside its 95%", cells: SHOWN.map((tests) => at(tests)?.within), digits: 0 },
]);
</script>

<template>
  <p class="figure-status" :class="{ failed }" role="status">{{ status }}</p>
  <ul class="chart-legend" aria-label="Guesses">
    <li v-for="line in LINES" :key="line.key"><span class="key" :style="{ background: line.colour }" />{{ line.name }}</li>
  </ul>
  <div ref="el" class="chart" :style="{ '--chart-height': `${HEIGHT}px` }" />
  <table>
    <colgroup>
      <col class="what" />
    </colgroup>
    <thead>
      <tr>
        <th scope="col">Tests</th>
        <th v-for="tests in SHOWN" :key="tests" scope="col">{{ tests }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="row in table" :key="row.name">
        <th scope="row">{{ row.name }}</th>
        <td v-for="(value, index) in row.cells" :key="index">{{ value === undefined ? "–" : percent(value, row.digits) }}</td>
      </tr>
    </tbody>
  </table>
</template>

<style scoped>
table {
  display: table;
  width: 100%;
  margin-top: 0.75rem;
  table-layout: fixed;
  border-collapse: collapse;
  font-variant-numeric: tabular-nums;
}

col.what {
  width: 49%;
}

th,
td {
  padding: 0.4rem 0;
  text-align: right;
}

th:first-child {
  text-align: left;
}

tbody th {
  font-weight: 400;
}
</style>
