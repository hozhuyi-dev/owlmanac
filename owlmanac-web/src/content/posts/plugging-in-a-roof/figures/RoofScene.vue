<script setup lang="ts" generic="Id extends string | number">
import { onBeforeUnmount, onMounted, ref, shallowRef, watch } from "vue";
import { Scene, type Colours, type Picture, type View } from "../engine/scene";
import type { Point } from "../engine/surface";

// The roof in 3D: drag it to turn it. Handles are buttons laid over it, to drag or to move with the arrow keys.
const props = defineProps<{
  picture?: Picture;
  view: View;
  label: string;
  handles?: { id: Id; name: string; at: Point }[];
  chosen?: Id;
  /** Which way handles move: up and down, or across the ground. */
  moves?: "height" | "plan";
  /** How far above the horizon to see it from, until it's turned by hand. */
  tilt?: number;
  /** Pixels to keep clear at the top, for what the slot lays over it. */
  inset?: number;
}>();
const emit = defineEmits<{
  choose: [id: Id];
  /** Where a handle has been taken. */
  move: [id: Id, to: Point];
}>();

const canvas = ref<HTMLCanvasElement | null>(null);
const probe = ref<HTMLElement | null>(null);
const failed = ref(false);
const places = shallowRef<[number, number][]>([]);
let scene: Scene | undefined;
let colours: Colours;
const cleanUps: (() => void)[] = [];

// three.js needs plain colours, so the browser works out each token for the theme it's in.
const TOKENS: Colours = {
  ink: "--fg",
  faint: "--muted",
  line: "--line",
  accent: "--accent",
  danger: "--danger",
  stretched: "--stretched",
  squashed: "--squashed",
};
function readColours() {
  const read = (token: string) => {
    probe.value!.style.color = `var(${token})`;
    return getComputedStyle(probe.value!).color;
  };
  colours = Object.fromEntries(Object.entries(TOKENS).map(([name, token]) => [name, read(token)])) as Colours;
}

const show = () => props.picture && scene?.show(props.picture, props.view, colours);
const settle = () => (places.value = (props.handles ?? []).map((handle) => scene!.project(handle.at)));

onMounted(() => {
  try {
    scene = new Scene(canvas.value!, settle);
  } catch {
    failed.value = true;
    return;
  }
  if (props.tilt !== undefined) scene.tilt = props.tilt;
  scene.inset = props.inset ?? 0;
  readColours();
  show();

  const sizes = new ResizeObserver(([entry]) => scene!.resize(entry.contentRect.width, entry.contentRect.height));
  sizes.observe(canvas.value!);
  const recolour = () => {
    readColours();
    show();
  };
  const theme = new MutationObserver(recolour);
  theme.observe(document.documentElement, { attributeFilter: ["data-theme"] });
  const system = matchMedia("(prefers-color-scheme: light)");
  system.addEventListener("change", recolour);
  cleanUps.push(
    () => sizes.disconnect(),
    () => theme.disconnect(),
    () => system.removeEventListener("change", recolour),
    () => cancelAnimationFrame(tilting),
    () => scene!.dispose(),
  );
});
onBeforeUnmount(() => cleanUps.forEach((clean) => clean()));
watch([() => props.picture, () => props.view], show);
watch(
  () => props.handles,
  () => scene && settle(),
);

// Tilts over rather than jumping, so you don't lose track of which end is which.
let tilting = 0;
watch(
  () => props.tilt,
  (to) => {
    if (!scene || to === undefined) return;
    cancelAnimationFrame(tilting);
    const from = scene.tilt;
    const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const started = performance.now();
    const step = (now: number) => {
      const done = still ? 1 : Math.min(1, Math.max(0, (now - started) / 350));
      scene!.tilt = from + (to - from) * done * done * (3 - 2 * done);
      scene!.draw();
      if (done < 1) tilting = requestAnimationFrame(step);
    };
    tilting = requestAnimationFrame(step);
  },
);

function turn(around: number, tilt: number) {
  if (!scene) return;
  cancelAnimationFrame(tilting);
  scene.around -= around;
  scene.tilt = Math.min(1.5, Math.max(0.05, scene.tilt + tilt));
  scene.draw();
}

let held: { x: number; y: number } | undefined;
function grab(event: PointerEvent) {
  held = { x: event.clientX, y: event.clientY };
  (event.currentTarget as Element).setPointerCapture(event.pointerId);
}
function drag(event: PointerEvent) {
  if (!held) return;
  // A finger moving up or down scrolls the page, so it only turns the roof around.
  turn((event.clientX - held.x) * 0.008, event.pointerType === "touch" ? 0 : (event.clientY - held.y) * 0.006);
  held = { x: event.clientX, y: event.clientY };
}

