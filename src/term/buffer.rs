use std::fmt::Write as FmtWrite;
use std::io::{self, Write};

use crate::term::layout::Rect;
use crate::term::style::{Color, Modifier, Style};
use crate::term::sys;
use crate::term::text::{char_width, Line, Span};
use crate::term::widgets::{StatefulWidget, Widget};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellSymbol {
    buf: [u8; 4],
    len: u8,
}

impl CellSymbol {
    pub const SPACE: Self = Self {
        buf: [b' ', 0, 0, 0],
        len: 1,
    };

    pub const EMPTY: Self = Self {
        buf: [0; 4],
        len: 0,
    };

    pub fn set_char(&mut self, ch: char) {
        self.buf = [0; 4];
        let encoded = ch.encode_utf8(&mut self.buf);
        self.len = encoded.len() as u8;
    }

    pub fn clear(&mut self) {
        *self = Self::EMPTY;
    }

    pub fn push(&mut self, ch: char) {
        self.set_char(ch);
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.buf[..self.len as usize]).unwrap_or(" ")
    }

    pub fn chars(&self) -> std::str::Chars<'_> {
        self.as_str().chars()
    }
}

impl Default for CellSymbol {
    fn default() -> Self {
        Self::SPACE
    }
}

impl PartialEq<&str> for CellSymbol {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl PartialEq<str> for CellSymbol {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferCell {
    pub symbol: CellSymbol,
    pub fg: Color,
    pub bg: Color,
    pub modifier: Modifier,
    pub skip: bool,
}

impl Default for BufferCell {
    fn default() -> Self {
        Self {
            symbol: CellSymbol::SPACE,
            fg: Color::Reset,
            bg: Color::Reset,
            modifier: Modifier::NONE,
            skip: false,
        }
    }
}

impl BufferCell {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn set_style(&mut self, style: Style) {
        if let Some(fg) = style.fg {
            self.fg = fg;
        }
        if let Some(bg) = style.bg {
            self.bg = bg;
        }
        self.modifier = self.modifier | style.modifier;
    }
}

#[derive(Clone, Debug)]
pub struct Buffer {
    pub area: Rect,
    pub cells: Vec<BufferCell>,
}

impl Buffer {
    pub fn empty(area: Rect) -> Self {
        let len = area.width as usize * area.height as usize;
        Self {
            area,
            cells: vec![BufferCell::default(); len],
        }
    }

    pub fn reset(&mut self) {
        self.cells.fill(BufferCell::default());
    }

    pub fn resize(&mut self, area: Rect) {
        self.area = area;
        let len = area.width as usize * area.height as usize;
        self.cells.clear();
        self.cells.resize(len, BufferCell::default());
    }

    fn index_of(&self, x: u16, y: u16) -> Option<usize> {
        if x < self.area.x || x >= self.area.right() || y < self.area.y || y >= self.area.bottom() {
            return None;
        }
        let lx = (x - self.area.x) as usize;
        let ly = (y - self.area.y) as usize;
        Some(ly * self.area.width as usize + lx)
    }

    pub fn get_mut(&mut self, x: u16, y: u16) -> Option<&mut BufferCell> {
        let idx = self.index_of(x, y)?;
        self.cells.get_mut(idx)
    }

    pub fn set_char(&mut self, x: u16, y: u16, ch: char, style: Style) {
        if let Some(cell) = self.get_mut(x, y) {
            cell.symbol.clear();
            cell.symbol.push(ch);
            cell.skip = false;
            cell.set_style(style);
        }
    }

    pub fn set_stringn(
        &mut self,
        mut x: u16,
        y: u16,
        s: &str,
        max_width: usize,
        style: Style,
    ) -> u16 {
        if y < self.area.y || y >= self.area.bottom() || max_width == 0 {
            return x;
        }
        let mut remaining = max_width;
        for ch in s.chars() {
            let w = char_width(ch);
            if w == 0 {
                continue;
            }
            if w > remaining || x >= self.area.right() {
                break;
            }
            if let Some(cell) = self.get_mut(x, y) {
                cell.symbol.clear();
                cell.symbol.push(ch);
                cell.skip = false;
                cell.set_style(style);
            }
            if w == 2 && x + 1 < self.area.right() {
                if let Some(next_cell) = self.get_mut(x + 1, y) {
                    next_cell.symbol.clear();
                    next_cell.skip = true;
                    next_cell.set_style(style);
                }
            }
            x = x.saturating_add(w as u16);
            remaining -= w;
        }
        x
    }

    pub fn set_span(
        &mut self,
        x: u16,
        y: u16,
        span: &Span<'_>,
        max_width: usize,
        base_style: Style,
    ) -> u16 {
        self.set_stringn(x, y, &span.content, max_width, base_style.patch(span.style))
    }

