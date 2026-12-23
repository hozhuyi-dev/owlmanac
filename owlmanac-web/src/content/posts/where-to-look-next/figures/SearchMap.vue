<script setup lang="ts">
import { computed } from "vue";
import ChoiceRow from "@/components/post/ChoiceRow.vue";
import RoofMap from "@/components/post/RoofMap.vue";
import type { Cell, Test } from "@/core/roof/landscape";
import { SPREAD_OUT } from "@/core/roof/race";

// A search to step through: the roofs tested so far, the one it tests next, and what it goes by.
const props = defineProps<{
  views: { value: string; name: string }[];
  viewLabel: string;
  /** Every test of the search, in order. */
  tests: Test[];
  most: number;
  next?: Cell;
  best: Cell;
  fills?: (string | undefined)[];
  legend: { title: string; items: { colour: string; label: string }[] };
  /** Marks a tested roof as no good. Only one that can't be built, by default. */
  fails?: (test: Test) => boolean;
  status: string;
  failed?: boolean;
}>();
const emit = defineEmits<{ aim: [cell: Cell | undefined] }>();
const view = defineModel<string>("view", { required: true });
const count = defineModel<number>("count", { required: true });

const fails = (test: Test) => (props.fails ? props.fails(test) : test.cost === undefined);
const dots = computed(() => props.tests.slice(0, count.value).map((test) => ({ ...test, failed: fails(test) })));
</script>

<template>
  <div class="chart-controls">
    <ChoiceRow v-model="view" :label="viewLabel" :options="views" />
    <label>
      <span class="tests">Tests: {{ count }}</span>
      <input v-model.number="count" type="range" :min="SPREAD_OUT" :max="most" />
    </label>
    <slot />
  </div>
  <RoofMap
    :fills="fills"
    :dots="dots"
    :best="best"
    :next="next"
    :legend="legend"
    label="Map of roofs. Arrow keys move over it, and the line below says more about each."
    @aim="emit('aim', $event)"
  />
  <p class="figure-status" :class="{ failed }" role="status">{{ status }}</p>
</template>

<style scoped>
label {
  display: flex;
  flex: 1 1 10rem;
  gap: 0.75rem;
  /* Shrinks, so a button fits beside it on a phone. */
  min-width: 0;
  align-items: center;
}

.tests {
  min-width: 4.5rem;
  font-variant-numeric: tabular-nums;
}

label input {
  height: 2.5rem;
  min-width: 0;
  margin: 0;
}

.figure-status {
  min-height: 2lh;
  font-variant-numeric: tabular-nums;
}
</style>
