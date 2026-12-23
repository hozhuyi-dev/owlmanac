<script setup lang="ts">
import { computed, ref } from "vue";
import ChoiceRow from "@/components/post/ChoiceRow.vue";
import RaceChart from "@/components/post/RaceChart.vue";
import { SERIES } from "@/core/plot/palette";
import data from "../data/extra-number.json";

// The same engine with two, three or four numbers to choose, on a roof where the extra ones pay and one where they don't.
const roofs = [
  { value: "canopy", name: "Canopy" },
  { value: "dome", name: "Dome" },
];
const roof = ref("canopy");
const COUNTS = [10, 20, 40, 60];

const NAMES = ["Two: bays, a", "Three: and b", "Four: and c"];
const racers = data.roofs[0].searches.map(({ depth }, at) => ({ id: depth, name: NAMES[at], colour: SERIES[[3, 2, 4][at]] }));
const points = computed(() =>
  data.roofs
    .find((one) => one.roof === roof.value)!
    .searches.flatMap(({ depth, over, found }) =>
      over.map((share, at) => ({ method: depth, tests: at + 1, over: share ?? undefined, found: found[at] })),
    ),
);
const status = computed(() =>
  roof.value === "canopy"
    ? "Two numbers never get within 1% of the best canopy."
    : "More numbers find no better dome, only more slowly.",
);
</script>

<template>
  <div class="chart-controls">
    <ChoiceRow v-model="roof" label="Roof" :options="roofs" />
  </div>
  <RaceChart :racers="racers" :points="points" :tests="[5, 60]" :most="0.15" :counts="COUNTS" :status="status" />
</template>
