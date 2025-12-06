use anyhow::Result;
use log::info;
use crate::{days::Day as D, tools::map::{Grid, Neighborhood}};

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

        let grid = Grid::new(self.input.clone(), |c| c);
        Ok(grid.iter().filter(|c| c.value == '@').map(|c| grid.neighbors(&c, Neighborhood::All).iter().filter(|n| n.value == '@').count()).filter(|&n| n < 4).count() as i64)

    }

    fn part_two(&self) -> Result<i64> {

        let mut grid = Grid::new(self.input.clone(), |c| c);

        let mut res: i64 = 0;

        let mut changes = grid.iter().filter(|c| c.value == '@' && grid.neighbors(c, Neighborhood::All).iter().filter(|n| n.value == '@').count() < 4).collect::<Vec<_>>();
        for change in &changes {
            grid.data[change.i][change.j] = '.';
            res += 1;
        }

        while changes.len() > 0 {
            let mut new_changes = vec![];
            for change in &changes {
                for neighbor in grid.neighbors(change, Neighborhood::All) {
                    if grid.data[neighbor.i][neighbor.j] == '@' && grid.neighbors(&neighbor, Neighborhood::All).iter().filter(|n| n.value == '@').count() < 4 {
                        grid.data[neighbor.i][neighbor.j] = '.';
                        new_changes.push(neighbor);
                        res += 1;
                    }
                }
            }
            changes = new_changes;
        }

        Ok(res)
    }

}

crate::test!(
    13,
    "
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.",

    43,
    "
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.");