    pub fn set_line(
        &mut self,
        mut x: u16,
        y: u16,
        line: &Line<'_>,
        max_width: usize,
        base_style: Style,
    ) -> u16 {
        let start_x = x;
        for span in &line.spans {
            let used = (x.saturating_sub(start_x)) as usize;
            if used >= max_width {
                break;
            }
            x = self.set_span(x, y, span, max_width - used, base_style);
        }
        x
    }

    pub fn set_style(&mut self, area: Rect, style: Style) {
        let x0 = area.x.max(self.area.x);
        let y0 = area.y.max(self.area.y);
        let x1 = area.right().min(self.area.right());
        let y1 = area.bottom().min(self.area.bottom());
        for y in y0..y1 {
            for x in x0..x1 {
                if let Some(cell) = self.get_mut(x, y) {
                    cell.set_style(style);
                }
            }
        }
    }

    pub fn clear_area(&mut self, area: Rect) {
        let x0 = area.x.max(self.area.x);
        let y0 = area.y.max(self.area.y);
        let x1 = area.right().min(self.area.right());
        let y1 = area.bottom().min(self.area.bottom());
        for y in y0..y1 {
            for x in x0..x1 {
                if let Some(cell) = self.get_mut(x, y) {
                    cell.reset();
                }
            }
        }
    }
}

pub struct Frame<'a> {
    buffer: &'a mut Buffer,
}

impl<'a> Frame<'a> {
    pub fn size(&self) -> Rect {
        self.buffer.area
    }

    pub fn render_widget<W: Widget>(&mut self, widget: W, area: Rect) {
        widget.render(area, self.buffer);
    }

    pub fn render_stateful_widget<W: StatefulWidget>(
        &mut self,
        widget: W,
        area: Rect,
        state: &mut W::State,
    ) {
        widget.render(area, self.buffer, state);
    }
}

pub struct Terminal<W: Write> {
    writer: W,
    current: Buffer,
    previous: Buffer,
    force_full_redraw: bool,
    no_color: bool,
    out_buf: String,
}

impl<W: Write> Terminal<W> {
    pub fn new(writer: W) -> io::Result<Self> {
        let (w, h) = sys::terminal_size().unwrap_or((80, 24));
        let area = Rect::new(0, 0, w, h);
        Ok(Self {
            writer,
            current: Buffer::empty(area),
            previous: Buffer::empty(area),
            force_full_redraw: true,
            no_color: false,
            out_buf: String::with_capacity(32 * 1024),
        })
    }

    pub fn set_no_color(&mut self, no_color: bool) {
        self.no_color = no_color;
    }

