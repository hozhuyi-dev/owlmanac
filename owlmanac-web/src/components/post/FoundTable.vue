<script setup lang="ts">
// The share of searches that got within 1% of the best, after so many tests.
defineProps<{ counts: number[]; rows: { name: string; found: (number | undefined)[] }[] }>();
</script>

<template>
  <table>
    <colgroup>
      <col class="who" />
    </colgroup>
    <thead>
      <tr>
        <th scope="col">Within 1% after</th>
        <th v-for="tests in counts" :key="tests" scope="col">{{ tests }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="row in rows" :key="row.name">
        <th scope="row">{{ row.name }}</th>
        <td v-for="(found, index) in row.found" :key="index">{{ found === undefined ? "–" : `${Math.round(found * 100)}%` }}</td>
      </tr>
    </tbody>
  </table>
</template>

<style scoped>
table {
  display: table;
  width: 100%;
  margin-top: 0.75rem;
  table-layout: fixed;
  border-collapse: collapse;
  font-variant-numeric: tabular-nums;
}

col.who {
  width: 40%;
}

th,
td {
  padding: 0.4rem 0;
  text-align: right;
}

th:first-child {
  text-align: left;
}

tbody th {
  font-weight: 400;
}
</style>
