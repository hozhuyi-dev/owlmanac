<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useTask } from "@/core/async/use-task";
import { costColour, costLegend, doubtColour, doubtLegend } from "@/core/roof/bands";
import { JOINT_PRICE, bestAt, everyCell, type Cell } from "@/core/roof/landscape";
import { SPREAD_OUT } from "@/core/roof/race";
import type { Guess } from "@/core/roof/searches";
import { savingColour, savingLegend } from "../engine/bands";
import { searcher } from "../engine/client";
import { roof, saving, standing, thousands } from "../engine/words";
import SearchMap from "./SearchMap.vue";

// The engine's own search: its guess, its doubt, and what they make a test worth.
const MOST = 25;
const VIEWS = [
  { value: "guess", name: "Guess" },
  { value: "doubt", name: "Doubt" },
  { value: "worth", name: "Worth" },
];
const best = bestAt(JOINT_PRICE);

const view = ref("worth");
const count = ref(SPREAD_OUT);
const seed = ref(0);

const search = useTask((start: number) => searcher().watch("engine", start, MOST));
onMounted(() => search.start(seed.value));

function startAgain() {
  count.value = SPREAD_OUT;
  search.start(++seed.value);
}

const moment = computed(() => search.result.value?.moments[count.value - SPREAD_OUT]);
const colour = (guess: Guess) => {
  if (view.value === "doubt") return doubtColour(guess);
  return view.value === "worth" ? savingColour(guess.saves ?? 0) : costColour(guess.cost, best.cost);
};
const fills = computed(() => moment.value?.guesses.map(colour));
const legend = computed(() => {
  if (view.value === "doubt") return { title: "Give or take", items: doubtLegend };
  return view.value === "worth" ? savingLegend : { title: "Guess, over the cheapest", items: costLegend };
});

const aim = ref<Cell>();
const guessAt = (cell: Cell) => moment.value!.guesses[everyCell.findIndex(({ row, col }) => row === cell.row && col === cell.col)];

const status = computed(() => {
  if (search.error.value) return "The search stopped with an error.";
  if (!moment.value) return "Searching…";
  if (aim.value) {
    const { low, high, saves = 0 } = guessAt(aim.value);
    return `${roof(aim.value)}: ${thousands(low)} to ${thousands(high)}. A test should save ${saving(saves)}.`;
  }
  const { next, settled } = moment.value;
  const standingNow = standing(search.result.value!.tests.slice(0, count.value), best.cost);
  const then = settled ? "It would stop here." : `The next test should save ${saving(guessAt(next).saves ?? 0)}.`;
  return `${standingNow}. ${then}`;
});
</script>

<template>
  <SearchMap
    v-model:view="view"
    v-model:count="count"
    :views="VIEWS"
    view-label="What the map shows"
    :tests="search.result.value?.tests ?? []"
    :most="MOST"
    :next="moment?.next"
    :best="best"
    :fills="fills"
    :legend="legend"
    :status="status"
    :failed="!!search.error.value"
    @aim="aim = $event"
  >
    <button type="button" @click="startAgain">New start</button>
  </SearchMap>
</template>

<style scoped>
button {
  min-height: 2.5rem;
  white-space: nowrap;
}
</style>