const TURNS: Record<string, [number, number]> = {
  ArrowLeft: [-0.15, 0],
  ArrowRight: [0.15, 0],
  ArrowUp: [0, 0.1],
  ArrowDown: [0, -0.1],
};
function turnByKey(event: KeyboardEvent) {
  const by = TURNS[event.key];
  if (!by) return;
  event.preventDefault();
  turn(...by);
}

/** A handle being dragged: where it and the pointer were when it was picked up. */
let picked: { id: Id; at: Point; x: number; y: number } | undefined;
function pickUp(event: PointerEvent, id: Id, at: Point) {
  picked = { id, at, x: event.clientX, y: event.clientY };
  (event.currentTarget as Element).setPointerCapture(event.pointerId);
  emit("choose", id);
}
function carry(event: PointerEvent) {
  if (!picked || !scene) return;
  const [dx, dy] = [event.clientX - picked.x, event.clientY - picked.y];
  const [x, y, z] = picked.at;
  const [px, py] = scene.project(picked.at);
  if (props.moves === "plan") {
    const to = scene.under([px + dx, py + dy], z);
    if (to) emit("move", picked.id, to);
    return;
  }
  const [upX, upY] = scene.project([x, y, z + 1]);
  const [ux, uy] = [upX - px, upY - py];
  emit("move", picked.id, [x, y, z + (dx * ux + dy * uy) / Math.max(1, ux * ux + uy * uy)]);
}

const NUDGE = 0.25;
function nudge(event: KeyboardEvent, id: Id, [x, y, z]: Point) {
  const [east, north] = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[event.key] ?? [0, 0];
  if (!east && !north) return;
  event.preventDefault();
  emit("move", id, props.moves === "plan" ? [x + east * NUDGE, y + north * NUDGE, z] : [x, y, z + (north || east) * NUDGE]);
}
</script>

<template>
  <div class="scene">
    <span ref="probe" hidden />
    <canvas
      ref="canvas"
      tabindex="0"
      role="img"
      :aria-label="`${label} Arrow keys turn it.`"
      @pointerdown="grab"
      @pointermove="drag"
      @pointerup="held = undefined"
      @pointercancel="held = undefined"
      @keydown="turnByKey"
    />
    <slot />
    <button
      v-for="(handle, at) in handles"
      v-show="places[at]"
      :key="handle.id"
      type="button"
      class="handle"
      :class="[moves, { chosen: handle.id === chosen }]"
      :style="places[at] && { transform: `translate(${places[at][0]}px, ${places[at][1]}px)` }"
      :aria-label="handle.name"
      :aria-pressed="handle.id === chosen"
      @pointerdown="pickUp($event, handle.id, handle.at)"
      @pointermove="carry"
      @pointerup="picked = undefined"
      @pointercancel="picked = undefined"
      @focus="emit('choose', handle.id)"
      @keydown="nudge($event, handle.id, handle.at)"
    />
    <div v-if="!picture && !failed" class="instead busy" />
    <p v-if="failed" class="instead none">This drawing needs WebGL, which your browser has turned off or doesn't have.</p>
  </div>
</template>

<style scoped>
.scene {
  /* Tension and compression: apart for colour-blind readers too, and 3:1 on both themes. */
  --stretched: light-dark(#2f6fb0, #5b9fd6);
  --squashed: light-dark(#b5532f, #d97a52);
  position: relative;
  overflow: hidden;
}

/* As big as whoever uses it makes the scene. */
canvas {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  cursor: grab;
  /* Up and down still scrolls the page. */
  touch-action: pan-y;
}

canvas:active {
  cursor: grabbing;
}

canvas:focus-visible {
  outline-offset: -2px;
}

/* Bigger than it looks, for a thumb. */
.handle {
  position: absolute;
  top: -1.125rem;
  left: -1.125rem;
  width: 2.25rem;
  height: 2.25rem;
  padding: 0;
  border: 0;
  background: none;
  cursor: move;
  touch-action: none;
  -webkit-tap-highlight-color: transparent;
}

.handle.height {
  cursor: ns-resize;
}

.handle::before {
  content: "";
  position: absolute;
  inset: 0.6875rem;
  border: 2px solid var(--fg);
  border-radius: 50%;
  background: var(--bg);
}

.handle.chosen {
  z-index: 1;
}

.handle.chosen::before {
  inset: 0.5rem;
  background: var(--fg);
}

.instead {
  position: absolute;
  inset: 0;
}

.none {
  display: grid;
  place-content: center;
  margin: 0;
  padding: 1rem;
  background: var(--surface);
  color: var(--muted);
  font-size: 0.875rem;
  text-align: center;
}
</style>
