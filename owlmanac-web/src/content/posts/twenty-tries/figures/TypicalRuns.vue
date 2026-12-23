<script setup lang="ts">
import * as Plot from "@observablehq/plot";
import { computed, onMounted, ref, shallowRef } from "vue";
import { SERIES } from "@/core/plot/palette";
import { usePlot } from "@/core/plot/use-plot";
import { rivals } from "../engine/client";
import { JOINT_PRICES } from "../engine/landscape";
import { METHODS, type MethodId } from "../engine/methods";
import type { Typical } from "../engine/rivals.worker";

const HEIGHT = 300;
const STARTS = 200;
const TESTS = 60;
const FROM = 5;
const colours = METHODS.map((_, index) => SERIES[index]);
const nameOf = (id: MethodId) => METHODS.find((method) => method.id === id)!.name;

const points = shallowRef<Typical[]>([]);
const failed = ref(false);

onMounted(async () => {
  try {
    const each = await Promise.all(METHODS.map(({ id }) => rivals().typical(id, STARTS, TESTS, JOINT_PRICES[0])));
    points.value = each.flat();
  } catch {
    failed.value = true;
  }
});

const status = computed(() => {
  if (failed.value) return "The searches stopped with an error.";
  if (!points.value.length) return "Searching…";
  return `${(STARTS * (METHODS.length - 1)).toLocaleString("en-GB")} searches, run in your browser.`;
});

const percent = (share: number) => `${(share * 100).toFixed(1)}%`;

const el = ref<HTMLElement | null>(null);
usePlot(
  el,
  (width) => {
    const rows = points.value.filter((point) => point.tests >= FROM);
    if (!rows.length) return undefined;
    return Plot.plot({
      width,
      height: HEIGHT,
      x: { domain: [FROM, TESTS], label: "Tests" },
      y: { domain: [0, 0.16], clamp: true, grid: true, tickFormat: "%", ticks: 5, label: "Over the best" },
      color: { type: "ordinal", domain: METHODS.map(({ id }) => id), range: colours },
      marks: [
        Plot.ruleY([0.01], { strokeOpacity: 0.5, strokeDasharray: "4 3" }),
        Plot.line(rows, {
          x: "tests",
          y: "over",
          stroke: "method",
          strokeWidth: (point: Typical) => (point.method === "grid" ? 1.25 : 2),
          z: "method",
        }),
        Plot.tip(
          rows,
          Plot.pointer({
            x: "tests",
            y: "over",
            channels: {
              Method: (point: Typical) => nameOf(point.method),
              "Over the best": (point: Typical) => percent(point.over),
            },
            format: { x: true, y: false, stroke: false },
          }),
        ),
      ],
    });
  },
  [points],
);

const COUNTS = [10, 20, 40, 60];
const table = computed(() =>
  METHODS.filter(({ id }) => id !== "grid").map(({ id, name }) => ({
    name,
    found: COUNTS.map((tests) => points.value.find((point) => point.method === id && point.tests === tests)?.found),
  })),
);
</script>

<template>
  <p class="figure-status" :class="{ failed }" role="status">{{ status }}</p>
  <ul class="chart-legend" aria-label="Methods">
    <li v-for="(method, index) in METHODS" :key="method.id">
      <span class="key" :style="{ background: colours[index] }" />{{ method.name }}
    </li>
  </ul>
  <div ref="el" class="chart" :style="{ '--chart-height': `${HEIGHT}px` }" />
  <table>
    <colgroup>
      <col class="who" />
    </colgroup>
    <thead>
      <tr>
        <th scope="col">Within 1% after</th>
        <th v-for="tests in COUNTS" :key="tests" scope="col">{{ tests }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="row in table" :key="row.name">
        <th scope="row">{{ row.name }}</th>
        <td v-for="(found, index) in row.found" :key="index">{{ found === undefined ? "–" : `${Math.round(found * 100)}%` }}</td>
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

col.who {
  width: 40%;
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
