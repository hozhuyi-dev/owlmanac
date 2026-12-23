import { SERIES } from "@/core/plot/palette";
import { tint } from "@/core/roof/bands";

// Colours for what a test is expected to save, in money, and for a roof's chance of passing.

export const SAVING = SERIES[1];
const PASSING = SERIES[5];

const SAVINGS = [
  { from: 1000, strength: 100, label: "1,000+" },
  { from: 300, strength: 72, label: "300+" },
  { from: 100, strength: 50, label: "100+" },
  { from: 30, strength: 32, label: "30+" },
  { from: 10, strength: 17, label: "10+" },
  { from: -Infinity, strength: 4, label: "less" },
];
export const savingColour = (saves: number) => tint(SAVINGS.find((band) => saves >= band.from)!.strength, SAVING);
export const savingLegend = {
  title: "Expected to save",
  items: SAVINGS.map(({ strength, label }) => ({ colour: tint(strength, SAVING), label })),
};

const CHANCES = [
  { from: 0.9, strength: 100, label: "90%+" },
  { from: 0.6, strength: 68, label: "60%+" },
  { from: 0.3, strength: 42, label: "30%+" },
  { from: 0.1, strength: 20, label: "10%+" },
  { from: -Infinity, strength: 4, label: "less" },
];
export const chanceColour = (chance: number) => tint(CHANCES.find((band) => chance >= band.from)!.strength, PASSING);
export const chanceLegend = {
  title: "Chance of passing",
  items: CHANCES.map(({ strength, label }) => ({ colour: tint(strength, PASSING), label })),
};
