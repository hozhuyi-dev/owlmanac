<script setup lang="ts">
import { computed } from "vue";
import { DEPTHS } from "../engine/roof";
import type { Studio } from "../engine/use-studio";

// How the depth may vary is the reader's to say. What its letters come to is the engine's.
const props = defineProps<{ studio: Studio }>();
const roof = props.studio.roof;
const preset = computed({
  get: () => DEPTHS.findIndex(({ formula }) => formula === roof.depth),
  set: (at) => at >= 0 && props.studio.useDepth(at),
});
</script>

<template>
  <select v-model="preset" aria-label="How the depth varies">
    <option v-for="(depth, at) in DEPTHS" :key="depth.formula" :value="at">{{ depth.name }}</option>
    <option :value="-1" disabled>Your own formula</option>
  </select>
  <label class="formula">
    <span>Depth =</span>
    <input v-model="roof.depth" type="text" spellcheck="false" autocapitalize="off" autocomplete="off" maxlength="200" />
  </label>
  <p class="hint">
    <b>u</b> and <b>v</b> run 0 to 1 across the roof, and <b>s</b> from 0 at a column to 1 furthest from any. The engine tunes every other
    letter.
  </p>
</template>

<style scoped>
select {
  width: 100%;
  height: 2.5rem;
}

.formula {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 0.5rem;
  align-items: center;
  margin-block: 0.375rem;
}

.formula input {
  min-width: 0;
  height: 2.5rem;
  padding: 0 0.5rem;
  border: 1px solid var(--line);
  border-radius: 0.375rem;
  background: var(--bg);
  color: var(--fg);
  /* Under 16px, iOS zooms the page in to type. */
  font-family: var(--font-mono);
  font-size: 1rem;
}
</style>
