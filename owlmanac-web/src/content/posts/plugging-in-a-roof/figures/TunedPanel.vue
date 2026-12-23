<script setup lang="ts">
import { BAYS, stepOf } from "../engine/roof";
import type { Studio } from "../engine/use-studio";
import SliderRow from "./SliderRow.vue";

// What the engine chooses, and how far each may go. The reader can set them too, to try a truss by hand.
const props = defineProps<{ studio: Studio }>();
const { letters, ranges, values, bays } = props.studio;

function limit(letter: string, end: "from" | "to", event: Event) {
  const input = event.target as HTMLInputElement;
  const range = { ...ranges[letter], [end]: input.valueAsNumber };
  if (range.from < range.to) {
    ranges[letter] = range;
    values[letter] = Math.min(range.to, Math.max(range.from, values[letter]));
  } else {
    input.valueAsNumber = ranges[letter][end];
  }
}
</script>

<template>
  <SliderRow v-model="bays" tuned label="Bays" :min="BAYS.from" :max="BAYS.to" :step="1" :shown="String(bays)">
    <template #from><span class="limit">{{ BAYS.from }}</span></template>
    <template #to><span class="limit">{{ BAYS.to }}</span></template>
  </SliderRow>
  <template v-for="letter in letters" :key="letter">
    <SliderRow
      v-if="ranges[letter]"
      v-model="values[letter]"
      tuned
      :label="letter"
      :min="ranges[letter].from"
      :max="ranges[letter].to"
      :step="stepOf(ranges[letter])"
      :shown="(values[letter] ?? 0).toFixed(2)"
    >
      <template v-for="end in ['from', 'to'] as const" :key="end" #[end]>
        <input
          class="limit"
          type="number"
          step="any"
          :value="ranges[letter][end]"
          :aria-label="end === 'from' ? `The least ${letter} may be` : `The most ${letter} may be`"
          @change="limit(letter, end, $event)"
        />
      </template>
    </SliderRow>
  </template>
</template>

<style scoped>
.limit {
  flex: none;
  width: 2.5rem;
  min-width: 0;
  height: 1.75rem;
  padding: 0;
  border: 1px solid transparent;
  font-family: var(--font-mono);
  /* Under 16px, iOS zooms the page in to type. */
  font-size: 1rem;
  line-height: 1.625rem;
  text-align: center;
}

input.limit {
  border-color: var(--line);
  border-radius: 0.375rem;
  background: var(--bg);
  color: var(--fg);
  appearance: textfield;
}

.limit::-webkit-inner-spin-button {
  display: none;
}
</style>
