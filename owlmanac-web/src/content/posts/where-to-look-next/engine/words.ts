import { BAYS, DEPTHS, cheapest, type Cell, type Test } from "@/core/roof/landscape";

export const percent = (share: number) => `${(share * 100).toFixed(1)}%`;
export const thousands = (cost: number) => `${(cost / 1000).toFixed(1)}k`;
export const saving = (saves: number) => (saves < 10 ? "less than 10" : `about ${Math.round(saves).toLocaleString("en-GB")}`);
export const roof = ({ row, col }: Cell) => `${BAYS[row]} bays, ${DEPTHS[col].toFixed(2)} m`;

/** How the cheapest of these compares with the best there is. */
export function standing(tests: Test[], best: number): string {
  const found = cheapest(tests);
  if (!found) return "Nothing has passed yet";
  return found.cost <= best ? "The best roof is found" : `The cheapest so far is ${percent(found.cost / best - 1)} over the best`;
}
