use crate::app::{self, App};
use crate::scan::human_size;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect as LRect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Widget};
use ratatui::Frame;

const PALETTE: [Color; 6] = [
    Color::Rgb(90, 130, 200),
    Color::Rgb(90, 170, 120),
    Color::Rgb(200, 160, 70),
    Color::Rgb(190, 90, 90),
    Color::Rgb(150, 100, 190),
    Color::Rgb(80, 170, 180),
];

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let header_h = 1;
    let footer_h = 3;
    let body_h = area.height.saturating_sub(header_h + footer_h);

    let header_area = LRect {
        x: area.x,
        y: area.y,
        width: area.width,
        height: header_h,
    };
    let body_area = LRect {
        x: area.x,
        y: area.y + header_h,
        width: area.width,
        height: body_h,
    };
    let footer_area = LRect {
        x: area.x,
        y: area.y + header_h + body_h,
        width: area.width,
        height: footer_h,
    };

    frame.render_widget(
        Paragraph::new(app::breadcrumb(app)).style(Style::default().fg(Color::White)),
        header_area,
    );

    frame.render_widget(TreemapWidget { app }, body_area);

    frame.render_widget(footer(app), footer_area);
}

struct TreemapWidget<'a> {
    app: &'a App,
}

impl<'a> Widget for TreemapWidget<'a> {
    fn render(self, area: LRect, buf: &mut Buffer) {
        for (i, r) in self.app.rects.iter().enumerate() {
            let entry = &self.app.current().children[r.index];
            let color = PALETTE[self.app.path.len() % PALETTE.len()];
            let selected = i == self.app.cursor;

            let x0 = area.x + r.x as u16;
            let y0 = area.y + r.y as u16;
            let x1 = area.x + ((r.x + r.w) as u16).min(area.width);
            let y1 = area.y + ((r.y + r.h) as u16).min(area.height);
            if x1 <= x0 || y1 <= y0 {
                continue;
            }

            let style = if selected {
                Style::default().bg(color).fg(Color::White)
            } else {
                Style::default().bg(color).fg(Color::Black)
            };

            for y in y0..y1 {
                for x in x0..x1 {
                    if let Some(cell) = buf.cell_mut((x, y)) {
                        let border = x == x0 || x == x1 - 1 || y == y0 || y == y1 - 1;
                        if border && x1 - x0 > 1 && y1 - y0 > 1 {
                            cell.set_char(border_char(x, y, x0, y0, x1 - 1, y1 - 1));
                        } else {
                            cell.set_char(' ');
                        }
                        cell.set_style(style);
                    }
                }
            }

            if x1 - x0 >= 4 && y1 - y0 >= 2 {
                let label = format!(" {} ", entry.name);
                for (i, ch) in label.chars().enumerate() {
                    let cx = x0 + 1 + i as u16;
                    if cx >= x1 - 1 {
                        break;
                    }
                    if let Some(cell) = buf.cell_mut((cx, y0 + 1)) {
                        cell.set_char(ch);
                        cell.set_style(style);
                    }
                }
            }
        }
    }
}

fn border_char(x: u16, y: u16, x0: u16, y0: u16, x1: u16, y1: u16) -> char {
    match (x == x0, x == x1, y == y0, y == y1) {
        (true, _, true, _) => '┌',
        (_, true, true, _) => '┐',
        (true, _, _, true) => '└',
        (_, true, _, true) => '┘',
        (_, _, true, _) | (_, _, _, true) => '─',
        _ => '│',
    }
}

fn footer(app: &App) -> Paragraph<'static> {
    let mut lines = Vec::new();

    if app.confirm_delete {
        let name = app.selected().map(|e| e.name.clone()).unwrap_or_default();
        lines.push(Line::from(Span::styled(
            format!("delete '{}'? y/n", name),
            Style::default().fg(Color::Red),
        )));
    } else if let Some(sel) = app.selected() {
        lines.push(Line::from(format!(
            "{}  {}  {}",
            sel.name,
            if sel.is_dir { "dir" } else { "file" },
            human_size(sel.size)
        )));
    } else {
        lines.push(Line::from("empty directory"));
    }

    if let Some(msg) = &app.message {
        lines.push(Line::from(Span::styled(
            msg.clone(),
            Style::default().fg(Color::Yellow),
        )));
    } else {
        lines.push(Line::from(""));
    }

    lines.push(Line::from(
        "tab/shift+tab: select  enter: drill in  backspace: up  d: delete  q: quit",
    ));

    Paragraph::new(lines).block(Block::default())
}
