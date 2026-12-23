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
