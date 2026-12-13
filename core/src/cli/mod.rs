//! CLI. Sem parâmetros, mostra a ajuda e sai 0.

use std::io::{self, IsTerminal};

use clap::{CommandFactory, Parser, Subcommand};

use crate::collect::{self, load_all};
use crate::config::Config;
use crate::domain::CLI_VERSION;
use crate::init::init_with;
use crate::managed::{self, COMPAT_RULES};
use crate::render::{self, Layout};
use crate::menu::{self, MenuChoice, MissingChoice, RemoveChoice, UpdateChoice};
use crate::remove::{self, Mode};
use crate::scan::{self, Choice};
use crate::update;

#[derive(Debug, Parser)]
#[command(
    name = "repols",
    version,
    about = "Global view of local AI-assisted git repositories",
    disable_help_subcommand = true
)]
pub struct Cli {
    /// Prints without color. The bars show their width with |.
    #[arg(long, global = true)]
    pub no_color: bool,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Lists the managed repositories.
    List {
        /// Fetches the remote before counting ahead and behind.
        #[arg(long)]
        fetch: bool,
        /// Order: updated, name, status. Several fields separated by a comma.
        #[arg(long, value_name = "FIELDS", default_value = "updated")]
        sort: String,
    },
    /// Creates .managed-repo and registers the repository.
    Init {
        path: String,
    },
    /// Searches for git repositories and offers to manage the ones outside.
    Scan {
        path: Option<String>,
        /// Does not ask. Without --force, stops without managing.
        #[arg(long)]
        quiet: bool,
        /// With --quiet, manages every repository that is outside.
        #[arg(long)]
        force: bool,
    },
    /// Updates .managed-repo rules when the file version is older.
    Update {
        path: Option<String>,
        /// Updates every repository in the config.
        #[arg(long)]
        all: bool,
        /// Does not ask. Requires --force to write.
        #[arg(long)]
        quiet: bool,
        /// Writes without confirmation.
        #[arg(long)]
        force: bool,
    },
    /// Removes repositories from management.
    Remove {
        /// Name or path of the repository to remove.
        target: Option<String>,
    },
    /// Shows one managed repository.
    #[command(visible_aliases = ["show", "repo"])]
    View {
        /// Name or path of the repository.
        target: String,
        /// Fetches the remote before reading sync.
        #[arg(long)]
        fetch: bool,
        /// Shows the card and the question text without a menu.
        #[arg(long)]
        quiet: bool,
        /// Wraps the value column to the terminal width.
        #[arg(long)]
        wrap: bool,
        /// Maximum value column width. Also wraps.
        #[arg(long, value_name = "N")]
        max_col_width: Option<usize>,
        /// Prints the full prompt and skips the card.
        #[arg(long)]
        last_prompt: bool,
    },
    /// Shows the template and can bring or deliver it.
    Template {
        /// Brings the template from the remote without asking.
        #[arg(long)]
        pull: bool,
        /// Does not ask. With --pull, still brings the template.
        #[arg(long)]
        quiet: bool,
        #[command(subcommand)]
        action: Option<TemplateCommand>,
    },
    /// Opens a managed repository in an editor or agent.
    Open {
        /// Saves the tool used by `repols open <repo>`.
        #[arg(long, value_name = "TOOL")]
        default: Option<String>,
        /// Saves the executable used for this tool when it is not on PATH.
        #[arg(long, value_name = "EXE")]
        path: Option<String>,
        /// A repository, or a tool when a repository follows.
        tool_or_repo: Option<String>,
        /// Repository, when the previous argument is the tool.
        repo: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum TemplateCommand {
    /// Delivers the template to a repository that has no template version.
    Install {
        /// Name or path of the repository.
        repo: String,
    },
    /// Delivers the template to a repository that is behind.
    Update {
        /// Name or path of the repository.
        repo: Option<String>,
        /// Updates every repository that is behind.
        #[arg(long)]
        all: bool,
        /// Does not ask. With --all, requires --force.
        #[arg(long)]
        quiet: bool,
        /// With --all and --quiet, writes without asking.
        #[arg(long)]
        force: bool,
    },
    /// Points the template at a folder, or returns to the default.
    Path {
        /// Folder that becomes the template.
        dir: Option<String>,
        /// Copies the template, including .git, without asking.
        #[arg(long)]
        copy: bool,
        /// Records the folder when it already matches the template.
        #[arg(long)]
        reference: bool,
        /// Clears the custom folder and checks the default one.
        #[arg(long)]
        default: bool,
        /// Does not ask. Replacing a folder requires --copy.
        #[arg(long)]
        quiet: bool,
    },
}

/// Linha em branco do fim, quando a saída não é um terminal.
/// No terminal a última linha da tela já está fechada, e esta quebra extra aparece como a segunda linha em branco.
pub fn trailing_blank() {
    if !io::stdout().is_terminal() {
        println!();
    }
}

pub fn run() -> Result<(), String> {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            render::print_opening(false);
            err.print().map_err(|e| format!("write message: {e}"))?;
            trailing_blank();
            std::process::exit(err.exit_code());
        }
    };
    render::print_opening(cli.no_color);
    let color = use_color(cli.no_color);
    match cli.command {
        None => {
            let mut cmd = Cli::command();
            let help = cmd.render_help();
            print!("{help}");
            Ok(())
        }
        Some(Command::List { fetch, sort }) => {
            let (mut repos, missing, outdated) = {
                let _dots = render::Dots::start();
                let config = Config::load()?;
                let missing = config.missing();
                let outdated = outdated_repos(&config.repos);
                let present: Vec<_> = config.repos.iter().filter(|path| path.join(".managed-repo").is_file()).cloned().collect();
                let mut repos = load_all(&present, fetch);
                repos.extend(missing.iter().map(|path| collect::not_found(path)));
                attach_template(&mut repos)?;
                (repos, missing, outdated)
            };
            render::sort_repos(&mut repos, &sort);
            let layout = Layout {
                width: render::terminal_width(),
                color,
                show_drive: cfg!(windows),
            };
            print!("{}", render::render_marked(&repos, layout, &update_paths(&outdated)));
            let ask = io::stdout().is_terminal();
            if review_missing(&missing, color, ask)? {
                let (_proceed, updated) = review_updates(&outdated, color, ask)?;
                print_management_prompt(&updated);
            }
            if io::stdout().is_terminal() {
                println!();
            }
            Ok(())
        }
        Some(Command::Init { path }) => {
            let registered = init_with(std::path::Path::new(&path), &Config::path())?;
            println!("OK   {}", registered.display());
            Ok(())
        }
        Some(Command::Scan { path, quiet, force }) => run_scan(path, quiet, force, color),
        Some(Command::Update { path, all, quiet, force }) => run_update(path, all, quiet, force, color),
        Some(Command::Remove { target }) => run_remove(target, color),
        Some(Command::View { target, fetch, quiet, wrap, max_col_width, last_prompt }) => {
            run_view(target, fetch, quiet, wrap, max_col_width, last_prompt, color)
        }
        Some(Command::Template { pull, quiet, action }) => run_template(pull, quiet, action, color),
        Some(Command::Open { default, path, tool_or_repo, repo }) => {
            let args = [tool_or_repo, repo].into_iter().flatten().collect::<Vec<_>>();
            crate::open::run(default.as_deref(), path.as_deref(), &args, &Config::path())
        }
    }
}

