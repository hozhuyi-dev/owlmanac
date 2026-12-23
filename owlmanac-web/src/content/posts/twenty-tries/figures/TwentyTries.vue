<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from "vue";
import { BAYS, DEPTHS, STEEL_PRICE, costAt, jointsIn, steelIn, type Cell } from "@/core/roof/landscape";
import { METHODS } from "../engine/methods";
import { TRIES, useGame, type PlayerId } from "../engine/use-game";
import LandscapeMap from "./LandscapeMap.vue";
import RoofView from "./RoofView.vue";

const { jointPrice, best, yours, over, error, test, finish, playAgain, testsOf, resultOf, wasTested } = useGame();

const PLAYERS: { id: PlayerId; name: string }[] = [{ id: "you", name: "You" }, ...METHODS];

const shown = ref<PlayerId>("you");
const aim = ref<Cell>();

// Choosing another player replays their tests in the order they made them.
const REPLAY_MS = 90;
const replayed = ref(TRIES);
let timer: ReturnType<typeof setInterval> | undefined;

function show(player: PlayerId) {
  clearInterval(timer);
  shown.value = player;
  replayed.value = TRIES;
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  replayed.value = 0;
  timer = setInterval(() => {
    if (++replayed.value >= TRIES) clearInterval(timer);
  }, REPLAY_MS);
}
onBeforeUnmount(() => clearInterval(timer));

function again() {
  clearInterval(timer);
  shown.value = "you";
  replayed.value = TRIES;
  playAgain();
}

const tests = computed(() => testsOf(shown.value).slice(0, replayed.value));

// The roof drawn: the one pointed at, else the last one tested, else one to start from.
const drawn = computed<Cell>(() => aim.value ?? tests.value.at(-1) ?? { row: 5, col: 32 });

const count = (value: number) => Math.round(value).toLocaleString("en-GB");
const size = ({ row, col }: Cell) => `${BAYS[row]} bays, ${DEPTHS[col].toFixed(2)} m deep`;
const share = (value: number) => `${(value * 100).toFixed(1)}%`;

// What a roof costs, and why. Its joints can be counted by looking; its steel takes a test, so that's
// only told for a roof that has been tested, until the landscape is out.
const told = computed(() => over.value || wasTested(drawn.value));
const cost = computed(() => (told.value ? costAt(drawn.value, jointPrice.value) : undefined));
const bill = computed(() => {
  const steel = told.value ? steelIn(drawn.value) : undefined;
  const joints = jointsIn(drawn.value);
  return [
    { name: "Steel", amount: steel === undefined ? "? kg" : `${count(steel)} kg`, price: STEEL_PRICE, cost: steel && steel * STEEL_PRICE },
    { name: "Joints", amount: count(joints), price: jointPrice.value, cost: joints * jointPrice.value },
  ];
});

const readout = computed(() => {
  if (!told.value) return size(drawn.value);
  if (cost.value === undefined) return `${size(drawn.value)}: can't be built`;
  return over.value ? `${size(drawn.value)}: ${share(cost.value / best.value.cost - 1)} over` : size(drawn.value);
});

const lowest = computed(() => Math.min(...yours.value.map((one) => one.cost ?? Infinity)));

const status = computed(() => {
  if (error.value) return "The other searches stopped with an error.";
  if (over.value) {
    const result = resultOf("you");
    if (result?.over === undefined) return "None of your roofs could be built. The best is ringed.";
    return result.after
      ? `You got within 1% of the best on test ${result.after}.`
      : `Your cheapest is ${share(result.over)} over the best, which is ringed.`;
  }
  if (!yours.value.length) return `Pick a roof to test. You have ${TRIES} tries.`;
  const left = TRIES - yours.value.length;
  const cheapest = Number.isFinite(lowest.value) ? `Your cheapest costs ${count(lowest.value)}.` : "None could be built yet.";
  return `${cheapest} ${left} ${left === 1 ? "try" : "tries"} left.`;
});

const rows = computed(() => PLAYERS.map((player) => ({ ...player, result: resultOf(player.id) })));
</script>

