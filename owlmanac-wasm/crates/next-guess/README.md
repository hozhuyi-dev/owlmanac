# next-guess

Finds the best design in few tests, for the series "The next best guess". It never calls a solver: `ask` names the next design to test, `tell` records what that found, and what happens in between is the caller's business. It knows only of parameters, designs, costs and limits. Start reading at [`src/engine.rs`](src/engine.rs).

## Layout

```
src/
  space.rs        parameters (continuous, stepped or whole), and the unit cube searches work on
  engine.rs       Engine: spread-out designs first, then wherever a test is worth most
  spread.rs       the first designs: the most spread out of many Latin hypercubes
  outcome.rs      what a test found: a cost and how much of each limit it uses, or a failure
  landscape.rs    surfaces for the cost, each limit and failure, and what a test is worth
  scale.rs        squeezes the dearest costs, so one terrible design doesn't flatten the rest
  gaussian.rs     the surface: a Gaussian process, Matérn 5/2, one length per parameter
  curves.rs       random landscapes that meet the tests, to show what a surface's doubt means
  minimise.rs     Nelder-Mead, which learns the surface's settings
  improvement.rs  expected improvement, and the chance of passing
  rivals/         random, grid, genetic, and walk (one parameter at a time, as by hand)
examples/         race (below), speed, surface (for scripts/check_gaussian.py)
tests/integration/  whole searches on functions whose best is known
```

## The race

`cargo run --release -p next-guess --example race -- [starts] [part of a name] [file]` (the file gets what a chart needs, as JSON): tests needed to get within 1% of the best, from many random starts of up to 60 tests (here 600, 100 and 100).

| Problem | Method | Half the starts | 9 in 10 | There within 20 |
| --- | --- | --- | --- | --- |
| Roof: bays and depth | Random | 49 | over 60 | 22% |
| | Genetic | 24 | 52 | 42% |
| | Walk | 13 | 36 | 72% |
| | **Engine** | **11** | **17** | **97%** |
| Roof: also extra depth over columns, and rise | Random, genetic, walk | over 60 | over 60 | 2%, 3%, 6% |
| | **Engine** | **27** | **45** | **32%** |
| Bracket: four parameters, five limits | Random, genetic, walk | over 60 | over 60 | none |
| | Engine, told only pass or fail | over 60 | over 60 | none |
| | **Engine** | **27** | **36** | **9%** |

A grid lands wherever its points happen to fall: on the first roof, grids of 10, 20, 40 and 60 tests end up 10.8%, 3.0%, 0.9% and 3.5% off. The engine is also well ahead on two standard test functions, Branin and Hartmann. For the roofs, the best is the cheapest found by anyone in the race, not a proven one.

**The bracket** (`examples/race/bracket.rs`) is the classic welded beam problem in S355, to Eurocode 3: a flat bar lapped onto a plate with two fillet welds, loaded at its end. Its best design uses all of both its weld strength and its bending strength. `uv run scripts/check_bracket.py` works it out separately and finds that best with SciPy.

## Decisions

- **A test reports how much of each limit it uses,** 1 being all of it, not just pass or fail. Each limit gets its own surface, and a design is worth its expected improvement times its chance of passing them all. Designs that pass teach it where the limit is too. On the bracket this is the whole difference: after 40 tests it's typically 0.5% off, against 28% when told only pass or fail.
- **An outright failure has no numbers,** so it's left out of the cost surface, and a surface of its own learns where designs fail. Counting it as the worst cost seen was tried first: about one test quicker on the first roof, but no better at a limit.
- **Until a design passes, cost is ignored:** it tests wherever passing is likeliest.
- **It settles after 5 designs in a row expected to save under 0.03% of the best cost.** That's advice (`settled`), since `ask` goes on answering. Half the searches settle within 20 tests on the first roof (1% of them too early, still over 1% off), 33 on the second (24%, though 9 in 10 are within 1.6%) and 36 on the bracket (6%). Looser rules, such as 3 in a row under 0.1%, stopped too early on 10%, 52% and 30%.
- **The surface needn't meet every test.** It learns how bumpy the landscape is, since a solver that picks tubes from a list gives a bumpy one.
- **Settings start from an expectation** (a prior on each), as a handful of tests fits almost anything.
- **It never repeats a test,** as solvers here give the same answer twice. A solver with random results would need that changed.
- **2d + 1 spread-out designs come first,** for d parameters.
- **Same seed, same search,** so a figure plays the same for every reader.
- A suggestion takes 2 to 40 ms natively for up to 60 tests and 6 parameters. Each limit adds a surface to fit: with five, about 110 ms after 60 tests.

`uv run scripts/check_gaussian.py` compares the surface, its doubt and its likelihood with scikit-learn's.
