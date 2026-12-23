"""Runs the reader's code for engine/python.ts, which calls `load`, then `test` for each design.

Both answer in JSON. What the reader got wrong is an answer too, {"problem", "line"}, never an exception.
"""

import inspect
import json
import sys
import traceback
from math import isfinite
from types import ModuleType

FILE = "your code"
MOST_NUMBERS = 10

ranges = {}
cost = None
#: The limits' names, as the first test that gave any had them.
limits = None


class Mistake(Exception):
    """The code runs, but isn't what the engine needs."""


def answers(run):
    """Turns what `run` returns, or how the reader's code failed, into JSON."""

    def wrapped(*args):
        try:
            return json.dumps(run(*args))
        except Mistake as mistake:
            return json.dumps({"problem": str(mistake)})
        except SyntaxError as error:
            line = error.lineno if error.filename == FILE else None
            return json.dumps({"problem": f"{error.msg}.", "line": line})
        except BaseException as error:  # noqa: BLE001, whatever it is, the reader should hear
            frames = traceback.extract_tb(error.__traceback__)
            lines = [frame.lineno for frame in frames if frame.filename == FILE]
            said = (
                f"{type(error).__name__}: {error}"
                if str(error)
                else type(error).__name__
            )
            return json.dumps({"problem": said, "line": lines[-1] if lines else None})

    return wrapped


@answers
def load(source):
    """Runs the reader's code once, and answers with the numbers it lets the engine choose."""
    global ranges, cost, limits
    space = {"__name__": "yours"}
    exec(compile(source, FILE, "exec"), space)  # noqa: S102, it's what this is for
    ranges, cost, limits = read_ranges(space.get("ranges")), space.get("cost"), None
    if not callable(cost):
        raise Mistake("There's no function called cost.")
    try:
        inspect.signature(cost).bind(**dict.fromkeys(ranges))
    except TypeError as error:
        raise Mistake(f"cost doesn't take the numbers in ranges: {error}.") from None
    except ValueError:
        pass  # Some built-in functions won't say what they take.
    return {"ranges": [{"name": name, **each} for name, each in ranges.items()]}


def read_ranges(given):
    if not isinstance(given, dict) or not given:
        raise Mistake(
            'There\'s no ranges = {"name": (from, to)}, with the numbers to choose.'
        )
    if len(given) > MOST_NUMBERS:
        raise Mistake(
            f"That's {len(given)} numbers to choose, and {MOST_NUMBERS} is the most."
        )
    found = {}
    for name, each in given.items():
        try:
            low, high, *rest = each
            step = rest[0] if rest else 0
            whole = bool(rest) and all(x == int(x) for x in (low, high, step))
            low, high, step = float(low), float(high), float(step)
        except (TypeError, ValueError, OverflowError):
            raise Mistake(
                f"{name} should be (from, to) or (from, to, step), all numbers."
            ) from None
        if len(rest) > 1 or not (isfinite(low) and isfinite(high) and low < high):
            raise Mistake(f"{name} should go from a number to a larger one.")
        if not 0 <= step <= high - low:
            raise Mistake(f"{name}'s step should be between 0 and how far it goes.")
        found[str(name)] = {"from": low, "to": high, "step": step, "whole": whole}
    return found


@answers
def test(design):
    """One test: `design` is JSON, a value for each of `ranges` in order."""
    values = {}
    for (name, each), value in zip(ranges.items(), json.loads(design), strict=True):
        # 0.1 + 0.2 should reach the reader as 0.3.
        values[name] = round(value) if each["whole"] else float(f"{value:.10g}")
    return read_result(cost(**values))


def read_result(result):
    global limits
    uses = None
    if isinstance(result, tuple):
        if len(result) != 2:
            raise Mistake(
                "cost should return a cost, or a cost and how much of each limit it uses."
            )
        result, uses = result
    if result is None:
        return {}
    price = number(result, "The cost")
    if uses is None:
        names, each = [], []
    elif isinstance(uses, dict):
        names, each = [str(name) for name in uses], list(uses.values())
    else:
        try:
            each = list(uses)
        except TypeError:
            each = [uses]
        names = [f"limit {at}" for at in range(1, len(each) + 1)]
    each = [number(x, f'"{name}"') for name, x in zip(names, each)]
    if limits is None:
        limits = names
    elif limits != names:
        raise Mistake(
            "cost should return the same limits every time, or None if it can't be done."
        )
    if not all(map(isfinite, [price, *each])):
        return {}
    return {"cost": price, "uses": dict(zip(names, each))}


def number(x, what):
    try:
        return float(x)
    except (TypeError, ValueError):
        raise Mistake(
            f"{what} should be a number, and it's a {type(x).__name__}."
        ) from None


def offer_roofs(solve):
    """Lets the reader's code import `roofs`. `solve` tests one, and talks JSON too."""

    def truss(roof, bays, depth="a", **letters):
        """The steel (kg), joints and sag of the lightest truss of this shape, or None if there isn't one."""
        found = json.loads(solve(roof, bays, depth, json.dumps(letters)))
        if found and "problem" in found:
            raise ValueError(found["problem"])
        return found

    module = ModuleType("roofs", "The solver from the post Plugging In a Roof.")
    module.truss = truss
    sys.modules["roofs"] = module
