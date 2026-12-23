import { wrap, type Remote } from "comlink";
import type { PythonApi } from "./python.worker";

// Not a `lazyWorker`, as this one has to be stoppable: the reader's code may never finish.
let worker: Worker | undefined;
let remote: Remote<PythonApi> | undefined;

export function python(): Remote<PythonApi> {
  worker ??= new Worker(new URL("./python.worker.ts", import.meta.url), { type: "module" });
  return (remote ??= wrap<PythonApi>(worker));
}

/** Stops whatever it's doing, there and then. The next call starts Python again. */
export function abandon() {
  worker?.terminate();
  worker = remote = undefined;
}