fn use_color(no_color: bool) -> bool {
    render::color_enabled(no_color || std::env::var_os("NO_COLOR").is_some(), io::stdout().is_terminal())
}

fn run_scan(path: Option<String>, quiet: bool, force: bool, color: bool) -> Result<(), String> {
    let (found, missing, outdated) = {
        let _dots = render::Dots::start();
        let found = if let Some(path) = path {
            scan::discover(std::path::Path::new(&path))?
        } else {
            scan::discover_all_drives()
        };
        let config = Config::load()?;
        let missing = config.missing();
        let outdated = outdated_repos(&config.repos);
        (found, missing, outdated)
    };
    println!("Managed: {}", found.managed.len());
    let updates = update_paths(&outdated);
    for repo in &found.managed {
        let shown = if render::name_needs_update(repo, &updates) {
            render::mark_repo_name(repo, color)
        } else {
            repo.display().to_string()
        };
        println!("  {shown}");
    }
    println!("Not Managed: {}", found.outsiders.len());
    let choice = if let Some(choice) = scan::resolve_choice(quiet, force) {
        choice
    } else {
        let choice = ask_scan(&found, color)?;
        if !matches!(choice, Choice::Stop) {
            println!();
        }
        choice
    };
    let mut failed = false;
    scan::execute(&found, choice, &Config::path(), |path, error| {
        print_outcome(path, error, color);
        if error.is_some() {
            failed = true;
        }
    })?;
    let ask = io::stdout().is_terminal();
    if review_missing(&missing, color, ask)? {
        let (_proceed, updated) = review_updates(&outdated, color, ask)?;
        print_management_prompt(&updated);
    }
    if failed {
        if io::stdout().is_terminal() {
            println!();
        }
        trailing_blank();
        std::process::exit(1);
    }
    if io::stdout().is_terminal() {
        println!();
    }
    Ok(())
}

fn review_missing(missing: &[std::path::PathBuf], color: bool, ask: bool) -> Result<bool, String> {
    if missing.is_empty() {
        return Ok(true);
    }
    if !ask {
        for path in missing {
            println!("{}", missing_prompt(path));
        }
        return Ok(true);
    }
    println!();
    for (index, path) in missing.iter().enumerate() {
        if index > 0 {
            println!();
        }
        println!("{}", paint_question(&missing_prompt(path), color));
        println!();
        match menu::ask_missing(color)? {
            MissingChoice::Exit => return Ok(false),
            MissingChoice::Maintain => {}
            MissingChoice::Remove => {
                println!();
                let error = drop_registered(path).err();
                for line in remove::lines(path, Mode::ListOnly, error.as_deref()) {
                    println!("{}", paint_outcome(&line, error.is_none(), color));
                }
            }
        }
    }
    Ok(true)
}

fn review_updates(outdated: &[Outdated], color: bool, ask: bool) -> Result<(bool, Vec<std::path::PathBuf>), String> {
    let mut updated = Vec::new();
    if outdated.is_empty() {
        return Ok((true, updated));
    }
    if !ask {
        for item in outdated {
            println!("{}", update_prompt(&item.path, &item.from, CLI_VERSION));
        }
        return Ok((true, updated));
    }
    println!();
    let mut index = 0;
    while index < outdated.len() {
        if index > 0 {
            println!();
        }
        let path = outdated[index].path.clone();
        let remaining = outdated.len() - index;
        println!("{}", paint_question(&update_prompt(&path, &outdated[index].from, CLI_VERSION), color));
        println!();
        match menu::ask_update(remaining, color)? {
            UpdateChoice::Exit => return Ok((false, updated)),
            UpdateChoice::Skip => index += 1,
            UpdateChoice::Update => {
                if apply_management(&path, color) {
                    updated.push(path);
                }
                index += 1;
            }
            UpdateChoice::All => {
                for item in &outdated[index..] {
                    if apply_management(&item.path, color) {
                        updated.push(item.path.clone());
                    }
                }
                break;
            }
        }
    }
    Ok((true, updated))
}

