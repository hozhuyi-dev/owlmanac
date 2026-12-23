<script setup lang="ts">
import { computed, ref } from "vue";
import { LENGTH, WIDTH, trussOf, type Point } from "../engine/truss";

// The roof in three dimensions, to scale, without perspective. Drag sideways to turn it.
const props = defineProps<{ row: number; depth: number }>();

const GROUND = -7.5;
/** How far above the horizon it's seen from. */
const TILT = (14 * Math.PI) / 180;
const turn = ref(-0.5);

const view = computed(() => {
  const [cos, sin] = [Math.cos(turn.value), Math.sin(turn.value)];
  const [up, back] = [Math.cos(TILT), Math.sin(TILT)];
  return ([x, y, z]: Point) => {
    const [east, north] = [x - LENGTH / 2, y - WIDTH / 2];
    const across = east * cos - north * sin;
    const away = east * sin + north * cos;
    return `${across.toFixed(2)},${(-z * up - away * back).toFixed(2)}`;
  };
});

const truss = computed(() => trussOf(props.row, props.depth));

const paths = computed(() => {
  const { nodes, top, bottom, web, supports } = truss.value;
  const seen = nodes.map(view.value);
  const members = (ends: number[]) => {
    let path = "";
    for (let at = 0; at < ends.length; at += 2) path += `M${seen[ends[at]]}L${seen[ends[at + 1]]}`;
    return path;
  };
  const corners: Point[] = [
    [0, 0, GROUND],
    [LENGTH, 0, GROUND],
    [LENGTH, WIDTH, GROUND],
    [0, WIDTH, GROUND],
  ];
  return {
    ground: `M${corners.map(view.value).join("L")}Z`,
    columns: supports.map((node) => `M${seen[node]}L${view.value([nodes[node][0], nodes[node][1], GROUND])}`).join(""),
    lower: members(bottom) + members(web),
    upper: members(top),
  };
});

let from: number | undefined;

function grab(event: PointerEvent) {
  from = event.clientX;
  (event.currentTarget as Element).setPointerCapture(event.pointerId);
}

function drag(event: PointerEvent) {
  if (from === undefined) return;
  turn.value += (event.clientX - from) * 0.008;
  from = event.clientX;
}
</script>

<template>
  <svg
    class="roof"
    viewBox="-25.5 -7 51 20.5"
    aria-hidden="true"
    @pointerdown="grab"
    @pointermove="drag"
    @pointerup="from = undefined"
    @pointercancel="from = undefined"
  >
    <path class="ground" :d="paths.ground" />
    <path class="columns" :d="paths.columns" />
    <path class="lower" :d="paths.lower" />
    <path class="upper" :d="paths.upper" />
  </svg>
</template>

<style scoped>
.roof {
  display: block;
  width: 100%;
  aspect-ratio: 51 / 20.5;
  fill: none;
  stroke-linecap: round;
  stroke-linejoin: round;
  cursor: grab;
  /* Up and down still scrolls the page. */
  touch-action: pan-y;
}

.roof:active {
  cursor: grabbing;
}

path {
  vector-effect: non-scaling-stroke;
}

.upper {
  stroke: var(--fg);
  stroke-width: 1;
}

.lower {
  stroke: var(--muted);
  stroke-width: 0.6;
}

.columns {
  stroke: var(--fg);
  stroke-width: 3;
}

.ground {
  stroke: var(--line);
  stroke-width: 1;
}
</style>
