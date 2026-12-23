import { lazyWorker } from "@/core/worker/lazy-worker";
import type { SurfaceApi } from "./surface.worker";

export const surface = lazyWorker<SurfaceApi>(
  () => new Worker(new URL("./surface.worker.ts", import.meta.url), { type: "module" }),
);
