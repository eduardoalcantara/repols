//! Acrescenta a regra do `.managed-repo` sem apagar regra existente.

use std::fs;
use std::path::Path;

/// Frase única acrescentada aos arquivos de agente.
pub const AGENT_RULE: &str = "Read and follow the `.managed-repo` file at the root of this repository. It holds repols compatibility rules and data the AI updates before each commit.";

const MARKER: &str = ".managed-repo";

enum Target {
    File(&'static str),
    Dir {
        dir: &'static str,
        file: &'static str,
        frontmatter: bool,
    },
}

const TARGETS: &[Target] = &[
    Target::File(".cursorrules"),
    Target::File("CLAUDE.md"),
    Target::File("CLAUDE.local.md"),
    Target::File(".claude/CLAUDE.md"),
    Target::File("GEMINI.md"),
    Target::File("AGENTS.md"),
    Target::File("AGENT.md"),
    Target::File(".windsurfrules"),
    Target::File(".roorules"),
    Target::File(".rules"),
    Target::File(".junie/guidelines.md"),
    Target::File(".junie/AGENTS.md"),
    Target::File(".github/copilot-instructions.md"),
    Target::File(".aider.conf.yml"),
    Target::Dir { dir: ".cursor/rules", file: "repols.mdc", frontmatter: true },
    Target::Dir { dir: ".clinerules", file: "repols.md", frontmatter: false },
    Target::Dir { dir: ".cline/rules", file: "repols.md", frontmatter: false },
    Target::Dir { dir: ".continue/rules", file: "repols.md", frontmatter: false },
    Target::Dir { dir: ".amazonq/rules", file: "repols.md", frontmatter: false },
    Target::Dir { dir: ".kiro/steering", file: "repols.md", frontmatter: false },
    Target::Dir { dir: ".roo/rules", file: "repols.md", frontmatter: false },
    Target::Dir { dir: ".junie/rules", file: "repols.md", frontmatter: false },
    Target::Dir { dir: ".devin/rules", file: "repols.md", frontmatter: false },
    Target::Dir { dir: ".windsurf/rules", file: "repols.md", frontmatter: false },
    Target::Dir { dir: ".github/instructions", file: "repols.instructions.md", frontmatter: false },
];

/// Arquivos de agente que já existem. O `init` os altera e, numa segunda
/// passagem, a data deles não serve de última atualização.
pub fn existing_rule_files(root: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for target in TARGETS {
        let path = match *target {
            Target::File(rel) => root.join(rel),
            Target::Dir { dir, file, .. } => root.join(dir).join(file),
        };
        if path.is_file() {
            found.push(path);
        }
    }
    found
}

pub fn apply(root: &Path) -> Result<(), String> {
    let mut found = false;
    for target in TARGETS {
        match *target {
            Target::File(rel) => {
                let path = root.join(rel);
                if path.is_file() {
                    found = true;
                    append_rule(&path)?;
                }
            }
            Target::Dir { dir, file, frontmatter } => {
                let path = root.join(dir);
                if path.is_dir() {
                    found = true;
                    ensure_dir_rule(&path, file, frontmatter)?;
                } else if path.is_file() {
                    found = true;
                    append_rule(&path)?;
                }
            }
        }
    }
    if !found {
        let agents = root.join("AGENTS.md");
        fs::write(&agents, format!("# AGENTS\n\n{AGENT_RULE}\n"))
            .map_err(|e| format!("criar {}: {e}", agents.display()))?;
    }
    Ok(())
}

fn append_rule(path: &Path) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    if text.contains(MARKER) {
        return Ok(());
    }
    let rule = if is_yaml(path) {
        format!("# {AGENT_RULE}")
    } else {
        AGENT_RULE.to_string()
    };
    let mut next = text;
    if !next.is_empty() && !next.ends_with('\n') {
        next.push('\n');
    }
    if !next.is_empty() {
        next.push('\n');
    }
    next.push_str(&rule);
    next.push('\n');
    fs::write(path, next).map_err(|e| format!("write {}: {e}", path.display()))
}

fn ensure_dir_rule(dir: &Path, file_name: &str, frontmatter: bool) -> Result<(), String> {
    if dir_has_marker(dir)? {
        return Ok(());
    }
    let body = if frontmatter {
        format!("---\ndescription: repols rules\nalwaysApply: true\n---\n\n{AGENT_RULE}\n")
    } else {
        format!("{AGENT_RULE}\n")
    };
    let path = dir.join(file_name);
    fs::write(&path, body).map_err(|e| format!("write {}: {e}", path.display()))
}

fn dir_has_marker(dir: &Path) -> Result<bool, String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("read {}: {e}", dir.display()))?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
        if text.contains(MARKER) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn is_yaml(path: &Path) -> bool {
    matches!(path.extension().and_then(|ext| ext.to_str()), Some("yml" | "yaml"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn appends_to_a_file_and_adds_a_new_file_in_a_rules_dir() {
        let dir = tempfile::tempdir().unwrap();
        let agents = dir.path().join("AGENTS.md");
        fs::write(&agents, "regra antiga\n").unwrap();
        let rules = dir.path().join(".cursor/rules");
        fs::create_dir_all(&rules).unwrap();
        let existing = rules.join("existente.mdc");
        fs::write(&existing, "nao mexer\n").unwrap();

        apply(dir.path()).unwrap();
        apply(dir.path()).unwrap();

        let agents_text = fs::read_to_string(&agents).unwrap();
        assert!(agents_text.starts_with("regra antiga\n"));
        assert_eq!(agents_text.matches(MARKER).count(), 1);

        let existing_text = fs::read_to_string(&existing).unwrap();
        assert_eq!(existing_text, "nao mexer\n");
        let added = fs::read_to_string(rules.join("repols.mdc")).unwrap();
        assert!(added.contains("alwaysApply: true"));
        assert_eq!(added.matches(MARKER).count(), 1);
    }

    #[test]
    fn creates_agents_when_nothing_exists_and_comments_yaml() {
        let dir = tempfile::tempdir().unwrap();
        apply(dir.path()).unwrap();
        let agents = fs::read_to_string(dir.path().join("AGENTS.md")).unwrap();
        assert!(agents.contains(AGENT_RULE));
        assert_eq!(agents.matches(MARKER).count(), 1);

        let yaml_dir = tempfile::tempdir().unwrap();
        fs::write(yaml_dir.path().join(".aider.conf.yml"), "model: test\n").unwrap();
        apply(yaml_dir.path()).unwrap();
        let yaml = fs::read_to_string(yaml_dir.path().join(".aider.conf.yml")).unwrap();
        assert!(yaml.starts_with("model: test\n"));
        assert!(yaml.contains(&format!("# {AGENT_RULE}")));
        assert!(!yaml_dir.path().join("AGENTS.md").exists());
    }

    #[test]
    fn file_shaped_rules_dir_is_appended() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(".clinerules"), "cline\n").unwrap();
        apply(dir.path()).unwrap();
        let text = fs::read_to_string(dir.path().join(".clinerules")).unwrap();
        assert!(text.starts_with("cline\n"));
        assert!(text.contains(AGENT_RULE));
    }
}
