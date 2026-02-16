use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use hex::encode;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    prelude::{Buffer, Rect},
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
    DefaultTerminal, Frame,
};
use ring::digest;

#[derive(Debug, Default)]
enum Mode {
    #[default]
    Normal,
    Insert,
}

#[derive(Debug, Default)]
struct App {
    input: String,
    input_buf: String,
    hash: String,
    mode: Mode,
    exit: bool,
}

fn main() -> io::Result<()> {
    ratatui::run(|terminal| App::default().run(terminal))
}
impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn calc_sha256(&mut self) {
        let digest = digest::digest(&digest::SHA256, self.input.as_bytes());
        self.hash = encode(digest.as_ref());
    }

    fn enter_insert(&mut self) {
        self.mode = Mode::Insert;
        self.input_buf.clear();
        self.hash.clear();
    }

    fn enter_normal(&mut self) {
        self.mode = Mode::Normal;
    }

    fn handle_normal(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Char('i') => self.enter_insert(),
            _ => {}
        }
    }
    fn handle_insert(&mut self, key: KeyEvent) {
        self.mode = Mode::Insert;
        match key.code {
            KeyCode::Esc => self.enter_normal(),
            KeyCode::Enter => {
                self.input = std::mem::take(&mut self.input_buf);
                self.enter_normal();
                self.calc_sha256();
            }
            KeyCode::Backspace => {
                self.input_buf.pop();
            }
            KeyCode::Char(ch) => {
                self.input_buf.push(ch);
            }
            _ => {}
        }
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match self.mode {
            Mode::Normal => self.handle_normal(key_event),
            Mode::Insert => self.handle_insert(key_event),
        }
    }
}
impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        let title = Line::from("SHA256 Calculator".bold());
        let instructions = match self.mode {
            Mode::Normal => Line::from(vec![
                "[Insert text]".into(),
                "<i>".green().bold(),
                "[quit]".into(),
                "<q>".green().bold(),
            ]),
            Mode::Insert => Line::from(vec![
                "[Calculate]".into(),
                "<Enter>".green().bold(),
                "[Cancel]".into(),
                "<Esc>".green().bold(),
            ]),
        };

        let outer = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK);

        let inner = outer.inner(area);
        outer.render(area, buf);

        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Length(3)])
            .split(inner);

        let hash_result_text = Text::from(vec![Line::from(vec![self.hash.clone().yellow()])]);

        let displayed_text = match self.mode {
            Mode::Normal => self.input.as_str(),
            Mode::Insert => self.input_buf.as_str(),
        };
        let input_text = Text::from(vec![Line::from(vec![displayed_text.yellow()])]);
        Paragraph::new(input_text)
            .centered()
            .block(Block::bordered().title("Input"))
            .render(rows[0], buf);
        Paragraph::new(hash_result_text)
            .centered()
            .block(Block::bordered().title("SHA-256"))
            .render(rows[1], buf);
    }
}
