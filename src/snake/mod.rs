use std::{array::from_mut, fs::canonicalize, io};

use color_eyre::eyre::Ok;
use crossterm::{event::{self, Event, KeyCode, KeyEvent, KeyEventKind}, style::Color};
use ratatui::{
    DefaultTerminal, Frame, buffer::Buffer, layout::Rect, style::{Color as OtherColor, Stylize}, symbols::border, text::{Line, Text}, widgets::{Block, Paragraph, Widget, canvas::{self, Canvas, Context}}
};
use ratatui::layout::{Constraint, Layout};

use crate::App;




pub struct SnakeDrawer {
    x_size: usize,
    y_size: usize
}

impl SnakeDrawer {
    pub fn new() -> Self {
        Self {
            x_size: 100,
            y_size: 100
        }
    }
    pub fn draw_food_snake(&self, game: &App, size: [u16;2], ctx: &mut Context ) {
        
        match game.food {
            Some(food) => {ctx.draw(&canvas::Rectangle{x:food[0] as f64,y:food[1] as f64,width:1.0,height:2.0   , color: OtherColor::Red})},
            _ => {}
        }    
        
        game.snake.iter().for_each(|point| {
                let x_ = point[0] as f64;//* (size[0] as f64 /self.x_size as f64);
                let y_ = point[1] as f64;// * (size[1] as f64 / self.y_size as f64);
                ctx.draw(&canvas::Circle{x:x_,y:y_,radius: 0.5, color: OtherColor::Black });
        });
    }
}