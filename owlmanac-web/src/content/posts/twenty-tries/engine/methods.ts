// The usual ways to search, raced against the reader. `id` is what next-guess-wasm calls it.

export type MethodId = "grid" | "random" | "genetic" | "walk";

export const METHODS: { id: MethodId; name: string }[] = [
  { id: "grid", name: "Grid" },
  { id: "random", name: "Random" },
  { id: "genetic", name: "Genetic" },
  { id: "walk", name: "One at a time" },
];
