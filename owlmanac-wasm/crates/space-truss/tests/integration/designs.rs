use space_truss::{Bearing, Failure, Formula, Layer, Model, Roof, utilisation};

fn model(roof: Roof, depth: &str) -> Model {
    Model::new(roof, Formula::parse(depth).unwrap())
}

#[test]
fn every_member_carries_its_force_and_the_roof_is_stiff_enough() {
    // The shallow one is governed by its deflection, the others by strength.
    for (bays, depth) in [(5, 3.0), (7, 2.75), (10, 0.8)] {
        let roof = Roof::default();
        let design = model(roof.clone(), "a").evaluate(bays, &[depth]).unwrap();
        assert!(design.deflection <= design.deflection_limit);
        for ((member, section), forces) in design
            .truss
            .members
            .iter()
            .zip(&design.sections)
            .zip(&design.forces)
        {
            assert!(forces.moment > 0.0);
            assert!(utilisation(section, member.length, *forces, roof.steel).unwrap() <= 1.0);
            assert!(member.length <= roof.slenderness * section.radius_of_gyration);
        }
    }
}

#[test]
fn the_grid_has_a_square_on_an_offset_square() {
    let design = model(Roof::default(), "a").evaluate(8, &[2.0]).unwrap();
    let count = |layer| {
        design
            .truss
            .members
            .iter()
            .filter(|member| member.layer == layer)
            .count()
    };
    // 8 × 6 bays: 9 × 7 nodes above, 8 × 6 below.
    assert_eq!(design.truss.nodes.len(), 63 + 48);
    assert_eq!(count(Layer::Top), 8 * 7 + 9 * 6);
    assert_eq!(count(Layer::Bottom), 7 * 6 + 8 * 5);
    assert_eq!(count(Layer::Web), 4 * 48);
}

#[test]
fn a_node_sits_on_every_support_however_many_bays() {
    let roof = Roof::default();
    let model = model(roof.clone(), "a");
    for bays in 4..=9 {
        let design = model.evaluate(bays, &[2.0]).unwrap();
        for (&[u, v], &node) in roof.supports.iter().zip(&design.truss.supports) {
            let column = model.surface().below(u, v, 2.0);
            let offset =
                [0, 1, 2].map(|axis| (design.truss.nodes[node][axis] - column[axis]).abs());
            assert!(offset.iter().all(|&away| away < 1e-9));
        }
    }
}

#[test]
fn depth_follows_its_formula() {
    let design = model(Roof::default(), "a + b*(1-s)")
        .evaluate(9, &[1.0, 1.0])
        .unwrap();
    let truss = &design.truss;
    // Every web is at least as long as the depth it spans: 2 m at a column, less further away.
    let shortest = |node: usize| {
        truss
            .members
            .iter()
            .filter(|member| member.layer == Layer::Web && member.ends[0] == node)
            .map(|member| member.length)
            .fold(f64::INFINITY, f64::min)
    };
    assert!(truss.supports.iter().all(|&node| shortest(node) >= 1.9));
}

#[test]
fn holding_the_columns_sideways_stiffens_a_dome() {
    let sag = |bearing| {
        let roof = Roof {
            bearing,
            ..Roof::default()
        };
        model(roof, "a").evaluate(8, &[2.0]).unwrap().deflection
    };
    assert!(sag(Bearing::Pinned) < sag(Bearing::Sliding));
}

#[test]
fn snow_and_wind_add_up_as_eurocode_says() {
    // On a flat roof wind presses straight down, as snow does, so every load has the same pattern and
    // only its size matters.
    let steel = |snow, wind_down| {
        let mut roof = Roof::default();
        roof.pins.iter_mut().for_each(|pin| pin.height = 0.0);
        roof.loads.snow = snow;
        roof.loads.wind_down = wind_down;
        model(roof, "a").evaluate(8, &[2.0]).unwrap().steel
    };
    // Alone, each counts in full. Together, the one that matters less is cut: snow of 1 leads with 0.6
    // of the wind, which comes to 1.6 of either.
    assert!((steel(1.0, 0.0) - steel(0.0, 1.0)).abs() < 1e-6);
    assert!((steel(1.0, 1.0) - steel(1.6, 0.0)).abs() < 1e-6);
    assert!(steel(1.0, 1.0) > steel(1.0, 0.0));
    // Wind no stronger than maintenance changes nothing on its own.
    assert!((steel(0.0, 0.4) - steel(0.0, 0.0)).abs() < 1e-6);
}

#[test]
fn says_why_a_shape_fails() {
    let failure = |roof, bays, depth: f64| model(roof, "a").evaluate(bays, &[depth]).err();
    let roof = Roof::default;
    assert_eq!(failure(roof(), 4, 0.4), Some(Failure::TooFlexible));
    assert_eq!(failure(roof(), 2, 2.0), Some(Failure::TooFewNodes));

    let mut heavy = roof();
    heavy.loads.snow = 50.0;
    assert!(matches!(
        failure(heavy, 6, 2.0),
        Some(Failure::TooWeak { .. })
    ));

    assert_eq!(
        model(roof(), "sqrt(0-a)").evaluate(6, &[2.0]).err(),
        Some(Failure::NoDepth)
    );

    let one_column = Roof {
        supports: vec![[0.5, 0.5]],
        ..roof()
    };
    assert!(matches!(
        failure(one_column, 6, 2.0),
        Some(Failure::Mechanism { .. })
    ));
}