fn apply_management(path: &std::path::Path, color: bool) -> bool {
    println!();
    let marker = path.join(".managed-repo");
    match managed::ManagedFile::apply_version(&marker, CLI_VERSION) {
        Ok(_) => {
            let line = format!("{} is updated.", path.display());
            println!("{}", paint_outcome(&line, true, color));
            true
        }
        Err(error) => {
            let line = format!("{} could not be updated because:", path.display());
            println!("{}", paint_outcome(&line, false, color));
            println!("{}", paint_outcome(&format!("[{error}]"), false, color));
            false
        }
    }
}

struct Outdated {
    path: std::path::PathBuf,
    from: String,
}

fn outdated_repos(repos: &[std::path::PathBuf]) -> Vec<Outdated> {
    repos
        .iter()
        .filter_map(|path| {
            if !path.is_dir() {
                return None;
            }
            let file = managed::ManagedFile::read(&path.join(".managed-repo")).ok()?;
            if !managed::needs_update(&file, CLI_VERSION) {
                return None;
            }
            Some(Outdated {
                path: path.clone(),
                from: file.version,
            })
        })
        .collect()
}

fn missing_prompt(path: &std::path::Path) -> String {
    if path.is_dir() {
        format!("{} has no .managed-repo. Do you want to: ", path.display())
    } else {
        format!("{} was not found. Do you want to: ", path.display())
    }
}

fn update_prompt(path: &std::path::Path, from: &str, to: &str) -> String {
    format!(
        "{} needs a management update from {from} to {to}. Do you want to: ",
        path.display()
    )
}

fn update_paths(outdated: &[Outdated]) -> Vec<std::path::PathBuf> {
    outdated.iter().map(|item| item.path.clone()).collect()
}

fn drop_registered(path: &std::path::Path) -> Result<(), String> {
    let mut config = Config::load()?;
    if !config.remove(path) {
        return Err("not in the list".to_string());
    }
    config.save()
}

fn print_outcome(path: &std::path::Path, error: Option<&str>, color: bool) {
    let success = error.is_none();
    for line in outcome_lines(path, error) {
        println!("{}", paint_outcome(&line, success, color));
    }
}

fn outcome_lines(path: &std::path::Path, error: Option<&str>) -> Vec<String> {
    let text = path.display().to_string();
    if let Some(error) = error {
        vec![
            format!("{text} could not be managed because:"),
            format!("[{error}]"),
        ]
    } else {
        vec![format!("{text} is now managed by me.")]
    }
}

fn paint_outcome(text: &str, success: bool, color: bool) -> String {
    if !color {
        return text.to_string();
    }
    let code = if success { "\u{1b}[32m" } else { "\u{1b}[31m" };
    format!("{code}{text}\u{1b}[0m")
}

fn paint_update(text: &str, color: bool) -> String {
    if !color {
        return text.to_string();
    }
    format!("\u{1b}[93m{text}\u{1b}[0m")
}

fn paint_question(text: &str, color: bool) -> String {
    if !color {
        return text.to_string();
    }
    format!("\u{1b}[97m{text}\u{1b}[0m")
}

fn run_remove(target: Option<String>, color: bool) -> Result<(), String> {
    let config = Config::load()?;
    if config.repos.is_empty() {
        println!("No managed repositories.");
        if io::stdout().is_terminal() {
            println!();
        }
        return Ok(());
    }
    if let Some(target) = target {
        let path = crate::view::resolve(&target, &config.repos)?;
        let error = drop_registered(&path).err();
        for line in remove::lines(&path, Mode::ListOnly, error.as_deref()) {
            println!("{}", paint_outcome(&line, error.is_none(), color));
        }
        if io::stdout().is_terminal() {
            println!();
        }
        if error.is_some() {
            std::process::exit(1);
        }
        return Ok(());
    }
    let (mode, picks) = match menu::ask_remove(&config.repos, color)? {
        RemoveChoice::Cancel => {
            if io::stdout().is_terminal() {
                println!();
            }
            return Ok(());
        }
        RemoveChoice::ListOnly(picks) => (Mode::ListOnly, picks),
        RemoveChoice::ListAndFolder(picks) => (Mode::ListAndFolder, picks),
    };
    println!();
    let mut failed = false;
    remove::execute(&config.repos, &picks, mode, &Config::path(), |path, error| {
        for line in remove::lines(path, mode, error) {
            println!("{}", paint_outcome(&line, error.is_none(), color));
        }
        if error.is_some() {
            failed = true;
        }
    })?;
    if failed {
        if io::stdout().is_terminal() {
            println!();
        }
        trailing_blank();
        std::process::exit(1);
    }
    if io::stdout().is_terminal() {
        println!();
    }
    Ok(())
}

fn ask_scan(found: &scan::Discovery, color: bool) -> Result<Choice, String> {
    match menu::ask_outside(&found.outsiders, color)? {
        MenuChoice::Exit => Ok(Choice::Stop),
        MenuChoice::ManageAll => Ok(Choice::InitAll),
        MenuChoice::Picks(picks) => Ok(Choice::Pick(picks)),
    }
}

fn run_view(
    target: String,
    fetch: bool,
    quiet: bool,
    wrap: bool,
    max_col_width: Option<usize>,
    last_prompt: bool,
    color: bool,
) -> Result<(), String> {
    let config = Config::load()?;
    let path = crate::view::resolve(&target, &config.repos)?;
    if last_prompt {
        println!("{}", crate::view::stored_prompt(&path));
        if io::stdout().is_terminal() {
            println!();
        }
        return Ok(());
    }
    let (text, missing) = {
        let _dots = render::Dots::start();
        let missing = !path.join(".managed-repo").is_file();
        let template_in_use = crate::template::use_template(&config)?
            .as_ref()
            .and_then(|folder| crate::template::read_version(folder));
        let text = crate::view::render(
            &path,
            &crate::view::Input {
                fetch,
                wrap: wrap || max_col_width.is_some(),
                max_col_width,
                color,
                width: render::terminal_width(),
                template_in_use,
            },
        );
        (text, missing)
    };
    println!();
    print!("{text}");
    let ask = io::stdout().is_terminal() && !quiet;
    if !missing {
        let (proceed, updated) = review_updates(&outdated_repos(std::slice::from_ref(&path)), color, ask)?;
        let delivered = if proceed {
            review_template(&path, color, ask)?
        } else {
            false
        };
        print_management_prompt(&updated);
        if delivered {
            print_template_prompt(std::slice::from_ref(&path));
        }
    } else {
        review_missing(std::slice::from_ref(&path), color, ask)?;
    }
    // A ficha termina na última linha de conteúdo. No terminal, esta quebra é a linha em branco antes do prompt.
    if io::stdout().is_terminal() {
        println!();
    }
    Ok(())
}

