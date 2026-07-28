use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, List, ListItem, ListState, Paragraph},
    Frame,
};

use crate::app::{App, Screen, GENRES};

pub fn draw(frame: &mut Frame, app: &App) {
    let [title_area, body_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(frame.area());

    match app.screen {
        Screen::Genres => draw_genres(frame, app, title_area, body_area),
        Screen::Stations => draw_stations(frame, app, title_area, body_area),
        Screen::NowPlaying => draw_now_playing(frame, app, title_area, body_area),
    }
}

fn draw_genres(frame: &mut Frame, app: &App, title_area: Rect, body_area: Rect) {
    frame.render_widget(Line::from("RadioTUI").centered(), title_area);

    let items: Vec<ListItem> = GENRES.iter().map(|genre| ListItem::new(*genre)).collect();
    let list = List::new(items)
        .block(Block::bordered().title("Genres"))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED).fg(Color::Yellow))
        .highlight_symbol("> ");

    let mut state = ListState::default().with_selected(Some(app.selected_genre));
    frame.render_stateful_widget(list, body_area, &mut state);
}

fn draw_stations(frame: &mut Frame, app: &App, title_area: Rect, body_area: Rect) {
    let title = format!("{} Stations", app.current_genre());
    frame.render_widget(Line::from(title).centered(), title_area);

    let stations = app.current_stations();
    let items: Vec<ListItem> = stations.into_iter().map(ListItem::new).collect();
    let list = List::new(items)
        .block(Block::bordered().title("Stations"))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED).fg(Color::Yellow))
        .highlight_symbol("> ");

    let mut state = ListState::default().with_selected(Some(app.selected_station));
    frame.render_stateful_widget(list, body_area, &mut state);
}

fn draw_now_playing(frame: &mut Frame, app: &App, title_area: Rect, body_area: Rect) {
    frame.render_widget(Line::from("RadioTUI").centered(), title_area);

    let lines = vec![
        Line::from(format!("Station: {}", app.current_station_name())),
        Line::from(format!("Artist: {}", app.current_artist())),
        Line::from(format!("Song: {}", app.current_song())),
        Line::from(""),
        Line::from("Esc <- back"),
    ];
    let paragraph = Paragraph::new(lines).block(Block::bordered().title("Now Playing"));
    frame.render_widget(paragraph, body_area);
}
