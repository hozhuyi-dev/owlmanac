<script setup lang="ts">
// One number to set: its name, a slider and what it's at, on one row down to 320px. The engine's own numbers
// (`tuned`) are in the accent colour, and the reader's aren't.
defineProps<{ label: string; min: number; max: number; step: number; shown: string; tuned?: boolean }>();
const value = defineModel<number>({ required: true });
</script>

<template>
  <label class="row" :class="{ tuned }">
    <span>{{ label }}</span>
    <span class="track">
      <slot name="from" />
      <input v-model.number="value" type="range" :min="min" :max="max" :step="step" />
      <slot name="to" />
    </span>
    <output>{{ shown }}</output>
  </label>
</template>

<style scoped>
.row {
  display: grid;
  grid-template-columns: 5rem 1fr 2.5rem;
  gap: 0.5rem;
  align-items: center;
  height: var(--row);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.tuned {
  grid-template-columns: 2rem 1fr 2.5rem;
}

.track {
  display: flex;
  gap: 0.5rem;
  align-items: center;
  min-width: 0;
}

.track input {
  flex: 1;
  width: 100%;
  min-width: 0;
  height: var(--row);
  margin: 0;
  accent-color: var(--fg);
}

.tuned input {
  accent-color: var(--accent);
}

output {
  text-align: right;
}
</style>
