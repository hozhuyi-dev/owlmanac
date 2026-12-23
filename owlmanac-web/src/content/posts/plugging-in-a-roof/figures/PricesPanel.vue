<script setup lang="ts">
import type { Studio } from "../engine/use-studio";
import SliderRow from "./SliderRow.vue";

const props = defineProps<{ studio: Studio }>();
const roof = props.studio.roof;
</script>

<template>
  <SliderRow v-model="roof.steelPrice" label="1 kg steel" :min="1" :max="10" :step="0.5" :shown="roof.steelPrice.toFixed(1)" />
  <SliderRow v-model="roof.jointPrice" label="A joint" :min="10" :max="600" :step="10" :shown="String(roof.jointPrice)" />
  <p class="hint">In any currency: only how the two compare changes the best truss.</p>
</template>
