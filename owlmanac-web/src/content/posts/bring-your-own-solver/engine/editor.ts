// The code editor: CodeMirror with the site's colours. Loaded once the figure is on the page, as it's of no
// use before that.
import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { python } from "@codemirror/lang-python";
import { HighlightStyle, bracketMatching, indentOnInput, indentUnit, syntaxHighlighting } from "@codemirror/language";
import { EditorState, StateEffect, StateField } from "@codemirror/state";
import { Decoration, EditorView, drawSelection, keymap, lineNumbers, type DecorationSet } from "@codemirror/view";
import { closeBrackets, closeBracketsKeymap } from "@codemirror/autocomplete";
import { tags } from "@lezer/highlight";

/** The colours of the site's other code (GitHub's), but for comments, which have to be readable here. */
const colours = HighlightStyle.define([
  { tag: tags.comment, color: "var(--muted)" },
  { tag: [tags.keyword, tags.operatorKeyword, tags.arithmeticOperator, tags.compareOperator], color: "light-dark(#c22f3e, #f97583)" },
  { tag: [tags.string, tags.special(tags.string)], color: "light-dark(#032f62, #9ecbff)" },
  { tag: [tags.number, tags.bool, tags.null], color: "light-dark(#005cc5, #79b8ff)" },
  { tag: tags.function(tags.definition(tags.variableName)), color: "light-dark(#6f42c1, #b392f0)" },
]);

const markLine = StateEffect.define<number | undefined>();
const marked = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(marks, { docChanged, effects, state }) {
    for (const effect of effects) {
      if (!effect.is(markLine)) continue;
      if (!effect.value || effect.value > state.doc.lines) return Decoration.none;
      return Decoration.set(Decoration.line({ class: "cm-wrong" }).range(state.doc.line(effect.value).from));
    }
    return docChanged ? Decoration.none : marks;
  },
  provide: (field) => EditorView.decorations.from(field),
});

export function createEditor(parent: HTMLElement, text: string, onWrite: (text: string) => void) {
  const view = new EditorView({
    parent,
    state: EditorState.create({
      doc: text,
      extensions: [
        lineNumbers(),
        history(),
        drawSelection(),
        indentOnInput(),
        indentUnit.of("    "),
        bracketMatching(),
        closeBrackets(),
        python(),
        syntaxHighlighting(colours),
        marked,
        EditorView.lineWrapping,
        EditorView.contentAttributes.of({ "aria-label": "Python code", autocapitalize: "off", autocorrect: "off", spellcheck: "false" }),
        // Tab isn't taken: it moves on, as a keyboard has to be able to leave.
        keymap.of([...closeBracketsKeymap, ...defaultKeymap, ...historyKeymap]),
        EditorView.updateListener.of((update) => update.docChanged && onWrite(update.state.doc.toString())),
      ],
    }),
  });
  return {
    /** Puts other code in. The reader can undo it, like anything they typed. */
    write(next: string) {
      if (next === view.state.doc.toString()) return;
      view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: next }, selection: { anchor: 0 }, scrollIntoView: true });
    },
    /** Marks the line a problem is on, and brings it into view, or clears the mark. */
    mark(line?: number) {
      const at = line && line <= view.state.doc.lines ? view.state.doc.line(line).from : undefined;
      view.dispatch({ effects: [markLine.of(line), ...(at === undefined ? [] : [EditorView.scrollIntoView(at, { y: "center" })])] });
    },
    destroy: () => view.destroy(),
  };
}

export type Editor = ReturnType<typeof createEditor>;
