import { lazyWorker } from "@/core/worker/lazy-worker";
import { RIVALS, type MethodId, type RivalId } from "@/core/roof/race";
import type { Run, SearchApi } from "./search.worker";

const spawn = () =>
  lazyWorker<SearchApi>(() => new Worker(new URL("./search.worker.ts", import.meta.url), { type: "module" }));

/** For one search or one surface at a time. */
export const searcher = spawn();

// The engine thinks for a few milliseconds before each test, so many searches are shared out over a few
// workers, leaving one of the reader's cores for the page.
const MOST_WORKERS = 4;
let crew: ReturnType<typeof spawn>[] | undefined;
const assemble = () =>
  (crew ??= Array.from({ length: Math.max(1, Math.min(MOST_WORKERS, navigator.hardwareConcurrency - 1)) }, spawn));

/** Our surface takes longer to think than the usual ways, so it gets fewer; theirs are the ones in "Twenty tries". */
export const STARTS = { rival: 200, surface: 60 };
export const TESTS = 30;
const AT_ONCE = 5;

const isRival = (method: MethodId): method is RivalId => RIVALS.some(({ id }) => id === method);

/** `STARTS` searches by one method, seeds from 0. `progress` hears how many are done. */
export async function manyRuns(method: MethodId, progress: (done: number) => void = () => {}): Promise<Run[]> {
  const starts = isRival(method) ? STARTS.rival : STARTS.surface;
  const runs: Run[] = [];
  let next = 0;
  let done = 0;
  await Promise.all(
    assemble().map(async (worker) => {
      while (next < starts) {
        const seeds = Array.from({ length: Math.min(AT_ONCE, starts - next) }, (_, at) => next + at);
        next += seeds.length;
        const found = await (isRival(method) ? worker().rivalRuns(method, seeds, TESTS) : worker().runs(method, seeds, TESTS));
        seeds.forEach((seed, at) => (runs[seed] = found[at]));
        progress((done += seeds.length));
      }
    }),
  );
  return runs;
}
