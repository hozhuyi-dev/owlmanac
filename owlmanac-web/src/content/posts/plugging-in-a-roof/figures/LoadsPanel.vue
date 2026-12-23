<script setup lang="ts">
import type { Studio } from "../engine/use-studio";
import SliderRow from "./SliderRow.vue";

const props = defineProps<{ studio: Studio }>();
const roof = props.studio.roof;
</script>

<template>
  <SliderRow v-model="roof.snow" label="Snow" :min="0" :max="3" :step="0.1" :shown="roof.snow.toFixed(1)" />
  <SliderRow v-model="roof.windDown" label="Wind down" :min="0" :max="2" :step="0.1" :shown="roof.windDown.toFixed(1)" />
  <SliderRow v-model="roof.windUp" label="Wind up" :min="0" :max="2" :step="0.1" :shown="roof.windUp.toFixed(1)" />
  <p class="hint">
    In kN/m²: 1 is about 100 kg on every square metre. Roofing, the steel and people mending it count too.
  </p>
</template>
