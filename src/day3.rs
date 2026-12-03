use rayon::prelude::*;
use std::cmp::max;
use std::collections::HashSet;
use std::fmt::{Display, Formatter};
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader};
use glam::prelude::*;

struct Forest {
    width: usize,
    height: usize,
    trees: HashSet<IVec2>
}

#[derive(Copy, Clone)]
struct Square {
    top_left: IVec2,
    top_right: IVec2,
    bottom_left: IVec2,
    bottom_right: IVec2
}

impl Square {
    fn points(&self) -> Vec<IVec2> {
        let mut points = vec![self.top_left, self.top_right, self.bottom_right, self.bottom_left];
        points.sort_by_key(|p| (p.x, p.y));
        points
    }
}

impl Display for Square {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}, {}, {}, {}]", self.top_left, self.top_right, self.bottom_left, self.bottom_right)
    }
}

impl PartialEq for Square {
    fn eq(&self, other: &Self) -> bool {
        self.points() == other.points()
    }
}

impl Eq for Square {}

impl Hash for Square {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.points().iter().for_each(|p| {
            p.x.hash(state);
            p.y.hash(state);
        });
    }
}

impl Forest {
    fn from_file(path: &str) -> Self {
        let reader = BufReader::new(File::open(path).expect("File not found"));

        let mut width = 0;
        let mut height = 0;
        let mut trees = HashSet::new();

        reader
            .lines()
            .map(|line| line.expect("Failed to parse line"))
            .enumerate()
            .for_each(|(y, line)| {
                height = max(height, y + 1);
                line
                    .chars()
                    .enumerate()
                    .filter(|(_, char)| *char == '#')
                    .for_each(|(x, _)| {
                        width = max(width, x + 1);
                        trees.insert(IVec2::new(x as i32, y as i32));
                    })
            });

        Self {
            width,
            height,
            trees
        }
    }

    fn contains(&self, point: IVec2) -> bool {
        point.x >= 0 && point.x < self.width as i32 && point.y >= 0 && point.y < self.height as i32
    }

    pub fn count_squares(&self) -> u32 {
        let mut count = 0;

        for step in 1..max(self.width, self.height) {
            for x in 0..self.width - step {
                for y in 0..self.height - step {
                    if !self.trees.contains(&IVec2::new(x as i32, y as i32)) {
                        continue
                    }

                    if !self.trees.contains(&IVec2::new((x + step) as i32, y as i32)) {
                        continue
                    }

                    if !self.trees.contains(&IVec2::new(x as i32, (y + step) as i32)) {
                        continue
                    }

                    if !self.trees.contains(&IVec2::new((x + step) as i32, (y + step) as i32)) {
                        continue
                    }

                    count += 1;
                }
            }
        }

        count
    }

    pub fn count_rotated_squares(&self) -> u32 {
        let mut squares = HashSet::new();

        self.trees
            .par_iter()
            .flat_map(|top_left|  {
                let mut squares = Vec::new();

                for a in 0..self.height as i32 {
                    for b in 1..self.width as i32 {
                        let top_right = IVec2::new(top_left.x + b, top_left.y + a);
                        let bottom_left = IVec2::new(top_left.x - a, top_left.y + b);
                        let bottom_right = IVec2::new(top_left.x + b - a, top_left.y + a + b);

                        if !self.contains(top_right) || !self.contains(bottom_left) || !self.contains(bottom_right) {
                            continue;
                        }

                        if self.trees.contains(&top_right) && self.trees.contains(&bottom_left) && self.trees.contains(&bottom_right) {
                            let square = Square {
                                top_left: *top_left,
                                top_right,
                                bottom_left,
                                bottom_right
                            };

                            squares.push(square);
                        }
                    }
                }

                squares
            })
            .collect::<Vec<Square>>()
            .into_iter()
            .for_each(|square| {
                squares.insert(square);
            });

        squares.len() as u32
    }
}

impl Display for Forest {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut output = String::new();

        for y in 0..self.height {
            for x in 0..self.width {
                output.push(match self.trees.contains(&IVec2::new(x as i32, y as i32)) {
                    true => '#',
                    false => '.'
                })
            }

            output.push('\n');
        }

        write!(f, "{output}")
    }
}

pub fn count_squares() -> u32 {
    let forest = Forest::from_file("inputs/day3.txt");
    //println!("{forest}");
    forest.count_rotated_squares()
}