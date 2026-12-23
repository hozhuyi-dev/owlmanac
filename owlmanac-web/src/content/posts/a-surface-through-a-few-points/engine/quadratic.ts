// The classic response surface: a quadratic, as close as it can get to every test at once.

/** The coefficients that make `rows` · coefficients closest to `values` (least squares). */
export function leastSquares(rows: number[][], values: number[]): number[] {
  const size = rows[0].length;
  // The normal equations, one row each, with the right-hand side as the last column.
  const table = Array.from({ length: size }, (_, i) => [
    ...Array.from({ length: size }, (_, j) => rows.reduce((sum, row) => sum + row[i] * row[j], 0)),
    rows.reduce((sum, row, at) => sum + row[i] * values[at], 0),
  ]);
  for (let i = 0; i < size; i++) {
    let pivot = i;
    for (let k = i + 1; k < size; k++) if (Math.abs(table[k][i]) > Math.abs(table[pivot][i])) pivot = k;
    [table[i], table[pivot]] = [table[pivot], table[i]];
    for (let k = 0; k < size; k++) {
      if (k === i) continue;
      const share = table[k][i] / table[i][i];
      for (let j = i; j <= size; j++) table[k][j] -= share * table[i][j];
    }
  }
  return table.map((row, i) => row[size] / row[i]);
}

const dot = (a: number[], b: number[]) => a.reduce((sum, value, at) => sum + value * b[at], 0);

/** In one number: a bowl along `x`. */
export function bowl(xs: number[], values: number[]): (x: number) => number {
  const terms = (x: number) => [1, x, x * x];
  const fit = leastSquares(xs.map(terms), values);
  return (x) => dot(terms(x), fit);
}

export const DISH_TERMS = 6;

/** In two numbers, each from -1 to 1. It needs at least `DISH_TERMS` tests. */
export function dish(points: [number, number][], values: number[]): (x: number, y: number) => number {
  const terms = (x: number, y: number) => [1, x, y, x * x, x * y, y * y];
  const fit = leastSquares(
    points.map(([x, y]) => terms(x, y)),
    values,
  );
  return (x, y) => dot(terms(x, y), fit);
}
