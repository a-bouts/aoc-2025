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

        let mut total = 0;

        for line in &self.input {
            for range in line.split(',') {

                let bounds: Vec<String> = range.split('-').map(|s| s.to_string()).collect::<Vec<_>>();
                let start = bounds[0].parse::<i64>()?;
                let end = bounds[1].parse::<i64>()?;

                for i in start..=end {

                    let id = i.to_string();
                    if id.len() %2 == 0 {
                        let size = id.len() / 2;
                        let first_half = &id[0..size];
                        let second_half = &id[size..];

                        if first_half == second_half {
                            total += i;
                        }
                    }
                }

            };
        }

        Ok(total)
    }

    fn part_two(&self) -> Result<i64> {
        let mut total = 0;

        fn is_valid(id: &str) -> bool {
            for s in 1..(id.len() / 2 + 1) {
                if id.len() % s == 0 {
                    let mut valid = false;
                    let reference = &id[0..s];
                    for i in 0..id.len() / s {
                        let part = &id[i*s..(i+1)*s];
                        if part != reference {
                            valid = true;
                            break;
                        }
                    }
                    if !valid {
                        return false;
                    }
                }
            }
            true
        }

        for line in &self.input {
            for range in line.split(',') {

                let bounds: Vec<String> = range.split('-').map(|s| s.to_string()).collect::<Vec<_>>();
                let start = bounds[0].parse::<i64>()?;
                let end = bounds[1].parse::<i64>()?;

                for i in start..=end {

                    if !is_valid(&i.to_string()) {
                        total += i;
                    }
                }
            };
        }

        Ok(total)
    }

}

crate::test!(
    1227775554,
    "
11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124",

    4174379265,
    "
11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124"
);
