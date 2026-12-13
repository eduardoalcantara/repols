//! Contagem recursiva de tasks. Cada arquivo numa pasta de estado conta um, menos `readme.md`.

use std::fs;
use std::path::Path;

use crate::domain::TaskCounts;
use crate::managed::ManagedData;

#[derive(Clone, Copy)]
enum State {
    Todo,
    Doing,
    Done,
}

pub fn count(repo: &Path, data: &ManagedData) -> TaskCounts {
    let container = repo.join(data.container());
    let mut counts = TaskCounts::default();
    add(&mut counts, &container.join("to-do"), State::Todo);
    add(&mut counts, &container.join("doing"), State::Doing);
    add(&mut counts, &container.join("done"), State::Done);
    for (folder, mapped) in &data.extra {
        if matches!(folder.as_str(), "to-do" | "doing" | "done") {
            continue;
        }
        let Some(state) = parse_state(mapped) else {
            continue;
        };
        add(&mut counts, &container.join(folder), state);
    }
    counts
}

fn add(counts: &mut TaskCounts, dir: &Path, state: State) {
    let n = count_files(dir);
    match state {
        State::Todo => counts.todo += n,
        State::Doing => counts.doing += n,
        State::Done => counts.done += n,
    }
}

fn count_files(dir: &Path) -> u32 {
    if !dir.is_dir() {
        return 0;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut total = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            total += count_files(&path);
        } else if path.is_file() && !is_readme(&path) {
            total += 1;
        }
    }
    total
}

fn is_readme(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case("readme.md"))
}

fn parse_state(raw: &str) -> Option<State> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "to-do" | "todo" => Some(State::Todo),
        "doing" => Some(State::Doing),
        "done" => Some(State::Done),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn touch(path: &Path) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, "x").unwrap();
    }

    #[test]
    fn recursive_count_in_specs_and_tasks() {
        let dir = tempfile::tempdir().unwrap();
        touch(&dir.path().join("specs/to-do/a.md"));
        touch(&dir.path().join("specs/to-do/sub/b.md"));
        touch(&dir.path().join("specs/done/c.md"));
        touch(&dir.path().join("specs/notes/ignored.md"));

        let mut data = ManagedData::default();
        data.container = "specs".to_string();
        let specs = count(dir.path(), &data);
        assert_eq!(specs.todo, 2);
        assert_eq!(specs.doing, 0);
        assert_eq!(specs.done, 1);

        touch(&dir.path().join("tasks/doing/d.md"));
        touch(&dir.path().join("tasks/doing/deep/e.md"));
        data.container = "tasks".to_string();
        let tasks = count(dir.path(), &data);
        assert_eq!(tasks.todo, 0);
        assert_eq!(tasks.doing, 2);
        assert_eq!(tasks.done, 0);
    }

    #[test]
    fn extra_folder_counts_only_when_mapped() {
        let dir = tempfile::tempdir().unwrap();
        touch(&dir.path().join("specs/review/a.md"));
        touch(&dir.path().join("specs/review/b.md"));
        touch(&dir.path().join("specs/other/c.md"));
        let mut data = ManagedData::default();
        data.container = "specs".to_string();
        data.extra.insert("review".to_string(), "doing".to_string());
        data.extra.insert("other".to_string(), "later".to_string());
        let counts = count(dir.path(), &data);
        assert_eq!(counts.doing, 2);
        assert_eq!(counts.todo, 0);
        assert_eq!(counts.done, 0);
    }

    #[test]
    fn a_readme_in_a_state_folder_does_not_count() {
        let dir = tempfile::tempdir().unwrap();
        touch(&dir.path().join("specs/to-do/readme.md"));
        touch(&dir.path().join("specs/to-do/spec.md"));
        touch(&dir.path().join("specs/done/sub/readme.md"));
        let mut data = ManagedData::default();
        data.container = "specs".to_string();
        let counts = count(dir.path(), &data);
        assert_eq!(counts.todo, 1);
        assert_eq!(counts.doing, 0);
        assert_eq!(counts.done, 0);
        assert!(is_readme(Path::new("Specs/TO-DO/README.md")));
    }
}
