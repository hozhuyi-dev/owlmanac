<script setup lang="ts">
import { computed, ref } from "vue";
import { BAYS, DEPTHS, everyCell, type Cell } from "@/core/roof/landscape";

// A map of every roof: depth across, bays down. What its colours and dots mean is up to the figure.
export type Dot = Cell & { fill?: string; failed?: boolean; cheapest?: boolean };

const props = defineProps<{
  /** A colour for each of `everyCell`, or undefined to leave it blank. Nothing is shown without it. */
  fills?: (string | undefined)[];
  dots: Dot[];
  /** Rings the best roof. */
  best?: Cell;
  /** Rings the roof about to be tested. */
  next?: Cell;
  label: string;
  legend: { title: string; items: { colour: string; label: string }[] };
  /** Whether a press picks a roof, not just points at it. */
  open?: boolean;
}>();
const emit = defineEmits<{ aim: [cell: Cell | undefined]; pick: [cell: Cell] }>();

const ROWS = BAYS.length;
const COLS = DEPTHS.length;

const cells = computed(() => everyCell.map((cell, at) => ({ ...cell, fill: props.fills?.[at] })).filter((cell) => cell.fill));

const place = ({ row, col }: Cell) => ({
  left: `${((col + 0.5) / COLS) * 100}%`,
  top: `${((row + 0.5) / ROWS) * 100}%`,
});

const depthTicks = [0.5, 1, 1.5, 2, 2.5, 3, 3.5, 4].map((depth) => ({
  depth,
  col: DEPTHS.findIndex((d) => Math.abs(d - depth) < 1e-6),
}));
const bayTicks = [4, 6, 8, 10, 12, 14, 16].map((bays) => ({ bays, row: BAYS.indexOf(bays) }));

const map = ref<HTMLElement | null>(null);
const aim = ref<Cell>();
const byKey = ref(false);

function look(cell: Cell | undefined) {
  aim.value = cell;
  emit("aim", cell);
}

function under(event: MouseEvent): Cell {
  const box = map.value!.getBoundingClientRect();
  const at = (share: number, count: number) => Math.min(count - 1, Math.max(0, Math.floor(share * count)));
  return {
    row: at((event.clientY - box.top) / box.height, ROWS),
    col: at((event.clientX - box.left) / box.width, COLS),
  };
}

function hover(event: PointerEvent) {
  if (event.pointerType === "touch") return;
  byKey.value = false;
  look(under(event));
}

function press(event: MouseEvent) {
  const cell = under(event);
  byKey.value = false;
  look(cell);
  if (props.open) emit("pick", cell);
}

const MOVES: Record<string, [number, number]> = {
  ArrowUp: [-1, 0],
  ArrowDown: [1, 0],
  ArrowLeft: [0, -1],
  ArrowRight: [0, 1],
};

function key(event: KeyboardEvent) {
  const from = aim.value ?? { row: Math.floor(ROWS / 2), col: Math.floor(COLS / 2) };
  const move = MOVES[event.key];
  if (move) {
    const stride = event.shiftKey ? 5 : 1;
    byKey.value = true;
    look({
      row: Math.min(ROWS - 1, Math.max(0, from.row + move[0])),
      col: Math.min(COLS - 1, Math.max(0, from.col + move[1] * stride)),
    });
  } else if ((event.key === "Enter" || event.key === " ") && aim.value) {
    if (props.open) emit("pick", aim.value);
  } else {
    return;
  }
  event.preventDefault();
}
</script>

