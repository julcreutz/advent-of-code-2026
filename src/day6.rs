use std::collections::{HashMap, HashSet, VecDeque};
use std::str::FromStr;
use glam::IVec2;
use itertools::Itertools;

type ControlTower = u32;

struct Grid {
    towers: HashSet<ControlTower>,
    connections: HashMap<ControlTower, Vec<ControlTower>>,
}

impl Grid {
    fn from_file(path: &str) -> Self {
        let mut towers: HashSet<ControlTower> = HashSet::new();
        let mut connections = HashMap::new();

        crate::common::parse_file_by_lines(path)
            .for_each(|s| {
                let split: Vec<&str> = s.split('-').collect();

                let origin = ControlTower::from_str(split[0])
                    .expect("Failed to parse connection");

                towers.insert(origin);

                split[1].split(',')
                    .map(|s| ControlTower::from_str(s).expect("Failed to parse connection"))
                    .for_each(|connection| {
                        towers.insert(connection);
                        connections.entry(connection).or_insert_with(Vec::new).push(origin);
                        connections.entry(origin).or_insert_with(Vec::new).push(connection);
                    });
            });

        Self { towers, connections }
    }

    fn find_distances(&self, tower: ControlTower) -> HashMap<ControlTower, i32> {
        let mut distances: HashMap<ControlTower, i32> = HashMap::new();
        let mut queue = VecDeque::new();

        distances.insert(tower, 0);
        queue.push_back(tower);

        while let Some(node) = queue.pop_front() {
            if !self.connections.contains_key(&node) {
                continue;
            }

            for &neighbor in &self.connections[&node] {
                if !distances.contains_key(&neighbor) {
                    distances.insert(neighbor, distances[&node] + 1);
                    queue.push_back(neighbor);
                }
            }
        }

        distances
    }

    fn find_center(&self) -> ControlTower {
        let mut best_node: ControlTower = 0;
        let mut best_eccentricity = i32::MAX;

        for &tower in &self.towers {
            let distances = self.find_distances(tower);
            let eccentricity = distances.values().max().unwrap();

            if eccentricity < &best_eccentricity {
                best_eccentricity = *eccentricity;
                best_node = tower as ControlTower;
            }
        }

        best_node
    }
}

pub fn find_middle() -> ControlTower {
    let grid = Grid::from_file("inputs/day6.txt");

    grid.find_center()
}

pub fn find_coordinates_of_2026() -> IVec2 {
    let grid = Grid::from_file("inputs/day6.txt");

    let mut anchors: Vec<(IVec2, HashMap<ControlTower, i32>)> = [
        (1, IVec2::new(47, 30)),
        (2, IVec2::new(29, 59)),
        (3, IVec2::new(56, 35)),
    ]
    .into_iter()
    .map(|(tower, position)| (position, grid.find_distances(tower)))
    .collect();

    let mut located: HashSet<ControlTower> = HashSet::from([1, 2, 3]);

    loop {
        let candidates = candidate_positions(&anchors, 2026);

        if candidates.len() == 1 {
            return candidates[0];
        }

        let newly_located: Vec<(ControlTower, IVec2)> = grid
            .towers
            .iter()
            .filter(|tower| !located.contains(tower))
            .filter_map(|&tower| match candidate_positions(&anchors, tower)[..] {
                [position] => Some((tower, position)),
                _ => None,
            })
            .collect();

        if newly_located.is_empty() {
            panic!("Tower 2026 is ambiguous: {} candidates", candidates.len());
        }

        for (tower, position) in newly_located {
            located.insert(tower);
            anchors.push((position, grid.find_distances(tower)));
        }
    }
}

fn candidate_positions(anchors: &[(IVec2, HashMap<ControlTower, i32>)], tower: ControlTower) -> Vec<IVec2> {
    let (origin, distances) = &anchors[0];
    let Some(&radius) = distances.get(&tower) else {
        return Vec::new();
    };

    (0..radius.max(1) * 4)
        .map(|i| {
            let side = i / radius.max(1);
            let step = i % radius.max(1);
            let offset = match side {
                0 => IVec2::new(step, radius - step),
                1 => IVec2::new(radius - step, -step),
                2 => IVec2::new(-step, step - radius),
                _ => IVec2::new(step - radius, step),
            };
            *origin + offset
        })
        .unique()
        .filter(|position| {
            anchors.iter().all(|(anchor, distances)| {
                distances.get(&tower) == Some(&(*position - *anchor).abs().element_sum())
            })
        })
        .collect()
}
