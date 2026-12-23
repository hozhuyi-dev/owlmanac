<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from "vue";
import FoundTable from "@/components/post/FoundTable.vue";
import { useTask } from "@/core/async/use-task";
import { costColour, costLegend, doubtColour, doubtLegend } from "@/core/roof/bands";
import { JOINT_PRICE, bestAt } from "@/core/roof/landscape";
import { SPREAD_OUT, typical, type SurfaceId, type Typical } from "@/core/roof/race";
import { manyRuns, searcher } from "../engine/client";
import { standing } from "../engine/words";
import SearchMap from "./SearchMap.vue";

// The surface's guess alone, or its doubt alone, choosing every test after the same first five.
const SEED = 0;
const MOST = 20;
const COUNTS = [10, 20, 30];
const RULES: { value: SurfaceId; name: string }[] = [
  { value: "cheapest", name: "Cheapest guess" },
  { value: "doubt", name: "Most doubt" },
];
const best = bestAt(JOINT_PRICE);

const rule = ref<string>("cheapest");
const count = ref(12);

const search = useTask((method: string) => searcher().watch(method as SurfaceId, SEED, MOST));
const summaries = reactive<Partial<Record<SurfaceId, Typical[]>>>({});
onMounted(async () => {
  await search.start(rule.value);
  for (const { value } of RULES) {
    // The table stays at its dashes if this fails; the map has its own say.
    const runs = await manyRuns(value).catch(() => undefined);
    if (runs) summaries[value] = typical(value, runs.map((run) => run.over));
  }
});
watch(rule, search.start);

// The search shown is the last to arrive, so its colours go by its own rule, not the one just pressed.
const shown = ref(rule.value);
watch(search.result, () => (shown.value = rule.value));

const moment = computed(() => search.result.value?.moments[count.value - SPREAD_OUT]);
const fills = computed(() =>
  moment.value?.guesses.map((guess) => (shown.value === "doubt" ? doubtColour(guess) : costColour(guess.cost, best.cost))),
);
const legend = computed(() =>
  shown.value === "doubt" ? { title: "Give or take", items: doubtLegend } : { title: "Guess, over the cheapest", items: costLegend },
);

const status = computed(() => {
  if (search.error.value) return "The search stopped with an error.";
  if (!search.result.value) return "Searching…";
  return `${standing(search.result.value.tests.slice(0, count.value), best.cost)}.`;
});

const rows = computed(() =>
  RULES.map(({ value, name }) => ({ name, found: COUNTS.map((tests) => summaries[value]?.[tests - 1].found) })),
);
</script>

<template>
  <SearchMap
    v-model:view="rule"
    v-model:count="count"
    :views="RULES"
    view-label="How the next test is chosen"
    :tests="search.result.value?.tests ?? []"
    :most="MOST"
    :next="moment?.next"
    :best="best"
    :fills="fills"
    :legend="legend"
    :status="status"
    :failed="!!search.error.value"
  />
  <FoundTable :counts="COUNTS" :rows="rows" />
</template>
