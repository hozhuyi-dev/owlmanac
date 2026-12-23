# A 330 ml drinks can, made of
# as little metal as possible.
from math import pi

# What the engine may choose,
# and how far it may go.
ranges = {
    "radius": (2, 6),  # cm
}

# How many times thicker the
# ends are than the wall.
LID = 1


# What it costs. Less is better.
def cost(radius):
    height = 330 / (pi * radius**2)
    wall = 2 * pi * radius * height
    ends = 2 * pi * radius**2
    return wall + LID * ends
