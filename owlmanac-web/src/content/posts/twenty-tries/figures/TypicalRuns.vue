<script setup lang="ts">
import { computed, onMounted, ref, shallowRef } from "vue";
import RaceChart from "@/components/post/RaceChart.vue";
import { SERIES } from "@/core/plot/palette";
import { JOINT_PRICE } from "@/core/roof/landscape";
import { RIVALS, type Typical } from "@/core/roof/race";
import { rivals } from "../engine/client";

const STARTS = 200;
const TESTS = 60;
// A grid has no luck in it, so there's no share of starts to give.
const racers = RIVALS.map((method, index) => ({
  ...method,
  colour: SERIES[index],
  ...(method.id === "grid" && { width: 1.25, untabled: true }),
}));

const points = shallowRef<Typical[]>([]);
const failed = ref(false);

onMounted(async () => {
  try {
    const each = await Promise.all(RIVALS.map(({ id }) => rivals().typical(id, STARTS, TESTS, JOINT_PRICE)));
    points.value = each.flat();
  } catch {
    failed.value = true;
  }
});

const status = computed(() => {
  if (failed.value) return "The searches stopped with an error.";
  if (!points.value.length) return "Searching…";
  return `${(STARTS * (RIVALS.length - 1)).toLocaleString("en-GB")} searches, run in your browser.`;
});
</script>

<template>
  <RaceChart
    :racers="racers"
    :points="points"
    :tests="[5, TESTS]"
    :most="0.16"
    :counts="[10, 20, 40, 60]"
    :status="status"
    :failed="failed"
  />
</template>
