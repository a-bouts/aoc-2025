use std::collections::HashSet;

use anyhow::Result;
use crate::days::Day as D;
use crate::tools::map::Grid;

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

        let mut grid = Grid::new(self.input.clone(), |c| c);

        let tachyons = &mut HashSet::from([(0_usize, grid.cols / 2)]);
        
        for _ in 0..grid.rows-1 {

            let mut new_tachyons = HashSet::new();

            for (t_i, t_j) in tachyons.iter() {

                match grid.data[t_i + 1][*t_j] {
                    '.' => {
                        new_tachyons.insert((t_i+1, *t_j));
                        grid.data[t_i+1][*t_j] = '|';
                    },
                    '^' => {
                        new_tachyons.insert((t_i+1, t_j-1));
                        new_tachyons.insert((t_i+1, t_j+1));
                        grid.data[t_i+1][t_j-1] = '|';
                        grid.data[t_i+1][t_j+1] = '|';
                        res += 1
                    },
                    _ =>{}
                }
            }

            // grid.print(|c| c.to_string());

            *tachyons = new_tachyons;
        }

        Ok(res)
    }

    fn part_two(&self) -> Result<i64> {

        let mut grid = Grid::new(self.input.clone(), |c| {
            match c {
                '.' => 0_i64,
                'S' => 1,
                '^' => -1,
                _ => 0
            }
        });

        let tachyons = &mut HashSet::from([(0_usize, grid.cols / 2)]);

        for _ in 0..grid.rows-1 {

            let mut new_tachyons = HashSet::new();

            for (t_i, t_j) in tachyons.iter() {

                match grid.data[t_i + 1][*t_j] {
                    -1 => {
                        new_tachyons.insert((t_i+1, t_j-1));
                        new_tachyons.insert((t_i+1, t_j+1));
                        grid.data[t_i+1][t_j-1] += grid.data[*t_i][*t_j];
                        grid.data[t_i+1][t_j+1] += grid.data[*t_i][*t_j];
                    },
                    _ =>{
                        new_tachyons.insert((t_i+1, *t_j));
                        grid.data[t_i+1][*t_j] += grid.data[*t_i][*t_j];
                    }
                }
            }

            *tachyons = new_tachyons;
        }

        grid.print(|c| if c == -1 { " ^".to_string() } else if c == 0 { "  ".to_string() } else { format!("{:>2}", c) });

        Ok(grid.data[grid.rows-1].iter().sum())
    }

}

crate::test!(
    21,
    "
.......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............",

    40,
    "
.......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
..............."
);
