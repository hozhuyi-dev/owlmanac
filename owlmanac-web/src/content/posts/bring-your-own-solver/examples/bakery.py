# How many loaves should a bakery
# bake, and at what price?
from random import Random

# A third number is a step:
# whole loaves, prices to 10p.
ranges = {
    "loaves": (20, 200, 1),
    "price": (2, 8, 0.1),
}

# To bake a loaf, sold or not.
FLOUR = 1.5


def cost(loaves, price):
    luck = Random(1)  # same year each time
    profit = 0
    for day in range(365):
        wanted = max(0, luck.gauss(240 - 30 * price, 25))
        profit += price * min(loaves, wanted) - FLOUR * loaves
    # Less is better, so a profit
    # is a cost below nothing.
    return -profit / 365
