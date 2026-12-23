import { SERIES } from "@/core/plot/palette";
import { NEAR } from "./landscape";

// One hue, in steps: the cheaper a roof, the stronger the colour, on both themes.

const BANDS = [
  { upTo: NEAR, strength: 100 },
  { upTo: 0.03, strength: 78 },
  { upTo: 0.06, strength: 58 },
  { upTo: 0.12, strength: 41 },
  { upTo: 0.25, strength: 26 },
  { upTo: 0.5, strength: 14 },
  { upTo: Infinity, strength: 5 },
];

/** So much of a hue, the rest the surface behind it. */
export const tint = (strength: number, hue = "var(--accent)") =>
  `color-mix(in oklab, ${hue} ${strength}%, var(--surface))`;

/** The colour of a cost, by how far it is over the lowest. */
export const costColour = (cost: number, lowest: number) =>
  tint(BANDS.find((band) => cost / lowest - 1 <= band.upTo + 1e-9)!.strength);

const percent = (share: number) => `${Math.round(share * 100)}%`;

export const costLegend = BANDS.map((band, at) => ({
  colour: tint(band.strength),
  label: Number.isFinite(band.upTo) ? percent(band.upTo) : `${percent(BANDS[at - 1].upTo)}+`,
}));

// How much a guess is in doubt, give or take, as a share of it.
const DOUBTS = [
  { upTo: 0.02, strength: 6, label: "2%" },
  { upTo: 0.05, strength: 22, label: "5%" },
  { upTo: 0.1, strength: 42, label: "10%" },
  { upTo: 0.2, strength: 64, label: "20%" },
  { upTo: Infinity, strength: 95, label: "20%+" },
];
const DOUBT = SERIES[3];

export function doubtColour({ cost, low, high }: { cost: number; low: number; high: number }): string {
  const share = (high - low) / 2 / cost;
  return tint(DOUBTS.find((band) => share <= band.upTo)!.strength, DOUBT);
}

export const doubtLegend = DOUBTS.map(({ strength, label }) => ({ colour: tint(strength, DOUBT), label }));
