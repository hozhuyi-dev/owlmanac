# The canopy from the last post,
# tested by the same solver.
from roofs import truss

ranges = {
    "bays": (4, 16, 1),
    "a": (0.4, 4, 0.05),  # m
    "b": (0, 4, 0.05),  # m
}


def cost(bays, a, b):
    # Or "dome", "wave" or "leaf".
    depth = "a + b*(1-s)"
    found = truss("canopy", bays, depth, a=a, b=b)
    if found is None:
        return None  # it can't be built
    return 4 * found["steel"] + 150 * found["joints"]
