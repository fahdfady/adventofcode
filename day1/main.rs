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
    distance: u32,
}

impl std::fmt::Display for Rotation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.direction, self.distance)
    }
}

struct Puzzle {
    rotations: Vec<Rotation>,
    password: u32,
}

fn main() {
    // parse each line in inputs
    // convert it to struct Rotation
    // play the game
    // increment password whenever you hit zero
    let puzzle = Puzzle {
        rotations: Vec::new(),
        password: 0,
    };
}
