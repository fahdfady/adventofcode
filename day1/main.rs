#![allow(dead_code, unused_variables)]

pub enum Direction {
    R,
    L,
}
impl std::fmt::Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::R => write!(f, "R"),
            Self::L => write!(f, "L"),
        }
    }
}

struct Rotation {
    direction: Direction,
    distance: u32,
}

impl std::fmt::Display for Rotation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.direction, self.distance)
    }
}

struct Puzzle {
    index: u32,
    rotations: Vec<Rotation>,
    password: u32,
}

impl Puzzle {
    pub fn play(&mut self) {
        for rotation in &self.rotations {
            match rotation.direction {
                Direction::R => {
                    for n in 0..rotation.distance {
                        if self.index == 99 && rotation.distance >= 1 {
                            self.index = 0;
                            self.password += 1;
                        };

                        self.index += 1;
                    }
                }
                Direction::L => {
                    for n in 0..rotation.distance {
                        if self.index == 0 && rotation.distance >= 1 {
                            self.index = 99;
                        };
                        self.index -= 1;
                    }
                }
            }
        }
    }
}

fn get_rotation(s: &str) -> Rotation {
    let our = s.split_at(1);
    let direction: Direction = if let "R" = our.0 {
        Direction::R
    } else {
        Direction::L
    };

    let distance = our.1.parse::<u32>().unwrap();
    // println!("{} {}", direction, distance);

    Rotation {
        direction,
        distance,
    }
}

fn main() {
    // parse each line in inputs
    // convert it to struct Rotation
    // play the game
    // increment password whenever you hit zero

    let mut puzzle = Puzzle {
        index: 50,
        rotations: Vec::new(),
        password: 0,
    };

    let mut inputs: Vec<String> = Vec::new();

    let _: () = std::fs::read_to_string("./input.txt")
        .unwrap()
        .lines()
        .map(|s| inputs.push(s.to_string()))
        .collect();

    for input in inputs {
        puzzle.rotations.push(get_rotation(&input));
    }

    puzzle.play();

    println!("{}", puzzle.index);
}
