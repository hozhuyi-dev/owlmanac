<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import RoofMap from "@/components/post/RoofMap.vue";
import { useTask } from "@/core/async/use-task";
import { SERIES } from "@/core/plot/palette";
import { costColour, costLegend, tint } from "@/core/roof/bands";
import { BAYS, DEPTHS, JOINT_PRICE, bestAt, costAt, everyCell, type Cell } from "@/core/roof/landscape";
import { surface } from "../engine/client";
import type { Guess } from "../engine/surface.worker";
import ChoiceRow from "./ChoiceRow.vue";

// The surface over both numbers: its guess, its doubt, and what the roofs really cost.
const [FEWEST, MOST, STEP] = [5, 40, 5];
const SEED = 4;
const best = bestAt(JOINT_PRICE);
const real = everyCell.map((cell) => costAt(cell, JOINT_PRICE));

const VIEWS = [
  { value: "guess", name: "Guess" },
  { value: "doubt", name: "Doubt" },
  { value: "real", name: "Real" },
];
const view = ref("guess");
const count = ref(10);

const look = useTask((tests: number) => surface().picture(tests, MOST, SEED));
onMounted(() => look.start(count.value));
watch(count, look.start);

/** Give or take this much, as a share of the guess. */
const doubtOf = (guess: Guess) => (guess.high - guess.low) / 2 / guess.cost;
const DOUBTS = [
  { upTo: 0.02, strength: 6, label: "2%" },
  { upTo: 0.05, strength: 22, label: "5%" },
  { upTo: 0.1, strength: 42, label: "10%" },
  { upTo: 0.2, strength: 64, label: "20%" },
  { upTo: Infinity, strength: 95, label: "20%+" },
];
const doubtColour = (share: number) => tint(DOUBTS.find((band) => share <= band.upTo)!.strength, SERIES[3]);
const legend = computed(() =>
  view.value === "doubt"
    ? { title: "Give or take", items: DOUBTS.map(({ strength, label }) => ({ colour: tint(strength, SERIES[3]), label })) }
    : { title: "Over the cheapest", items: costLegend },
);

const fills = computed(() => {
  if (view.value === "real") return real.map((cost) => (cost === undefined ? undefined : costColour(cost, best.cost)));
  return look.result.value?.guesses.map((guess) => {
    if (view.value === "doubt") return doubtColour(doubtOf(guess));
    return guess.builds < 0.5 ? undefined : costColour(guess.cost, best.cost);
  });
});

const dots = computed(() => (look.result.value?.tests ?? []).map((test) => ({ ...test, failed: test.cost === undefined })));

const aim = ref<Cell>();
const thousands = (cost: number) => `${(cost / 1000).toFixed(1)}k`;
const status = computed(() => {
  if (look.error.value) return "The surface couldn't be worked out.";
  const guesses = look.result.value?.guesses;
  if (!guesses) return "Fitting…";
  const at = aim.value ? everyCell.findIndex(({ row, col }) => row === aim.value!.row && col === aim.value!.col) : -1;
  if (at < 0) return "Point at a roof to compare its guess with what it really costs.";
  const { row, col } = everyCell[at];
  const guess = guesses[at];
  const truth = real[at] === undefined ? "can't be built" : `really ${thousands(real[at])}`;
  return `${BAYS[row]} bays, ${DEPTHS[col].toFixed(2)} m: ${thousands(guess.cost)} (${thousands(guess.low)} to ${thousands(guess.high)}), ${truth}.`;
});
</script>

<template>
  <div class="chart-controls">
    <ChoiceRow v-model="view" label="What the map shows" :options="VIEWS" />
    <label>
      <span class="tests">Tests: {{ count }}</span>
      <input v-model.number="count" type="range" :min="FEWEST" :max="MOST" :step="STEP" />
    </label>
  </div>
  <RoofMap
    :fills="fills"
    :dots="dots"
    :best="view === 'real' ? best : undefined"
    :legend="legend"
    label="Map of roofs. Arrow keys move over it, and the line below says what each is guessed to cost."
    @aim="aim = $event"
  />
  <p class="figure-status" :class="{ failed: look.error.value }" role="status">{{ status }}</p>
</template>

<style scoped>
label {
  display: flex;
  flex: 1 1 14rem;
  gap: 0.75rem;
  align-items: center;
}

.tests {
  min-width: 4.5rem;
  font-variant-numeric: tabular-nums;
}

label input {
  height: 2.5rem;
  margin: 0;
}

.figure-status {
  min-height: 2lh;
  font-variant-numeric: tabular-nums;
}

@media (min-width: 40rem) {
  .figure-status {
    min-height: 1lh;
  }
}
</style>
