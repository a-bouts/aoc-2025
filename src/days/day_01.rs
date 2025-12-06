use anyhow::Result;
use crate::days::Day as D;

pub(crate) struct Day {
    input: Vec<String>
}

impl D for Day {
    fn new(input: Vec<String>) -> Self {
        Self {
            input
        }
    }

    fn part_one(&self) -> Result<i64> {

        let mut pos = 50;
        let mut cpt = 0;

        for line in &self.input {
            let dir = line.chars().nth(0).unwrap();
            let number = &line[1..].parse::<i64>()?;

            match dir {
                'L' => {
                    pos -= number;
                    while pos < 0 {
                        pos += 100;
                    }
                },
                'R' => {
                    pos += number;
                    while pos >= 100 {
                        pos -= 100;
                    }
                },
                _ => panic!("Unknown direction {}", dir)
            }

            if pos == 0 {
                cpt += 1;
            }
        }

        Ok(cpt)
    }

    fn part_two(&self) -> Result<i64> {

        let mut pos = 50;
        let mut cpt = 0;

        for line in &self.input {
            let dir = line.chars().nth(0).unwrap();
            let number = &line[1..].parse::<i64>()?;

            match dir {
                'L' => {
                    if pos == 0 {
                        cpt -= 1;
                    }
                    pos -= number;
                    while pos < 0 {
                        pos += 100;
                        cpt += 1;
                    }
                },
                'R' => {
                    pos += number;
                    while pos > 100 {
                        pos -= 100;
                        cpt += 1;
                    }
                    if pos == 100 {
                        pos = 0;
                    }
                },
                _ => panic!("Unknown direction {}", dir)
            }

            if pos == 0 {
                cpt += 1;
            }
        }

        Ok(cpt)
    }

}

crate::test!(
    3,
    "
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82",

    6,
    "
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82"
);
