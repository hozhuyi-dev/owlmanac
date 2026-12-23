<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useTask } from "@/core/async/use-task";
import { JOINT_PRICE, cheapest, costAt, everyCell, steelIn, type Cell, type Test } from "@/core/roof/landscape";
import { SPREAD_OUT } from "@/core/roof/race";
import type { Guess } from "@/core/roof/searches";
import { chanceColour, chanceLegend, savingColour, savingLegend } from "../engine/bands";
import { searcher } from "../engine/client";
import { roof, saving, standing } from "../engine/words";
import SearchMap from "./SearchMap.vue";

// The engine again, when the steel may only weigh so much: a saving counts for as much as its chance of passing.
const MOST_STEEL = 17_000;
const SEED = 6;
const MOST = 20;
const VIEWS = [
  { value: "saving", name: "Saving" },
  { value: "chance", name: "Chance" },
  { value: "both", name: "Both" },
];

const passes = (cell: Cell) => (steelIn(cell) ?? Infinity) <= MOST_STEEL;
const best = cheapest(everyCell.filter(passes).map((cell) => ({ ...cell, cost: costAt(cell, JOINT_PRICE) })))!;
const passing = (tests: Test[]) => tests.filter(passes);

const view = ref("both");
const count = ref(8);

const search = useTask(() => searcher().watch("engine", SEED, MOST, MOST_STEEL));
onMounted(() => search.start());

const moment = computed(() => search.result.value?.moments[count.value - SPREAD_OUT]);
/** What a test would save if the roof passes. Nothing to save on until one has. */
const ifItPasses = ({ saves, passes }: Guess) => (saves === undefined ? undefined : saves / Math.max(passes, 1e-9));
const started = computed(() => moment.value?.guesses[0].saves !== undefined);

const fills = computed(() =>
  moment.value?.guesses.map((guess) => {
    if (view.value === "chance" || (view.value === "both" && !started.value)) return chanceColour(guess.passes);
    const saves = view.value === "both" ? guess.saves : ifItPasses(guess);
    return saves === undefined ? undefined : savingColour(saves);
  }),
);
const legend = computed(() => {
  if (view.value === "chance" || (view.value === "both" && !started.value)) return chanceLegend;
  return view.value === "both" ? savingLegend : { ...savingLegend, title: "Expected to save, if it passes" };
});

const aim = ref<Cell>();
const status = computed(() => {
  if (search.error.value) return "The search stopped with an error.";
  if (!moment.value) return "Searching…";
  if (aim.value) {
    const guess = moment.value.guesses[everyCell.findIndex(({ row, col }) => row === aim.value!.row && col === aim.value!.col)];
    const saves = ifItPasses(guess);
    const chance = `${Math.round(guess.passes * 100)}% likely to pass`;
    return saves === undefined ? `${roof(aim.value)}: ${chance}.` : `${roof(aim.value)}: ${chance}, and then saves ${saving(saves)}.`;
  }
  const now = standing(passing(search.result.value!.tests.slice(0, count.value)), best.cost);
  return started.value ? `${now}.` : `${now}, so it tests wherever passing is likeliest.`;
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
    :fails="(test) => !passes(test)"
    :status="status"
    :failed="!!search.error.value"
    @aim="aim = $event"
  />
</template>
