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

        for line in &self.input {
            let batteries = line.chars().map(|c| c.to_digit(10).unwrap() as usize).collect::<Vec<_>>();

            let mut l = 0;
            let mut r = batteries.len() - 1;

            for i in 0..batteries.len() - 1 {
                if batteries[i] > batteries[l] {
                    l = i;
                }
            }
            for i in (l+1..batteries.len()).rev() {
                if batteries[i] > batteries[r] {
                    r = i;
                }
            }

            res += (batteries[l] * 10 + batteries[r]) as i64;
        }

        Ok(res)
    }

    fn part_two(&self) -> Result<i64> {

        let mut total = 0;

        for line in &self.input {
            let batteries = line.chars().map(|c| c.to_digit(10).unwrap() as usize).collect::<Vec<_>>();

            let mut bs = [0;12];

            for i in 0..12 {
                bs[i] = batteries.len() - 1 - 12 + i + 1;
            }

            let mut l = 0;

            for i in 0..12 {
                for b in l..bs[i] {
                    if batteries[b] > batteries[bs[i]] || batteries[b] == batteries[bs[i]] && b < bs[i] {
                        bs[i] = b;
                    }
                }
                l = bs[i] + 1;
            }

            let res = bs.into_iter().enumerate().map(|(n, b)| {
                (batteries[b] as i64) * 10_i64.pow(11 - n as u32)
            }).sum::<i64>();

            total += res;
        }

        Ok(total)
    }

}

crate::test!(
    357,
    "
987654321111111
811111111111119
234234234234278
818181911112111",

    3121910778619,
    "
987654321111111
811111111111119
234234234234278
818181911112111"
);
