<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import ChoiceRow from "@/components/post/ChoiceRow.vue";
import { useTask } from "@/core/async/use-task";
import { solver } from "../engine/client";
import { ROOFS } from "@/core/roof/roofs";
import type { Shape } from "../engine/roof";
import type { View } from "../engine/scene";
import RoofScene from "./RoofScene.vue";

// What happens inside one test, a step at a time, on the roof the post is about.
const { roof } = ROOFS[0];
const SHAPE: Shape = { bays: 8, values: [1, 2] };

const STAGES = [
  { value: "shape", name: "Shape" },
  { value: "truss", name: "Truss" },
  { value: "loads", name: "Loads" },
  { value: "forces", name: "Forces" },
  { value: "tubes", name: "Tubes" },
] as const;
type Stage = (typeof STAGES)[number]["value"];
const stage = ref<Stage>("shape");

const VIEWS: Record<Stage, View> = {
  shape: { roofing: true },
  truss: { roofing: true, truss: true },
  loads: { roofing: true, truss: true, loads: true },
  forces: { truss: true, forces: true },
  tubes: { truss: true, forces: true, sizes: true },
};

const test = useTask(async () => {
  const [look, found] = await Promise.all([solver().look(roof, SHAPE), solver().test(roof, SHAPE)]);
  if ("problem" in look) throw new Error(look.problem);
  return { surface: look.surface, truss: look.truss, found };
});
onMounted(() => test.start());

const count = (value: number) => Math.round(value).toLocaleString("en-GB");

const words = computed(() => {
  if (test.error.value) return "The solver stopped with an error.";
  const { truss, found } = test.result.value ?? {};
  if (!truss || !found || found.failure) return "Working out the roof…";
  const largest = (way: number) => count(Math.max(...found.forces.map((force) => way * force)));
  const across = [...found.diameters].map(Math.round);
  return {
    shape: "The architect's part: a surface, and four columns. None of it is up for change.",
    truss: `The engine's three numbers fill in the rest: ${SHAPE.bays} bays make ${count(truss.layers.length)} tubes and ${count(found.joints)} joints.`,
    loads: "Roofing, snow and wind land on the upper joints. The wind can press down or suck up.",
    forces: `Every tube is either stretched, up to ${largest(1)} kN, or squashed, up to ${largest(-1)} kN.`,
    tubes: `Each tube is as light as its force allows, from ${Math.min(...across)} to ${Math.max(...across)} mm across. That took ${found.analyses} rounds. The bill: ${count(found.cost)}.`,
  }[stage.value];
});
</script>

<template>
  <div class="chart-controls">
    <ChoiceRow v-model="stage" label="Step" :options="[...STAGES]" />
  </div>
  <RoofScene class="view" :picture="test.result.value" :view="VIEWS[stage]" label="The roof, one step of a test at a time." />
  <ul class="chart-legend" :class="{ off: !VIEWS[stage].forces }">
    <li><span class="key stretched" />Stretched</li>
    <li><span class="key squashed" />Squashed</li>
  </ul>
  <p class="figure-status" :class="{ failed: test.error.value }" role="status">{{ words }}</p>
</template>

<style scoped>
.view {
  /* Said outright, or the least height would widen it to keep the ratio. */
  width: 100%;
  aspect-ratio: 2;
  min-height: 15rem;
}

.chart-legend {
  justify-content: center;
}

.off {
  visibility: hidden;
}

.stretched {
  background: light-dark(#2f6fb0, #5b9fd6);
}

.squashed {
  background: light-dark(#b5532f, #d97a52);
}

.figure-status {
  min-height: 3lh;
}
</style>
