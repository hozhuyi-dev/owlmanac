<script setup lang="ts">
import { computed } from "vue";
import type { Studio } from "../engine/use-studio";
import { HIGHEST, pinName, pinParts } from "../engine/words";
import PickRow from "./PickRow.vue";
import SliderRow from "./SliderRow.vue";

// The roof's surface: nine pins to lift, corners to move and edges to bow.
const props = defineProps<{ studio: Studio }>();
const chosen = defineModel<number>("chosen", { required: true });
const roof = props.studio.roof;

const metres = (value: number) => `${value.toFixed(1)} m`;
const parts = computed(() => pinParts(chosen.value));
/** A corner stays on its own side of the roof, so edges don't cross. */
const reach = computed(() => {
  const { corner = 0 } = parts.value;
  return { along: corner % 2 ? [26, 46] : [-6, 14], across: corner > 1 ? [16, 36] : [-6, 14] };
});
</script>

<template>
  <PickRow v-model="chosen" :count="9" :name="pinName(chosen)" what="point" />
  <SliderRow v-model="roof.heights[chosen]" label="Height" :min="0" :max="HIGHEST" :step="0.1" :shown="metres(roof.heights[chosen])" />
  <template v-if="parts.corner !== undefined">
    <SliderRow
      v-model="roof.corners[parts.corner][0]"
      label="Along"
      :min="reach.along[0]"
      :max="reach.along[1]"
      :step="0.5"
      :shown="metres(roof.corners[parts.corner][0])"
    />
    <SliderRow
      v-model="roof.corners[parts.corner][1]"
      label="Across"
      :min="reach.across[0]"
      :max="reach.across[1]"
      :step="0.5"
      :shown="metres(roof.corners[parts.corner][1])"
    />
  </template>
  <SliderRow
    v-else-if="parts.edge !== undefined"
    v-model="roof.bulges[parts.edge]"
    label="Bow"
    :min="-4"
    :max="9"
    :step="0.5"
    :shown="metres(roof.bulges[parts.edge])"
  />
</template>
