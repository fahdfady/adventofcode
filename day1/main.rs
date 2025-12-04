#![allow(dead_code, unused_variables)]

enum Direction {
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
    distance: i32,
}

impl std::fmt::Display for Rotation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.direction, self.distance)
    }
}

struct Puzzle {
    index: i32,
    rotations: Vec<Rotation>,
    password: u32,
}

impl Puzzle {
    pub fn play(&mut self) {
        for rotation in &self.rotations {
            // println!("{rotation}");
            match rotation.direction {
                Direction::R => {
                    for n in 0..rotation.distance {
                        self.index += 1;
                        if self.index >= 100 {
                            self.index = 0;
                        }
                    }
                }
                Direction::L => {
                    for n in 0..rotation.distance {
                        if self.index < 0 {
                            self.index = 99;
                        }
                        self.index -= 1;
                    }
                }
            }

            // if the dial STOP at 0
            if self.index == 0 {
                self.password += 1;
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

    let distance = our.1.parse::<i32>().unwrap();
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

    println!("{}", puzzle.password);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let mut puzzle = Puzzle {
            index: 98,
            rotations: Vec::new(),
            password: 0,
        };

        let inputs = vec!["R5"];

        for input in inputs {
            puzzle.rotations.push(get_rotation(&input));
        }

        puzzle.play();

        println!("password: {}", puzzle.password);

        assert_eq!(puzzle.password, 0);
    }

    #[test]
    fn test_2() {
        let mut puzzle = Puzzle {
            index: 50,
            rotations: Vec::new(),
            password: 0,
        };

        let inputs = vec![
            "L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14", "L82",
        ];

        for input in inputs {
            puzzle.rotations.push(get_rotation(&input));
        }

        puzzle.play();

        println!("password: {}", puzzle.password);

        assert_eq!(puzzle.password, 3);
    }
}
