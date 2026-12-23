<script setup lang="ts">
import { computed, ref } from "vue";
import ChoiceRow from "@/components/post/ChoiceRow.vue";
import RaceChart from "@/components/post/RaceChart.vue";
import { SERIES } from "@/core/plot/palette";
import bracket from "../data/bracket.json";
import fourNumbers from "../data/four-numbers.json";
import { RACERS } from "../engine/racers";

// Raced beforehand (see the README): four numbers to choose, without and with limits.
type Raced = { starts: number; methods: Record<string, { over: (number | null)[]; found: number[] }> };

const PROBLEMS = {
  roof: { raced: fourNumbers as Raced, most: 0.12 },
  bracket: { raced: bracket as Raced, most: 1.5 },
};
const OPTIONS = [
  { value: "roof", name: "Roof, four numbers" },
  { value: "bracket", name: "Bracket, five limits" },
];
const problem = ref("roof");
const shown = computed(() => PROBLEMS[problem.value as keyof typeof PROBLEMS]);

// The engine told only whether a bracket passed. The roof has no limits, so there it's the engine itself.
const TOLD_LESS = { id: "pass/fail", name: "Ours, told pass or fail", colour: SERIES[4], width: 2 };
const racers = [...RACERS.slice(0, -1), TOLD_LESS, RACERS.at(-1)!];

const points = computed(() =>
  Object.entries(shown.value.raced.methods).flatMap(([method, { over, found }]) =>
    over.map((share, at) => ({ method, tests: at + 1, over: share ?? undefined, found: found[at] })),
  ),
);
const status = computed(() => `${shown.value.raced.starts} searches each, run beforehand.`);
</script>

<template>
  <div class="chart-controls"><ChoiceRow v-model="problem" label="Problem" :options="OPTIONS" /></div>
  <RaceChart :racers="racers" :points="points" :tests="[5, 60]" :most="shown.most" :counts="[20, 40, 60]" :status="status" />
</template>