fn attach_template(repos: &mut [crate::domain::ManagedRepo]) -> Result<(), String> {
    let config = Config::load()?;
    let Some(folder) = crate::template::use_template(&config)? else {
        return Ok(());
    };
    let Some(version) = crate::template::read_version(&folder) else {
        return Ok(());
    };
    for repo in repos {
        if matches!(repo.status, crate::domain::RepoStatus::NotFound) {
            continue;
        }
        repo.template = Some(crate::template::sigil(&crate::template::detect(&repo.path, &version)));
    }
    Ok(())
}

fn review_template(path: &std::path::Path, color: bool, ask: bool) -> Result<bool, String> {
    let config = Config::load()?;
    let Some(folder) = crate::template::use_template(&config)? else {
        return Ok(false);
    };
    let Some(version) = crate::template::read_version(&folder) else {
        return Ok(false);
    };
    if config.template_declined(path, &version) {
        return Ok(false);
    }
    let state = crate::template::detect(path, &version);
    let Some(prompt) = template_prompt(path, &state) else {
        return Ok(false);
    };
    if !ask {
        println!("{prompt}");
        return Ok(false);
    }
    println!();
    println!("{}", paint_question(&prompt, color));
    println!();
    let update_labels = menu::template_update_actions(1);
    let actions: Vec<&str> = if matches!(state, crate::template::State::Unused) {
        menu::TEMPLATE_IMPLEMENT_ACTIONS.to_vec()
    } else {
        update_labels.iter().map(String::as_str).collect()
    };
    match menu::ask_template(&actions, color)? {
        menu::TemplateChoice::Exit => Ok(false),
        menu::TemplateChoice::Decline => {
            crate::template::record_decline(&Config::path(), path, &version)?;
            Ok(false)
        }
        menu::TemplateChoice::Apply | menu::TemplateChoice::All => {
            println!();
            Ok(report_delivery(path, &folder, color)?)
        }
    }
}

fn template_prompt(path: &std::path::Path, state: &crate::template::State) -> Option<String> {
    let text = match state {
        crate::template::State::Behind { repo, available } => {
            format!("{} needs a template update from {repo} to {available}. Do you want to: ", path.display())
        }
        crate::template::State::Unversioned => {
            format!("{} seems to use the template without a version. Do you want to: ", path.display())
        }
        crate::template::State::Unused => {
            format!("{} does not use the template. Do you want to: ", path.display())
        }
        _ => return None,
    };
    Some(text)
}

fn report_delivery(repo: &std::path::Path, template: &std::path::Path, color: bool) -> Result<bool, String> {
    match crate::template::deliver(repo, template) {
        Ok(version) => {
            crate::template::clear_decline(&Config::path(), repo)?;
            let line = format!("{} received the template {version} in .repols/template.", repo.display());
            println!("{}", paint_outcome(&line, true, color));
            Ok(true)
        }
        Err(error) => {
            let line = format!("{} could not receive the template because:", repo.display());
            println!("{}", paint_outcome(&line, false, color));
            println!("{}", paint_outcome(&format!("[{error}]"), false, color));
            Ok(false)
        }
    }
}

fn run_template(pull: bool, quiet: bool, action: Option<TemplateCommand>, color: bool) -> Result<(), String> {
    if pull && action.is_some() {
        return Err("--pull applies to `repols template` without install, update or path".to_string());
    }
    match action {
        Some(TemplateCommand::Install { repo }) => deliver_named(&repo, crate::template::Purpose::Install, color),
        Some(TemplateCommand::Update { repo, all, quiet, force }) => {
            update_template(repo, all, quiet, force, color)
        }
        Some(TemplateCommand::Path { dir, copy, reference, default, quiet: path_quiet }) => {
            run_template_path(dir, copy, reference, default, quiet || path_quiet, color)
        }
        None => show_template(pull, quiet, color),
    }
}

fn reject_path_flags(dir: &Option<String>, copy: bool, reference: bool, default: bool) -> Result<(), String> {
    if copy && reference {
        return Err("--copy and --reference cannot be used together".to_string());
    }
    if default && (dir.is_some() || copy || reference) {
        return Err("--default applies to `repols template path` without a folder".to_string());
    }
    if !default && dir.is_none() {
        return Err("template path requires a folder or --default".to_string());
    }
    Ok(())
}

