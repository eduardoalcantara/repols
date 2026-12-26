//! Menus do scan. A ação anda na horizontal. A lista de repositórios, na vertical.

use std::io::{self, IsTerminal, Write};
use std::path::Path;

use crossterm::cursor::{Hide, MoveToColumn, MoveToPreviousLine, Show};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor};
use crossterm::terminal::{self, disable_raw_mode, enable_raw_mode, Clear, ClearType};
use crossterm::QueueableCommand;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

fn scan_actions() -> [&'static str; 3] {
    [crate::text::exit(), crate::text::select_repos(), crate::text::manage_all()]
}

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

pub fn step_action(current: usize, key: ActionKey, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    match key {
        ActionKey::Left => current.saturating_sub(1),
        ActionKey::Right => (current + 1).min(len - 1),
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

fn select_hint() -> &'static str {
    crate::text::hint_manage()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuChoice {
    Exit,
    ManageAll,
    Picks(Vec<usize>),
}

pub fn action_text(label: &str, selected: bool) -> String {
    if selected {
        format!(" » {label} ")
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
        format!(" » {mark} {path} ")
    } else {
        format!("   {mark} {path} ")
    }
}

pub fn ask_outside(paths: &[impl AsRef<Path>], color: bool) -> Result<MenuChoice, String> {
    let mut ui = Ui::enter(color)?;
    let mut action = 0usize;
    let mut picks = Picks::new(paths.len());
    let mut scroll = 0usize;
    let mut selecting = false;
    let actions = scan_actions();
    let view = ui.list_view(paths.len());
    ui.paint_rows(paths, &picks, scroll, view, false, false)?;
    ui.paint_actions(&actions, action)?;
    loop {
        match ui.read_key()? {
            Key::Left if !selecting => {
                action = step_action(action, ActionKey::Left, actions.len());
                ui.paint_actions(&actions, action)?;
            }
            Key::Right if !selecting => {
                action = step_action(action, ActionKey::Right, actions.len());
                ui.paint_actions(&actions, action)?;
            }
            Key::Enter if !selecting => match action {
                0 => {
                    ui.end_line()?;
                    return Ok(MenuChoice::Exit);
                }
                1 => {
                    selecting = true;
                    scroll = scroll_window(picks.cursor, scroll, view);
                    ui.paint_rows(paths, &picks, scroll, view, true, true)?;
                    ui.paint_hint()?;
                }
                _ => {
                    ui.end_line()?;
                    return Ok(MenuChoice::ManageAll);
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
            Key::Cancel => return Err(crate::text::interrupted().to_string()),
            _ => {}
        }
    }
}

fn remove_actions() -> [&'static str; 3] {
    [
        crate::text::cancel(),
        crate::text::remove_list_only(),
        crate::text::remove_list_and_folder(),
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoveChoice {
    Cancel,
    ListOnly(Vec<usize>),
    ListAndFolder(Vec<usize>),
}

pub fn ask_remove(paths: &[impl AsRef<Path>], color: bool) -> Result<RemoveChoice, String> {
    let mut ui = Ui::enter(color)?;
    let mut picks = Picks::new(paths.len());
    let mut scroll = 0usize;
    let view = ui.list_view(paths.len());
    let hint = crate::text::hint_remove();
    ui.paint_rows(paths, &picks, scroll, view, true, false)?;
    ui.paint_line(hint)?;
    loop {
        match ui.read_key()? {
            Key::Up => {
                picks.apply(PickKey::Up);
                scroll = scroll_window(picks.cursor, scroll, view);
                ui.paint_rows(paths, &picks, scroll, view, true, true)?;
                ui.paint_line(hint)?;
            }
            Key::Down => {
                picks.apply(PickKey::Down);
                scroll = scroll_window(picks.cursor, scroll, view);
                ui.paint_rows(paths, &picks, scroll, view, true, true)?;
                ui.paint_line(hint)?;
            }
            Key::Space => {
                picks.apply(PickKey::Space);
                ui.paint_rows(paths, &picks, scroll, view, true, true)?;
                ui.paint_line(hint)?;
            }
            Key::Enter => break,
            Key::Esc => {
                ui.end_line()?;
                return Ok(RemoveChoice::Cancel);
            }
            Key::Cancel => return Err(crate::text::interrupted().to_string()),
            _ => {}
        }
    }
    let chosen = picks.confirmed();
    let actions = remove_actions();
    let mut action = 0usize;
    ui.paint_actions(&actions, action)?;
    loop {
        match ui.read_key()? {
            Key::Left => {
                action = step_action(action, ActionKey::Left, actions.len());
                ui.paint_actions(&actions, action)?;
            }
            Key::Right => {
                action = step_action(action, ActionKey::Right, actions.len());
                ui.paint_actions(&actions, action)?;
            }
            Key::Enter => {
                ui.end_line()?;
                return Ok(match action {
                    1 => RemoveChoice::ListOnly(chosen),
                    2 => RemoveChoice::ListAndFolder(chosen),
                    _ => RemoveChoice::Cancel,
                });
            }
            Key::Esc => {
                ui.end_line()?;
                return Ok(RemoveChoice::Cancel);
            }
            Key::Cancel => return Err(crate::text::interrupted().to_string()),
            _ => {}
        }
    }
}

pub fn missing_actions() -> [&'static str; 3] {
    [crate::text::exit(), crate::text::remove(), crate::text::maintain()]
}

pub fn update_actions(remaining: usize) -> Vec<String> {
    vec![
        crate::text::exit().to_string(),
        crate::text::skip().to_string(),
        crate::text::update().to_string(),
        crate::text::all_remaining(remaining),
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissingChoice {
    Remove,
    Maintain,
    Exit,
}

/// `entered` falso é ESC: para de perguntar e mantém o que falta.
pub fn missing_choice(action: usize, entered: bool) -> MissingChoice {
    if !entered {
        return MissingChoice::Exit;
    }
    match action {
        1 => MissingChoice::Remove,
        2 => MissingChoice::Maintain,
        _ => MissingChoice::Exit,
    }
}

pub fn ask_missing(color: bool) -> Result<MissingChoice, String> {
    let mut ui = Ui::enter(color)?;
    let actions = missing_actions();
    let mut action = 0usize;
    ui.paint_actions(&actions, action)?;
    loop {
        match ui.read_key()? {
            Key::Left => {
                action = step_action(action, ActionKey::Left, actions.len());
                ui.paint_actions(&actions, action)?;
            }
            Key::Right => {
                action = step_action(action, ActionKey::Right, actions.len());
                ui.paint_actions(&actions, action)?;
            }
            Key::Enter => {
                ui.end_line()?;
                return Ok(missing_choice(action, true));
            }
            Key::Esc => {
                ui.end_line()?;
                return Ok(missing_choice(action, false));
            }
            Key::Cancel => return Err(crate::text::interrupted().to_string()),
            _ => {}
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateChoice {
    Update,
    All,
    Skip,
    Exit,
}

/// `entered` falso é ESC: para de perguntar e deixa o arquivo como está.
pub fn update_choice(action: usize, entered: bool) -> UpdateChoice {
    if !entered {
        return UpdateChoice::Exit;
    }
    match action {
        1 => UpdateChoice::Skip,
        2 => UpdateChoice::Update,
        3 => UpdateChoice::All,
        _ => UpdateChoice::Exit,
    }
}

pub fn ask_update(remaining: usize, color: bool) -> Result<UpdateChoice, String> {
    let labels = update_actions(remaining);
    let actions: Vec<&str> = labels.iter().map(String::as_str).collect();
    let (action, entered) = ask_index(&actions, color)?;
    Ok(update_choice(action, entered))
}

pub fn pull_actions() -> [&'static str; 3] {
    [crate::text::exit(), crate::text::skip(), crate::text::pull()]
}

pub fn path_actions() -> [&'static str; 2] {
    [crate::text::exit(), crate::text::replace()]
}

pub fn template_update_actions(remaining: usize) -> Vec<String> {
    vec![
        crate::text::exit().to_string(),
        crate::text::dont_ask_again().to_string(),
        crate::text::update().to_string(),
        crate::text::all_remaining(remaining),
    ]
}

pub fn template_implement_actions() -> [&'static str; 3] {
    [crate::text::exit(), crate::text::dont_ask_again(), crate::text::implement()]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PullChoice {
    Pull,
    Skip,
    Exit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateChoice {
    Apply,
    All,
    Decline,
    Exit,
}

pub fn pull_choice(action: usize, entered: bool) -> PullChoice {
    if !entered {
        return PullChoice::Exit;
    }
    match action {
        1 => PullChoice::Skip,
        2 => PullChoice::Pull,
        _ => PullChoice::Exit,
    }
}

pub fn template_choice(action: usize, entered: bool) -> TemplateChoice {
    if !entered {
        return TemplateChoice::Exit;
    }
    match action {
        1 => TemplateChoice::Decline,
        2 => TemplateChoice::Apply,
        3 => TemplateChoice::All,
        _ => TemplateChoice::Exit,
    }
}

pub fn ask_pull(color: bool) -> Result<PullChoice, String> {
    let actions = pull_actions();
    let (action, entered) = ask_index(&actions, color)?;
    Ok(pull_choice(action, entered))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathChoice {
    Replace,
    Exit,
}

pub fn path_choice(action: usize, entered: bool) -> PathChoice {
    if entered && action == 1 {
        PathChoice::Replace
    } else {
        PathChoice::Exit
    }
}

pub fn yes_no_actions() -> [&'static str; 3] {
    [crate::text::exit(), crate::text::no(), crate::text::yes()]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YesNo {
    Yes,
    No,
    Stop,
}

/// `entered` falso é ESC: para antes da ação.
pub fn yes_no_choice(action: usize, entered: bool) -> YesNo {
    if !entered {
        return YesNo::Stop;
    }
    match action {
        1 => YesNo::No,
        2 => YesNo::Yes,
        _ => YesNo::Stop,
    }
}

pub fn ask_yes_no(color: bool) -> Result<YesNo, String> {
    let actions = yes_no_actions();
    ask_yes_no_labels(&actions, color)
}

pub fn ask_yes_no_labels(actions: &[&str], color: bool) -> Result<YesNo, String> {
    let (action, entered) = ask_index(actions, color)?;
    Ok(yes_no_choice(action, entered))
}

pub fn ask_path(color: bool) -> Result<PathChoice, String> {
    let actions = path_actions();
    let (action, entered) = ask_index(&actions, color)?;
    Ok(path_choice(action, entered))
}

/// `None` é Esc: a escolha de idioma não é gravada.
pub fn ask_lang(color: bool) -> Result<Option<crate::text::Lang>, String> {
    let actions = [crate::text::Lang::En.code(), crate::text::Lang::PtBr.code()];
    let (action, entered) = ask_index(&actions, color)?;
    if !entered {
        return Ok(None);
    }
    Ok(Some(if action == 0 {
        crate::text::Lang::En
    } else {
        crate::text::Lang::PtBr
    }))
}

pub fn ask_template(actions: &[&str], color: bool) -> Result<TemplateChoice, String> {
    let (action, entered) = ask_index(actions, color)?;
    Ok(template_choice(action, entered))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallChoice {
    Exit,
    User,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CategoryChoice {
    Pick(usize),
    Skip,
    Exit,
}

/// Menu da categoria do init: nomes registrados, Skip, Exit. Esc sai.
pub fn ask_category(actions: &[&str], color: bool) -> Result<CategoryChoice, String> {
    let (action, entered) = ask_index(actions, color)?;
    Ok(category_choice(actions.len(), action, entered))
}

pub fn category_choice(len: usize, action: usize, entered: bool) -> CategoryChoice {
    if !entered || len < 2 {
        return CategoryChoice::Exit;
    }
    let last = len - 1;
    let skip = last - 1;
    if action == last {
        CategoryChoice::Exit
    } else if action == skip {
        CategoryChoice::Skip
    } else {
        CategoryChoice::Pick(action)
    }
}

/// Menu da instalação: Sair, pasta do usuário, outra pasta. Esc sai.
pub fn ask_install(actions: &[&str], color: bool) -> Result<InstallChoice, String> {
    let (action, entered) = ask_index(actions, color)?;
    if !entered {
        return Ok(InstallChoice::Exit);
    }
    Ok(match action {
        1 => InstallChoice::User,
        2 => InstallChoice::Other,
        _ => InstallChoice::Exit,
    })
}

fn ask_index(actions: &[&str], color: bool) -> Result<(usize, bool), String> {
    let mut ui = Ui::enter(color)?;
    let mut action = 0usize;
    ui.paint_actions(actions, action)?;
    loop {
        match ui.read_key()? {
            Key::Left => {
                action = step_action(action, ActionKey::Left, actions.len());
                ui.paint_actions(actions, action)?;
            }
            Key::Right => {
                action = step_action(action, ActionKey::Right, actions.len());
                ui.paint_actions(actions, action)?;
            }
            Key::Enter => {
                ui.end_line()?;
                return Ok((action, true));
            }
            Key::Esc => {
                ui.end_line()?;
                return Ok((action, false));
            }
            Key::Cancel => return Err(crate::text::interrupted().to_string()),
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
    fn enter(color: bool) -> Result<Self, String> {
        if !io::stdout().is_terminal() {
            return Err(crate::text::menu_needs_terminal().to_string());
        }
        enable_raw_mode().map_err(term)?;
        let mut stdout = io::stdout();
        if let Err(error) = stdout.queue(Hide).and_then(|out| out.flush()) {
            let _ = disable_raw_mode();
            return Err(term(error));
        }
        let (columns, rows) = terminal::size().unwrap_or((80, 24));
        Ok(Self {
            color,
            width: columns as usize,
            rows: rows as usize,
        })
    }

    fn list_view(&self, len: usize) -> usize {
        self.rows.saturating_sub(2).min(len)
    }

    fn paint_actions(&mut self, labels: &[&str], current: usize) -> Result<(), String> {
        let mut stdout = io::stdout();
        stdout.queue(MoveToColumn(0)).map_err(term)?;
        stdout.queue(Clear(ClearType::CurrentLine)).map_err(term)?;
        let mut used = 0usize;
        for (index, label) in labels.iter().enumerate() {
            if index > 0 {
                if used + 2 >= self.width {
                    break;
                }
                stdout.queue(Print("  ")).map_err(term)?;
                used += 2;
            }
            let text = action_text(label, index == current);
            let room = self.width.saturating_sub(used);
            let shown = if text.width() > room { fit(&text, room) } else { text.clone() };
            let complete = shown == text;
            self.paint_action(&mut stdout, &shown, index == current && complete)?;
            used += shown.width();
            if !complete {
                break;
            }
        }
        stdout.flush().map_err(term)?;
        Ok(())
    }

    fn paint_hint(&mut self) -> Result<(), String> {
        self.paint_line(select_hint())
    }

    fn paint_line(&mut self, text: &str) -> Result<(), String> {
        let mut stdout = io::stdout();
        stdout.queue(MoveToColumn(0)).map_err(term)?;
        stdout.queue(Clear(ClearType::CurrentLine)).map_err(term)?;
        if self.color {
            stdout.queue(SetForegroundColor(Color::White)).map_err(term)?;
        }
        stdout.queue(Print(fit(text, self.width))).map_err(term)?;
        if self.color {
            stdout.queue(ResetColor).map_err(term)?;
        }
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
        if rewind {
            stdout.queue(MoveToPreviousLine((view + 1) as u16)).map_err(term)?;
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
        stdout.queue(MoveToColumn(0)).map_err(term)?;
        stdout.queue(Clear(ClearType::CurrentLine)).map_err(term)?;
        stdout.queue(Print("\r\n")).map_err(term)?;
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

    fn paint_action(&self, stdout: &mut io::Stdout, text: &str, selected: bool) -> Result<(), String> {
        if self.color {
            if selected {
                stdout.queue(SetForegroundColor(Color::White)).map_err(term)?;
                stdout.queue(SetBackgroundColor(Color::Cyan)).map_err(term)?;
            } else {
                stdout.queue(SetForegroundColor(Color::Cyan)).map_err(term)?;
            }
        }
        stdout.queue(Print(text)).map_err(term)?;
        if self.color {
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
    crate::text::terminal(&error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_menu_skip_and_exit() {
        assert_eq!(category_choice(4, 0, true), CategoryChoice::Pick(0));
        assert_eq!(category_choice(4, 2, true), CategoryChoice::Skip);
        assert_eq!(category_choice(4, 3, true), CategoryChoice::Exit);
        assert_eq!(category_choice(4, 0, false), CategoryChoice::Exit);
    }

    #[test]
    fn action_stops_at_the_ends() {
        assert_eq!(step_action(0, ActionKey::Left, 3), 0);
        assert_eq!(step_action(0, ActionKey::Right, 3), 1);
        assert_eq!(step_action(2, ActionKey::Right, 3), 2);
        assert_eq!(step_action(2, ActionKey::Left, 3), 1);
        assert_eq!(remove_actions()[0], "cancel");
        assert_eq!(
            scan_actions(),
            ["Exit", "Select repos from list above", "Manage all repos above"]
        );
        assert_eq!(missing_actions(), ["Exit", "Remove", "Maintain"]);
        assert_eq!(
            update_actions(4),
            ["Exit", "Skip", "Update", "All (4)"]
        );
        assert_eq!(yes_no_actions(), ["Exit", "No", "Yes"]);
        assert_eq!(yes_no_choice(0, true), YesNo::Stop);
        assert_eq!(yes_no_choice(1, true), YesNo::No);
        assert_eq!(yes_no_choice(2, true), YesNo::Yes);
        assert_eq!(yes_no_choice(2, false), YesNo::Stop);
        assert_eq!(update_choice(0, true), UpdateChoice::Exit);
        assert_eq!(update_choice(1, true), UpdateChoice::Skip);
        assert_eq!(update_choice(2, true), UpdateChoice::Update);
        assert_eq!(update_choice(3, true), UpdateChoice::All);
        assert_eq!(update_choice(1, false), UpdateChoice::Exit);
        assert_eq!(pull_choice(2, true), PullChoice::Pull);
        assert_eq!(pull_choice(1, true), PullChoice::Skip);
        assert_eq!(pull_choice(2, false), PullChoice::Exit);
        assert_eq!(template_choice(1, true), TemplateChoice::Decline);
        assert_eq!(template_choice(2, true), TemplateChoice::Apply);
        assert_eq!(template_choice(0, true), TemplateChoice::Exit);
        assert_eq!(path_actions(), ["Exit", "Replace"]);
        assert_eq!(path_choice(1, true), PathChoice::Replace);
        assert_eq!(path_choice(0, true), PathChoice::Exit);
        assert_eq!(path_choice(1, false), PathChoice::Exit);
        assert_eq!(template_update_actions(2)[1], "Don't ask again");
        assert_eq!(template_update_actions(2)[3], "All (2)");
        assert_eq!(template_choice(3, true), TemplateChoice::All);
        assert_eq!(template_implement_actions()[2], "Implement");
        assert_eq!(missing_choice(0, true), MissingChoice::Exit);
        assert_eq!(missing_choice(1, true), MissingChoice::Remove);
        assert_eq!(missing_choice(2, true), MissingChoice::Maintain);
        assert_eq!(missing_choice(1, false), MissingChoice::Exit);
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
        assert_eq!(action_text("Select", true), " » Select ");
        assert_eq!(action_text("Select", false), "   Select ");
        assert_eq!(row_text(r"D:\proj\cars", false, true, true), " » [ ] D:\\proj\\cars ");
        assert_eq!(row_text(r"D:\proj\cars", true, false, true), r"   [x] D:\proj\cars ");
        assert_eq!(row_text(r"D:\proj\cars", false, false, false), r"  D:\proj\cars");
    }
}
