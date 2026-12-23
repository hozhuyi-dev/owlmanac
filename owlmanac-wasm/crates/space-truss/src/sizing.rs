//! Picking a tube for every member: strong enough first, then stiff enough.
//!
//! Changing sizes shifts the forces, so both are loops. The first gives each member the lightest tube
//! that carries its force until nothing changes. The second finds the node that moves most, and
//! thickens the members where a kilogram of steel does most to hold it, until it moves little enough.

use crate::analysis::{Analysis, Frame};
use crate::catalogue::Section;
use crate::eurocode::{Demand, Steel, utilisation};
use crate::geometry::{Point, add, scale};
use crate::loads::{BASIC, STIFFNESS, STRENGTH, of_members, own_moment};
use crate::truss::Truss;

/// Why a shape can't be built from the catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The truss folds up, whatever its sizes. First noticed at this node.
    Mechanism { node: usize },
    /// No tube carries this member's force, or it's too long for any of them.
    TooWeak { member: usize },
    /// It still sags too far with nothing left worth thickening.
    TooFlexible,
    /// More supports than lower nodes to put on them.
    TooFewNodes,
    /// Somewhere on the roof the depth's formula gives no number, such as the root of a negative.
    NoDepth,
    /// The sizes never settled.
    Unsettled,
}

pub struct Sized {
    /// Each member's section, as its place in the catalogue.
    pub sections: Vec<usize>,
    /// What each member carries.
    pub forces: Vec<Demand>,
    /// The furthest any node moves vertically, in metres.
    pub deflection: f64,
    /// How many times the truss was analysed.
    pub analyses: usize,
}

/// Rounds in which a member may get lighter. After these it only gets heavier, so the loop must end.
const FREE_ROUNDS: usize = 12;
const MOST_ROUNDS: usize = 200;

pub struct Sizer<'a> {
    pub truss: &'a Truss,
    pub ends: &'a [[usize; 2]],
    pub roof_loads: &'a [Vec<Point>; BASIC - 1],
    pub catalogue: &'a [Section],
    pub steel: Steel,
    /// The most any member's length may be over its radius of gyration.
    pub slenderness: f64,
    /// The furthest any node may move vertically, in metres.
    pub limit: f64,
}

/// One analysis of the truss at its current sizes.
struct Round {
    analysis: Analysis,
    forces: Vec<Demand>,
    /// The movement that comes nearest the limit: its node, its size (down is negative), and the
    /// axial forces that go with it.
    worst: (usize, f64, Vec<f64>),
}

