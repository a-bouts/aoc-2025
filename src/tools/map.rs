use log::info;

#[allow(dead_code)]
pub struct Grid<T: Clone> {
    pub data: Vec<Vec<T>>,
    pub rows: usize,
    pub cols: usize,
}

#[allow(dead_code)]
impl<T: Clone> Grid<T> {
    pub fn new(data: Vec<String>, parse_fn: fn(char) -> T) -> Self {
        let rows = data.len();
        let cols = data[0].len();

        let mut grid = Grid {
            data: vec![],
            rows,
            cols,
        };

        for line in data {
            grid.data.push(line.chars().map(|c| parse_fn(c)).collect());
        }
        grid
    }

    pub fn neighbors(&self, cell: &Cell<T>, neighborhood: Neighborhood) -> Vec<Cell<T>> {
        let mut neighbors = vec![];

        for (di, dj) in neighborhood.dirs() {
            let ni = cell.i as isize + di;
            let nj = cell.j as isize + dj;

            if ni < 0 || ni >= self.rows as isize || nj < 0 || nj >= self.cols as isize {
                continue;
            }

            neighbors.push(Cell::new((ni as usize, nj as usize), self.data[ni as usize][nj as usize].clone()));
        }

        neighbors
    }

    pub fn iter(&self) -> GridIterator<T> {
        GridIterator {
            grid: &self,
            current_i: 0,
            current_j: 0,
        }
    }

    pub fn print(&self, print_fn: fn(T) -> String) {
        for i in 0..self.rows {
            info!("{}", self.data[i].iter().map(|c| print_fn(c.clone())).collect::<Vec<_>>().join(""))
        }
    }
}

pub struct GridIterator<'a, T: Clone> {
    grid: &'a Grid<T>,
    current_i: usize,
    current_j: usize,
}

impl<'a, T: Clone> Iterator for GridIterator<'a, T> {
    type Item = Cell<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current_i >= self.grid.rows || self.current_j >= self.grid.cols {
            return None;
        }

        let cell = Cell::new((self.current_i, self.current_j), self.grid.data[self.current_i][self.current_j].clone());

        if self.current_j + 1 >= self.grid.cols {
            self.current_i += 1;
            self.current_j = 0;
        } else {
            self.current_j += 1;
        }

        Some(cell)
    }
}

#[derive(Clone)]
pub struct Cell<T: Clone> {
    pub i: usize,
    pub j: usize,
    pub value: T,
}

impl<T: Clone> Cell<T> {
    pub fn new((i, j): (usize, usize), value: T) -> Self {
        Self {
            i,
            j,
            value,
        }
    }
}

#[allow(dead_code)]
pub enum Neighborhood {
    Cross,
    Diagonal,
    All,
}

impl Neighborhood {
    pub fn dirs(&self) -> Vec<(isize, isize)> {
        match self {
            Neighborhood::Cross => {
                vec![(0, 1), (1, 0), (0, -1), (-1, 0)]
            },
            Neighborhood::Diagonal => {
                vec![(1, 1), (1, -1), (-1, 1), (-1, -1)]
            },
            Neighborhood::All => {
                vec![
                    (0, 1), (1, 0), (0, -1), (-1, 0),
                    (1, 1), (1, -1), (-1, 1), (-1, -1)
                ]
            },
        }
    }
}
