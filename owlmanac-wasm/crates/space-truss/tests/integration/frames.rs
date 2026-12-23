use space_truss::{Analysis, Frame, Steel};

const AREA: f64 = 1e-3;
const FREE: [bool; 3] = [false; 3];
const HELD: [bool; 3] = [true; 3];

fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} is not {b}");
}

/// Two bars at 45° either side of a load: each carries P/√2, and the node drops PL/EA, where L is a
/// bar's length.
#[test]
fn two_bars_share_a_load() {
    let nodes = [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    let frame = Frame {
        nodes: &nodes,
        members: &[[0, 2], [1, 2]],
        held: &[HELD, HELD, [false, true, false]],
    };
    let analysis = Analysis::new(frame, [AREA; 2].into_iter()).unwrap();
    let movements = analysis.movements(&[[0.0; 3], [0.0; 3], [0.0, 0.0, -10.0]]);
    near(movements[2][2], -10.0 * 2f64.sqrt() / (Steel::E * AREA));
    for axial in analysis.axial(&movements) {
        near(axial, -10.0 / 2f64.sqrt());
    }
}

/// A tripod's legs each take a third of the load, over the sine of their slope.
#[test]
fn a_tripod_shares_its_load_equally() {
    let foot = |degrees: f64| {
        [
            3.0 * degrees.to_radians().cos(),
            3.0 * degrees.to_radians().sin(),
            0.0,
        ]
    };
    let nodes = [foot(0.0), foot(120.0), foot(240.0), [0.0, 0.0, 4.0]];
    let frame = Frame {
        nodes: &nodes,
        members: &[[0, 3], [1, 3], [2, 3]],
        held: &[HELD, HELD, HELD, FREE],
    };
    let analysis = Analysis::new(frame, [AREA; 3].into_iter()).unwrap();
    let mut forces = [[0.0; 3]; 4];
    forces[3][2] = -12.0;
    for axial in analysis.axial(&analysis.movements(&forces)) {
        near(axial, -12.0 / 3.0 / (4.0 / 5.0));
    }
}

/// A square with no diagonal folds flat.
#[test]
fn a_square_without_a_diagonal_is_a_mechanism() {
    let nodes = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
    ];
    let in_plane = [false, true, false];
    let held = [HELD, HELD, in_plane, in_plane];
    let square = [[1, 2], [2, 3], [3, 0]];
    let braced = [[1, 2], [2, 3], [3, 0], [0, 2]];
    let analyse = |members: &[[usize; 2]]| {
        let frame = Frame {
            nodes: &nodes,
            members,
            held: &held,
        };
        Analysis::new(frame, members.iter().map(|_| AREA)).map(|_| ())
    };
    assert!(analyse(&square).is_err());
    assert!(analyse(&braced).is_ok());
}
