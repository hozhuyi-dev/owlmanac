import { DEPTHS, JOINT_PRICE, cellOf, costAt } from "./landscape";

// The roof with one number left to choose: 7 bays, and any depth from 1 m.

const BAYS_FIXED = 7;
export const FROM = 1;
export const TO = DEPTHS.at(-1)!;

export const LINE = DEPTHS.filter((depth) => depth >= FROM);
export const realCost = (depth: number) => costAt(cellOf(BAYS_FIXED, depth), JOINT_PRICE)!;

export type DepthTest = { depth: number; cost: number };
export const tested = (depth: number): DepthTest => ({ depth, cost: realCost(depth) });
