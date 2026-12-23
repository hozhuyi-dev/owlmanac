import { SERIES } from "@/core/plot/palette";
import { RIVALS, type MethodId } from "@/core/roof/race";

/** Each keeps its colour from "Twenty tries". The grid sits this one out: its line is only where its points fall. */
export const RACERS: { id: MethodId; name: string; colour: string; width?: number }[] = [
  ...RIVALS.map((rival, at) => ({ ...rival, colour: SERIES[at] })).filter(({ id }) => id !== "grid"),
  { id: "engine", name: "Our engine", colour: "var(--accent)", width: 3 },
];
