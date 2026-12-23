<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import TestsChart from "@/components/post/TestsChart.vue";
import { EXAMPLES } from "../engine/examples";
import { BATCH, MOST_TESTS, useBench } from "../engine/use-bench";
import { passes, rangeOf, say, sayProblem } from "../engine/words";
import CodeEditor from "./CodeEditor.vue";

const bench = useBench();
const { source, original, phase, ranges, tests, cheapest, sure, all, cut, problem, error } = bench;
onMounted(bench.restore);

const example = computed({ get: () => bench.example.value, set: bench.choose });

const charted = computed(() => tests.value.map((test) => ({ cost: test.outcome.cost, passes: passes(test) })));
const scale = computed(() => rangeOf(tests.value, 2 * ranges.value.length + 1));
/** Room for this batch and the ones before, never less than one. */
const room = computed(() => Math.max(1, Math.ceil(tests.value.length / BATCH)) * BATCH);

// Which test is on show: the latest while it works, then the cheapest, then the reader's pick.
const chosen = ref(0);
watch([tests, phase], () => (chosen.value = Math.max(0, phase.value === "idle" ? (cheapest.value ?? tests.value.length - 1) : tests.value.length - 1)));

const shown = computed(() => {
  const broken = problem.value?.design;
  const test = broken ? { design: broken, outcome: {} } : tests.value[chosen.value];
  if (!test) return undefined;
  return {
    title: broken ? `Test ${tests.value.length + 1}` : `Test ${chosen.value + 1}`,
    cost: test.outcome.cost,
    numbers: ranges.value.map(({ name }, at) => ({ name, value: say(test.design[at]) })),
    uses: Object.entries(test.outcome.uses ?? {}).map(([name, use]) => ({ name, value: use < 10 ? `${Math.round(use * 100)}%` : "over 1,000%", over: use > 1 })),
    failed: !broken && test.outcome.cost === undefined,
  };
});

const full = computed(() => all.value || tests.value.length >= MOST_TESTS);
const button = computed(() => {
  if (phase.value !== "idle") return "Stop";
  return tests.value.length && !problem.value && !cut.value ? `${BATCH} more` : `Run ${BATCH} tests`;
});

const status = computed(() => {
  if (error.value) return "Python couldn't start. It has to be downloaded, so check your connection and try again.";
  if (problem.value) return sayProblem(problem.value);
  const count = tests.value.length;
  if (phase.value === "starting") return "Starting. Python, and whatever your code imports, is downloaded the first time.";
  const best = cheapest.value === undefined ? undefined : say(tests.value[cheapest.value].outcome.cost!);
  if (phase.value === "testing") return `Test ${count + 1}. ${best ? `Cheapest so far: ${best}.` : count ? "None will do yet." : ""}`;
  if (cut.value) return `Stopped in the middle of test ${count + 1}, so the next run starts over.`;
  if (!count) return "The engine picks the numbers, and your code says what they cost.";
  if (!best) return `${count} tests, and none will do.`;
  const found = `Cheapest: ${best}, on test ${cheapest.value! + 1}.`;
  if (all.value) return `${found} That's every design there is.`;
  return `${found} ${sure.value ? `The engine was sure after ${sure.value}.` : "The engine isn't sure yet."}`;
});
</script>

<template>
  <div class="bench">
    <div class="top">
      <select v-model="example" aria-label="Code to start from">
        <option v-for="one in EXAMPLES" :key="one.id" :value="one.id">{{ one.name }}</option>
      </select>
      <button type="button" :disabled="source === original" @click="bench.reset">Reset</button>
      <p v-if="shown" class="bill">
        {{ shown.title }}<br />
        <b v-if="shown.cost !== undefined">{{ say(shown.cost) }}</b>
        <template v-else>{{ shown.failed ? "can't be done" : "broke" }}</template>
      </p>
    </div>
    <CodeEditor class="code" :text="source" :wrong="problem?.line ?? undefined" @write="bench.write" />
    <div class="go">
      <button v-if="phase !== 'idle'" type="button" @click="bench.stop">{{ button }}</button>
      <button v-else type="button" class="main" :disabled="full" @click="bench.run">{{ button }}</button>
      <p class="figure-status" :class="{ failed: error, wrong: problem }" role="status">{{ status }}</p>
    </div>
    <TestsChart v-model="chosen" :tests="charted" :most="room" :range="scale" :running="phase !== 'idle'" />
    <dl class="numbers" aria-label="The test on show">
      <template v-if="shown">
        <div v-for="one in shown.numbers" :key="one.name" class="tuned">
          <dt>{{ one.name }}</dt>
          <dd>{{ one.value }}</dd>
        </div>
        <div v-for="one in shown.uses" :key="`limit ${one.name}`" :class="{ over: one.over }">
          <dt>{{ one.name }}</dt>
          <dd>{{ one.value }}</dd>
        </div>
      </template>
    </dl>
  </div>
</template>

<style scoped>
.bench {
  display: grid;
  gap: 0.5rem;
  font-size: 0.875rem;
}

.top {
  display: flex;
  gap: 0.5rem;
  align-items: center;
  height: 2.5rem;
}

.top select,
.bench button {
  height: 2.5rem;
  padding: 0 0.75rem;
  border: 1px solid var(--line);
  border-radius: 0.375rem;
  background: var(--surface);
  color: var(--fg);
  font: inherit;
  cursor: pointer;
}

.bench button:disabled {
  cursor: default;
  opacity: 0.6;
}

.bill {
  flex: 1;
  margin: 0;
  color: var(--muted);
  font-size: 0.75rem;
  font-variant-numeric: tabular-nums;
  line-height: 1.4;
  text-align: right;
}

.bill b {
  color: var(--fg);
  font-size: 0.9375rem;
  font-weight: 600;
}

/* The code takes the height the rest leaves, so all of it is on screen at once, down to a small phone. */
.code {
  height: clamp(10.5rem, 100svh - 26rem, 22rem);
}

.go {
  display: grid;
  grid-template-columns: 7.5rem 1fr;
  gap: 0.75rem;
  align-items: center;
}

.bench .go button {
  height: 2.75rem;
}

.bench .go .main {
  border-color: var(--accent);
  background: var(--accent);
  color: var(--bg);
  font-weight: 600;
}

/* Room for three short lines. A longer message, from Python, scrolls. */
.figure-status {
  display: grid;
  align-content: safe center;
  height: 3.25rem;
  margin: 0;
  overflow-y: auto;
  font-size: 0.8125rem;
  line-height: 1.3;
  overflow-wrap: anywhere;
}

.wrong {
  color: var(--danger);
}

/* Always as tall, however many numbers there are: past three lines, they scroll. */
.numbers {
  display: flex;
  flex-wrap: wrap;
  align-content: start;
  gap: 0 0.875rem;
  height: 3.75rem;
  margin: 0;
  overflow-y: auto;
  font-size: 0.8125rem;
  font-variant-numeric: tabular-nums;
  line-height: 1.25rem;
}

.numbers div {
  display: flex;
  gap: 0.375rem;
}

.numbers dt {
  color: var(--muted);
}

.numbers dd {
  margin: 0;
}

/* What the engine chose is in its colour, as in the last post. */
.tuned dd {
  color: var(--accent);
  font-weight: 600;
}

.over dt,
.over dd {
  color: var(--danger);
}
</style>
