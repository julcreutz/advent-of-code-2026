use std::cmp::max;
use std::collections::HashSet;
use std::f32::consts::PI;
use std::fmt::{Display, Formatter};
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader};

#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
struct Point {
    x: isize,
    y: isize
}

impl Point {
    fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

struct Forest {
    width: usize,
    height: usize,
    trees: HashSet<Point>
}

#[derive(Copy, Clone)]
struct Square {
    top_left: Point,
    top_right: Point,
    bottom_left: Point,
    bottom_right: Point
}

impl Square {
    fn new(top_left: Point, size: usize) -> Self {
        Self {
            top_left,
            top_right: Point::new(top_left.x + size as isize, top_left.y),
            bottom_left: Point::new(top_left.x, top_left.y + size as isize),
            bottom_right: Point::new(top_left.x + size as isize, top_left.y + size as isize),
        }
    }

    fn points(&self) -> Vec<Point> {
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
        let points = self.points();
        let other_points = other.points();

        if points.len() != other_points.len() {
            return false;
        }

        for i in 0..points.len() {
            if points[i] != other_points[i] {
                return false;
            }
        }

        true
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
                        trees.insert(Point::new(x as isize, y as isize));
                    })
            });

        Self {
            width,
            height,
            trees
        }
    }

    fn contains(&self, point: Point) -> bool {
        point.x >= 0 && point.x < self.width as isize && point.y >= 0 && point.y < self.height as isize
    }

    pub fn count_squares(&self) -> u32 {
        let mut count = 0;

        for step in 1..max(self.width, self.height) {
            for x in 0..self.width - step {
                for y in 0..self.height - step {
                    if !self.trees.contains(&Point::new(x as isize, y as isize)) {
                        continue
                    }

                    if !self.trees.contains(&Point::new((x + step) as isize, y as isize)) {
                        continue
                    }

                    if !self.trees.contains(&Point::new(x as isize, (y + step) as isize)) {
                        continue
                    }

                    if !self.trees.contains(&Point::new((x + step) as isize, (y + step) as isize)) {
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

        self.trees.iter().for_each(|top_left|  {
            for a in 0..self.height as isize {
                for b in 1..self.width as isize {
                    let top_right = Point::new(top_left.x + b, top_left.y + a);
                    let bottom_left = Point::new(top_left.x - a, top_left.y + b);
                    let bottom_right = Point::new(top_left.x + b - a, top_left.y + a + b);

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

                        squares.insert(square);
                    }
                }
            }
        });

        squares.len() as u32
    }
}

impl Display for Forest {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut output = String::new();

        for y in 0..self.height {
            for x in 0..self.width {
                output.push(match self.trees.contains(&Point::new(x as isize, y as isize)) {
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