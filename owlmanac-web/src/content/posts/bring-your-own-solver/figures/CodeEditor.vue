<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import type { Editor } from "../engine/editor";

const props = defineProps<{ text: string; wrong?: number }>();
const emit = defineEmits<{ write: [text: string] }>();

const el = ref<HTMLElement | null>(null);
let editor: Editor | undefined;
const ready = ref(false);

onMounted(async () => {
  const { createEditor } = await import("../engine/editor");
  if (!el.value) return;
  editor = createEditor(el.value, props.text, (text) => emit("write", text));
  editor.write(props.text);
  ready.value = true;
});
watch(() => props.text, (text) => editor?.write(text));
watch(() => props.wrong, (line) => editor?.mark(line));
onBeforeUnmount(() => editor?.destroy());
</script>

<template>
  <div class="code">
    <!-- The same text in the same place, until the editor has loaded. -->
    <pre v-if="!ready">{{ text }}</pre>
    <div ref="el" class="editor" />
  </div>
</template>

<style scoped>
.code {
  overflow: hidden;
  border-radius: 0.5rem;
  background: var(--surface);
  font-family: var(--font-mono);
  font-size: 0.8125rem;
  line-height: 1.5;
}

/* Under 16px, iOS zooms the page in to type. */
@media (pointer: coarse) {
  .code {
    font-size: 1rem;
    line-height: 1.4;
  }
}

.code:has(:focus-visible) {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

pre {
  height: 100%;
  margin: 0;
  padding: 0.5rem 0.5rem 0.5rem calc(2ch + 1.125rem);
  overflow: hidden;
  background: none;
  font: inherit;
  white-space: pre-wrap;
}

.editor {
  height: 100%;
}

.editor :deep(.cm-editor) {
  height: 100%;
  outline: none;
  color: var(--fg);
}

.editor :deep(.cm-scroller) {
  overflow: auto;
  font: inherit;
}

.editor :deep(.cm-content) {
  padding: 0.5rem 0;
  caret-color: var(--fg);
}

.editor :deep(.cm-line) {
  padding: 0 0.5rem 0 0.25rem;
}

.editor :deep(.cm-gutters) {
  border: 0;
  background: none;
  color: var(--muted);
  opacity: 0.7;
}

.editor :deep(.cm-lineNumbers .cm-gutterElement) {
  min-width: calc(2ch + 0.875rem);
  padding: 0 0.375rem 0 0.5rem;
}

.editor :deep(.cm-cursor) {
  border-left-color: var(--fg);
}

.editor :deep(.cm-selectionBackground),
.editor :deep(.cm-focused .cm-selectionBackground) {
  background: color-mix(in srgb, var(--accent) 30%, transparent) !important;
}

.editor :deep(.cm-matchingBracket) {
  background: none;
  outline: 1px solid var(--muted);
}

.editor :deep(.cm-wrong) {
  background: color-mix(in srgb, var(--danger) 20%, transparent);
  box-shadow: inset 2px 0 var(--danger);
}
</style>