fn run_template_path(
    dir: Option<String>,
    copy: bool,
    reference: bool,
    default: bool,
    quiet: bool,
    color: bool,
) -> Result<(), String> {
    reject_path_flags(&dir, copy, reference, default)?;
    if default {
        crate::template::clear_template_path(&Config::path())?;
        return show_template(false, quiet, color);
    }
    let dest = folder_path(dir.as_deref().unwrap_or(""));
    let config = Config::load()?;
    let source = crate::template::use_template(&config)?;
    let mode = if copy {
        crate::template::PathMode::Copy
    } else if reference {
        crate::template::PathMode::Reference
    } else {
        crate::template::PathMode::Passive
    };
    match crate::template::plan_path(source.as_deref(), &dest, mode) {
        crate::template::PathPlan::Save => save_template_at(&dest, color),
        crate::template::PathPlan::Copy => {
            let source = source.ok_or_else(|| "template not found".to_string())?;
            crate::template::copy_tree(&source, &dest)?;
            save_template_at(&dest, color)
        }
        crate::template::PathPlan::Ask => {
            if !(io::stdout().is_terminal() && !quiet) {
                return Err("template path with --quiet requires --copy".to_string());
            }
            let prompt = format!("{} does not match the template. Do you want to: ", dest.display());
            println!();
            println!("{}", paint_question(&prompt, color));
            println!();
            if matches!(menu::ask_path(color)?, menu::PathChoice::Replace) {
                let source = source.ok_or_else(|| "template not found".to_string())?;
                crate::template::copy_tree(&source, &dest)?;
                save_template_at(&dest, color)
            } else {
                Ok(())
            }
        }
        crate::template::PathPlan::NotFound => Err(format!("{} was not found.", dest.display())),
        crate::template::PathPlan::Mismatch => Err(format!("{} does not match the template.", dest.display())),
        crate::template::PathPlan::NoSource => Err("template not found".to_string()),
    }
}

fn save_template_at(dest: &std::path::Path, color: bool) -> Result<(), String> {
    crate::template::drop_license(dest)?;
    crate::template::write_template_path(&Config::path(), dest)?;
    println!("{}", paint_outcome(&format!("The template is at {}.", dest.display()), true, color));
    Ok(())
}

fn folder_path(text: &str) -> std::path::PathBuf {
    let path = std::path::PathBuf::from(text);
    let path = if path.is_absolute() {
        path
    } else {
        std::env::current_dir().map(|dir| dir.join(&path)).unwrap_or(path)
    };
    crate::config::plain_path(path)
}

fn show_template(pull_now: bool, quiet: bool, color: bool) -> Result<(), String> {
    let config = Config::load()?;
    let Some(folder) = crate::template::use_template(&config)? else {
        println!("template not found");
        return Ok(());
    };
    if pull_now {
        if let Err(error) = crate::template::pull(&folder) {
            println!("{}", paint_outcome("The template could not be pulled because:", false, color));
            println!("{}", paint_outcome(&format!("[{error}]"), false, color));
        }
    }
    let info = crate::template::info(&folder);
    println!("Template: {}", info.path.display());
    println!("Version: {}", info.version.as_deref().unwrap_or("unknown"));
    println!("Commit: {}", info.short.as_deref().unwrap_or("none"));
    println!("Remote: {}", info.remote.as_deref().unwrap_or("none"));
    if info.version_lag {
        println!("{}", paint_update("The template changed and the version did not.", color));
    }
    if info.dirty {
        println!("{}", paint_update("The template tree is dirty.", color));
    }
    let remote = match crate::template::remote_head(&folder) {
        Ok(head) => head,
        Err(error) => {
            println!("{}", paint_update(&format!("The remote could not be checked because: {error}"), color));
            None
        }
    };
    let newer = matches!((&info.head, &remote), (Some(local), Some(remote)) if local != remote);
    let ask = io::stdout().is_terminal() && !quiet;
    if newer && !pull_now {
        let prompt = "The template has a new version on the remote. Do you want to: ";
        if ask {
            println!();
            println!("{}", paint_question(prompt, color));
            println!();
            if matches!(menu::ask_pull(color)?, menu::PullChoice::Pull) {
                match crate::template::pull(&folder) {
                    Ok(()) => {
                        let again = crate::template::info(&folder);
                        let version = again.version.as_deref().unwrap_or("unknown");
                        println!("{}", paint_outcome(&format!("The template is at {version}."), true, color));
                        if let Some(head) = again.head {
                            crate::template::remember_head(&Config::path(), &head)?;
                        }
                        return Ok(());
                    }
                    Err(error) => {
                        println!("{}", paint_outcome("The template could not be pulled because:", false, color));
                        println!("{}", paint_outcome(&format!("[{error}]"), false, color));
                    }
                }
            }
        } else {
            println!("{}", paint_update("The template has a new version on the remote.", color));
        }
    }
    if let Some(head) = info.head {
        crate::template::remember_head(&Config::path(), &head)?;
    }
    Ok(())
}

fn deliver_named(target: &str, purpose: crate::template::Purpose, color: bool) -> Result<(), String> {
    let config = Config::load()?;
    let folder = crate::template::use_template(&config)?.ok_or_else(|| "template not found".to_string())?;
    let repo = crate::view::resolve(target, &config.repos)?;
    if !repo.is_dir() {
        return Err(format!("{} was not found.", repo.display()));
    }
    let version = crate::template::read_version(&folder).ok_or_else(|| "the template has no .template-version".to_string())?;
    let state = crate::template::detect(&repo, &version);
    if let Some(reason) = crate::template::reject_purpose(&state, purpose) {
        return Err(reason.to_string());
    }
    if !report_delivery(&repo, &folder, color)? {
        trailing_blank();
        std::process::exit(1);
    }
    print_template_prompt(std::slice::from_ref(&repo));
    Ok(())
}

