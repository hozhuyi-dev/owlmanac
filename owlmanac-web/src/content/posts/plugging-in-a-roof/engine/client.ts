import { lazyWorker } from "@/core/worker/lazy-worker";
import type { RoofApi } from "./roof.worker";

export const solver = lazyWorker<RoofApi>(() => new Worker(new URL("./roof.worker.ts", import.meta.url), { type: "module" }));
