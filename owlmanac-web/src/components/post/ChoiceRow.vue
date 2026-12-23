<script setup lang="ts" generic="Value extends string | number">
// A few choices side by side, sharing the width equally, so choosing one never moves another.
defineProps<{ label: string; options: { value: Value; name: string }[] }>();
const chosen = defineModel<Value>({ required: true });
</script>

<template>
  <div class="choice" role="group" :aria-label="label">
    <button
      v-for="option in options"
      :key="option.value"
      type="button"
      :aria-pressed="chosen === option.value"
      @click="chosen = option.value"
    >
      {{ option.name }}
    </button>
  </div>
</template>

<style scoped>
.choice {
  display: flex;
  flex: 1 1 14rem;
}

.choice button {
  flex: 1 1 0;
  min-height: 2.5rem;
  padding: 0 0.25rem;
  border-radius: 0;
  white-space: nowrap;
}

.choice button + button {
  border-left: 0;
}

.choice button:first-child {
  border-radius: 0.375rem 0 0 0.375rem;
}

.choice button:last-child {
  border-radius: 0 0.375rem 0.375rem 0;
}

.choice button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--bg);
}
</style>
