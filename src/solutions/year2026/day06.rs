use anyhow::Context;
use ndarray::{Array2, Axis};
use std::str::FromStr;

use petgraph::graph::{NodeIndex, UnGraph};

type LightId = u32;
type Node = NodeIndex<u32>;

struct LightGrid(UnGraph<(), ()>);

impl FromStr for LightGrid {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut edges = Vec::new();

        for line in s.trim().split("\n") {
            let (a, rest) = line
                .split_once("-")
                .context("Input line could not be split at '-': {line}.")?;

            let a = a
                .parse::<LightId>()
                .context("Failed to parse light id from number.")?;
            for b in rest.split(",") {
                let b = b
                    .parse::<LightId>()
                    .context("Failed to parse light id from number.")?;
                edges.push((a, b));
            }
        }

        let g = UnGraph::<(), ()>::from_edges(edges.as_slice());
        Ok(LightGrid(g))
    }
}

impl LightGrid {
    fn corners(&self) -> [Node; 4] {
        self.0
            .node_indices()
            .filter(|n| self.0.neighbors(*n).count() == 2)
            .collect::<Vec<_>>()
            .try_into()
            .expect("Square does not have four corners.")
    }

    // TODO size is somewhat ambigous, this would better be named: node_diameter/node_width
    fn size(&self) -> usize {
        // petgraph uses numbers as inices and "creates" phantom nodes if an edge with high index
        // number has been inserted.
        // Hence, we have to filter out nodes that are part of the grid (connected to anything).
        self.0
            .node_indices()
            .filter(|n| self.0.neighbors(*n).next().is_some())
            .count()
            .isqrt()
    }

    fn center(&self) -> Node {
        let g = &self.0;
        let s = self.size();

        let corners = self.corners();

        let distances = petgraph::algo::dijkstra(&g, corners[0], None, |_| 1);
        let center_candidates = distances
            .into_iter()
            .filter(|(_, d)| *d == s - 1)
            .map(|(n, _)| n);

        for candidate in center_candidates {
            let distances = petgraph::algo::dijkstra(&g, candidate, None, |_| 1);
            if distances
                .iter()
                .filter(|(n, _)| corners.contains(n))
                .all(|(_, d)| *d == s - 1)
            {
                return candidate;
            }
        }

        unreachable!("there must be a center");
    }

    fn distance(&self, from: Node, to: Node) -> usize {
        let distances = petgraph::algo::dijkstra(&self.0, from, Some(to), |_| 1);
        distances[&to].to_owned()
    }

    fn path_from_to(&self, from: Node, to: Node) -> Vec<Node> {
        petgraph::algo::astar(&self.0, from, |finish| finish == to, |_| 1, |_| 0)
            .expect("Graph is connected, there must be a path.")
            .1
    }

    fn untangle(&self) -> UntangledLightGrid {
        let s = self.size();
        let mut grid = Array2::zeros((s, s));

        let mut corners = self.corners().into_iter().collect::<Vec<_>>();

        // identify corner relationship
        let upper_left = corners.pop().unwrap();

        let width = s - 1;
        let lower_right_index = (0..3)
            .into_iter()
            .find(|index| self.distance(upper_left, corners[*index]) == 2 * width)
            .unwrap();

        let lower_right = corners[lower_right_index];
        corners.swap_remove(lower_right_index);

        let upper_right = corners[0];
        let lower_left = corners[1];

        assert_eq!(self.distance(upper_left, upper_right), width);
        assert_eq!(self.distance(upper_left, lower_left), width);
        assert_eq!(self.distance(upper_left, lower_right), 2 * width);

        // we can build a ladder structure from opposite square edges
        let left_column = self.path_from_to(upper_left, lower_left);
        let right_column = self.path_from_to(upper_right, lower_right);
        for row_index in 0..s {
            let row = self.path_from_to(left_column[row_index], right_column[row_index]);
            for column_index in 0..s {
                grid[(column_index, row_index)] = row[column_index].index() as LightId;
            }
        }

        UntangledLightGrid { grid }
    }
}

type Coordinate = i16;

struct UntangledLightGrid {
    grid: Array2<LightId>,
}

impl UntangledLightGrid {
    fn size(&self) -> usize {
        self.grid.shape()[0]
    }

    fn coordinates(&self, id: LightId) -> (Coordinate, Coordinate) {
        let s = self.size();
        for x in 0..s {
            for y in 0..s {
                if self.grid[(x, y)] == id {
                    return (x as Coordinate, y as Coordinate);
                }
            }
        }
        panic!("id not found")
    }

    /// Coordinate system shift which translates UntangledGrid coordinates
    /// into world coordinates (given by the anchor position).
    fn anchor_shift(&self, anchor: (LightId, (u16, u16))) -> (i16, i16) {
        (
            anchor.1.0 as i16 - self.coordinates(anchor.0).0 as i16,
            anchor.1.1 as i16 - self.coordinates(anchor.0).1 as i16,
        )
    }

    /// True, if all anchors agree on the coordinate system shift.
    fn check_anchors(&self, anchors: [(LightId, (u16, u16)); 3]) -> bool {
        self.anchor_shift(anchors[0]) == self.anchor_shift(anchors[1])
            && self.anchor_shift(anchors[0]) == self.anchor_shift(anchors[2])
    }

    /// Orients the LightGrid so it fits into world coordinate system by shifting (translation).
    fn orient(&mut self, anchors: [(LightId, (u16, u16)); 3]) {
        if self.check_anchors(anchors) {
            return;
        }

        let operations: [fn(&mut Self); _] = [
            Self::mirror,
            Self::transpose,
            Self::mirror,
            Self::transpose,
            Self::mirror,
            Self::transpose,
            Self::mirror,
        ];

        for o in operations {
            o(self);
            if self.check_anchors(anchors) {
                return;
            }
        }
        panic!("couldnt find orientation");
    }

    fn transpose(&mut self) {
        // TODO performance
        self.grid = self.grid.clone().reversed_axes();
    }

    fn mirror(&mut self) {
        self.grid.invert_axis(Axis(0));
    }

    fn world_coordinates_of(
        &mut self,
        anchors: [(LightId, (u16, u16)); 3],
        query: LightId,
    ) -> (u16, u16) {
        self.orient(anchors);
        let shift = self.anchor_shift(anchors[0]);
        let (x, y) = self.coordinates(query);
        let (x, y) = (x + shift.0 as Coordinate, y + shift.1 as Coordinate);
        (x as u16, y as u16)
    }
}

pub fn solution(input: String) -> (String, String) {
    let grid: LightGrid = input.as_str().parse().unwrap();
    let light_coordinates = grid
        .untangle()
        .world_coordinates_of([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026);
    (
        grid.center().index().to_string(),
        format!("{},{}", light_coordinates.0, light_coordinates.1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    #[test]
    fn test_example_part_one() {
        let grid: LightGrid = EXAMPLE.parse().unwrap();
        assert_eq!(grid.center().index(), 6);
    }

    #[test]
    fn test_example_part_two() {
        let grid: LightGrid = EXAMPLE.parse().unwrap();
        assert_eq!(
            grid.untangle()
                .world_coordinates_of([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7),
            (12, 22)
        );
    }

    // TODO more tests
}
