<script setup lang="ts">
import { computed } from "vue";
import RoofMap from "@/components/post/RoofMap.vue";
import { costColour, costLegend } from "@/core/roof/bands";
import { cheapest, costAt, everyCell, type Cell, type Test } from "@/core/roof/landscape";

// The reader's tests, and once the game is over, the whole landscape behind them.
const props = defineProps<{
  tests: Test[];
  jointPrice: number;
  /** The cheapest design there is. Shows the whole landscape, measured against it. */
  best?: Test & { cost: number };
  /** Whether a design can be picked. */
  open: boolean;
}>();
const emit = defineEmits<{ aim: [cell: Cell | undefined]; pick: [cell: Cell] }>();

const fills = computed(() => {
  const best = props.best;
  if (!best) return undefined;
  return everyCell.map((cell) => {
    const cost = costAt(cell, props.jointPrice);
    return cost === undefined ? undefined : costColour(cost, best.cost);
  });
});

// Before the landscape is shown, the only yardstick is the cheapest test so far.
const dots = computed(() => {
  const found = cheapest(props.tests);
  const lowest = props.best?.cost ?? found?.cost ?? 1;
  return props.tests.map((test) => ({
    ...test,
    fill: test.cost === undefined ? undefined : costColour(test.cost, lowest),
    failed: test.cost === undefined,
    cheapest: test.row === found?.row && test.col === found.col,
  }));
});
</script>

<template>
  <RoofMap
    :fills="fills"
    :dots="dots"
    :best="best"
    :open="open"
    :legend="{ title: 'Over the cheapest', items: costLegend }"
    label="Map of roofs. Arrow keys change the bays and the depth, and Enter tests that roof."
    @aim="emit('aim', $event)"
    @pick="emit('pick', $event)"
  />
</template>
