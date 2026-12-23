<script setup lang="ts">
import RaceChart from "@/components/post/RaceChart.vue";
import { SERIES } from "@/core/plot/palette";
import telling from "../data/telling.json";

// One bracket and one engine, told of a broken limit in four ways. Raced beforehand (see the README).
const WAYS = [
  { id: "million", name: "Return a million", colour: SERIES[1] },
  { id: "nothing", name: "Return None", colour: SERIES[4] },
  { id: "fine", name: "Add a fine", colour: SERIES[3] },
  { id: "uses", name: "Say how much of each limit", colour: "var(--accent)", width: 3 },
];
const points = telling.ways.flatMap(({ id, over, found }) =>
  over.map((share, at) => ({ method: id, tests: at + 1, over: share ?? undefined, found: found[at] })),
);
</script>

<template>
  <RaceChart
    :racers="WAYS"
    :points="points"
    :tests="[9, 60]"
    :most="1.5"
    :counts="[20, 40, 60]"
    :status="`${telling.starts} searches each, run beforehand.`"
  />
</template>
