# space-truss

A space truss roof, from an outline and a few pinned heights to a sized, costed truss, for the series "The next best guess". It knows nothing of optimisation or WASM. Start reading at [`src/model.rs`](src/model.rs): `Model::evaluate(bays, depth)` is the one question asked of it.

## Layout

```
src/
  model.rs      Roof (everything not being optimised, with the default roof), Model, Design
  surface.rs    the roof's surface: four Bézier edges, and a B-spline height fitted to the pins
  formula.rs    the depth formula; letters other than u, v and s are parameters
  truss.rs      square on offset square: nodes, members, supports
  loads.rs      loads on nodes, and EN 1990 combinations
  analysis.rs   one bar element per member; matrix.rs is its banded Cholesky solver
  eurocode.rs   EN 1993-1-1 for tubes: tension, flexural buckling, and bending from own weight
  catalogue.rs  the shortlist of CHS sizes
  sizing.rs     strong enough, then stiff enough
  bin/landscape.rs   steel and nodes over depth and bays, sizing every combination
examples/sensitivity.rs   how far each assumption moves the best shape
tests/integration/        frames solved by hand, and what must be true of whole designs
```

## Commands

```sh
cargo run --release -p space-truss --bin landscape -- <output folder>
cargo run --release -p space-truss --example sensitivity
cargo run --release -q -p space-truss --example export > designs.jsonl && uv run scripts/check_truss.py designs.jsonl
```

The last rebuilds five designs' stiffness, loads and Eurocode checks in NumPy, sharing no code, and compares every force. Buckling is also tested against Example 6.7 of the Designers' Guide to Eurocode 3, and section masses against a published table.

## Decisions

- **Member sizes stay in here.** A shape goes in and a cost comes out; sizing is a loop inside, so whatever is optimising sees only shape parameters.
- **Bays are counted, not measured.** A whole number of bays always fits the roof; a bay size wouldn't.
- **The nearest lower node moves onto each support,** so columns stay put as the grid changes.
- **Sizing is fully stressed design, then virtual work.** Each member gets the lightest tube that carries its force until nothing changes. If the roof still sags too far, the members where a kilogram saves the most movement are thickened. It's a good design, not a proven lightest one.
- **Buckling is checked for every member,** as a strut pinned at its nodes, and combined with bending from its own weight (6.3.3, Annex B). Own weight adds up to about 6% to a member's use and 0.6% to the best roof's cost. Buckling governs most members: a 6 m top bar keeps about a third of its strength.
- **The whole roof doesn't buckle first.** `check_truss.py` finds the elastic load factor: 107 near the best shape, 21 for a 0.7 m deep roof. Above 10, linear analysis is allowed (5.2.1). It isn't checked while optimising.
- **Four load combinations,** with EN 1990's recommended factors: maintenance alone, snow leading, wind pressing down leading, and uplift against the least weight. Snow and downward wind count at 0.5 and 0.6 of themselves when the other leads. The default roof has only maintenance and uplift: a downward wind of up to about the same 0.4 kN/m² needs no more strength, as the two are never combined.
- **Two costs had to be added,** as without them the cheapest roof was absurd: 8 m bays, over 4 m deep, with bars far more slender than anyone would build.
  - *Purlins* span between nodes, so they weigh more the further apart nodes are: 1 kg/m² per metre of bay, a round figure, not a design.
  - *Slenderness* is limited to 200. Eurocode 3 sets no limit; this is common practice.
- **Rates are placeholders** (4 per kg, 150 per node). Only their ratio moves the best shape.

The default roof's best shape under each assumption, from `sensitivity` (depths in steps of 0.25 m; the finer map puts the default at 2.8 m):

| Assumption | Bays | Depth |
| --- | --- | --- |
| Default | 7 | 3 m |
| No purlins or slenderness limit | 5 | 4.25 m |
| No purlins | 7 | 3 m |
| No slenderness limit | 7 | 3.5 m |
| Purlins 1.5 kg/m² per metre | 7 | 3 m |
| Nodes at a third of the price | 11 | 1.75 m |
| Nodes at double | 7 | 3 m |
| Columns hold it sideways | 7 | 2.25 m |

## Not checked

Joints, loads landing between nodes (purlins must sit on them), drifting snow, wind that differs from place to place, and the purlins themselves. It's for studying shapes, not for building one.
