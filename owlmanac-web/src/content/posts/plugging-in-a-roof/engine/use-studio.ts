import { computed, onBeforeUnmount, reactive, ref, shallowRef, watch } from "vue";
import { proxy } from "comlink";
import { solver } from "./client";
import { ROOFS, type Roof } from "@/core/roof/roofs";
import { ANY, DEPTHS, FIRST, type Range, type Shape } from "./roof";
import type { Found, SearchStep } from "./roof.worker";
import type { Picture } from "./scene";

export type Test = { shape: Shape; found: Found };

/** A test takes a few hundredths of a second, so a search may as well use them all, sure of itself or not. */
export const MOST_TESTS = 60;
/** The engine is quicker than the eye: each roof it tests stays at least this long, in milliseconds. */
const PACE = 90;

const copy = <Value>(value: Value): Value => JSON.parse(JSON.stringify(value));

/** The reader's roof, the truss under it, and the engine's search for a cheaper one. */
export function useStudio() {
  const roof = reactive<Roof>(copy(ROOFS[0].roof));
  const letters = ref("ab");
  /** What each letter may be, and is. Kept for letters that leave the formula, in case they come back. */
  const ranges = reactive<Record<string, Range>>({});
  const values = reactive<Record<string, number>>({});
  const bays = ref(FIRST.bays);
  /** What's wrong with the formula, if anything. The drawing keeps the last roof that made sense. */
  const problem = ref<string>();
  const error = shallowRef<unknown>();

  const picture = shallowRef<Picture>();
  const found = shallowRef<Found>();

  const tests = shallowRef<Test[]>([]);
  /** What the reader's own roof cost when the search began, to compare with. */
  const yours = ref<number>();
  const running = ref(false);
  /** Whether the last search is over, and after how many tests the engine would have stopped by itself. */
  const done = ref(false);
  const sure = ref<number>();
  let seed = 0;
  let gone = false;

  const shape = computed<Shape>(() => ({ bays: bays.value, values: [...letters.value].map((letter) => values[letter] ?? 0) }));
  const cheapest = computed(() =>
    tests.value.reduce<Test | undefined>(
      (best, test) => (test.found.cost !== undefined && test.found.cost < (best?.found.cost ?? Infinity) ? test : best),
      undefined,
    ),
  );

  function useDepth(at: number) {
    const { formula, ranges: theirs } = DEPTHS[at];
    const names = [...new Set(formula.match(/\b[a-rtw-z]\b/g))].sort();
    names.forEach((letter, index) => {
      ranges[letter] = { ...theirs[index] };
      values[letter] = letter === "a" ? FIRST.a : 0;
    });
    roof.depth = formula;
  }
  useDepth(0);

  // The drawing follows every change at once, and the bill as soon as the reader pauses. Only the latest
  // change counts, and no work queues up behind it.
  let wanted = 0;
  let busy = false;
  async function refresh() {
    wanted++;
    if (busy) return;
    busy = true;
    try {
      for (let doing = -1; doing !== wanted && !gone; ) {
        doing = wanted;
        const [now, under] = [copy(roof), copy(shape.value)];
        const look = await solver().look(now, under);
        if ("problem" in look) {
          problem.value = look.problem;
          continue;
        }
        problem.value = undefined;
        letters.value = look.letters;
        for (const letter of look.letters) {
          ranges[letter] ??= { ...ANY };
          values[letter] ??= 1;
        }
        const fresh = { surface: look.surface, truss: look.truss };
        if (doing !== wanted) {
          picture.value = fresh;
          continue;
        }
        // Unsized for a moment, if sizing takes a while.
        const slow = setTimeout(() => (picture.value = fresh), 60);
        const result = await solver().test(now, copy(shape.value));
        clearTimeout(slow);
        picture.value = { ...fresh, found: result };
        found.value = result;
      }
      error.value = undefined;
    } catch (failure) {
      error.value = failure;
    } finally {
      busy = false;
    }
  }

  // A search belongs to the roof, prices and ranges it was made for: change one, and it's out of date.
  watch([roof, ranges], () => {
    running.value = done.value = false;
    tests.value = [];
    yours.value = undefined;
    refresh();
  });
  // While the engine works, the roof on show is its own, and it has already been tested.
  watch(shape, (now, before) => {
    if (!running.value && JSON.stringify(now) !== JSON.stringify(before)) refresh();
  });

  function put({ bays: count, values: each }: Shape) {
    bays.value = count;
    [...letters.value].forEach((letter, at) => (values[letter] = each[at]));
  }

  async function design() {
    if (running.value || problem.value) return;
    running.value = true;
    done.value = false;
    sure.value = undefined;
    tests.value = [];
    yours.value = found.value?.cost;
    const mine = copy(shape.value);
    let shown = 0;
    const report = async ({ shape: at, truss, found: result, settled }: SearchStep) => {
      await new Promise((resolve) => setTimeout(resolve, Math.max(0, shown + PACE - performance.now())));
      if (!running.value || gone) return false;
      shown = performance.now();
      if (settled) sure.value ??= tests.value.length;
      tests.value = [...tests.value, { shape: at, found: result }];
      put(at);
      picture.value = { surface: picture.value!.surface, truss, found: result };
      found.value = result;
      return true;
    };
    try {
      const within = [...letters.value].map((letter) => copy(ranges[letter]));
      await solver().search(copy(roof), within, copy(shape.value), seed++, MOST_TESTS, proxy(report));
      // Changing the roof stops the search too, and there's nothing to say about a search that's gone.
      done.value = tests.value.length > 0;
    } catch (failure) {
      error.value = failure;
    } finally {
      running.value = false;
      if (cheapest.value && cheapest.value.found.cost! <= (yours.value ?? Infinity)) put(cheapest.value.shape);
      else put(mine);
      refresh();
    }
  }

  const stop = () => (running.value = false);

  /** Starts over from one of the ready-made roofs. */
  function start(id: string) {
    Object.assign(roof, copy(ROOFS.find((one) => one.id === id)!.roof));
    useDepth(DEPTHS.findIndex(({ formula }) => formula === roof.depth));
    bays.value = FIRST.bays;
  }

  onBeforeUnmount(() => (gone = true));

  return {
    roof, letters, ranges, values, bays, shape, problem, error, picture, found,
    tests, cheapest, yours, running, done, sure, useDepth, put, design, stop, start, refresh,
  };
}

export type Studio = ReturnType<typeof useStudio>;
