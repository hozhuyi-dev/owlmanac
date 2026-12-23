import { computed, onBeforeUnmount, reactive, ref, shallowRef } from "vue";
import { proxy } from "comlink";
import { abandon, python } from "./client";
import { EXAMPLES } from "./examples";
import type { Opened, Problem, Ranged } from "./python";
import type { Ended, SearchStep } from "./python.worker";
import { cheapestOf, type Test } from "./words";

/** How many tests a press of the button buys. */
export const BATCH = 20;
/** Past this, the engine thinks for longer than anyone would wait. */
export const MOST_TESTS = 100;
/** The engine is quicker than the eye: each test stays at least this long, in milliseconds. */
const PACE = 90;
/** How long the reader's code gets to finish its test once they press Stop. */
const PATIENCE = 500;
/** What the reader has written, kept in their browser. */
const STORE = "bring-your-own-solver";

const STOPPED = Symbol("stopped");

/** The reader's code, and the engine's search with it. */
export function useBench() {
  const example = ref(EXAMPLES[0].id);
  /** Each example as the reader left it. */
  const sources = reactive(Object.fromEntries(EXAMPLES.map(({ id, source }) => [id, source])));
  const source = computed(() => sources[example.value]);
  const original = computed(() => EXAMPLES.find(({ id }) => id === example.value)!.source);

  const phase = ref<"idle" | "starting" | "testing">("idle");
  const ranges = shallowRef<Ranged[]>([]);
  const tests = shallowRef<Test[]>([]);
  /** After how many tests the engine was sure of itself, if it is. */
  const sure = ref<number>();
  /** Whether it has tested every design there is. */
  const all = ref(false);
  /** Whether the last run had to be cut off in the middle of a test, and Python with it. */
  const cut = ref(false);
  /** What's wrong with the reader's code, and the design that showed it. */
  const problem = shallowRef<Problem & { design?: number[] }>();
  /** What went wrong that isn't the reader's doing. */
  const error = shallowRef<unknown>();
  const cheapest = computed(() => cheapestOf(tests.value));

  /** Whether the worker has this code open, so more tests carry on from the ones before. */
  let open = false;
  let giveUp: (() => void) | undefined;
  let stopping = false;
  let gone = false;

  /** Runs one call to the worker, unless the reader stops it first. */
  async function call<Result>(work: Promise<Result>): Promise<Result> {
    const stopped = new Promise<never>((_, reject) => (giveUp = () => reject(STOPPED)));
    try {
      return await Promise.race([work, stopped]);
    } finally {
      giveUp = undefined;
    }
  }

  function forget() {
    open = all.value = cut.value = false;
    tests.value = [];
    ranges.value = [];
    sure.value = problem.value = error.value = undefined;
  }

  async function run() {
    if (phase.value !== "idle") return;
    stopping = false;
    let shown = 0;
    const report = async ({ design, outcome, settled }: SearchStep) => {
      await new Promise((resolve) => setTimeout(resolve, Math.max(0, shown + PACE - performance.now())));
      if (stopping || gone) return false;
      shown = performance.now();
      if (settled) sure.value ??= tests.value.length;
      tests.value = [...tests.value, { design, outcome }];
      return true;
    };
    try {
      if (!open) {
        forget();
        phase.value = "starting";
        // The same seed each time, so the same code always gets the same search.
        const opened = await call<Opened>(python().open(source.value, 0));
        if ("problem" in opened) {
          problem.value = opened;
          return;
        }
        ranges.value = opened.ranges;
        open = true;
      }
      phase.value = "testing";
      const ended = await call<Ended>(python().run(Math.min(BATCH, MOST_TESTS - tests.value.length), proxy(report)));
      if (stopping) return;
      if ("problem" in ended) {
        problem.value = ended;
        open = false;
      } else all.value = ended.all;
    } catch (failure) {
      open = false;
      // Changing the code cuts it off too, but then there's nothing left to say about it.
      if (failure !== STOPPED) error.value = failure;
      else cut.value = phase.value === "testing" && ranges.value.length > 0;
    } finally {
      phase.value = "idle";
    }
  }

  /** Lets the test it's on finish, but not for long: the reader's code may be going round in circles. */
  function stop() {
    if (phase.value === "idle") return;
    stopping = true;
    const waiting = giveUp;
    const kill = () => {
      if (!waiting || giveUp !== waiting) return;
      abandon();
      waiting();
    };
    if (phase.value === "starting") kill();
    else setTimeout(kill, PATIENCE);
  }

  function save() {
    const changed = EXAMPLES.filter(({ id, source: first }) => sources[id] !== first).map(({ id }) => [id, sources[id]]);
    try {
      localStorage.setItem(STORE, JSON.stringify({ example: example.value, sources: Object.fromEntries(changed) }));
    } catch {
      // A browser that keeps nothing still runs everything.
    }
  }

  /** Brings back what the reader wrote last time. In the browser only, once the page is up. */
  function restore() {
    try {
      const kept = JSON.parse(localStorage.getItem(STORE) ?? "{}");
      for (const { id } of EXAMPLES) if (typeof kept.sources?.[id] === "string") sources[id] = kept.sources[id];
      if (EXAMPLES.some(({ id }) => id === kept.example)) example.value = kept.example;
    } catch {
      // Then it opens as it does for everybody else.
    }
  }

  /** A search belongs to the code it was made for: change that, and it's out of date. */
  function changed() {
    stop();
    forget();
    save();
  }
  function write(text: string) {
    if (text === source.value) return;
    sources[example.value] = text;
    changed();
  }
  function choose(id: string) {
    example.value = id;
    changed();
  }

  onBeforeUnmount(() => {
    gone = true;
    abandon();
  });

  return {
    example, source, original, phase, ranges, tests, cheapest, sure, all, cut, problem, error,
    run, stop, write, choose, restore, reset: () => write(original.value),
  };
}