fn update_template(
    repo: Option<String>,
    all: bool,
    quiet: bool,
    force: bool,
    color: bool,
) -> Result<(), String> {
    if repo.is_some() && all {
        return Err("pass a repository or --all, not both".to_string());
    }
    if repo.is_none() && !all {
        return Err("pass a repository or --all".to_string());
    }
    if let Some(repo) = repo {
        return deliver_named(&repo, crate::template::Purpose::Update, color);
    }
    let ask = io::stdout().is_terminal() && !quiet;
    if !ask && !force {
        return Err("template update with --quiet requires --force".to_string());
    }
    let config = Config::load()?;
    let folder = crate::template::use_template(&config)?.ok_or_else(|| "template not found".to_string())?;
    let version = crate::template::read_version(&folder).ok_or_else(|| "the template has no .template-version".to_string())?;
    let mut failed = false;
    let mut considered = false;
    let mut delivered = Vec::new();
    let mut pending = Vec::new();
    for path in &config.repos {
        if !path.is_dir() {
            continue;
        }
        let state = crate::template::detect(path, &version);
        if !matches!(state, crate::template::State::Behind { .. }) {
            continue;
        }
        considered = true;
        if config.template_declined(path, &version) {
            println!("SKIP {}", path.display());
            continue;
        }
        pending.push(path.clone());
    }
    if ask {
        let mut index = 0;
        while index < pending.len() {
            let path = pending[index].clone();
            let state = crate::template::detect(&path, &version);
            let Some(prompt) = template_prompt(&path, &state) else {
                index += 1;
                continue;
            };
            println!();
            println!("{}", paint_question(&prompt, color));
            println!();
            match menu::ask_update(pending.len() - index, color)? {
                UpdateChoice::Exit => {
                    print_template_prompt(&delivered);
                    return Ok(());
                }
                UpdateChoice::Skip => index += 1,
                UpdateChoice::Update => {
                    println!();
                    if report_delivery(&path, &folder, color)? {
                        delivered.push(path);
                    } else {
                        failed = true;
                    }
                    index += 1;
                }
                UpdateChoice::All => {
                    for path in &pending[index..] {
                        println!();
                        if report_delivery(path, &folder, color)? {
                            delivered.push(path.clone());
                        } else {
                            failed = true;
                        }
                    }
                    break;
                }
            }
        }
    } else {
        for path in &pending {
            if report_delivery(path, &folder, color)? {
                delivered.push(path.clone());
            } else {
                failed = true;
            }
        }
    }
    print_template_prompt(&delivered);
    if !considered {
        println!("No repository needs a template update.");
    }
    if failed {
        trailing_blank();
        std::process::exit(1);
    }
    Ok(())
}

fn run_update(path: Option<String>, all: bool, quiet: bool, force: bool, color: bool) -> Result<(), String> {
    let selected = update::select_paths(path.as_deref().map(std::path::Path::new), all, &Config::path())?;
    let plans = update::plan(&selected, crate::domain::CLI_VERSION)?;
    if plans.is_empty() {
        println!("No .managed-repo needs an update.");
        return Ok(());
    }
    for plan in &plans {
        println!("{}: {} -> {}", plan.path.display(), plan.from, plan.to);
        if plan.fresh {
            println!("This file was not implemented. The update replaces .managed-repo.");
        }
    }
    if plans.iter().any(|plan| !plan.fresh) {
        println!("Section 2 stays where the file was already implemented. Section 1 becomes:");
    } else {
        println!("Section 1 becomes:");
    }
    println!("{COMPAT_RULES}");
    let confirmed = if force {
        true
    } else if quiet {
        return Err("update with --quiet requires --force".to_string());
    } else {
        ask_confirm(color)?
    };
    if !confirmed {
        println!("SKIP");
        return Ok(());
    }
    update::apply(&plans, crate::domain::CLI_VERSION)?;
    println!("OK");
    print_management_prompt(&plans.iter().map(|plan| plan.path.clone()).collect::<Vec<_>>());
    Ok(())
}

fn print_management_prompt(updated: &[std::path::PathBuf]) {
    if updated.is_empty() {
        return;
    }
    println!();
    println!("{}", management_ai_prompt());
}

fn print_template_prompt(delivered: &[std::path::PathBuf]) {
    if delivered.is_empty() {
        return;
    }
    println!();
    println!("{}", template_ai_prompt());
}

fn management_ai_prompt() -> String {
    "\
Copy this prompt into the AI of each updated repository:

Read AGENTS.md and .managed-repo at the root. Follow the rules in .managed-repo. Read observacao and do not edit it. Fill every empty field. Write llm as the model that answered the user's prompt. If the user chose auto, write the model that actually answered, not the word auto. When you finish implementing this file, set implemented to true. Do not set it back to false. Set implemented_version to the same value as version. Show what you will change and apply only after a yes."
        .to_string()
}

fn template_ai_prompt() -> String {
    "\
Copy this prompt into the AI of each repository that received the template:

Read AGENTS.md and .managed-repo. The template is in .repols/template. Read the sections of .repols/template/template-changes.md above template_version. Compare them with this repository, show what you will change, and apply only after a yes. Copy a missing file whole. Merge a file this repository already has. Strip exactly one leading _ from the name. On a conflict, the local rule of this repository wins, and you ask. You know whether this repository is new or already has end product you created. If it is new, new product belongs in core/. If it already has end product, decide what of the existing content moves to core/. Do not move or alter child repositories (folders with their own .git); treat them as autonomous unless the user explicitly asks to move them. Update the folder and file references those moves require, in the objects you move and in the objects you leave in place. Show that plan and apply it only after a yes. When finished, write template_version and commit it together with .repols/template. Then run scripts/validation/validate-structure.ps1 or scripts/validation/validate-structure.sh."
        .to_string()
}

fn ask_confirm(color: bool) -> Result<bool, String> {
    loop {
        println!("{}", paint_question("Update the rules? 1 = yes, 0 = no. Enter = 0.", color));
        if let Some(answer) = update::parse_confirm(&read_line()?) {
            return Ok(answer);
        }
        println!("Invalid option. Type 1 or 0.");
    }
}

