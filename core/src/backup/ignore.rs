//! Regras do `.bkpignore`, no feitio do `.gitignore`.

use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
struct Rule {
    negate: bool,
    dir_only: bool,
    anchored: bool,
    pattern: String,
}

#[derive(Debug, Clone, Default)]
pub struct Ignore {
    rules: Vec<Rule>,
}

impl Ignore {
    pub fn load(repo: &Path) -> Self {
        let path = repo.join(".bkpignore");
        let Ok(text) = fs::read_to_string(&path) else {
            return Self::default();
        };
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Self {
        let mut rules = Vec::new();
        for raw in text.lines() {
            let line = raw.trim_end();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (negate, rest) = if let Some(rest) = line.strip_prefix('!') {
                (true, rest)
            } else {
                (false, line)
            };
            if rest.is_empty() {
                continue;
            }
            let dir_only = rest.ends_with('/');
            let rest = rest.trim_end_matches('/');
            let anchored = rest.starts_with('/') || rest.contains('/');
            let pattern = rest.trim_start_matches('/').replace('\\', "/");
            if pattern.is_empty() {
                continue;
            }
            rules.push(Rule { negate, dir_only, anchored, pattern });
        }
        Self { rules }
    }

    pub fn excluded(&self, relative: &str, is_dir: bool) -> bool {
        let relative = relative.replace('\\', "/");
        let relative = relative.trim_matches('/');
        if relative.is_empty() {
            return false;
        }
        let mut ignored = false;
        for rule in &self.rules {
            if rule.dir_only && !is_dir && !relative_is_under_dir(relative, rule) {
                if !rule_matches(rule, relative) {
                    continue;
                }
            }
            if rule_matches(rule, relative) || parent_dir_matched(rule, relative) {
                ignored = !rule.negate;
            }
        }
        ignored
    }
}

fn relative_is_under_dir(relative: &str, rule: &Rule) -> bool {
    if rule.anchored {
        relative == rule.pattern || relative.starts_with(&(rule.pattern.clone() + "/"))
    } else {
        relative.split('/').any(|part| glob_match(&rule.pattern, part))
            || relative.split('/').any(|part| glob_match(&rule.pattern, part))
    }
}

fn parent_dir_matched(rule: &Rule, relative: &str) -> bool {
    let mut prefix = String::new();
    for part in relative.split('/') {
        if !prefix.is_empty() {
            prefix.push('/');
        }
        prefix.push_str(part);
        if prefix == relative {
            break;
        }
        if rule_matches(rule, &prefix) {
            return true;
        }
    }
    false
}

fn rule_matches(rule: &Rule, relative: &str) -> bool {
    if rule.anchored {
        glob_match(&rule.pattern, relative)
    } else if rule.pattern.contains('/') {
        glob_match(&rule.pattern, relative)
    } else {
        relative.split('/').any(|part| glob_match(&rule.pattern, part))
            || glob_match(&rule.pattern, relative)
    }
}

fn glob_match(pattern: &str, text: &str) -> bool {
    glob_from(pattern.as_bytes(), text.as_bytes())
}

fn glob_from(pattern: &[u8], text: &[u8]) -> bool {
    if pattern.is_empty() {
        return text.is_empty();
    }
    if pattern.starts_with(b"**") {
        let rest = if pattern.len() > 2 && pattern[2] == b'/' {
            &pattern[3..]
        } else {
            &pattern[2..]
        };
        if glob_from(rest, text) {
            return true;
        }
        for i in 0..text.len() {
            if glob_from(pattern, &text[i + 1..]) {
                return true;
            }
            if text[i] == b'/' && glob_from(rest, &text[i + 1..]) {
                return true;
            }
        }
        return false;
    }
    if pattern[0] == b'*' {
        let rest = &pattern[1..];
        if glob_from(rest, text) {
            return true;
        }
        for i in 0..text.len() {
            if text[i] == b'/' {
                break;
            }
            if glob_from(rest, &text[i + 1..]) {
                return true;
            }
        }
        return false;
    }
    if pattern[0] == b'?' {
        if text.is_empty() || text[0] == b'/' {
            return false;
        }
        return glob_from(&pattern[1..], &text[1..]);
    }
    if text.is_empty() || pattern[0] != text[0] {
        return false;
    }
    glob_from(&pattern[1..], &text[1..])
}

pub const DEFAULT_IGNORE: &str = ".venv/\ntarget/\ndist/\nbuild/\n";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_folders_are_ignored() {
        let ignore = Ignore::parse(DEFAULT_IGNORE);
        assert!(ignore.excluded("target", true));
        assert!(ignore.excluded("target/debug/app", false));
        assert!(ignore.excluded("src/.venv", true) || ignore.excluded(".venv", true));
        assert!(!ignore.excluded("src/main.rs", false));
    }

    #[test]
    fn negation_brings_a_file_back() {
        let ignore = Ignore::parse("*.log\n!keep.log\n");
        assert!(ignore.excluded("a.log", false));
        assert!(!ignore.excluded("keep.log", false));
    }
}
