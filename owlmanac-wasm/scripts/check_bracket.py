# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy"]
# ///
"""Finds the best welded bracket (crates/next-guess/examples/race/bracket.rs) with SciPy, to give the
race a known answer. Written separately from the Rust, so the two check each other.

A flat bar lapped onto a plate, held by a fillet weld along its top and bottom edges, carries a load at
its free end: the classic welded beam problem, in S355 and to Eurocode 3. Millimetres and newtons.

    uv run scripts/check_bracket.py
"""

import numpy as np
from scipy.optimize import differential_evolution, minimize

REACH = 400.0  # from the end of the welds to the load
DESIGN_LOAD, SERVICE_LOAD = 30e3, 20e3
E, G = 210e3, 81e3
FY, FU = 355.0, 490.0
STEEL, WELD = 4.0, 92.0  # cost per kg: 1 to 23, the original problem's ratio by volume
DENSITY = 7.85e-6
NAMES = ["weld", "bending", "deflection", "weld size", "weld length"]
# Weld leg, weld length, bar depth, bar thickness.
BOUNDS = [(4.3, 20.0), (30.0, 300.0), (40.0, 300.0), (4.0, 40.0)]


def cost(x: np.ndarray) -> float:
    leg, length, depth, thickness = x
    welds = 2 * leg**2 / 2 * length
    return DENSITY * (STEEL * depth * thickness * (REACH + length) + WELD * welds)


def uses(x: np.ndarray) -> np.ndarray:
    leg, length, depth, thickness = x
    throat = leg / np.sqrt(2)

    # EN 1993-1-8, 4.5.3.3: the resultant force per mm of weld, from an elastic weld group. The ends
    # of each weld don't count (4.5.1).
    full = max(length - 2 * throat, 1e-3)
    corner = np.array([full / 2, depth / 2])
    polar = 2 * (full**3 / 12 + full * corner[1] ** 2)
    twist = DESIGN_LOAD * (REACH + length / 2)
    per_mm = np.hypot(twist * corner[1] / polar, DESIGN_LOAD / 2 / full + twist * corner[0] / polar)
    weld = per_mm / (throat * FU / (np.sqrt(3) * 0.9 * 1.25))

    # EN 1993-1-1, 6.3.2.2: lateral torsional buckling of a cantilever strip, on curve d.
    modulus = thickness * depth**2 / 6
    minor = depth * thickness**3 / 12
    critical = 4.013 / REACH * np.sqrt(E * minor * G * 4 * minor)
    slender = np.sqrt(modulus * FY / critical)
    phi = 0.5 * (1 + 0.76 * (slender - 0.2) + slender**2)
    reduction = 1.0 if slender <= 0.2 else min(1.0, 1 / (phi + np.sqrt(phi**2 - slender**2)))
    bending = DESIGN_LOAD * REACH / (reduction * modulus * FY)

    sag = SERVICE_LOAD * REACH**3 / (3 * E * thickness * depth**3 / 12)
    return np.array(
        [weld, bending, sag / (REACH / 200), leg / thickness, max(30.0, 6 * throat) / length]
    )


def main() -> None:
    def penalised(x: np.ndarray) -> float:
        return cost(x) + 1e3 * np.maximum(uses(x) - 1, 0).sum()

    limits = {"type": "ineq", "fun": lambda x: 1 - uses(x)}
    found = []
    for seed in range(4):
        rough = differential_evolution(penalised, BOUNDS, seed=seed, maxiter=300, tol=1e-10)
        fine = minimize(cost, rough.x, bounds=BOUNDS, constraints=limits, options={"ftol": 1e-12})
        found.append(fine.x if fine.success and uses(fine.x).max() < 1 + 1e-7 else rough.x)
    best = min(found, key=cost)
    print("best of each start:", ", ".join(f"{cost(x):.5f}" for x in found))
    print("leg {:.3f}, length {:.3f}, depth {:.3f}, thickness {:.3f}".format(*best))
    print(f"cost {cost(best):.5f}:", ", ".join(f"{n} {u:.4f}" for n, u in zip(NAMES, uses(best))))
    shear = DESIGN_LOAD / (best[2] * best[3] * FY / np.sqrt(3))
    print(f"shear in the bar, not among the limits, uses {shear:.2f}")

    rng = np.random.default_rng(1)
    low, high = np.array(BOUNDS).T
    points = low + rng.random((20000, 4)) * (high - low)
    passing = np.array([uses(x).max() <= 1 for x in points])
    print(f"{passing.mean():.1%} of random designs pass")
    example = np.array([8.0, 120.0, 160.0, 12.0])
    print(f"example {example}: cost {cost(example):.9f}, uses {[float(u) for u in uses(example)]}")


if __name__ == "__main__":
    main()
