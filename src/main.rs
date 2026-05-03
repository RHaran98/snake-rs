use std::{hash::RandomState, io};

use color_eyre::eyre::Ok;
use crossterm::{event::{self, Event, KeyCode, KeyEvent, KeyEventKind}, style::Color};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Stylize,Color as OtherColor},
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget, canvas, canvas::Canvas},
    DefaultTerminal, Frame,
};
use ratatui::layout::{Constraint, Layout};

mod snake;
use snake::SnakeDrawer;
use rand::{Rng, RngExt};
use std::time::Duration;

#[derive(Debug)]
pub struct App {
    counter: u8,
    snake: Vec<[i32;2]>,
    food: Option<[i32;2]>,
    exit: bool,
    direction: [Option<bool>;2],
}
impl App {

    pub fn spawn_food_location() -> [i32;2] {
        let mut rng = rand::rng();

        [rng.random_range(1..99), rng.random_range(1..99)]
    }
    pub fn default() -> Self {
        let food = Self::spawn_food_location();
        Self {
            counter: 0,
            snake: vec![[50,50], [50,51]],
            exit: false,
            food: Some(food),
            direction: [Some(true),None]
        }
    }
fn run(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
    let tick = Duration::from_millis(150);
    while !self.exit {
        terminal.draw(|frame| self.draw(frame))?;
        if event::poll(tick)? {
            self.handle_events()?;       // calls read(), known to be ready
        } else {
            self.move_snake(self.direction);   // timeout fired → tick
        }
    }
    Ok(())
}
    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> color_eyre::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_event_key(key_event)
            },
            _ => {self.move_snake(self.direction)}
        };
        Ok(())
    }

    fn handle_event_key(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Up => {self.move_snake([None, Some(true)])}
            KeyCode::Down => {self.move_snake([None, Some(false)])},
            KeyCode::Right => self.move_snake([Some(true), None]),
            KeyCode::Left => self.move_snake([Some(false), None]),
            _ => {}
        };
    }

    fn exit(&mut self ) {
        self.exit = true;
    }

    fn move_snake(&mut self, delta: [Option<bool>;2]) {
        let head: Option<&[i32; 2]> = self.snake.last().clone();
        match head {
            Some(head) => {
                let new_pos = [
                        head[0] + delta[0].map_or(0, |b| b as i32 * 2 - 1),
                        head[1] +  delta[1].map_or(0, |b| b as i32 * 2 - 1)
                    ];
                if new_pos[0] > 100 || new_pos[0] < 0 || new_pos[1] > 100 || new_pos[1] < 0 || self.snake.contains(&new_pos) {
                    return;
                }
                self.direction = delta;
                self.snake.push(new_pos);

                if let Some(food) = self.food {
                    // Manhattan, try euclid later
                    let diff = (new_pos[0] - food[0]).abs() + (new_pos[1] - food[1]).abs();
                    
                    // Tolerate some diff - Snake has eaten food
                    if diff.abs() < 2 {
                        self.food = Some(Self::spawn_food_location());
                        
                    }

                    else {
                        self.snake.remove(0);
                    }    
                }

                else {
                    self.snake.remove(0);
                }
            },
            _ => {self.snake.push([50,50])}
        }
    }
}
impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer ) {
        let title = Line::from(format!("Points {}",self.snake.len()).bold());
        let head = self.snake.last().cloned().unwrap_or_default();
        let instruction = Line::from(
            vec![
                "Decrement ".into(),
                format!("X coord: {} ",head[0]).into(),
                format!("Y coord: {}",head[1]).into(),
                "<Left>".blue().bold(),
                "Increment ".into(),
                "<Right>".red().bold(),
                " Quit".into(),
                "<Q> ".blue().bold()
                
                ]);
                
        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instruction.centered())
            .border_set(border::THICK);

        let inner = block.inner(area);
        block.render(area, buf);
        let [top, bottom] = Layout::vertical([Constraint::Length(1), Constraint::Min(50)]).areas(inner);
            
        let snake_drawer = SnakeDrawer::new();
        let drawable_area = bottom.as_size();

        let canvas = Canvas::default().block(Block::bordered().title("Ola"))
        .x_bounds([0., 100.0])
        .y_bounds([00.0,100.0])
        .paint(|ctx| {
            snake_drawer.draw_food_snake(self, [drawable_area.width, drawable_area.height], ctx);
            // ctx.draw(&canvas::Line {x1:0.0, x2: 180.0, y1: 0.0, y2: 100.0, color: OtherColor::Cyan});
        }).render(bottom,buf);
        

        // let counter_text = Text::from(vec![Line::from(vec![
        //     "Value ".into(),
        //     self.counter.to_string().yellow()
        //     ])]);

        // Paragraph::new(counter_text)
        // .centered()
        // .render(area, buf);

    }
}


fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    // ratatui::run(app)?;
    let _ = ratatui::run(|terminal| App::default().run(terminal));
    Ok(())
}



#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Style;

    #[test]
    fn render() {
        let app = App::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 50, 4));

        app.render(buf.area, &mut buf);

        let mut expected = Buffer::with_lines(vec![
            "┏━━━━━━━━━━━━━ Counter App Tutorial ━━━━━━━━━━━━━┓",
            "┃                    Value: 0                    ┃",
            "┃                                                ┃",
            "┗━ Decrement <Left> Increment <Right> Quit <Q> ━━┛",
        ]);
        let title_style = Style::new().bold();
        let counter_style = Style::new().yellow();
        let key_style = Style::new().blue().bold();
        expected.set_style(Rect::new(14, 0, 22, 1), title_style);
        expected.set_style(Rect::new(28, 1, 1, 1), counter_style);
        expected.set_style(Rect::new(13, 3, 6, 1), key_style);
        expected.set_style(Rect::new(30, 3, 7, 1), key_style);
        expected.set_style(Rect::new(43, 3, 4, 1), key_style);

        assert_eq!(buf, expected);
    }
}