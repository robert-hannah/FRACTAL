// use ratatui::{
//     layout::{Constraint, Direction, Layout},
//     style::{Color, Style},
//     widgets::{Block, Paragraph, canvas::Canvas},
//     Terminal,
// };
// use std::io;
// use std::time::Instant;
// use crossterm::{
//     event,
//     terminal::enable_raw_mode,
// };

fn main() { 
    println!("Hello, world!");
}

// fn main() {
//     enable_raw_mode().unwrap();
//     let stdout = io::stdout();
//     let backend = ratatui::prelude::CrosstermBackend::new(stdout);
//     let mut terminal = Terminal::new(backend).unwrap();
//     terminal.clear().unwrap();

//     let start = Instant::now();
//     let status_bar_block = Block::default()
//         .title("Status")
//         .borders(ratatui::widgets::Borders::ALL)
//         .style(Style::default().fg(Color::Blue));

//     let mut x = 0;
//     let mut direction = 1;

//     loop {
//         let terminal_size = terminal.size().unwrap();
//         let chunks = Layout::default()
//             .direction(Direction::Vertical)
//             .constraints([Constraint::Length(1), Constraint::Min(0)].as_ref())
//             .split(terminal_size);

//         let status_area = chunks[0];
//         let main_area = chunks[1];

//         let status_text = Paragraph::new(format!("Time elapsed: {} seconds", start.elapsed().as_secs()))
//             .style(Style::default().fg(Color::White).bg(Color::Black));

//         let main_content = Canvas::default().paint(|ctx| {
//             // let canvas_height = ctx.size().height as i32;
//             ctx.draw(&ratatui::widgets::canvas::Rectangle {
//                 x: 0.0,
//                 y: 0.0,
//                 width: 4.0,
//                 color: Color::Yellow,
//                 height: 100.0,
//             });
//         });

//         let paragraph_text = format!("Rectangle position: x = {}", x);
//         let paragraph = Paragraph::new(paragraph_text)
//             .style(Style::default().fg(Color::Green));

//         let main_chunks = Layout::default()
//             .direction(Direction::Vertical)
//             .constraints([Constraint::Percentage(50), Constraint::Percentage(50)].as_ref())
//             .split(main_area);

//         let canvas_area = main_chunks[0];
//         let paragraph_area = main_chunks[1];

//         terminal.draw(|f| {
//             f.render_widget(status_bar_block.clone(), status_area);
//             let inner_status_area = status_bar_block.inner(status_area);
//             f.render_widget(status_text, inner_status_area);
//             f.render_widget(main_content, canvas_area);
//             f.render_widget(paragraph, paragraph_area);
//         }).unwrap();

//         x += direction;
//         if x >= main_area.width as i32 - 5 {
//             direction = -1;
//         } else if x <= 0 {
//             direction = 1;
//         }

//         if let Ok(event) = event::poll(std::time::Duration::from_millis(100)) {
//             if let event::Event::Key(key) = event::read().unwrap() {
//                 if key.code == event::KeyCode::Char('q') {
//                     break;
//                 }
//             }
//         }
//     }

//     // terminal.restore().unwrap();
// }