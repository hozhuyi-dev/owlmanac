<script setup lang="ts">
import * as Plot from "@observablehq/plot";
import { computed, ref } from "vue";
import { usePlot } from "@/core/plot/use-plot";
import FoundTable from "./FoundTable.vue";

// How ways of searching typically do as they test more: a line each, and how often each has got there.
export type Racer = { id: string; name: string; colour: string; width?: number; untabled?: boolean };
export type RacePoint = { method: string; tests: number; over?: number; found: number };

const props = defineProps<{
  racers: Racer[];
  points: RacePoint[];
  /** The numbers of tests drawn, and the most over the best. */
  tests: [number, number];
  most: number;
  /** The numbers of tests in the table. */
  counts: number[];
  status: string;
  failed?: boolean;
}>();

const HEIGHT = 300;
const nameOf = (id: string) => props.racers.find((racer) => racer.id === id)!.name;
const percent = (share: number) => `${(share * 100).toFixed(1)}%`;

const el = ref<HTMLElement | null>(null);
usePlot(
  el,
  (width) => {
    const [from, to] = props.tests;
    const rows = props.points.filter((point) => point.tests >= from && point.tests <= to && Number.isFinite(point.over));
    if (!rows.length) return undefined;
    return Plot.plot({
      width,
      height: HEIGHT,
      x: { domain: [from, to], label: "Tests" },
      y: { domain: [0, props.most], clamp: true, grid: true, tickFormat: "%", ticks: 5, label: "Over the best" },
      color: {
        type: "ordinal",
        domain: props.racers.map(({ id }) => id),
        range: props.racers.map(({ colour }) => colour),
      },
      marks: [
        Plot.ruleY([0.01], { strokeOpacity: 0.5, strokeDasharray: "4 3" }),
        // A line each, as one mark has one width.
        props.racers.map(({ id, width: thick = 2 }) =>
          Plot.line(
            rows.filter((point) => point.method === id),
            { x: "tests", y: "over", stroke: "method", strokeWidth: thick },
          ),
        ),
        Plot.tip(
          rows,
          Plot.pointer({
            x: "tests",
            y: "over",
            channels: {
              Method: (point: RacePoint) => nameOf(point.method),
              "Over the best": (point: RacePoint) => percent(point.over!),
            },
            format: { x: true, y: false, stroke: false },
          }),
        ),
      ],
    });
  },
  [() => props.points, () => props.racers],
);

const table = computed(() =>
  props.racers
    .filter((racer) => !racer.untabled)
    .map(({ id, name }) => ({
      name,
      found: props.counts.map((tests) => props.points.find((point) => point.method === id && point.tests === tests)?.found),
    })),
);
</script>

<template>
  <p class="figure-status" :class="{ failed }" role="status">{{ status }}</p>
  <ul class="chart-legend" aria-label="Methods">
    <li v-for="racer in racers" :key="racer.id">
      <span class="key" :style="{ background: racer.colour }" />{{ racer.name }}
    </li>
  </ul>
  <div ref="el" class="chart" :style="{ '--chart-height': `${HEIGHT}px` }" />
  <FoundTable :counts="counts" :rows="table" />
</template>

<style scoped>
/* Room for two lines on a phone, so what it says when it's done moves nothing. */
@media (max-width: 40rem) {
  .figure-status {
    min-height: 2lh;
  }
}
</style>