<template>
  <div class="landscape">
    <span class="axis-name bays" aria-hidden="true">Bays</span>
    <div class="ticks bays" aria-hidden="true">
      <span v-for="tick in bayTicks" :key="tick.bays" :style="{ top: place({ row: tick.row, col: 0 }).top }">
        {{ tick.bays }}
      </span>
    </div>
    <div
      ref="map"
      class="map"
      :class="{ open }"
      role="application"
      tabindex="0"
      :aria-label="label"
      @pointermove="hover"
      @pointerleave="look(undefined)"
      @click="press"
      @keydown="key"
    >
      <svg :viewBox="`0 0 ${COLS} ${ROWS}`" preserveAspectRatio="none" :class="{ shown: fills }" aria-hidden="true">
        <rect
          v-for="cell in cells"
          :key="`${cell.row}-${cell.col}`"
          :x="cell.col"
          :y="cell.row"
          width="1.02"
          height="1.02"
          :style="{ fill: cell.fill }"
        />
      </svg>
      <span v-if="best" class="best" :style="place(best)" />
      <span
        v-for="(dot, index) in dots"
        :key="index"
        class="dot"
        :class="{ failed: dot.failed, cheapest: dot.cheapest }"
        :style="{ ...place(dot), background: dot.fill }"
      />
      <span v-if="next" class="next" :style="place(next)" />
      <span v-if="aim && byKey" class="aim" :style="place(aim)" />
    </div>
    <div class="ticks depths" aria-hidden="true">
      <span
        v-for="tick in depthTicks"
        :key="tick.depth"
        :class="{ half: tick.depth % 1 }"
        :style="{ left: place({ row: 0, col: tick.col }).left }"
      >
        {{ tick.depth }}
      </span>
    </div>
    <span class="axis-name depths" aria-hidden="true">Depth (m)</span>
    <!-- Always there, so showing the colours moves nothing. -->
    <ul class="legend" :class="{ waiting: !fills }" :aria-hidden="!fills">
      <li class="title">{{ legend.title }}</li>
      <li v-for="item in legend.items" :key="item.label">
        <span class="swatch" :style="{ background: item.colour }" />{{ item.label }}
      </li>
    </ul>
  </div>
</template>

<style scoped>
.landscape {
  display: grid;
  grid-template-columns: 1.5rem 1fr;
  gap: 0.25rem 0.375rem;
  color: var(--muted);
  font-size: 0.75rem;
  font-variant-numeric: tabular-nums;
}

.axis-name.bays {
  grid-column: 1 / -1;
}

.axis-name.depths {
  grid-column: 2;
  text-align: center;
}

.ticks {
  position: relative;
}

.ticks.depths {
  grid-column: 2;
  height: 1.1rem;
}

.ticks span {
  position: absolute;
  line-height: 1;
}

.ticks.bays span {
  right: 0;
  transform: translateY(-50%);
}

.ticks.depths span {
  top: 0.15rem;
  transform: translateX(-50%);
}

.map {
  position: relative;
  height: 17rem;
  overflow: hidden;
  border-radius: 0.375rem;
  background: var(--surface);
  -webkit-tap-highlight-color: transparent;
  user-select: none;
  touch-action: manipulation;
}

.map.open {
  cursor: crosshair;
}

.map svg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  opacity: 0;
}

.map svg.shown {
  opacity: 1;
  transition: opacity 0.6s ease;
}

.dot,
.best,
.next,
.aim {
  position: absolute;
  width: 0.75rem;
  height: 0.75rem;
  border-radius: 50%;
  transform: translate(-50%, -50%);
  pointer-events: none;
}

.dot {
  border: 1.5px solid var(--fg);
  box-shadow: 0 0 0 1.5px var(--bg);
}

.dot.cheapest {
  z-index: 1;
  width: 1.125rem;
  height: 1.125rem;
  border-width: 2.5px;
}

/* A roof that can't be built: a cross, not a colour. */
.dot.failed {
  border: 0;
  box-shadow: none;
}

.dot.failed::before {
  content: "×";
  position: absolute;
  inset: 0;
  display: grid;
  place-content: center;
  color: var(--fg);
  font-size: 1.1rem;
  line-height: 1;
}

/* The cheapest there is. */
.best {
  z-index: 2;
  width: 1.75rem;
  height: 1.75rem;
  border: 1.5px dashed var(--fg);
}

/* The one about to be tested. */
.next {
  z-index: 2;
  width: 1.125rem;
  height: 1.125rem;
  border: 3px solid var(--accent);
  box-shadow:
    0 0 0 1.5px var(--bg),
    inset 0 0 0 1.5px var(--bg);
}

.aim {
  border: 1.5px solid var(--accent);
  border-radius: 2px;
}

.legend {
  grid-column: 2;
  display: flex;
  flex-wrap: wrap;
  gap: 0.1rem 0.625rem;
  margin: 0;
  padding: 0;
  list-style: none;
}

/* On a phone some legends take a row more than others: room for the longest, so switching moves nothing. */
@media (max-width: 40rem) {
  .legend {
    align-content: flex-start;
    min-height: calc(3lh + 0.2rem);
  }
}

.legend.waiting {
  visibility: hidden;
}

.legend li {
  display: inline-flex;
  gap: 0.25rem;
  align-items: center;
}

.legend .title {
  width: 100%;
}

.swatch {
  width: 0.75rem;
  height: 0.75rem;
  border: 1px solid var(--line);
  border-radius: 2px;
}

@media (prefers-reduced-motion: reduce) {
  .map svg.shown {
    transition: none;
  }
}
</style>
