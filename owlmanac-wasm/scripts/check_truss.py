# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy"]
# ///
"""Checks space-truss against an independent analysis: rebuilds each design's stiffness matrix, loads
and Eurocode 3 checks from scratch with NumPy, and compares forces, deflection and utilisation.

    cargo run --release -q -p space-truss --example export > designs.jsonl
    uv run scripts/check_truss.py designs.jsonl
"""

import json
import sys

import numpy as np

E, G = 210e6, 9.81e-3
failed = False


def report(what: str, ok: bool, detail: str) -> None:
    global failed
    failed |= not ok
    print(f"  {'ok  ' if ok else 'FAIL'} {what}: {detail}")


def check(d: dict) -> None:
    print(d["name"], d["loads"])
    X = np.array(d["nodes"])
    M = np.array(d["members"])
    n, m = len(X), len(M)
    outer = np.array(d["diameter"]) / 1000
    inner = outer - 2 * np.array(d["thickness"]) / 1000
    area = np.pi / 4 * (outer**2 - inner**2)
    inertia = np.pi / 64 * (outer**4 - inner**4)
    vector = X[M[:, 1]] - X[M[:, 0]]
    L = np.linalg.norm(vector, axis=1)

    # Equilibrium matrix: each column is one member's pull on its nodes. K = B diag(EA/L) B'.
    B = np.zeros((3 * n, m))
    for k, (a, b) in enumerate(M):
        B[3 * a : 3 * a + 3, k] = -vector[k] / L[k]
        B[3 * b : 3 * b + 3, k] = vector[k] / L[k]
    free = ~np.array(d["held"]).ravel()
    K = (B * (E * area / L)) @ B.T

    # Loads, with each panel's area from two triangles.
    own, g, q, s, up, down = (np.zeros((n, 3)) for _ in range(6))
    weight = area * L * 7850 * G
    np.add.at(own[:, 2], M[:, 0], -weight / 2)
    np.add.at(own[:, 2], M[:, 1], -weight / 2)
    plan_total = 0.0
    for corners in d["panels"]:
        p = X[corners]
        facing = np.cross(p[1] - p[0], p[2] - p[0]) / 2
        facing = facing + np.cross(p[2] - p[0], p[3] - p[0]) / 2
        facing *= np.sign(facing[2])
        plan_total += facing[2]
        g[corners, 2] -= d["loads"][0] * np.linalg.norm(facing) / 4
        q[corners, 2] -= d["loads"][1] * facing[2] / 4
        s[corners, 2] -= d["loads"][2] * facing[2] / 4
        up[corners] += d["loads"][3] * facing / 4
        down[corners] -= d["loads"][4] * facing / 4

    def solve(load: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        moved = np.zeros(3 * n)
        moved[free] = np.linalg.solve(K[np.ix_(free, free)], load.ravel()[free])
        return moved.reshape(n, 3), E * area / L * (B.T @ moved)

    # EN 1990 6.10 and 6.14b. Whichever of snow and wind isn't leading counts at 0.5 and 0.6 of itself.
    dead = own + g
    strength = [
        solve(1.35 * dead + 1.5 * q)[1],
        solve(1.35 * dead + 1.5 * s + 0.9 * down)[1],
        solve(1.35 * dead + 0.75 * s + 1.5 * down)[1],
        solve(dead + 1.5 * up)[1],
    ]
    tension = np.maximum(np.max(strength, axis=0), 0)
    compression = np.maximum(-np.min(strength, axis=0), 0)
    stiffness = [dead + q, dead + s + 0.6 * down, dead + 0.5 * s + down, dead + up]
    sag = max(np.abs(solve(load)[0][:, 2]).max() for load in stiffness)

    slenderness = np.sqrt(area * d["fy"] / (np.pi**2 * E * inertia / L**2))
    phi = 0.5 * (1 + 0.21 * (slenderness - 0.2) + slenderness**2)
    chi = np.minimum(1, 1 / (phi + np.sqrt(np.maximum(phi**2 - slenderness**2, 0))))
    buckled = compression / (chi * area * d["fy"])
    # Bending under own weight: EN 1993-1-1 6.3.3 with Annex B (Cm = 0.95) in compression, a plain sum
    # in tension.
    plan = np.hypot(vector[:, 0], vector[:, 1])
    bent = 1.35 * area * 7850 * G * plan * L / 8 / ((outer**3 - inner**3) / 6 * d["fy"])
    k = 0.95 * (1 + np.clip(slenderness - 0.2, 0, 0.8) * buckled)
    used = np.maximum(tension / (area * d["fy"]) + bent, buckled + k * bent)

    top = max(tension.max(), compression.max())
    error = max(np.abs(tension - d["tension"]).max(), np.abs(compression - d["compression"]).max())
    report("forces", error < 1e-6 * top, f"largest {top:.1f} kN, largest difference {error:.1e}")
    report(
        "deflection",
        abs(sag / d["deflection"] - 1) < 1e-6,
        f"{sag * 1000:.2f} mm of {d['limit'] * 1000:.0f}",
    )
    report(
        "within limits",
        used.max() <= 1 + 1e-6 and sag <= d["limit"] * (1 + 1e-6),
        f"hardest-worked member {used.max():.3f}",
    )
    steel = float((weight / G).sum())

    # The roof as a whole: the load factor at which it buckles elastically, from how each member's
    # force stiffens or softens its nodes sideways. From 10, EN 1993-1-1 5.2.1 allows the linear
    # analysis used here.
    factor = float("inf")
    Ki = np.linalg.inv(np.linalg.cholesky(K[np.ix_(free, free)]))
    for axial in strength:
        Kg = np.zeros((3 * n, 3 * n))
        for (a, b), along, length, force in zip(M, vector, L, axial):
            along = along / length
            block = force / length * (np.eye(3) - np.outer(along, along))
            for i, j, sign in ((a, a, 1), (b, b, 1), (a, b, -1), (b, a, -1)):
                Kg[3 * i : 3 * i + 3, 3 * j : 3 * j + 3] += sign * block
        softest = np.linalg.eigvalsh(-Ki @ Kg[np.ix_(free, free)] @ Ki.T).max()
        factor = min(factor, 1 / softest)
    report("whole roof", factor >= 10, f"buckles at {factor:.0f} times its load")
    report("steel", abs(steel / d["steel"] - 1) < 1e-9, f"{steel:.0f} kg in {m} members")
    report("roof area", abs(plan_total - 1200) < 1e-6, f"{plan_total:.1f} m2 on plan")
    print(
        f"       median utilisation {np.median(used):.2f}, slenderness up to {(slenderness.max()):.1f}"
    )


with open(sys.argv[1], encoding="utf-8") as designs:
    for line in designs:
        check(json.loads(line))
sys.exit(failed)
