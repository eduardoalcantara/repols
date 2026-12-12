//! Menus do scan. A ação anda na horizontal. A lista de repositórios, na vertical.

use std::io::{self, IsTerminal, Write};
use std::path::Path;

use crossterm::cursor::{Hide, MoveToColumn, MoveToPreviousLine, Show};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor};
use crossterm::terminal::{self, disable_raw_mode, enable_raw_mode, Clear, ClearType};
use crossterm::QueueableCommand;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::render;

const ACTIONS: [&str; 3] = ["Exit", "Manage all", "Select"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKey {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickKey {
    Up,
    Down,
    Space,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picks {
    cursor: usize,
    marked: Vec<bool>,
}

impl Picks {
    pub fn new(len: usize) -> Self {
        Self { cursor: 0, marked: vec![false; len] }
    }

    pub fn apply(&mut self, key: PickKey) {
        let len = self.marked.len();
        match key {
            PickKey::Up => self.cursor = self.cursor.saturating_sub(1),
            PickKey::Down => {
                if len > 0 && self.cursor + 1 < len {
                    self.cursor += 1;
                }
            }
            PickKey::Space => {
                if len > 0 {
                    self.marked[self.cursor] = !self.marked[self.cursor];
                }
            }
        }
    }

    pub fn confirmed(&self) -> Vec<usize> {
        self.marked
            .iter()
            .enumerate()
            .filter(|(_, on)| **on)
            .map(|(index, _)| index)
            .collect()
    }
}

pub fn step_action(current: usize, key: ActionKey) -> usize {
    match key {
        ActionKey::Left => current.saturating_sub(1),
        ActionKey::Right => (current + 1).min(ACTIONS.len() - 1),
    }
}

pub fn scroll_window(cursor: usize, scroll: usize, view: usize) -> usize {
    if view == 0 {
        return 0;
    }
    if cursor < scroll {
        cursor
    } else if cursor >= scroll + view {
        cursor + 1 - view
    } else {
        scroll
    }
}

const SELECT_HINT: &str = "Select repos you want to manage with SPACE, then press ENTER to confirm or ESC to exit.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuChoice {
    Exit,
    ManageAll,
    Picks(Vec<usize>),
}

pub fn action_text(label: &str, selected: bool) -> String {
    if selected {
        format!(" > {label} ")
    } else {
        format!("   {label} ")
    }
}

pub fn row_text(path: &str, marked: bool, cursor: bool, selecting: bool) -> String {
    if !selecting {
        return format!("  {path}");
    }
    let mark = if marked { "[x]" } else { "[ ]" };
    if cursor {
        format!(" > {mark} {path} ")
    } else {
        format!("   {mark} {path} ")
    }
}

pub fn ask_outside(paths: &[impl AsRef<Path>]) -> Result<MenuChoice, String> {
    let mut ui = Ui::enter()?;
    let mut action = 0usize;
    let mut picks = Picks::new(paths.len());
    let mut scroll = 0usize;
    let mut selecting = false;
    let view = ui.list_view(paths.len());
    ui.paint_rows(paths, &picks, scroll, view, false, false)?;
    ui.paint_actions(action)?;
    loop {
        match ui.read_key()? {
            Key::Left if !selecting => {
                action = step_action(action, ActionKey::Left);
                ui.paint_actions(action)?;
            }
            Key::Right if !selecting => {
                action = step_action(action, ActionKey::Right);
                ui.paint_actions(action)?;
            }
            Key::Enter if !selecting => match action {
                0 => {
                    ui.end_line()?;
                    return Ok(MenuChoice::Exit);
                }
                1 => {
                    ui.end_line()?;
                    return Ok(MenuChoice::ManageAll);
                }
                _ => {
                    selecting = true;
                    scroll = scroll_window(picks.cursor, scroll, view);
                    ui.paint_rows(paths, &picks, scroll, view, true, true)?;
                    ui.paint_hint()?;
                }
            },
            Key::Esc if !selecting => {
                ui.end_line()?;
                return Ok(MenuChoice::Exit);
            }
            Key::Up if selecting => {
                picks.apply(PickKey::Up);
                scroll = scroll_window(picks.cursor, scroll, view);
                ui.paint_rows(paths, &picks, scroll, view, true, true)?;
                ui.paint_hint()?;
            }
            Key::Down if selecting => {
                picks.apply(PickKey::Down);
                scroll = scroll_window(picks.cursor, scroll, view);
                ui.paint_rows(paths, &picks, scroll, view, true, true)?;
                ui.paint_hint()?;
            }
            Key::Space if selecting => {
                picks.apply(PickKey::Space);
                ui.paint_rows(paths, &picks, scroll, view, true, true)?;
                ui.paint_hint()?;
            }
            Key::Enter if selecting => {
                ui.end_line()?;
                return Ok(MenuChoice::Picks(picks.confirmed()));
            }
            Key::Esc if selecting => {
                ui.end_line()?;
                return Ok(MenuChoice::Exit);
            }
            Key::Cancel => return Err("interrupted".to_string()),
            _ => {}
        }
    }
}

struct Ui {
    color: bool,
    width: usize,
    rows: usize,
}

impl Ui {
    fn enter() -> Result<Self, String> {
        if !io::stdout().is_terminal() {
            return Err("the menu needs a terminal".to_string());
        }
        enable_raw_mode().map_err(term)?;
        let mut stdout = io::stdout();
        if let Err(error) = stdout.queue(Hide).and_then(|out| out.flush()) {
            let _ = disable_raw_mode();
            return Err(term(error));
        }
        let (columns, rows) = terminal::size().unwrap_or((80, 24));
        Ok(Self {
            color: render::color_enabled(std::env::var_os("NO_COLOR").is_some(), true),
            width: columns as usize,
            rows: rows as usize,
        })
    }

    fn list_view(&self, len: usize) -> usize {
        self.rows.saturating_sub(1).min(len)
    }

    fn paint_actions(&mut self, current: usize) -> Result<(), String> {
        let mut stdout = io::stdout();
        stdout.queue(MoveToColumn(0)).map_err(term)?;
        stdout.queue(Clear(ClearType::CurrentLine)).map_err(term)?;
        for (index, label) in ACTIONS.iter().enumerate() {
            if index > 0 {
                stdout.queue(Print("  ")).map_err(term)?;
            }
            self.paint(&mut stdout, &action_text(label, index == current), index == current)?;
        }
        stdout.flush().map_err(term)?;
        Ok(())
    }

    fn paint_hint(&mut self) -> Result<(), String> {
        let mut stdout = io::stdout();
        stdout.queue(MoveToColumn(0)).map_err(term)?;
        stdout.queue(Clear(ClearType::CurrentLine)).map_err(term)?;
        stdout.queue(Print(fit(SELECT_HINT, self.width))).map_err(term)?;
        stdout.flush().map_err(term)?;
        Ok(())
    }

    fn paint_rows(
        &mut self,
        paths: &[impl AsRef<Path>],
        picks: &Picks,
        scroll: usize,
        view: usize,
        selecting: bool,
        rewind: bool,
    ) -> Result<(), String> {
        let mut stdout = io::stdout();
        if rewind && view > 0 {
            stdout.queue(MoveToPreviousLine(view as u16)).map_err(term)?;
        }
        for row in 0..view {
            let index = scroll + row;
            let shown = crate::config::plain_path(paths[index].as_ref().to_path_buf());
            let text = row_text(
                &shown.display().to_string(),
                picks.marked[index],
                index == picks.cursor,
                selecting,
            );
            stdout.queue(MoveToColumn(0)).map_err(term)?;
            stdout.queue(Clear(ClearType::CurrentLine)).map_err(term)?;
            self.paint(&mut stdout, &fit(&text, self.width), selecting && index == picks.cursor)?;
            stdout.queue(Print("\r\n")).map_err(term)?;
        }
        stdout.flush().map_err(term)?;
        Ok(())
    }

    fn paint(&self, stdout: &mut io::Stdout, text: &str, highlight: bool) -> Result<(), String> {
        if highlight && self.color {
            stdout.queue(SetForegroundColor(Color::Black)).map_err(term)?;
            stdout.queue(SetBackgroundColor(Color::Grey)).map_err(term)?;
        }
        stdout.queue(Print(text)).map_err(term)?;
        if highlight && self.color {
            stdout.queue(ResetColor).map_err(term)?;
        }
        Ok(())
    }

    fn end_line(&mut self) -> Result<(), String> {
        let mut stdout = io::stdout();
        stdout.queue(Print("\r\n")).map_err(term)?;
        stdout.flush().map_err(term)?;
        Ok(())
    }

    fn read_key(&mut self) -> Result<Key, String> {
        loop {
            let event = event::read().map_err(term)?;
            let Event::Key(key) = event else { continue };
            if key.kind == KeyEventKind::Release {
                continue;
            }
            if key.modifiers.contains(KeyModifiers::CONTROL) && matches!(key.code, KeyCode::Char('c' | 'C')) {
                return Ok(Key::Cancel);
            }
            if let Some(mapped) = map_key(key.code) {
                return Ok(mapped);
            }
        }
    }
}

impl Drop for Ui {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = stdout.queue(Show);
        let _ = stdout.flush();
    }
}

enum Key {
    Left,
    Right,
    Up,
    Down,
    Space,
    Enter,
    Esc,
    Cancel,
}

fn map_key(code: KeyCode) -> Option<Key> {
    match code {
        KeyCode::Left => Some(Key::Left),
        KeyCode::Right => Some(Key::Right),
        KeyCode::Up => Some(Key::Up),
        KeyCode::Down => Some(Key::Down),
        KeyCode::Char(' ') => Some(Key::Space),
        KeyCode::Enter => Some(Key::Enter),
        KeyCode::Esc => Some(Key::Esc),
        _ => None,
    }
}

fn fit(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    if width == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut used = 0usize;
    for ch in text.chars() {
        let w = ch.width().unwrap_or(0);
        if used + w >= width {
            break;
        }
        out.push(ch);
        used += w;
    }
    out.push('…');
    if out.width() > width && width > 0 {
        out.pop();
    }
    out
}

fn term(error: impl std::fmt::Display) -> String {
    format!("terminal: {error}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_stops_at_the_ends() {
        assert_eq!(step_action(0, ActionKey::Left), 0);
        assert_eq!(step_action(0, ActionKey::Right), 1);
        assert_eq!(step_action(2, ActionKey::Right), 2);
        assert_eq!(step_action(2, ActionKey::Left), 1);
    }

    #[test]
    fn space_toggles_and_enter_keeps_only_the_marked() {
        let mut picks = Picks::new(3);
        picks.apply(PickKey::Space);
        picks.apply(PickKey::Down);
        picks.apply(PickKey::Down);
        picks.apply(PickKey::Space);
        picks.apply(PickKey::Up);
        picks.apply(PickKey::Space);
        picks.apply(PickKey::Space);
        assert_eq!(picks.confirmed(), vec![0, 2]);
        let mut empty = Picks::new(0);
        empty.apply(PickKey::Down);
        empty.apply(PickKey::Space);
        assert!(empty.confirmed().is_empty());
    }

    #[test]
    fn window_follows_the_cursor() {
        assert_eq!(scroll_window(0, 0, 3), 0);
        assert_eq!(scroll_window(3, 0, 3), 1);
        assert_eq!(scroll_window(1, 2, 3), 1);
    }

    #[test]
    fn selected_item_has_a_space_on_each_side() {
        assert_eq!(action_text("Select", true), " > Select ");
        assert_eq!(action_text("Select", false), "   Select ");
        assert_eq!(row_text(r"D:\proj\cars", false, true, true), r" > [ ] D:\proj\cars ");
        assert_eq!(row_text(r"D:\proj\cars", true, false, true), r"   [x] D:\proj\cars ");
        assert_eq!(row_text(r"D:\proj\cars", false, false, false), r"  D:\proj\cars");
    }
}
