# A flat steel bar, welded to a
# plate at one end, with 2 tonnes
# on the other. Sizes are in mm.
from math import hypot, sqrt

ranges = {
    "weld": (4.3, 20),
    "length": (30, 300),
    "depth": (40, 300),
    "thickness": (4, 40),
}

REACH = 400  # from weld to load
LOAD = 30_000  # N, 1.5 for safety
STEEL = 355  # N/mm2


def cost(weld, length, depth, thickness):
    bar = depth * thickness * (REACH + length)
    price = 7.85e-6 * (4 * bar + 92 * weld**2 * length)

    # How much of each limit it
    # uses: 1 is all of it.
    throat = weld / sqrt(2)
    return price, {
        "weld force": weld_force(throat, length, depth),
        "bending": bending(depth, thickness),
        "sag": sag(depth, thickness),
        "fit": weld / thickness,
        "shortest": max(30, 6 * throat) / length,
    }


def weld_force(throat, length, depth):  # EN 1993-1-8, 4.5.3.3
    full = max(length - 2 * throat, 0.001)
    polar = 2 * (full**3 / 12 + full * (depth / 2) ** 2)
    twist = LOAD * (REACH + length / 2) / polar
    across = twist * depth / 2
    down = LOAD / 2 / full + twist * full / 2
    return hypot(across, down) / (throat * 490 / (sqrt(3) * 1.125))


def sag(depth, thickness):  # at most 1/200 of the reach
    stiffness = 210_000 * thickness * depth**3 / 12
    return LOAD / 1.5 * REACH**3 / (3 * stiffness) / (REACH / 200)


def bending(depth, thickness):  # EN 1993-1-1, 6.3.2.2, curve d
    section = thickness * depth**2 / 6
    minor = depth * thickness**3 / 12
    twists = 4.013 / REACH * minor * sqrt(210_000 * 81_000 * 4)
    slender = sqrt(section * STEEL / twists)
    phi = 0.5 * (1 + 0.76 * (slender - 0.2) + slender**2)
    share = 1
    if slender > 0.2:
        share = min(1, 1 / (phi + sqrt(phi**2 - slender**2)))
    return LOAD * REACH / (share * section * STEEL)
