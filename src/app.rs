pub const GENRES: [&str; 5] = ["Jazz", "Rock", "Classical", "Ambient", "Lo-fi"];

const STATION_SUFFIXES: [&str; 4] = ["FM", "Radio", "Live", "Classics"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Genres,
    Stations,
}

pub struct App {
    pub screen: Screen,
    pub selected_genre: usize,
    pub selected_station: usize,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Genres,
            selected_genre: 0,
            selected_station: 0,
            should_quit: false,
        }
    }

    pub fn select_next(&mut self) {
        match self.screen {
            Screen::Genres => {
                self.selected_genre = (self.selected_genre + 1) % GENRES.len();
            }
            Screen::Stations => {
                self.selected_station = (self.selected_station + 1) % STATION_SUFFIXES.len();
            }
        }
    }

    pub fn select_previous(&mut self) {
        match self.screen {
            Screen::Genres => {
                self.selected_genre = (self.selected_genre + GENRES.len() - 1) % GENRES.len();
            }
            Screen::Stations => {
                self.selected_station =
                    (self.selected_station + STATION_SUFFIXES.len() - 1) % STATION_SUFFIXES.len();
            }
        }
    }

    /// Enter drills into the highlighted genre's stations; it is a no-op
    /// once already on the Stations screen (playback isn't implemented yet).
    pub fn enter(&mut self) {
        if let Screen::Genres = self.screen {
            self.screen = Screen::Stations;
            self.selected_station = 0;
        }
    }

    /// Esc backs out one level, or quits if already at the top screen.
    pub fn back(&mut self) {
        match self.screen {
            Screen::Genres => self.quit(),
            Screen::Stations => self.screen = Screen::Genres,
        }
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn current_genre(&self) -> &'static str {
        GENRES[self.selected_genre]
    }

    pub fn current_stations(&self) -> Vec<String> {
        STATION_SUFFIXES
            .iter()
            .map(|suffix| format!("{} {suffix}", self.current_genre()))
            .collect()
    }
}
