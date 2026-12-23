# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scikit-learn"]
# ///
"""Checks next-guess's Gaussian process against scikit-learn's: the same tests and settings should give
the same surface, the same doubt about it and the same likelihood.

    cargo run --release -q -p next-guess --example surface > surfaces.jsonl
    uv run scripts/check_gaussian.py surfaces.jsonl
"""

import json
import sys

import numpy as np
from sklearn.gaussian_process import GaussianProcessRegressor
from sklearn.gaussian_process.kernels import ConstantKernel, Matern


def check(d: dict) -> bool:
    x, y = np.array(d["tests"]), np.array(d["values"])
    n = len(x)
    shape = Matern(length_scale=d["lengths"], nu=2.5)
    # next-guess works these two out from a formula: the likeliest mean and variance.
    inverse = np.linalg.inv(shape(x) + d["bumps"] * np.eye(n))
    mean = inverse.sum(axis=0) @ y / inverse.sum()
    variance = (y - mean) @ inverse @ (y - mean) / n

    theirs = GaussianProcessRegressor(
        ConstantKernel(variance) * shape, alpha=variance * d["bumps"], optimizer=None
    ).fit(x, y - mean)
    heights, doubts = theirs.predict(np.array(d["asked"]), return_std=True)
    apart = {
        "heights": np.abs(heights + mean - d["heights"]).max(),
        "doubts": np.abs(doubts - d["doubts"]).max(),
        "likelihood": abs(theirs.log_marginal_likelihood_value_ - d["logLikelihood"]),
    }
    ok = max(apart.values()) < 1e-5
    differences = ", ".join(f"{name} {value:.1e}" for name, value in apart.items())
    print(f"{'ok  ' if ok else 'FAIL'} {n} tests of {x.shape[1]} parameters: {differences}")
    return ok


with open(sys.argv[1], encoding="utf-8") as surfaces:
    results = [check(json.loads(line)) for line in surfaces]
sys.exit(not all(results))
