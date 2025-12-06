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
        let mut res = 0;

        let mut ranges = vec![];

        let mut load_freshes = true;
        for line in &self.input {
            if line.is_empty() {
                load_freshes = false;
                continue
            }

            if load_freshes {
                let mut parts = line.split('-');
                let start: i64 = parts.next().unwrap().parse().unwrap();
                let end: i64 = parts.next().unwrap().parse().unwrap();
                ranges.push((start, end));
            } else {
                let id = line.parse::<i64>()?;
                for range in ranges.iter() {
                    if id >= range.0 && id <= range.1 {
                        res += 1;
                        break;
                    }
                }
            }
        }

        Ok(res)
    }

    fn part_two(&self) -> Result<i64> {
        let mut res = 0;

        let mut ranges = vec![];

        for line in &self.input {
            if line.is_empty() {
                break
            }

            let mut parts = line.split('-');
            let start: i64 = parts.next().unwrap().parse().unwrap();
            let end: i64 = parts.next().unwrap().parse().unwrap();
            ranges.push((start, end));
        }

        let new_ranges = &mut vec![];

        ranges.sort_by_key(|r| r.0);

        new_ranges.push(ranges[0]);

        for i in 1..ranges.len() {
            // cas après celui d'avant -> add

            if ranges[i].0 > new_ranges.last().unwrap().1 {
                new_ranges.push(ranges[i]);

            } else {
                let right = new_ranges.last().unwrap().1.max(ranges[i].1);
                new_ranges.last_mut().unwrap().1 = right;
            }
        }

        for range in new_ranges {
            res += range.1 - range.0 + 1;
        }

        Ok(res)
    }

}

crate::test!(
    3,
    "
3-5
10-14
16-20
12-18

1
5
8
11
17
32",

    14,
    "
3-5
10-14
16-20
12-18

1
5
8
11
17
32"
);