<template>
  <div class="game">
    <label class="price">
      <span>A joint costs {{ jointPrice }}</span>
      <input v-model.number="jointPrice" type="range" min="10" max="600" step="10" :disabled="yours.length > 0" />
    </label>
    <RoofView :row="drawn.row" :depth="DEPTHS[drawn.col]" />
    <p class="readout">{{ readout }}</p>
    <table class="bill">
      <tbody>
        <tr v-for="line in bill" :key="line.name">
          <th scope="row">{{ line.name }}</th>
          <td class="number">{{ line.amount }}</td>
          <td class="number">× {{ line.price }}</td>
          <td class="number">{{ line.cost === undefined ? "?" : count(line.cost) }}</td>
        </tr>
        <tr class="total">
          <th scope="row" colspan="3">Cost</th>
          <td class="number">{{ cost === undefined ? "?" : count(cost) }}</td>
        </tr>
      </tbody>
    </table>
    <LandscapeMap
      :tests="tests"
      :joint-price="jointPrice"
      :best="over ? best : undefined"
      :open="!over"
      @aim="aim = $event"
      @pick="test"
    />
    <div class="chart-controls">
      <button v-if="!over" type="button" :disabled="!yours.length" @click="finish">Stop and show the map</button>
      <button v-else type="button" @click="again">Play again</button>
    </div>
    <p class="figure-status" :class="{ failed: error }" role="status">{{ status }}</p>
    <table class="results">
      <colgroup>
        <col class="who" />
        <col class="over" />
        <col />
      </colgroup>
      <thead>
        <tr>
          <th scope="col">{{ TRIES }} tries each</th>
          <th scope="col" class="number">Over the best</th>
          <th scope="col" class="number">Within 1% after</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="row in rows" :key="row.id" :class="{ current: over && shown === row.id }">
          <th scope="row">
            <button type="button" :disabled="!row.result" :aria-pressed="over && shown === row.id" @click="show(row.id)">
              {{ row.name }}
            </button>
          </th>
          <td class="number">{{ row.result?.over === undefined ? "–" : share(row.result.over) }}</td>
          <td class="number">
            {{ !row.result ? "–" : row.result.after ? `${row.result.after} ${row.result.after === 1 ? "test" : "tests"}` : "never" }}
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<style scoped>
.readout {
  margin: 0.25rem 0;
  font-size: 0.875rem;
  font-variant-numeric: tabular-nums;
  text-align: center;
}

.chart-controls {
  margin: 0.75rem 0 0;
}

.chart-controls button {
  min-width: 11.5rem;
  min-height: 2.5rem;
}

.price {
  display: flex;
  gap: 1rem;
  align-items: center;
  margin-bottom: 0.5rem;
  font-size: 0.875rem;
  font-variant-numeric: tabular-nums;
}

/* As wide as its longest, so the slider never moves under the thumb. */
.price span {
  min-width: 8rem;
}

.price input {
  flex: 1;
  min-width: 0;
  height: 2.5rem;
  margin: 0;
  accent-color: var(--accent);
}

.bill {
  max-width: 24rem;
  margin: 0 auto 0.75rem;
}

.bill th {
  width: 20%;
  font-weight: 400;
}

/* The heaviest roof's steel fits on a line at 320px. */
.bill td {
  white-space: nowrap;
}

.bill td:nth-child(2) {
  width: 32%;
}

.bill th,
.bill td {
  padding-block: 0.2rem;
}

.bill .total th,
.bill .total td {
  border-bottom: 0;
  font-weight: 600;
}

/* Room for two lines on a phone, so a longer message never moves the table. */
.figure-status {
  min-height: 2lh;
}

@media (min-width: 40rem) {
  .figure-status {
    min-height: 1lh;
  }
}

table {
  display: table;
  width: 100%;
  table-layout: fixed;
  border-collapse: collapse;
  font-size: 0.875rem;
  font-variant-numeric: tabular-nums;
}

col.who {
  width: 32%;
}

col.over {
  width: 28%;
}

th,
td {
  padding: 0;
  border-bottom: 1px solid var(--line);
  line-height: 1.3;
  text-align: left;
  vertical-align: middle;
}

thead th {
  padding-block: 0.35rem;
}

.number {
  text-align: right;
}

.results button {
  width: 100%;
  min-height: 2.5rem;
  padding: 0;
  border: 0;
  background: none;
  color: var(--fg);
  font: inherit;
  font-weight: 400;
  text-align: left;
  text-decoration: underline;
  text-decoration-color: var(--accent);
  text-underline-offset: 4px;
  cursor: pointer;
}

.results button:disabled {
  color: var(--muted);
  text-decoration-color: transparent;
  cursor: default;
}

.results .current {
  background: var(--surface);
}
</style>
