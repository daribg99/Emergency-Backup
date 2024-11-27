// Enum representing different states of the tracker
#[derive(Debug)]
pub enum Status {
    InsidePreviousArea,
    InsideCurrentArea,
    InsideNextArea,
    RectangleShapeCompleted,
    DashShapeCompleted,
    OutsideBoundaries,
}

// Coordinates structure
#[derive(Copy, Clone, Debug)]
pub struct Coordinate {
    pub x: i32,
    pub y: i32,
}

// Area area structure
#[derive(Copy, Clone, Debug)]
pub struct Area {
    pub top_left: Coordinate,
    pub bottom_right: Coordinate,
}

impl Area {
    // Creates a new Area from two points
    pub fn new(start: Coordinate, end: Coordinate) -> Self {
        Area { top_left: start, bottom_right: end }
    }

    // Checks if a point is inside the rectangle
    pub fn contains(&self, point: &Coordinate) -> bool {
        point.x >= self.top_left.x && point.x <= self.bottom_right.x &&
        point.y >= self.top_left.y && point.y <= self.bottom_right.y
    }
}

// Tracker for tracking mouse movement and paths
pub struct Tracker {
    shape: u8,
    screen_width: i32,
    screen_height: i32,
    path: Vec<Area>,
    position: usize,
}

impl Tracker {
    // Creates a new Tracker
    pub fn new(width: i32, height: i32) -> Self {
        Tracker {
            shape: 0,
            screen_width: width,
            screen_height: height,
            path: generate_path(width, height, 0),
            position: 0,
        }
    }

    // Updates the tracker based on mouse position
    pub fn update(&mut self, point: Coordinate) -> Status {
        let current_area = &self.path[self.position];

        if current_area.contains(&point) {
            Status::InsideCurrentArea
        } else if self.position > 0 && self.path[self.position - 1].contains(&point) {
            Status::InsidePreviousArea
        } else if self.position + 1 < self.path.len() && self.path[self.position + 1].contains(&point) {
            self.position += 1;
            if self.position != self.path.len() - 1 {
                Status::InsideNextArea
            } else {
                self.handle_shape_completion()
            }
        } else {
            Status::OutsideBoundaries
        }
    }

    // Handles completion of shapes and switches modes
    fn handle_shape_completion(&mut self) -> Status {
        if self.shape == 0 {
            self.shape = 1;
            self.position = 0;
            self.path = generate_path(self.screen_width, self.screen_height, 1);
            Status::RectangleShapeCompleted
        } else {
            self.shape = 0;
            self.position = 0;
            self.path = generate_path(self.screen_width, self.screen_height, 0);
            Status::DashShapeCompleted
        }
    }
}

// General function to generate paths
fn generate_path(w: i32, h: i32, shape: u8) -> Vec<Area> {
    let mut path: Vec<Area> = Vec::<Area>::new();

    let min_cells = 8;
    let size = (i32::min(h, w) + min_cells - 1) / min_cells;
    let limit = size * 2 / 3;

    if shape == 0 {
        // Generates a Area path

        // Oxy in top left corner
        // vertical, left line
        let mut i = 0;
        while i < h {
            if h < i + size || h - (i + size) < limit {
                path.push(Area {
                    top_left: Coordinate { x: -100, y: i },
                    bottom_right: Coordinate { x: size-1, y: h + 100 },
                });
                i = h;
            } else {
                path.push(Area {
                    top_left: Coordinate { x: -100, y: i },
                    bottom_right: Coordinate {
                        x: size-1,
                        y: i32::min(h + 100, i + size - 1),
                    },
                });
                i += size;
            }
        }

        // horizontal, bottom line
        i = size;
        while i < w {
            if w < i + size || w - (i + size) < limit {
                path.push(Area {
                    top_left: Coordinate { x: i, y: h - size },
                    bottom_right: Coordinate { x: w + 100, y: h + 100 },
                });
                i = w;
            } else {
                path.push(Area {
                    top_left: Coordinate { x: i, y: h - size },
                    bottom_right: Coordinate {
                        x: i32::min(w + 100, i + size - 1),
                        y: h + 100,
                    },
                });
                i += size;
            }
        }

        // vertical, right line
        let mut i = h - size - 1;
        while i > 0 {
            if i < size || i - size < limit {
                path.push(Area {
                    top_left: Coordinate { x: w - size, y: -100 },
                    bottom_right: Coordinate { x: w + 100, y: i },
                });
                i = 0;
            } else {
                path.push(Area {
                    top_left: Coordinate {
                        x: w - size,
                        y: if i >= size - 1 { i - size + 1 } else { -100 },
                    },
                    bottom_right: Coordinate { x: w + 100, y: i },
                });
                i -= size;
            }
        }

        // horizontal, top line
        i = w - size - 1;
        while i > 0 {
            if i < size || i - size < limit {
                path.push(Area {
                    top_left: Coordinate { x: -100, y: -100 },
                    bottom_right: Coordinate { x: i, y: size - 1 },
                });
                i = 0;
            } else {
                path.push(Area {
                    top_left: Coordinate {
                        x: if i >= size - 1 { i - size + 1 } else { -100 },
                        y: -100,
                    },
                    bottom_right: Coordinate { x: i, y: size - 1 },
                });
                i -= size;
            }
        }

    } else {
        // Generates a dash shape path

        // first rect
        path.push(Area {
            top_left: Coordinate { x: -100, y: -100 },
            bottom_right: Coordinate { x: size - 1, y: h + 100 },
        });

        // horizontal, bottom line
        let mut i = size;
        while i < w {
            if w < i + size || w - (i + size) < limit {
                path.push(Area {
                    top_left: Coordinate { x: i, y: -100 },
                    bottom_right: Coordinate { x: w + 100, y: h + 100 },
                });
                i = w;
            } else {
                path.push(Area {
                    top_left: Coordinate { x: i, y: -100 },
                    bottom_right: Coordinate {
                        x: i32::min(w + 100, i + size - 1),
                        y: h + 100,
                    },
                });
                i += size;
            }
        }
    }

    path
}

