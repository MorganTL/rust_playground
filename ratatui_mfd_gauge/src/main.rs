use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    symbols::Marker,
    text::{Line, Text},
    widgets::{Block, Paragraph},
};
use std::time::Duration;
mod circular_gauge;
use circular_gauge::CircularGauge;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new().run(terminal);
    ratatui::restore();
    result
}

#[derive(Debug, Default)]
pub enum Scene {
    #[default]
    Gauge,
    Exit,
}

#[derive(Debug, Default)]
pub struct App {
    scene: Scene,
    angle: f64,
}

const START_DEGREE: f64 = -50.0;
const STOP_DEGREE: f64 = 180.0;

impl App {
    pub fn new() -> Self {
        Self {
            scene: Scene::default(),
            angle: 0.0,
        }
    }

    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while !matches!(self.scene, Scene::Exit) {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_crossterm_events()?;
        }
        Ok(())
    }

    fn render(&mut self, frame: &mut Frame) {
        let label = format!("angle {:.3}", self.angle);
        let vert = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(20),
            Constraint::Fill(1),
        ]);
        let [_, main_area, _] = vert.areas(frame.area());
        let horiz = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(40),
            Constraint::Fill(1),
        ]);
        let [_, gauge_area, _] = horiz.areas(main_area);

        let gauge = CircularGauge::default()
            .ratio(self.angle)
            .filled(false)
            .start_mark(false)
            .start_angle_deg(START_DEGREE)
            .stop_angle_deg(STOP_DEGREE)
            .stop_mark(false)
            .marker(Marker::Braille)
            .block(Block::bordered().title(label));
        frame.render_widget(gauge, gauge_area);

        let text = Text::from(vec![
            Line::from("press `q` to exit, `w` or `s` to move needle").left_aligned(),
        ])
        .centered();
        frame.render_widget(Paragraph::new(text).block(Block::bordered()), frame.area());
    }

    fn handle_crossterm_events(&mut self) -> color_eyre::Result<()> {
        if event::poll(Duration::from_millis(100))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => self.on_key_event(key),
                Event::Mouse(_) => {}
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    fn on_key_event(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.exit(),
            KeyCode::Char('w') => self.angle = (self.angle + 0.01).min(STOP_DEGREE / 360.0),
            KeyCode::Char('s') => self.angle = (self.angle - 0.01).max(START_DEGREE / 360.0),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.scene = Scene::Exit
    }
}
