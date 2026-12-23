<script setup lang="ts">
import { computed } from "vue";
import type { Plan } from "@/core/roof/roofs";
import type { Studio } from "../engine/use-studio";
import { MOST_COLUMNS, NEAR_EDGE, mayStand, roomiest } from "../engine/words";
import PickRow from "./PickRow.vue";
import SliderRow from "./SliderRow.vue";

const props = defineProps<{ studio: Studio }>();
const chosen = defineModel<number>("chosen", { required: true });
const roof = props.studio.roof;

const share = (value: number) => `${Math.round(value * 100)}%`;
const at = (axis: 0 | 1) =>
  computed({
    get: () => roof.columns[chosen.value][axis],
    set: (value) => {
      const to: Plan = [...roof.columns[chosen.value]];
      to[axis] = value;
      if (mayStand(roof.columns, chosen.value, to)) roof.columns[chosen.value] = to;
    },
  });
const [along, across] = [at(0), at(1)];

function add() {
  roof.columns.push(roomiest(roof.columns));
  chosen.value = roof.columns.length - 1;
}
function remove() {
  const gone = chosen.value;
  chosen.value = Math.max(0, gone - 1);
  roof.columns.splice(gone, 1);
}
</script>

<template>
  <PickRow v-model="chosen" :count="roof.columns.length" :name="`Column ${chosen + 1} of ${roof.columns.length}`" what="column" />
  <SliderRow v-model="along" label="Along" :min="NEAR_EDGE" :max="1 - NEAR_EDGE" :step="0.01" :shown="share(along)" />
  <SliderRow v-model="across" label="Across" :min="NEAR_EDGE" :max="1 - NEAR_EDGE" :step="0.01" :shown="share(across)" />
  <div class="both">
    <button type="button" :disabled="roof.columns.length >= MOST_COLUMNS" @click="add">Add a column</button>
    <button type="button" :disabled="roof.columns.length <= 1" @click="remove">Remove it</button>
  </div>
</template>

<style scoped>
.both {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 0.5rem;
}

button {
  min-height: 2.5rem;
}
</style>