fn read_line() -> Result<String, String> {
    let mut line = String::new();
    io::stdin().read_line(&mut line).map_err(|e| format!("read answer: {e}"))?;
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_args_parses_as_help_path() {
        let cli = Cli::try_parse_from(["repols"]).unwrap();
        assert!(cli.command.is_none());
    }

    #[test]
    fn help_text_names_the_subcommands() {
        let help = Cli::command().render_help().to_string();
        assert!(help.contains("list"));
        assert!(help.contains("init"));
        assert!(help.contains("scan"));
        assert!(help.contains("update"));
        assert!(help.contains("remove"));
        assert!(help.contains("template"));
        assert!(help.contains("view"));
        assert!(help.contains("open"));
        assert!(help.contains("show"));
        assert!(help.contains("repo"));
        assert!(help.contains("--no-color"));
        assert!(help.ends_with('\n'));
        assert!(!help.ends_with("\n\n"));
    }

    #[test]
    fn the_ai_prompts_name_the_rules_once() {
        let management = management_ai_prompt();
        assert!(management.contains("each updated repository"));
        assert!(!management.contains(r"D:\proj\mayte"));
        assert!(management.contains("set implemented to true"));
        assert!(management.contains("implemented_version"));
        assert!(management.contains("do not edit it"));
        assert!(management.contains("Write llm as the model that answered the user's prompt."));
        assert!(management.contains("not the word auto"));
        let template = template_ai_prompt();
        assert!(template.contains("each repository that received the template"));
        assert!(template.contains("template-changes.md"));
        assert!(template.contains("Strip exactly one leading _"));
        assert!(template.contains("end product you created"));
        assert!(template.contains("Do not move or alter child repositories"));
        assert!(template.contains("objects you leave in place"));
        assert!(template.contains("validate-structure.ps1"));
        assert_eq!(management.matches("Copy this prompt").count(), 1);
    }

    #[test]
    fn open_parses_the_default_the_repo_and_the_tool() {
        let saved = Cli::try_parse_from(["repols", "open", "--default", "cursor"]).unwrap();
        match saved.command {
            Some(Command::Open { default, path, tool_or_repo, repo }) => {
                assert_eq!(default.as_deref(), Some("cursor"));
                assert!(path.is_none());
                assert!(tool_or_repo.is_none());
                assert!(repo.is_none());
            }
            other => panic!("open esperado, veio {other:?}"),
        }
        let repo = Cli::try_parse_from(["repols", "open", "mayte"]).unwrap();
        match repo.command {
            Some(Command::Open { default, path, tool_or_repo, repo }) => {
                assert!(default.is_none());
                assert!(path.is_none());
                assert_eq!(tool_or_repo.as_deref(), Some("mayte"));
                assert!(repo.is_none());
            }
            other => panic!("open esperado, veio {other:?}"),
        }
        let once = Cli::try_parse_from(["repols", "open", "code", "mayte"]).unwrap();
        match once.command {
            Some(Command::Open { default, path, tool_or_repo, repo }) => {
                assert!(default.is_none());
                assert!(path.is_none());
                assert_eq!(tool_or_repo.as_deref(), Some("code"));
                assert_eq!(repo.as_deref(), Some("mayte"));
            }
            other => panic!("open esperado, veio {other:?}"),
        }
        let pointed = Cli::try_parse_from(["repols", "open", "cursor", "--path", r"D:\app\dev\cursor\resources\app\bin\cursor.cmd"]).unwrap();
        match pointed.command {
            Some(Command::Open { default, path, tool_or_repo, repo }) => {
                assert!(default.is_none());
                assert_eq!(path.as_deref(), Some(r"D:\app\dev\cursor\resources\app\bin\cursor.cmd"));
                assert_eq!(tool_or_repo.as_deref(), Some("cursor"));
                assert!(repo.is_none());
            }
            other => panic!("open esperado, veio {other:?}"),
        }
    }

    #[test]
    fn no_color_works_before_and_after_the_command() {
        let before = Cli::try_parse_from(["repols", "--no-color", "list"]).unwrap();
        assert!(before.no_color);
        let after = Cli::try_parse_from(["repols", "list", "--no-color"]).unwrap();
        assert!(after.no_color);
        let plain = Cli::try_parse_from(["repols", "list"]).unwrap();
        assert!(!plain.no_color);
    }

    #[test]
    fn list_is_offline_and_sorts_by_updated_unless_asked() {
        let cli = Cli::try_parse_from(["repols", "list"]).unwrap();
        match cli.command {
            Some(Command::List { fetch, sort }) => {
                assert!(!fetch);
                assert_eq!(sort, "updated");
            }
            other => panic!("list esperado, veio {other:?}"),
        }
        let cli = Cli::try_parse_from(["repols", "list", "--fetch", "--sort", "name,status"]).unwrap();
        match cli.command {
            Some(Command::List { fetch, sort }) => {
                assert!(fetch);
                assert_eq!(sort, "name,status");
            }
            other => panic!("list esperado, veio {other:?}"),
        }
    }

    #[test]
    fn outcome_is_green_on_success_and_red_on_failure() {
        let path = std::path::Path::new(r"D:\proj\cast");
        let ok = outcome_lines(path, None);
        assert_eq!(ok, vec![r"D:\proj\cast is now managed by me."]);
        let painted = paint_outcome(&ok[0], true, true);
        assert!(painted.contains("\u{1b}[32m"));
        let fail = outcome_lines(path, Some("not a folder"));
        assert_eq!(
            fail,
            vec![
                r"D:\proj\cast could not be managed because:".to_string(),
                "[not a folder]".to_string(),
            ]
        );
        assert!(paint_outcome(&fail[0], false, true).contains("\u{1b}[31m"));
        assert!(paint_outcome(&fail[1], false, true).contains("\u{1b}[31m"));
        assert_eq!(paint_outcome(&ok[0], true, false), ok[0]);
    }

    #[test]
    fn a_missing_repo_is_asked_in_bright_white() {
        let path = std::path::Path::new(r"D:\proj\gone");
        let line = missing_prompt(path);
        assert_eq!(line, r"D:\proj\gone was not found. Do you want to: ");
        let painted = paint_question(&line, true);
        assert!(painted.contains("\u{1b}[97m"));
        assert_eq!(paint_question(&line, false), line);
    }

    #[test]
    fn a_folder_without_managed_repo_is_asked_as_having_no_managed_repo() {
        let dir = tempfile::tempdir().unwrap();
        let line = missing_prompt(dir.path());
        assert_eq!(
            line,
            format!("{} has no .managed-repo. Do you want to: ", dir.path().display())
        );
    }

    #[test]
    fn remove_parses_optional_target() {
        let without = Cli::try_parse_from(["repols", "remove"]).unwrap();
        assert!(matches!(without.command, Some(Command::Remove { target: None })));

        let with_target = Cli::try_parse_from(["repols", "remove", r"D:\proj\mayte\api"]).unwrap();
        match with_target.command {
            Some(Command::Remove { target: Some(target) }) => {
                assert_eq!(target, r"D:\proj\mayte\api");
            }
            other => panic!("remove esperado, veio {other:?}"),
        }
    }

    #[test]
    fn an_outdated_repo_is_asked_in_bright_white() {
        let path = std::path::Path::new(r"D:\proj\old");
        let line = update_prompt(path, "0.1.0", "0.2.0");
        assert_eq!(
            line,
            r"D:\proj\old needs a management update from 0.1.0 to 0.2.0. Do you want to: "
        );
        let painted = paint_question(&line, true);
        assert!(painted.contains("\u{1b}[97m"));
        assert_eq!(paint_question(&line, false), line);
    }

    #[test]
    fn view_aliases_and_flags_parse() {
        for name in ["view", "show", "repo"] {
            let cli = Cli::try_parse_from(["repols", name, "repols", "--fetch", "--quiet", "--wrap"]).unwrap();
            match cli.command {
                Some(Command::View { target, fetch, quiet, wrap, max_col_width, last_prompt }) => {
                    assert_eq!(target, "repols");
                    assert!(fetch && quiet && wrap);
                    assert!(max_col_width.is_none());
                    assert!(!last_prompt);
                }
                other => panic!("{name} esperado, veio {other:?}"),
            }
        }
        let full = Cli::try_parse_from(["repols", "view", "repols", "--last-prompt"]).unwrap();
        match full.command {
            Some(Command::View { last_prompt, .. }) => assert!(last_prompt),
            other => panic!("view esperado, veio {other:?}"),
        }
        let cli = Cli::try_parse_from(["repols", "view", "repols", "--max-col-width", "40"]).unwrap();
        match cli.command {
            Some(Command::View { wrap, max_col_width, .. }) => {
                assert!(!wrap);
                assert_eq!(max_col_width, Some(40));
            }
            other => panic!("view esperado, veio {other:?}"),
        }
    }

    #[test]
    fn template_commands_parse() {
        let cli = Cli::try_parse_from(["repols", "template", "--pull", "--quiet"]).unwrap();
        match cli.command {
            Some(Command::Template { pull, quiet, action }) => {
                assert!(pull && quiet);
                assert!(action.is_none());
            }
            other => panic!("template esperado, veio {other:?}"),
        }
        let cli = Cli::try_parse_from(["repols", "template", "install", "cast"]).unwrap();
        match cli.command {
            Some(Command::Template { action: Some(TemplateCommand::Install { repo }), .. }) => {
                assert_eq!(repo, "cast");
            }
            other => panic!("install esperado, veio {other:?}"),
        }
        let cli = Cli::try_parse_from(["repols", "template", "update", "--all", "--quiet", "--force"]).unwrap();
        match cli.command {
            Some(Command::Template { action: Some(TemplateCommand::Update { repo, all, quiet, force }), .. }) => {
                assert!(repo.is_none() && all && quiet && force);
            }
            other => panic!("update esperado, veio {other:?}"),
        }
        let cli = Cli::try_parse_from(["repols", "template", "path", r"D:\repos\template", "--reference"]).unwrap();
        match cli.command {
            Some(Command::Template { action: Some(TemplateCommand::Path { dir, copy, reference, default, quiet }), .. }) => {
                assert_eq!(dir.as_deref(), Some(r"D:\repos\template"));
                assert!(!copy && reference && !default && !quiet);
            }
            other => panic!("path esperado, veio {other:?}"),
        }
        let err = run_template(
            true,
            false,
            Some(TemplateCommand::Path {
                dir: Some("a".into()),
                copy: false,
                reference: false,
                default: false,
                quiet: false,
            }),
            false,
        )
        .unwrap_err();
        assert_eq!(err, "--pull applies to `repols template` without install, update or path");
        assert_eq!(
            reject_path_flags(&Some("a".into()), true, true, false).unwrap_err(),
            "--copy and --reference cannot be used together"
        );
        assert_eq!(
            reject_path_flags(&Some("a".into()), false, false, true).unwrap_err(),
            "--default applies to `repols template path` without a folder"
        );
        assert_eq!(
            reject_path_flags(&None, true, false, true).unwrap_err(),
            "--default applies to `repols template path` without a folder"
        );
        assert_eq!(
            reject_path_flags(&None, false, false, false).unwrap_err(),
            "template path requires a folder or --default"
        );
        assert!(reject_path_flags(&None, false, false, true).is_ok());
    }

    #[test]
    fn template_prompts_name_the_state() {
        let path = std::path::Path::new(r"D:\proj\cast");
        let behind = crate::template::State::Behind { repo: "1.1.0".into(), available: "1.2.0".into() };
        assert_eq!(
            template_prompt(path, &behind).unwrap(),
            r"D:\proj\cast needs a template update from 1.1.0 to 1.2.0. Do you want to: "
        );
        assert!(template_prompt(path, &crate::template::State::Unversioned).unwrap().contains("without a version"));
        assert!(template_prompt(path, &crate::template::State::Unused).unwrap().contains("does not use"));
        assert!(template_prompt(path, &crate::template::State::Current { version: "1.2.0".into() }).is_none());
    }
}
