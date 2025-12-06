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

        let mut operations: Vec<Vec<i64>> = vec![];

        for line in &self.input {

            if line.starts_with("*") || line.starts_with("+") {

                total = line.split_whitespace().enumerate()
                    .map(|(n, opp)| {

                        let mut res = match opp {
                            "+" => 0,
                            "*" => 1,
                            _ => 0
                        };

                        for i in 0..operations.len() {
                            match opp {
                                "+" => res += operations[i][n],
                                "*" => res *= operations[i][n],
                                _ => {}
                            }
                        }

                        res
                    })
                    .sum::<i64>();

            } else {
                let numbers = line.split_whitespace().map(|v| v.parse::<i64>().unwrap()).collect::<Vec<_>>();
                operations.push(numbers);
            }
        }

        Ok(total)
    }

    fn part_two(&self) -> Result<i64> {

        let mut total = 0;

        let mut operations = vec![];

        for line in &self.input {
            operations.push(line.chars().collect::<Vec<_>>());
        }

        let mut numbers = vec![];
        for j in (0..operations[0].len()).rev() {

            let mut number = 0;
            for i in 0..operations.len() - 1 {
                if operations[i][j] != ' ' {
                    number = number * 10 + operations[i][j].to_digit(10).unwrap() as i64;
                }
            }
            if number != 0 {
                numbers.push(number);
            }

            if operations[operations.len()-1][j] != ' ' {
                let mut res = match operations[operations.len()-1][j] {
                    '+' => 0,
                    '*' => 1,
                    _ => 0
                };
                for number in &numbers {
                    match operations[operations.len()-1][j] {
                        '+' => res += number,
                        '*' => res *= number,
                        _ => {}
                    }

                }

                total += res;
                numbers.clear();
            }

        }


        Ok(total)
    }

}

crate::test!(
    4277556,
    "
123 328  51 64
 45 64  387 23
  6 98  215 314
*   +   *   +
",

    3263827,
    "123 328  51 64 \n 45 64  387 23 \n  6 98  215 314\n*   +   *   +  \n"
);
