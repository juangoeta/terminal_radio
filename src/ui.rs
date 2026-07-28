use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, List, ListItem, ListState},
    Frame,
};

use crate::app::{App, GENRES};

pub fn draw(frame: &mut Frame, app: &App) {
    let [title_area, body_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(frame.area());

    frame.render_widget(Line::from("RadioTUI").centered(), title_area);

    let items: Vec<ListItem> = GENRES.iter().map(|genre| ListItem::new(*genre)).collect();
    let list = List::new(items)
        .block(Block::bordered().title("Genres"))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED).fg(Color::Yellow))
        .highlight_symbol("> ");

    let mut state = ListState::default().with_selected(Some(app.selected));
    frame.render_stateful_widget(list, body_area, &mut state);
}