impl Sizer<'_> {
    pub fn size(&self) -> Result<Sized, Failure> {
        let mut sections = vec![self.catalogue.len() / 3; self.truss.members.len()];
        for done in 1..=MOST_ROUNDS {
            let round = self.analyse(&sections)?;
            let free = done <= FREE_ROUNDS;
            let mut settled = true;
            for (member, forces) in round.forces.iter().enumerate() {
                let at_least = if free { 0 } else { sections[member] };
                let pick = self
                    .lightest(member, *forces, at_least)
                    .ok_or(Failure::TooWeak { member })?;
                settled &= pick == sections[member];
                sections[member] = pick;
            }
            // Out of free rounds, thickening for stiffness can go on beside thickening for strength.
            if !settled {
                continue;
            }
            let (_, movement, _) = round.worst;
            if movement.abs() <= self.limit {
                return Ok(Sized {
                    sections,
                    forces: round.forces,
                    deflection: movement.abs(),
                    analyses: done,
                });
            }
            return self.stiffen(sections, done);
        }
        Err(Failure::Unsettled)
    }

    /// Thickens an already strong enough truss until it's stiff enough. Members only get heavier.
    fn stiffen(&self, mut sections: Vec<usize>, before: usize) -> Result<Sized, Failure> {
        for done in before + 1..=MOST_ROUNDS {
            let round = self.analyse(&sections)?;
            let mut strong = true;
            for (member, forces) in round.forces.iter().enumerate() {
                let pick = self
                    .lightest(member, *forces, sections[member])
                    .ok_or(Failure::TooWeak { member })?;
                strong &= pick == sections[member];
                sections[member] = pick;
            }
            let (node, movement, axial) = &round.worst;
            let excess = movement.abs() - self.limit;
            if strong && excess <= 0.0 {
                return Ok(Sized {
                    sections,
                    forces: round.forces,
                    deflection: movement.abs(),
                    analyses: done,
                });
            }
            if excess > 0.0 {
                self.thicken(
                    &mut sections,
                    &round,
                    *node,
                    movement.signum(),
                    axial,
                    excess,
                )?;
            }
        }
        Err(Failure::Unsettled)
    }

    /// Virtual work: a member contributes N·n·L/EA to the node's movement, where n is its force under
    /// a unit load there. Steps up the members that save the most per kilogram until, by that
    /// estimate, the excess is gone.
    fn thicken(
        &self,
        sections: &mut [usize],
        round: &Round,
        node: usize,
        way: f64,
        axial: &[f64],
        excess: f64,
    ) -> Result<(), Failure> {
        let mut unit = vec![[0.0; 3]; self.truss.nodes.len()];
        unit[node][2] = way;
        let virtual_axial = round.analysis.axial(&round.analysis.movements(&unit));
        let mut steps: Vec<(f64, f64, usize, usize)> = Vec::new();
        for (at, member) in self.truss.members.iter().enumerate() {
            let now = &self.catalogue[sections[at]];
            let Some(next) = self.lightest(at, round.forces[at], sections[at] + 1) else {
                continue;
            };
            let thicker = &self.catalogue[next];
            let saved = axial[at] * virtual_axial[at] * member.length / Steel::E
                * (1.0 / now.area - 1.0 / thicker.area);
            if saved > 0.0 {
                let added = (thicker.mass - now.mass) * member.length;
                steps.push((saved / added, saved, at, next));
            }
        }
        if steps.is_empty() {
            return Err(Failure::TooFlexible);
        }
        steps.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut left = excess;
        for (_, saved, at, next) in steps {
            if left <= 0.0 {
                break;
            }
            sections[at] = next;
            left -= saved;
        }
        Ok(())
    }

    /// The lightest section that carries these forces and its own weight, no lighter than `at_least`.
    fn lightest(&self, member: usize, forces: Demand, at_least: usize) -> Option<usize> {
        let member = &self.truss.members[member];
        (at_least..self.catalogue.len()).find(|&at| {
            let section = &self.catalogue[at];
            let demand = Demand {
                moment: own_moment(section.mass, member),
                ..forces
            };
            member.length <= self.slenderness * section.radius_of_gyration
                && utilisation(section, member.length, demand, self.steel)
                    .is_some_and(|used| used <= 1.0)
        })
    }

    fn analyse(&self, sections: &[usize]) -> Result<Round, Failure> {
        let frame = Frame {
            nodes: &self.truss.nodes,
            members: self.ends,
            held: &self.truss.held,
        };
        let areas = sections.iter().map(|&at| self.catalogue[at].area);
        let analysis = Analysis::new(frame, areas).map_err(|mechanism| Failure::Mechanism {
            node: mechanism.node,
        })?;
        let own = of_members(
            self.truss,
            sections.iter().map(|&at| self.catalogue[at].mass),
        );

        // The analysis is linear, so each basic load is solved once and combinations are sums.
        let basic: Vec<Vec<Point>> = std::iter::once(&own)
            .chain(self.roof_loads)
            .map(|forces| analysis.movements(forces))
            .collect();
        let combine = |factors: &[f64; BASIC]| -> Vec<Point> {
            (0..self.truss.nodes.len())
                .map(|node| {
                    basic
                        .iter()
                        .zip(factors)
                        .fold([0.0; 3], |sum, (case, by)| add(sum, scale(case[node], *by)))
                })
                .collect()
        };
        let mut forces = vec![Demand::default(); sections.len()];
        for factors in &STRENGTH {
            for (demand, axial) in forces.iter_mut().zip(analysis.axial(&combine(factors))) {
                demand.tension = demand.tension.max(axial);
                demand.compression = demand.compression.max(-axial);
            }
        }
        for ((demand, member), &at) in forces.iter_mut().zip(&self.truss.members).zip(sections) {
            demand.moment = own_moment(self.catalogue[at].mass, member);
        }
        let (node, movement, movements) = STIFFNESS
            .iter()
            .map(|factors| {
                let movements = combine(factors);
                let node = (0..movements.len())
                    .max_by(|&a, &b| movements[a][2].abs().total_cmp(&movements[b][2].abs()))
                    .expect("a truss has nodes");
                (node, movements[node][2], movements)
            })
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            .expect("there are load combinations");
        let axial = analysis.axial(&movements);
        Ok(Round {
            analysis,
            forces,
            worst: (node, movement, axial),
        })
    }
}
