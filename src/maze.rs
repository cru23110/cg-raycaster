use std::fs;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cell {
    Empty,
    WallP,     // 'p'
    WallG,     // 'g'
    WallPipe,  // '|'
    WallPlus,  // '+'
    WallMinus, // '-'
}

pub struct Maze {
    pub width: usize,
    pub height: usize,
    pub data: Vec<Vec<Cell>>,
}

impl Maze {
    pub fn load_from_file(path: &str) -> Result<Self, String> {
        let contents = fs::read_to_string(path)
            .map_err(|e| format!("Error reading file: {}", e))?;

        let mut data: Vec<Vec<Cell>> = Vec::new();
        let mut width = 0;
        let mut height = 0;

        for line in contents.lines() {
            let mut row: Vec<Cell> = Vec::new();
            for ch in line.chars() {
                let cell = match ch {
                    'p' => Cell::WallP,
                    'g' => Cell::WallG,
                    '|' => Cell::WallPipe,
                    '+' => Cell::WallPlus,
                    '-' => Cell::WallMinus,
                    ' ' => Cell::Empty,
                    _ => Cell::Empty,
                };
                row.push(cell);
            }
            if !row.is_empty() {
                if width == 0 {
                    width = row.len();
                }
                data.push(row);
                height += 1;
            }
        }

        if height == 0 || width == 0 {
            return Err("Maze is empty".to_string());
        }

        Ok(Maze { width, height, data })
    }

    pub fn get_cell(&self, x: i32, y: i32) -> Option<&Cell> {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            return Some(&self.data[y as usize][x as usize]);
        }
        None
    }

    pub fn is_wall(&self, x: f32, y: f32) -> bool {
        let ix = x as i32;
        let iy = y as i32;

        match self.get_cell(ix, iy) {
            Some(Cell::Empty) => false,
            Some(_) => true,
            None => true, // Fuera del mapa es pared
        }
    }
}
