<script setup lang="ts">
import { computed, onMounted, ref, shallowRef } from "vue";
import RaceChart from "@/components/post/RaceChart.vue";
import { median, typical, type Typical } from "@/core/roof/race";
import { TESTS, manyRuns } from "../engine/client";
import { RACERS } from "../engine/racers";

const points = shallowRef<Typical[]>([]);
const stopped = ref<number>();
const done = ref(0);
const failed = ref(false);

onMounted(async () => {
  try {
    for (const { id } of RACERS) {
      const runs = await manyRuns(id, (count) => (done.value = count));
      points.value = [...points.value, ...typical(id, runs.map((run) => run.over))];
      if (id === "engine") stopped.value = median(runs.map((run) => run.stopped ?? Infinity));
    }
  } catch {
    failed.value = true;
  }
});

const status = computed(() => {
  if (failed.value) return "The searches stopped with an error.";
  if (stopped.value === undefined) return `Searching… ${done.value} done.`;
  return `Left to itself, our engine typically stops after ${stopped.value} tests.`;
});
</script>

<template>
  <RaceChart
    :racers="RACERS"
    :points="points"
    :tests="[5, TESTS]"
    :most="0.1"
    :counts="[10, 20, 30]"
    :status="status"
    :failed="failed"
  />
</template>
