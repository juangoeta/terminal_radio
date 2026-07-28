pub const GENRES: [&str; 5] = ["Jazz", "Rock", "Classical", "Ambient", "Lo-fi"];

pub struct App {
    pub selected: usize,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            selected: 0,
            should_quit: false,
        }
    }

    pub fn select_next(&mut self) {
        self.selected = (self.selected + 1) % GENRES.len();
    }

    pub fn select_previous(&mut self) {
        self.selected = (self.selected + GENRES.len() - 1) % GENRES.len();
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }
}
