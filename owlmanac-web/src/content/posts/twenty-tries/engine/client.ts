import { lazyWorker } from "@/core/worker/lazy-worker";
import type { RivalsApi } from "./rivals.worker";

export const rivals = lazyWorker<RivalsApi>(
  () => new Worker(new URL("./rivals.worker.ts", import.meta.url), { type: "module" }),
);
