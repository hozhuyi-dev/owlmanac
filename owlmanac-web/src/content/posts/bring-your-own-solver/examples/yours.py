# Each number to choose: from, to,
# and a step if it has one.
ranges = {
    "x": (0, 10),
    "n": (1, 8, 1),
}


# Takes those numbers, gives back
# a cost. Less is better.
def cost(x, n):
    return (x - 3) ** 2 + 12 / n + n


# With limits to keep, also say
# how much of each it uses:
#     return price, {"sag": 0.8}
# If it can't be done at all:
#     return None