    #[cfg(test)]
    pub fn draw_at<F>(&mut self, area: Rect, render_fn: F) -> io::Result<()>
    where
        F: FnOnce(&mut Frame<'_>),
    {
        self.current.resize(area);
        self.previous.resize(area);
        self.current.reset();
        {
            let mut frame = Frame {
                buffer: &mut self.current,
            };
            render_fn(&mut frame);
        }
        self.out_buf.clear();
        emit_diff_with_color(
            &self.previous,
            &self.current,
            true,
            self.no_color,
            &mut self.out_buf,
        );
        self.writer.write_all(self.out_buf.as_bytes())?;
        self.writer.flush()?;
        std::mem::swap(&mut self.current, &mut self.previous);
        Ok(())
    }

    pub fn draw<F>(&mut self, render_fn: F) -> io::Result<()>
    where
        F: FnOnce(&mut Frame<'_>),
    {
        if let Ok((w, h)) = sys::terminal_size() {
            if w != self.current.area.width || h != self.current.area.height {
                let area = Rect::new(0, 0, w, h);
                self.current.resize(area);
                self.previous.resize(area);
                self.force_full_redraw = true;
            }
        }

        self.current.reset();
        {
            let mut frame = Frame {
                buffer: &mut self.current,
            };
            render_fn(&mut frame);
        }

        self.out_buf.clear();

        self.out_buf.push_str("\x1b[?2026h");
        if self.force_full_redraw {
            self.out_buf.push_str("\x1b[0m");
            if !self.no_color {
                Color::Reset.write_bg_ansi(&mut self.out_buf);
            }
            self.out_buf.push_str("\x1b[2J");
        }
        emit_diff_with_color(
            &self.previous,
            &self.current,
            self.force_full_redraw,
            self.no_color,
            &mut self.out_buf,
        );
        self.out_buf.push_str("\x1b[0m\x1b[?2026l");

        self.writer.write_all(self.out_buf.as_bytes())?;
        self.writer.flush()?;

        std::mem::swap(&mut self.current, &mut self.previous);
        self.force_full_redraw = false;
        Ok(())
    }

    pub fn backend_mut(&mut self) -> &mut W {
        &mut self.writer
    }

    pub fn show_cursor(&mut self) -> io::Result<()> {
        sys::show_cursor(&mut self.writer)
    }
}

#[cfg(test)]
pub fn emit_diff(prev: &Buffer, curr: &Buffer, full: bool, out: &mut String) {
    emit_diff_with_color(prev, curr, full, false, out);
}

pub fn emit_diff_with_color(
    prev: &Buffer,
    curr: &Buffer,
    full: bool,
    no_color: bool,
    out: &mut String,
) {
    let w = curr.area.width as usize;
    let h = curr.area.height as usize;

    let mut last_x: Option<usize> = None;
    let mut last_y: Option<usize> = None;
    let mut cur_fg = Color::Reset;
    let mut cur_bg = Color::Reset;
    let mut cur_mod = Modifier::NONE;
    let mut style_initialized = false;

    for y in 0..h {
        let row_off = y * w;
        for x in 0..w {
            let idx = row_off + x;
            let cell = &curr.cells[idx];
            if cell.skip {
                continue;
            }
            if !full && prev.cells.get(idx) == Some(cell) {
                continue;
            }

            if last_y != Some(y) || last_x != Some(x) {
                let _ = write!(out, "\x1b[{};{}H", y + 1, x + 1);
            }

            if !style_initialized || cell.modifier != cur_mod {
                out.push_str("\x1b[0m");
                if cell.modifier.contains(Modifier::BOLD) {
                    out.push_str("\x1b[1m");
                }
                if cell.modifier.contains(Modifier::REVERSED) {
                    out.push_str("\x1b[7m");
                }
                cur_mod = cell.modifier;
                cur_fg = Color::Reset;
                cur_bg = Color::Reset;
                style_initialized = true;
            }

            if !no_color {
                if cell.fg != cur_fg {
                    cell.fg.write_fg_ansi(out);
                    cur_fg = cell.fg;
                }
                if cell.bg != cur_bg {
                    cell.bg.write_bg_ansi(out);
                    cur_bg = cell.bg;
                }
            }

            out.push_str(cell.symbol.as_str());
            let adv = cell
                .symbol
                .chars()
                .next()
                .map(char_width)
                .unwrap_or(1)
                .max(1);
            last_x = Some(x + adv);
            last_y = Some(y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buffer_diff_emits_only_changed_cells() {
        let area = Rect::new(0, 0, 10, 2);
        let prev = Buffer::empty(area);
        let mut curr = Buffer::empty(area);
        curr.set_stringn(
            2,
            1,
            "HI",
            5,
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        );

        let mut out = String::new();
        emit_diff(&prev, &curr, false, &mut out);
        assert!(out.contains("\x1b[2;3H"));
        assert!(out.contains("\x1b[1m"));
        assert!(out.contains("\x1b[32m"));
        assert!(out.contains("HI"));

        assert_eq!(out.matches("\x1b[").count(), 4);
    }

    #[test]
    fn test_cell_symbol_inline_utf8_and_size() {
        let mut sym = CellSymbol::default();
        assert_eq!(sym, " ");
        sym.set_char('A');
        assert_eq!(sym.as_str(), "A");
        sym.set_char('╭');
        assert_eq!(sym.as_str(), "╭");
        sym.set_char('⣿');
        assert_eq!(sym.as_str(), "⣿");
        sym.set_char('🚀');
        assert_eq!(sym.as_str(), "🚀");
        sym.clear();
        assert_eq!(sym.as_str(), "");
        assert!(std::mem::size_of::<BufferCell>() <= 24);
    }

    #[test]
    fn test_emit_diff_no_color_strips_sgr_colors() {
        let area = Rect::new(0, 0, 10, 2);
        let prev = Buffer::empty(area);
        let mut curr = Buffer::empty(area);
        curr.set_stringn(
            0,
            0,
            "OK",
            4,
            Style::default()
                .fg(Color::Red)
                .bg(Color::Blue)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED),
        );
        let mut out = String::new();
        emit_diff_with_color(&prev, &curr, false, true, &mut out);
        assert!(out.contains("OK"));
        assert!(out.contains("\x1b[1m"));
        assert!(out.contains("\x1b[7m"));
        assert!(!out.contains("\x1b[3"));
        assert!(!out.contains("\x1b[4"));
        assert!(!out.contains("\x1b[9"));
        assert!(!out.contains("\x1b[10"));
    }

    #[test]
    fn test_buffer_wide_and_rtl_char_clipping() {
        let area = Rect::new(0, 0, 6, 2);
        let mut buf = Buffer::empty(area);
        let end_x = buf.set_stringn(0, 0, "A日本", 4, Style::default());
        assert_eq!(end_x, 3);
        assert_eq!(buf.get_mut(0, 0).unwrap().symbol, "A");
        assert_eq!(buf.get_mut(1, 0).unwrap().symbol, "日");
        assert!(buf.get_mut(2, 0).unwrap().skip);
        assert_eq!(buf.get_mut(3, 0).unwrap().symbol, " ");

        let rtl_end = buf.set_stringn(0, 1, "\u{202B}مَرْحَبًا\u{202C}", 6, Style::default());
        assert_eq!(rtl_end, 5);
        assert_eq!(buf.get_mut(0, 1).unwrap().symbol, "م");
        assert_eq!(buf.get_mut(4, 1).unwrap().symbol, "ا");
    }
}
