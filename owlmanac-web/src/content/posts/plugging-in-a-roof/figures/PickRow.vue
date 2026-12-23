<script setup lang="ts">
// Steps through a few things one at a time, for a thumb or a keyboard: what the handles in 3D do for a mouse.
const props = defineProps<{ count: number; name: string; what: string }>();
const chosen = defineModel<number>({ required: true });
const step = (by: number) => (chosen.value = (chosen.value + by + props.count) % props.count);
</script>

<template>
  <div class="pick">
    <button type="button" :aria-label="`Previous ${what}`" @click="step(-1)">‹</button>
    <span aria-live="polite">{{ name }}</span>
    <button type="button" :aria-label="`Next ${what}`" @click="step(1)">›</button>
  </div>
</template>

<style scoped>
.pick {
  display: grid;
  grid-template-columns: 2.75rem 1fr 2.75rem;
  align-items: center;
  text-align: center;
}

button {
  height: 2.5rem;
  font-size: 1.125rem;
  line-height: 1;
}
</style>
