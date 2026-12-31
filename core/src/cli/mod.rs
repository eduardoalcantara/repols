//! CLI. Sem parâmetros, mostra a ajuda e sai 0.

use std::io::{self, IsTerminal};

use clap::{CommandFactory, Parser, Subcommand};

use crate::collect::{self, load_all};
use crate::config::Config;
use crate::domain::CLI_VERSION;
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
    /// Installs repols into this folder without asking.
    #[arg(long, global = true, value_name = "PATH")]
    pub install_path: Option<String>,
    /// Installs git during the first install, without asking.
    #[arg(long, global = true)]
    pub install_git: bool,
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
        /// Order: updated, name, status, category. Several fields separated by a comma.
        #[arg(long, value_name = "FIELDS", default_value = "updated")]
        sort: String,
        /// Shows only repositories of this registered category.
        #[arg(long, value_name = "NAME")]
        category: Option<String>,
    },
    /// Creates .managed-repo and registers the repository.
    Init {
        path: Option<String>,
        /// Installs the template, or updates it when this repository already has a version.
        #[arg(long, conflicts_with = "no_template")]
        template: bool,
        /// Does not install or update the template.
        #[arg(long)]
        no_template: bool,
        /// Creates .git in this folder.
        #[arg(long, conflicts_with = "no_git")]
        git: bool,
        /// Leaves the folder without .git.
        #[arg(long)]
        no_git: bool,
        /// Writes this registered category on the new file.
        #[arg(long, value_name = "NAME")]
        category: Option<String>,
    },
    /// Lists registered categories, or records one.
    Category {
        /// Registered category whose folder changes.
        name: Option<String>,
        /// New folder of the category.
        #[arg(long, value_name = "FOLDER")]
        path: Option<String>,
        #[command(subcommand)]
        action: Option<CategoryCommand>,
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
        target: Option<String>,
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
        /// Runs the editor with elevated privileges (as administrator).
        #[arg(long, short = 'a')]
        admin: bool,
        /// A repository, or a tool when a repository follows.
        tool_or_repo: Option<String>,
        /// Repository, when the previous argument is the tool.
        repo: Option<String>,
    },
    /// Opens the repository folder in a new Explorer window.
    Browse {
        /// Name or path of the repository.
        target: Option<String>,
    },
    /// Saves the user note of a managed repository.
    Note {
        /// Name or path of the repository.
        target: Option<String>,
        /// Note text. Without it, asks.
        text: Vec<String>,
        /// Deletes the user note.
        #[arg(long)]
        clear: bool,
        /// Does not ask. Without text, prints the current note.
        #[arg(long)]
        quiet: bool,
    },
    /// Sets the language of repols.
    Lang {
        /// en or pt-br. Without it, asks.
        code: Option<String>,
    },
    /// Lists archived repositories, or moves one to the archive folder.
    Archive {
        /// Name or path of the repository.
        target: Option<String>,
        /// Sets or changes the archive folder.
        #[arg(long, value_name = "FOLDER", num_args = 0..=1, default_missing_value = "")]
        path: Option<String>,
        /// Restores the repository to its original path.
        #[arg(long)]
        unarchive: bool,
        /// Does not ask.
        #[arg(long)]
        quiet: bool,
        /// Archives or restores without asking.
        #[arg(long)]
        force: bool,
    },
    /// Copies a managed repository to a backup folder.
    Backup {
        /// Name or path of the repository.
        target: Option<String>,
        /// Sets or changes the backup folder.
        #[arg(long, value_name = "FOLDER")]
        path: Option<String>,
        /// Updates every configured backup that is not paused.
        #[arg(long)]
        all: bool,
        /// Removes the backup configuration.
        #[arg(long)]
        unregister: bool,
        /// Pauses this backup.
        #[arg(long)]
        pause: bool,
        /// Resumes this backup.
        #[arg(long = "continue")]
        resume: bool,
        /// Configures backup for child repositories.
        #[arg(long)]
        include_children: bool,
        /// Does not configure child repositories.
        #[arg(long)]
        no_include_children: bool,
        /// Deletes destination files that left the source.
        #[arg(long)]
        delete_missing: bool,
        /// Keeps destination files that left the source.
        #[arg(long)]
        no_delete_missing: bool,
        /// Does not ask.
        #[arg(long)]
        quiet: bool,
        /// With --quiet, registers a new child with the filled path.
        #[arg(long)]
        force: bool,
        #[command(subcommand)]
        action: Option<BackupCommand>,
    },
    /// Runs the local release script of a managed repository.
    Release {
        /// Name or path of the repository.
        target: Option<String>,
        /// Sets or changes the common release folder.
        #[arg(long, value_name = "FOLDER")]
        path: Option<String>,
        /// Does not ask.
        #[arg(long)]
        quiet: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum CategoryCommand {
    /// Registers a category and its folder.
    Add {
        /// Category name.
        cat: String,
        /// Folder of the category.
        path: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum BackupCommand {
    /// Turns the Windows lock schedule on or off.
    Schedule {
        /// on or off.
        state: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum TemplateCommand {
    /// Delivers the template to a repository that has no template version.
    Install {
        /// Name or path of the repository.
        repo: Option<String>,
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

/// Fim da execução. Sempre imprime uma linha em branco.
pub fn trailing_blank() {
    println!();
}

pub fn run() -> Result<(), String> {
    crate::bootstrap::install_if_loose()?;
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            let no_color = std::env::args().any(|arg| arg == "--no-color");
            let color = use_color(no_color);
            if resolve_lang(None, color)?.is_none() {
                return Ok(());
            }
            match err.kind() {
                clap::error::ErrorKind::DisplayHelp => {
                    render::print_opening(no_color);
                    render::leading_blank();
                    print!("{}", localized_help_for_args(std::env::args()));
                    return Ok(());
                }
                clap::error::ErrorKind::DisplayVersion => {
                    render::print_opening(no_color);
                    render::begin_body();
                    println!("repols {CLI_VERSION}");
                    return Ok(());
                }
                _ => {
                    render::print_opening(no_color);
                    return Err(localized_clap_error(&err));
                }
            }
        }
    };
    let color = use_color(cli.no_color);
    match resolve_lang(cli.command.as_ref(), color) {
        Ok(None) => return Ok(()),
        Ok(Some(_)) => {}
        Err(err) => {
            render::print_opening(cli.no_color);
            return Err(err);
        }
    }
    render::print_opening(cli.no_color);
    match cli.command {
        None => {
            render::begin_body();
            print!("{}", localized_help());
            Ok(())
        }
        Some(Command::Lang { .. }) => {
            render::begin_body();
            println!("{}", render::paint_info(&crate::text::language_set(crate::text::lang().code()), color));
            Ok(())
        }
        Some(Command::List { fetch, sort, category }) => {
            render::begin_body();
            let (mut repos, missing, outdated) = {
                let _dots = render::Dots::start();
                let config = Config::load()?;
                if let Some(name) = category.as_deref() {
                    crate::category::require_registered(name, &config)?;
                }
                let live = config.live_repos();
                let missing: Vec<_> = live.iter().filter(|path| !path.join(".managed-repo").is_file()).cloned().collect();
                let outdated = outdated_repos(&live);
                let present: Vec<_> = live.iter().filter(|path| path.join(".managed-repo").is_file()).cloned().collect();
                let mut repos = load_all(&present, fetch);
                repos.extend(missing.iter().map(|path| collect::not_found(path)));
                if let Some(name) = category.as_deref() {
                    repos.retain(|repo| repo.category == name);
                }
                attach_template(&mut repos)?;
                attach_backup(&mut repos, &config);
                (repos, missing, outdated)
            };
            render::sort_repos(&mut repos, &sort);
            let layout = Layout {
                width: render::terminal_width(),
                color,
                show_drive: cfg!(windows),
            };
            if render::sorts_by_category(&sort) {
                print!("{}", render::render_grouped(&repos, layout, &update_paths(&outdated)));
            } else {
                print!("{}", render::render_marked(&repos, layout, &update_paths(&outdated)));
            }
            let archived = Config::load().map(|config| crate::archive::archived_count(&config)).unwrap_or(0);
            if archived > 0 {
                println!("{}", render::paint_info(&crate::text::archive_hidden(archived), color));
            }
            let ask = io::stdout().is_terminal();
            if review_missing(&missing, color, ask)? {
                let (_proceed, updated) = review_updates(&outdated, color, ask)?;
                print_management_prompt(&updated);
            }
            Ok(())
        }
        Some(Command::Init { path, template, no_template, git, no_git, category }) => {
            let path = init_folder(path)?;
            run_init(&path, git, no_git, template, no_template, category.as_deref(), color)
        }
        Some(Command::Category { name, path, action }) => {
            render::begin_body();
            let add = match action {
                Some(CategoryCommand::Add { cat, path }) => Some((cat, path)),
                None => None,
            };
            crate::category::run(
                add.as_ref().map(|(cat, path)| (cat.as_str(), path.as_str())),
                name.as_deref(),
                path.as_deref(),
                &Config::path(),
            )
        }
        Some(Command::Scan { path, quiet, force }) => run_scan(path, quiet, force, color),
        Some(Command::Update { path, all, quiet, force }) => run_update(path, all, quiet, force, color),
        Some(Command::Remove { target }) => run_remove(target, color),
        Some(Command::View { target, fetch, quiet, wrap, max_col_width, last_prompt }) => {
            run_view(target, fetch, quiet, wrap, max_col_width, last_prompt, color)
        }
        Some(Command::Template { pull, quiet, action }) => run_template(pull, quiet, action, color),
        Some(Command::Open { default, path, admin, tool_or_repo, repo }) => {
            let args = [tool_or_repo, repo].into_iter().flatten().collect::<Vec<_>>();
            crate::open::run(default.as_deref(), path.as_deref(), admin, &args, &Config::path())
        }
        Some(Command::Browse { target }) => {
            let target = required_repo(target)?;
            crate::browse::run(&target, &Config::path())
        }
        Some(Command::Note { target, text, clear, quiet }) => {
            let target = required_repo(target)?;
            crate::note::run(&target, &text, clear, quiet, color, &Config::path())
        }
        Some(Command::Archive { target, path, unarchive, quiet, force }) => {
            run_archive(target, path, unarchive, quiet, force, color)
        }
        Some(Command::Backup {
            target,
            path,
            all,
            unregister,
            pause,
            resume,
            include_children,
            no_include_children,
            delete_missing,
            no_delete_missing,
            quiet,
            force,
            action,
        }) => run_backup(
            target,
            path,
            all,
            unregister,
            pause,
            resume,
            include_children,
            no_include_children,
            delete_missing,
            no_delete_missing,
            quiet,
            force,
            action,
            color,
        ),
        Some(Command::Release { target, path, quiet }) => run_release(target, path, quiet, color),
    }
}

fn use_color(no_color: bool) -> bool {
    render::color_enabled(no_color || std::env::var_os("NO_COLOR").is_some(), io::stdout().is_terminal())
}

/// `None` cancela a pergunta de idioma sem gravar.
fn resolve_lang(command: Option<&Command>, color: bool) -> Result<Option<crate::text::Lang>, String> {
    let mut config = Config::load()?;
    if let Some(existing) = config.lang.as_deref().and_then(crate::text::Lang::parse) {
        crate::text::set_lang(existing);
    }
    if let Some(Command::Lang { code: Some(code) }) = command {
        let lang = crate::text::Lang::parse(code).ok_or_else(|| crate::text::unknown_lang(code))?;
        config.lang = Some(lang.code().to_string());
        config.save()?;
        crate::text::set_lang(lang);
        return Ok(Some(lang));
    }
    if let Some(Command::Lang { code: None }) = command {
        return ask_and_save_lang(&mut config, color);
    }
    if let Some(lang) = config.lang.as_deref().and_then(crate::text::Lang::parse) {
        crate::text::set_lang(lang);
        return Ok(Some(lang));
    }
    if !io::stdout().is_terminal() {
        crate::text::set_lang(crate::text::Lang::En);
        return Ok(Some(crate::text::Lang::En));
    }
    ask_and_save_lang(&mut config, color)
}

fn ask_and_save_lang(config: &mut Config, color: bool) -> Result<Option<crate::text::Lang>, String> {
    if !io::stdout().is_terminal() {
        return Err(crate::text::lang_required().to_string());
    }
    render::leading_blank();
    println!("{}", paint_question(&crate::text::language_question(), color));
    let Some(lang) = menu::ask_lang(color)? else {
        return Ok(None);
    };
    config.lang = Some(lang.code().to_string());
    config.save()?;
    crate::text::set_lang(lang);
    Ok(Some(lang))
}

fn localized_command() -> clap::Command {
    let mut cmd = Cli::command().about(crate::text::about());
    cmd = cmd.mut_arg("no_color", |arg| arg.help(crate::text::help_no_color()));
    cmd = cmd.mut_arg("install_path", |arg| arg.help(crate::text::help_install_path()));
    cmd = cmd.mut_arg("install_git", |arg| arg.help(crate::text::help_install_git()));
    cmd = help_sub(cmd, "list", crate::text::help_list(), &[
        ("fetch", crate::text::help_fetch()),
        ("sort", crate::text::help_sort()),
        ("category", crate::text::help_list_category()),
    ]);
    cmd = help_sub(cmd, "init", crate::text::help_init(), &[
        ("template", crate::text::help_init_template()),
        ("no_template", crate::text::help_init_no_template()),
        ("git", crate::text::help_init_git()),
        ("no_git", crate::text::help_init_no_git()),
        ("category", crate::text::help_init_category()),
    ]);
    cmd = help_sub(cmd, "category", crate::text::help_category(), &[
        ("name", crate::text::help_category_name()),
        ("path", crate::text::help_category_path()),
    ]);
    cmd = cmd.mut_subcommand("category", |sub| {
        help_sub(sub, "add", crate::text::help_category_add(), &[])
    });
    cmd = help_sub(cmd, "scan", crate::text::help_scan(), &[
        ("quiet", crate::text::help_quiet_scan()),
        ("force", crate::text::help_force_scan()),
    ]);
    cmd = help_sub(cmd, "update", crate::text::help_update(), &[
        ("all", crate::text::help_all()),
        ("quiet", crate::text::help_quiet_update()),
        ("force", crate::text::help_force()),
    ]);
    cmd = help_sub(cmd, "remove", crate::text::help_remove(), &[
        ("target", crate::text::help_remove_target()),
    ]);
    cmd = help_sub(cmd, "view", crate::text::help_view(), &[
        ("target", crate::text::help_target()),
        ("fetch", crate::text::help_fetch_view()),
        ("quiet", crate::text::help_quiet_view()),
        ("wrap", crate::text::help_wrap()),
        ("max_col_width", crate::text::help_max_col()),
        ("last_prompt", crate::text::help_last_prompt()),
    ]);
    cmd = help_sub(cmd, "open", crate::text::help_open(), &[
        ("default", crate::text::help_open_default()),
        ("path", crate::text::help_open_path()),
        ("admin", crate::text::help_open_admin()),
        ("tool_or_repo", crate::text::help_tool_or_repo()),
        ("repo", crate::text::help_open_repo()),
    ]);
    cmd = help_sub(cmd, "browse", crate::text::help_browse(), &[
        ("target", crate::text::help_target()),
    ]);
    cmd = help_sub(cmd, "note", crate::text::help_note(), &[
        ("target", crate::text::help_target()),
        ("text", crate::text::help_note_text()),
        ("clear", crate::text::help_note_clear()),
        ("quiet", crate::text::help_note_quiet()),
    ]);
    cmd = help_sub(cmd, "lang", crate::text::help_lang(), &[
        ("code", crate::text::help_lang_code()),
    ]);
    cmd = help_sub(cmd, "archive", crate::text::help_archive(), &[
        ("path", crate::text::help_archive_path()),
        ("unarchive", crate::text::help_archive_unarchive()),
        ("quiet", crate::text::help_archive_quiet()),
        ("force", crate::text::help_archive_force()),
    ]);
    cmd = help_sub(cmd, "backup", crate::text::help_backup(), &[
        ("path", crate::text::help_backup_path()),
        ("all", crate::text::help_backup_all()),
        ("unregister", crate::text::help_backup_unregister()),
        ("pause", crate::text::help_backup_pause()),
        ("resume", crate::text::help_backup_continue()),
        ("include_children", crate::text::help_backup_include()),
        ("no_include_children", crate::text::help_backup_no_include()),
        ("delete_missing", crate::text::help_backup_delete()),
        ("no_delete_missing", crate::text::help_backup_no_delete()),
        ("quiet", crate::text::help_backup_quiet()),
        ("force", crate::text::help_backup_force()),
    ]);
    cmd = cmd.mut_subcommand("backup", |sub| {
        sub.mut_subcommand("schedule", |mut schedule| {
            schedule = schedule.about(crate::text::help_backup_schedule());
            schedule.mut_arg("state", |arg| arg.help(crate::text::help_backup_schedule_state()))
        })
    });
    cmd = help_sub(cmd, "release", crate::text::help_release(), &[
        ("target", crate::text::help_target()),
        ("path", crate::text::help_release_path()),
        ("quiet", crate::text::help_release_quiet()),
    ]);
    cmd = cmd.mut_subcommand("template", |mut sub| {
        sub = sub.about(crate::text::help_template());
        sub = sub.mut_arg("pull", |arg| arg.help(crate::text::help_pull()));
        sub = sub.mut_arg("quiet", |arg| arg.help(crate::text::help_quiet_template()));
        sub = help_sub(sub, "install", crate::text::help_install(), &[]);
        sub = help_sub(sub, "update", crate::text::help_template_update(), &[
            ("all", crate::text::help_template_all()),
            ("quiet", crate::text::help_quiet_template_update()),
            ("force", crate::text::help_force_template()),
        ]);
        help_sub(sub, "path", crate::text::help_path(), &[
            ("copy", crate::text::help_copy()),
            ("reference", crate::text::help_reference()),
            ("default", crate::text::help_path_default()),
            ("quiet", crate::text::help_quiet_path()),
        ])
    });
    cmd.build();
    hide_install_flags_on_subcommands(cmd)
}

fn hide_install_flags_on_subcommands(mut cmd: clap::Command) -> clap::Command {
    let names: Vec<String> = cmd.get_subcommands().map(|sub| sub.get_name().to_string()).collect();
    for name in names {
        cmd = cmd.mut_subcommand(name, |mut sub| {
            if sub.get_arguments().any(|arg| arg.get_id() == "install_path") {
                sub = sub.mut_arg("install_path", |arg| arg.hide(true));
            }
            if sub.get_arguments().any(|arg| arg.get_id() == "install_git") {
                sub = sub.mut_arg("install_git", |arg| arg.hide(true));
            }
            hide_install_flags_on_subcommands(sub)
        });
    }
    cmd
}

fn localized_help() -> String {
    localize_help_text(localized_command().render_help().to_string())
}

fn localized_help_for_args<I, S>(args: I) -> String
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut cmd = localized_command();
    cmd.build();
    let mut path = Vec::new();
    let mut node = &cmd;
    for arg in args.into_iter().skip(1) {
        let arg = arg.as_ref();
        if arg == "--" {
            break;
        }
        if arg.starts_with('-') {
            continue;
        }
        let Some(sub) = node.find_subcommand(arg) else {
            break;
        };
        path.push(sub.get_name().to_string());
        node = sub;
    }
    if path.is_empty() {
        return localize_help_text(cmd.render_help().to_string());
    }
    let mut current = &cmd;
    for name in &path {
        current = current.find_subcommand(name).expect("subcommand");
    }
    let mut help_cmd = current.clone();
    help_cmd = help_cmd.bin_name(format!("repols {}", path.join(" ")));
    let mut text = localize_help_text(help_cmd.render_help().to_string());
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

fn localize_help_text(text: String) -> String {
    text.replace("Print help (see more with '--help')", crate::text::help_print_help())
        .replace("Print help (see a summary with '-h')", crate::text::help_print_help())
        .replace("Print help", crate::text::help_print_help())
        .replace("Print version", crate::text::help_print_version())
        .replace("Usage:", crate::text::help_usage())
        .replace("Arguments:", crate::text::help_arguments())
        .replace("Options:", crate::text::help_options())
        .replace("Commands:", crate::text::help_commands())
        .replace("[OPTIONS]", crate::text::help_options_token())
        .replace("[COMMAND]", crate::text::help_command_token())
        .replace("[aliases:", &format!("[{}", crate::text::help_aliases()))
}

fn clap_context(err: &clap::Error, kind: clap::error::ContextKind) -> Option<String> {
    err.get(kind).map(ToString::to_string).filter(|text| !text.is_empty())
}

fn localized_clap_error(err: &clap::Error) -> String {
    match err.kind() {
        clap::error::ErrorKind::InvalidSubcommand => {
            let name = clap_context(err, clap::error::ContextKind::InvalidSubcommand).unwrap_or_default();
            crate::text::clap_unrecognized_subcommand(&name)
        }
        clap::error::ErrorKind::UnknownArgument => {
            let name = clap_context(err, clap::error::ContextKind::InvalidArg).unwrap_or_default();
            crate::text::clap_unexpected_argument(&name)
        }
        clap::error::ErrorKind::ArgumentConflict => {
            let arg = clap_context(err, clap::error::ContextKind::InvalidArg)
                .or_else(|| clap_context(err, clap::error::ContextKind::InvalidSubcommand))
                .unwrap_or_default();
            let other = clap_context(err, clap::error::ContextKind::PriorArg).unwrap_or_else(|| match crate::text::lang() {
                crate::text::Lang::En => "another argument".to_string(),
                crate::text::Lang::PtBr => "outro argumento".to_string(),
            });
            crate::text::clap_argument_conflict(&arg, &other)
        }
        clap::error::ErrorKind::MissingRequiredArgument => {
            let args = clap_context(err, clap::error::ContextKind::InvalidArg).unwrap_or_default();
            crate::text::clap_missing_required(&args)
        }
        clap::error::ErrorKind::InvalidValue => {
            let value = clap_context(err, clap::error::ContextKind::InvalidValue).unwrap_or_default();
            let arg = clap_context(err, clap::error::ContextKind::InvalidArg).unwrap_or_default();
            crate::text::clap_invalid_value(&value, &arg)
        }
        other => {
            let detail = other.as_str().unwrap_or("invalid command line");
            crate::text::clap_parse_fallback(detail)
        }
    }
}

fn release_help() -> String {
    let mut cmd = localized_command();
    localize_help_text(
        cmd.find_subcommand_mut("release")
            .expect("release")
            .render_help()
            .to_string(),
    )
}

fn help_sub(cmd: clap::Command, name: &str, about: &'static str, args: &[(&str, &'static str)]) -> clap::Command {
    cmd.mut_subcommand(name, |mut sub| {
        sub = sub.about(about);
        for (id, help) in args {
            sub = sub.mut_arg(*id, |arg| arg.help(*help));
        }
        sub
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OptionalStep {
    Do,
    Skip,
    Inform,
    Ask,
}

/// `already` pula. A flag sim faz. A flag não pula. Sem flag, o terminal pergunta e o resto só informa.
fn optional_step(already: bool, yes: bool, no: bool, interactive: bool) -> OptionalStep {
    if already || no {
        OptionalStep::Skip
    } else if yes {
        OptionalStep::Do
    } else if interactive {
        OptionalStep::Ask
    } else {
        OptionalStep::Inform
    }
}

enum Take {
    Go(bool),
    Stop,
}

fn take_step(step: OptionalStep, question: &str, color: bool) -> Result<Take, String> {
    match step {
        OptionalStep::Do => Ok(Take::Go(true)),
        OptionalStep::Skip => Ok(Take::Go(false)),
        OptionalStep::Inform => {
            render::begin_body();
            println!("{question}");
            Ok(Take::Go(false))
        }
        OptionalStep::Ask => {
            render::leading_blank();
            println!("{}", paint_question(question, color));
            match menu::ask_yes_no(color)? {
                menu::YesNo::Yes => Ok(Take::Go(true)),
                menu::YesNo::No => Ok(Take::Go(false)),
                menu::YesNo::Stop => Ok(Take::Stop),
            }
        }
    }
}

fn init_folder(path: Option<String>) -> Result<String, String> {
    let cwd = std::env::current_dir().map_err(|error| error.to_string())?;
    Ok(init_folder_in(path.as_deref(), &cwd))
}

fn init_folder_in(path: Option<&str>, cwd: &std::path::Path) -> String {
    match path {
        Some(path) if path.trim() == "." => cwd.display().to_string(),
        Some(path) if path.trim() == ".." => cwd
            .parent()
            .map(std::path::Path::to_path_buf)
            .unwrap_or_else(|| cwd.to_path_buf())
            .display()
            .to_string(),
        Some(path) => path.to_string(),
        None => cwd.display().to_string(),
    }
}

fn required_repo(target: Option<String>) -> Result<String, String> {
    if let Some(target) = target {
        return Ok(target);
    }
    let config = Config::load()?;
    crate::view::cwd_repo(&config.repos)
        .map(|path| path.display().to_string())
        .ok_or_else(|| crate::text::missing_target().to_string())
}

fn update_folder(path: Option<String>, all: bool) -> Result<Option<String>, String> {
    if all {
        return Ok(path);
    }
    if let Some(path) = path {
        if path.trim() == "." || path.trim() == ".." {
            let cwd = std::env::current_dir().map_err(|error| error.to_string())?;
            let folder = if path.trim() == "." {
                cwd
            } else {
                cwd.parent().map(std::path::Path::to_path_buf).unwrap_or(cwd)
            };
            let config = Config::load()?;
            if let Some(repo) = crate::view::repo_from_folder(&folder, &config.repos) {
                return Ok(Some(repo.display().to_string()));
            }
            return Ok(Some(folder.display().to_string()));
        }
        return Ok(Some(path));
    }
    let config = Config::load()?;
    Ok(crate::view::cwd_repo(&config.repos).map(|repo| repo.display().to_string()))
}

fn run_init(
    path: &str,
    git: bool,
    no_git: bool,
    template: bool,
    no_template: bool,
    category: Option<&str>,
    color: bool,
) -> Result<(), String> {
    let folder = std::path::Path::new(path);
    if !ensure_init_folder(folder, color)? {
        return Ok(());
    }
    let interactive = io::stdout().is_terminal();
    let git_step = optional_step(folder.join(".git").exists(), git, no_git, interactive);
    let make_git = match take_step(git_step, crate::text::init_git_question(), color)? {
        Take::Stop => return Ok(()),
        Take::Go(value) => value,
    };
    if make_git {
        crate::git::init_repo(folder)?;
    }
    let chosen = choose_init_category(category, interactive, color)?;
    let Some(chosen) = chosen else {
        return Ok(());
    };
    let registered = crate::init::init_with_category(folder, &Config::path(), &chosen)?;
    render::leading_blank();
    println!("{}", crate::text::ok_path(&registered.display().to_string()));
    let offer = init_template_offer(&registered);
    let already = matches!(offer, InitTemplateOffer::Skip);
    let template_step = optional_step(already, template, no_template, interactive);
    let question = match &offer {
        InitTemplateOffer::Update { from, to } => crate::text::init_template_update_question(from, to),
        _ => crate::text::init_template_question().to_string(),
    };
    let deliver = match take_step(template_step, &question, color)? {
        Take::Stop => {
            offer_init_children(&registered, color)?;
            return Ok(());
        }
        Take::Go(value) => value,
    };
    if deliver {
        if !crate::bootstrap::prepare_template()? {
            return Err(crate::text::template_not_found().to_string());
        }
        let purpose = match offer {
            InitTemplateOffer::Update { .. } => crate::template::Purpose::Update,
            _ => crate::template::Purpose::Install,
        };
        deliver_named(&registered.display().to_string(), purpose, color)?;
    }
    offer_init_children(&registered, color)?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum InitTemplateOffer {
    Install,
    Update { from: String, to: String },
    Skip,
}

fn init_template_offer(repo: &std::path::Path) -> InitTemplateOffer {
    let Ok(config) = Config::load() else {
        return InitTemplateOffer::Install;
    };
    let Some(folder) = crate::template::locate(&config) else {
        return InitTemplateOffer::Install;
    };
    let Some(version) = crate::template::read_version(&folder) else {
        return InitTemplateOffer::Install;
    };
    init_template_kind(&crate::template::detect(repo, &version))
}

fn init_template_kind(state: &crate::template::State) -> InitTemplateOffer {
    match state {
        crate::template::State::Behind { repo, available } => InitTemplateOffer::Update {
            from: repo.clone(),
            to: available.clone(),
        },
        crate::template::State::Current { .. } | crate::template::State::Delivered { .. } => InitTemplateOffer::Skip,
        crate::template::State::Unused | crate::template::State::Unversioned => InitTemplateOffer::Install,
    }
}

/// Depois do registro, procura repositórios git dentro da pasta e pergunta como o `scan`.
fn offer_init_children(root: &std::path::Path, color: bool) -> Result<(), String> {
    let found = scan::discover(root)?;
    if !has_nested_repos(&found, root) {
        return Ok(());
    }
    render::leading_blank();
    print_scan_lists(&found, color)?;
    let interactive = io::stdout().is_terminal();
    if !interactive {
        for path in &found.outsiders {
            println!("  {}", path.display());
        }
    }
    let choice = if interactive {
        let choice = ask_scan(&found, color)?;
        if !matches!(choice, Choice::Stop) {
            render::leading_blank();
        }
        choice
    } else {
        Choice::Stop
    };
    if run_scan_choice(&found, choice, color)? {
        trailing_blank();
        std::process::exit(1);
    }
    Ok(())
}

fn run_scan_choice(found: &scan::Discovery, choice: Choice, color: bool) -> Result<bool, String> {
    let mut failed = false;
    let mut started = 0usize;
    scan::execute(found, choice.clone(), &Config::path(), |path, error| {
        print_outcome(path, error, color);
        if error.is_some() {
            failed = true;
        } else {
            started += 1;
        }
    })?;
    if scan_choice_started_none(&choice, started, failed) {
        println!("{}", crate::text::none_started());
    }
    Ok(failed)
}

fn scan_choice_started_none(choice: &Choice, started: usize, failed: bool) -> bool {
    !matches!(choice, Choice::Stop) && started == 0 && !failed
}

fn has_nested_repos(found: &scan::Discovery, root: &std::path::Path) -> bool {
    let root = crate::config::plain_path(root.canonicalize().unwrap_or_else(|_| root.to_path_buf()));
    found
        .managed
        .iter()
        .chain(found.outsiders.iter())
        .any(|path| path != &root)
}

fn print_scan_lists(found: &scan::Discovery, color: bool) -> Result<(), String> {
    let config = Config::load()?;
    let updates = update_paths(&outdated_repos(&config.repos));
    println!("{} {}", crate::text::managed(), found.managed.len());
    for repo in &found.managed {
        let shown = if render::name_needs_update(repo, &updates) {
            render::mark_repo_name(repo, color)
        } else {
            repo.display().to_string()
        };
        println!("  {shown}");
    }
    println!("{} {}", crate::text::not_managed(), found.outsiders.len());
    Ok(())
}

/// Pasta existente segue. Pasta ausente pergunta. `Não` e `Sair` param. Fora do terminal, informa e não cria.
fn ensure_init_folder(folder: &std::path::Path, color: bool) -> Result<bool, String> {
    if folder.is_dir() {
        return Ok(true);
    }
    if folder.exists() {
        return Err(crate::text::not_a_folder_label(&folder.display().to_string()));
    }
    let interactive = io::stdout().is_terminal();
    match take_step(optional_step(false, false, false, interactive), crate::text::init_folder_question(), color)? {
        Take::Stop => Ok(false),
        Take::Go(true) => {
            std::fs::create_dir_all(folder).map_err(|error| {
                crate::text::init_folder_failed(&folder.display().to_string(), &error.to_string())
            })?;
            Ok(true)
        }
        Take::Go(false) if interactive => Ok(false),
        Take::Go(false) => Err(crate::text::not_a_folder_label(&folder.display().to_string())),
    }
}

fn choose_init_category(category: Option<&str>, interactive: bool, color: bool) -> Result<Option<String>, String> {
    let config = Config::load()?;
    if let Some(name) = category {
        crate::category::require_registered(name, &config)?;
        return Ok(Some(name.to_string()));
    }
    let names = config.category_names();
    if names.is_empty() {
        return Ok(Some(String::new()));
    }
    if !interactive {
        render::begin_body();
        println!("{}", crate::text::init_category_question());
        return Ok(Some(String::new()));
    }
    render::leading_blank();
    println!("{}", paint_question(crate::text::init_category_question(), color));
    let mut labels: Vec<String> = names;
    labels.push(crate::text::skip().to_string());
    labels.push(crate::text::exit().to_string());
    let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
    match menu::ask_category(&refs, color)? {
        menu::CategoryChoice::Pick(index) => Ok(Some(labels[index].clone())),
        menu::CategoryChoice::Skip => Ok(Some(String::new())),
        menu::CategoryChoice::Exit => Ok(None),
    }
}

fn run_scan(path: Option<String>, quiet: bool, force: bool, color: bool) -> Result<(), String> {
    render::begin_body();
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
    print_scan_lists(&found, color)?;
    let choice = if let Some(choice) = scan::resolve_choice(quiet, force) {
        choice
    } else {
        let choice = ask_scan(&found, color)?;
        if !matches!(choice, Choice::Stop) {
            render::leading_blank();
        }
        choice
    };
    let failed = run_scan_choice(&found, choice, color)?;
    let ask = io::stdout().is_terminal();
    if review_missing(&missing, color, ask)? {
        let (_proceed, updated) = review_updates(&outdated, color, ask)?;
        print_management_prompt(&updated);
    }
    if failed {
        trailing_blank();
        std::process::exit(1);
    }
    Ok(())
}

fn review_missing(missing: &[std::path::PathBuf], color: bool, ask: bool) -> Result<bool, String> {
    if missing.is_empty() {
        return Ok(true);
    }
    if !ask {
        for path in missing {
            render::begin_body();
            println!("{}", missing_prompt(path));
        }
        return Ok(true);
    }
    render::leading_blank();
    for (index, path) in missing.iter().enumerate() {
        if index > 0 {
            render::leading_blank();
        }
        println!("{}", paint_question(&missing_prompt(path), color));
        match menu::ask_missing(color)? {
            MissingChoice::Exit => return Ok(false),
            MissingChoice::Maintain => {}
            MissingChoice::Remove => {
                render::leading_blank();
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
            render::begin_body();
            println!("{}", update_prompt(&item.path, &item.from, CLI_VERSION));
        }
        return Ok((true, updated));
    }
    render::leading_blank();
    let mut index = 0;
    while index < outdated.len() {
        if index > 0 {
            render::leading_blank();
        }
        let path = outdated[index].path.clone();
        let remaining = outdated.len() - index;
        println!("{}", paint_question(&update_prompt(&path, &outdated[index].from, CLI_VERSION), color));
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
    render::leading_blank();
    let marker = path.join(".managed-repo");
    match managed::ManagedFile::apply_version(&marker, CLI_VERSION) {
        Ok(_) => {
            let line = crate::text::updated_ok(&path.display().to_string());
            println!("{}", paint_outcome(&line, true, color));
            true
        }
        Err(error) => {
            let line = crate::text::could_not_update(&path.display().to_string());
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
    let shown = path.display().to_string();
    if path.is_dir() {
        crate::text::missing_no_file(&shown)
    } else {
        crate::text::missing_absent(&shown)
    }
}

fn update_prompt(path: &std::path::Path, from: &str, to: &str) -> String {
    crate::text::update_prompt(&path.display().to_string(), from, to)
}

fn update_paths(outdated: &[Outdated]) -> Vec<std::path::PathBuf> {
    outdated.iter().map(|item| item.path.clone()).collect()
}

fn drop_registered(path: &std::path::Path) -> Result<(), String> {
    let mut config = Config::load()?;
    if !config.remove(path) {
        return Err(crate::text::not_in_list().to_string());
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
            crate::text::managed_fail(&text),
            format!("[{error}]"),
        ]
    } else {
        vec![crate::text::managed_ok(&text)]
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
        render::begin_body();
        println!("{}", render::paint_info(crate::text::no_managed(), color));
        return Ok(());
    }
    let target = if target.is_none() {
        crate::view::cwd_repo(&config.repos).map(|path| path.display().to_string())
    } else {
        target
    };
    if let Some(target) = target {
        let path = crate::view::resolve(&target, &config.repos)?;
        render::begin_body();
        let error = drop_registered(&path).err();
        for line in remove::lines(&path, Mode::ListOnly, error.as_deref()) {
            println!("{}", paint_outcome(&line, error.is_none(), color));
        }
        if error.is_some() {
            trailing_blank();
            std::process::exit(1);
        }
        return Ok(());
    }
    render::leading_blank();
    let (mode, picks) = match menu::ask_remove(&config.repos, color)? {
        RemoveChoice::Cancel => {
            return Ok(());
        }
        RemoveChoice::ListOnly(picks) => (Mode::ListOnly, picks),
        RemoveChoice::ListAndFolder(picks) => (Mode::ListAndFolder, picks),
    };
    render::leading_blank();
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
        trailing_blank();
        std::process::exit(1);
    }
    Ok(())
}

fn ask_scan(found: &scan::Discovery, color: bool) -> Result<Choice, String> {
    render::leading_blank();
    match menu::ask_outside(&found.outsiders, color)? {
        MenuChoice::Exit => Ok(Choice::Stop),
        MenuChoice::ManageAll => Ok(Choice::InitAll),
        MenuChoice::Picks(picks) => Ok(Choice::Pick(picks)),
    }
}

fn run_view(
    target: Option<String>,
    fetch: bool,
    quiet: bool,
    wrap: bool,
    max_col_width: Option<usize>,
    last_prompt: bool,
    color: bool,
) -> Result<(), String> {
    let target = required_repo(target)?;
    let config = Config::load()?;
    let path = crate::view::resolve(&target, &config.repos)?;
    if last_prompt {
        render::begin_body();
        println!("{}", crate::view::stored_prompt(&path));
        return Ok(());
    }
    render::begin_body();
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
                user_notes: config.user_note(&path).to_string(),
                backup: crate::backup::view_line(&config, &path),
            },
        );
        (text, missing)
    };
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
    Ok(())
}

fn run_release(target: Option<String>, path: Option<String>, quiet: bool, color: bool) -> Result<(), String> {
    render::begin_body();
    let outcome = crate::release::run(crate::release::Request {
        target: target.as_deref(),
        path: path.as_deref(),
        path_flag: path.is_some(),
        quiet,
        color,
        config_path: &Config::path(),
        cwd: None,
    });
    match outcome {
        Ok(crate::release::Outcome::Done) => Ok(()),
        Ok(crate::release::Outcome::Help) => {
            print!("{}", release_help());
            Ok(())
        }
        Ok(crate::release::Outcome::List(paths)) => print_release_list(&paths, color),
        Err(err) => {
            if let Some(prompt) = err.prompt {
                let fail_line = format!("{} {}", crate::text::fail(), err.message);
                if render::opening_printed() {
                    if render::body_started() {
                        render::leading_blank();
                    } else {
                        render::begin_body();
                    }
                }
                println!("{}", render::paint_error(&fail_line, color));
                render::leading_blank();
                println!("{prompt}");
                trailing_blank();
                std::process::exit(1);
            }
            Err(err.message)
        }
    }
}

fn print_release_list(paths: &[std::path::PathBuf], color: bool) -> Result<(), String> {
    let config = Config::load()?;
    let missing: Vec<_> = paths.iter().filter(|path| !path.join(".managed-repo").is_file()).cloned().collect();
    let present: Vec<_> = paths.iter().filter(|path| path.join(".managed-repo").is_file()).cloned().collect();
    let mut repos = load_all(&present, false);
    repos.extend(missing.iter().map(|path| collect::not_found(path)));
    attach_template(&mut repos)?;
    attach_backup(&mut repos, &config);
    render::sort_repos(&mut repos, "updated");
    let layout = Layout {
        width: render::terminal_width(),
        color,
        show_drive: cfg!(windows),
    };
    print!("{}", render::render_marked(&repos, layout, &[]));
    Ok(())
}

fn run_archive(
    target: Option<String>,
    path: Option<String>,
    unarchive: bool,
    quiet: bool,
    force: bool,
    color: bool,
) -> Result<(), String> {
    let path_flag = path.is_some();
    let target = if target.is_none() && !path_flag {
        match required_repo(None) {
            Ok(repo) => Some(repo),
            Err(_) => return list_archived(color),
        }
    } else {
        target
    };
    crate::archive::run(crate::archive::Request {
        target: target.as_deref(),
        path: path.as_deref(),
        path_flag,
        unarchive,
        force,
        quiet,
        color,
        config_path: &Config::path(),
    })?;
    Ok(())
}

fn list_archived(color: bool) -> Result<(), String> {
    let config = Config::load()?;
    let archived = config.archived_repos();
    if archived.is_empty() {
        render::begin_body();
        println!("{}", render::paint_info(crate::text::archive_empty(), color));
        return Ok(());
    }
    render::begin_body();
    let missing: Vec<_> = archived.iter().filter(|path| !path.join(".managed-repo").is_file()).cloned().collect();
    let present: Vec<_> = archived.iter().filter(|path| path.join(".managed-repo").is_file()).cloned().collect();
    let mut repos = load_all(&present, false);
    repos.extend(missing.iter().map(|path| collect::not_found(path)));
    attach_template(&mut repos)?;
    attach_backup(&mut repos, &config);
    render::sort_repos(&mut repos, "updated");
    let layout = Layout {
        width: render::terminal_width(),
        color,
        show_drive: cfg!(windows),
    };
    print!("{}", render::render_marked(&repos, layout, &[]));
    Ok(())
}

fn attach_backup(repos: &mut [crate::domain::ManagedRepo], config: &Config) {
    for repo in repos {
        if matches!(repo.status, crate::domain::RepoStatus::NotFound) {
            continue;
        }
        repo.backup = Some(crate::backup::state_of(config, &repo.path));
    }
}

fn run_backup(
    target: Option<String>,
    path: Option<String>,
    all: bool,
    unregister: bool,
    pause: bool,
    resume: bool,
    include_children: bool,
    no_include_children: bool,
    delete_missing: bool,
    no_delete_missing: bool,
    quiet: bool,
    force: bool,
    action: Option<BackupCommand>,
    color: bool,
) -> Result<(), String> {
    if include_children && no_include_children {
        return Err(crate::text::backup_children_conflict().to_string());
    }
    if delete_missing && no_delete_missing {
        return Err(crate::text::backup_delete_conflict().to_string());
    }
    let target = if target.is_none() && !all && action.is_none() {
        required_repo(None).ok()
    } else {
        target
    };
    let schedule = match action {
        Some(BackupCommand::Schedule { state }) => {
            if target.is_some()
                || all
                || path.is_some()
                || unregister
                || pause
                || resume
                || include_children
                || no_include_children
                || delete_missing
                || no_delete_missing
            {
                return Err(crate::text::backup_schedule_usage().to_string());
            }
            match state.as_str() {
                "on" => Some(true),
                "off" => Some(false),
                _ => return Err(crate::text::backup_schedule_usage().to_string()),
            }
        }
        None => None,
    };
    let include = if include_children {
        Some(true)
    } else if no_include_children {
        Some(false)
    } else {
        None
    };
    let delete = if delete_missing {
        Some(true)
    } else if no_delete_missing {
        Some(false)
    } else {
        None
    };
    crate::backup::run(crate::backup::Request {
        target: target.as_deref(),
        dest: path.as_deref(),
        all,
        unregister,
        pause,
        resume,
        include_children: include,
        delete_missing: delete,
        force,
        quiet,
        schedule,
        color,
        config_path: &Config::path(),
    })?;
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
        render::begin_body();
        println!("{prompt}");
        return Ok(false);
    }
    render::leading_blank();
    println!("{}", paint_question(&prompt, color));
    let update_labels = menu::template_update_actions(1);
    let actions: Vec<&str> = if matches!(state, crate::template::State::Unused) {
        menu::template_implement_actions().to_vec()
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
            Ok(report_delivery(path, &folder, color)?)
        }
    }
}

fn template_prompt(path: &std::path::Path, state: &crate::template::State) -> Option<String> {
    let text = match state {
        crate::template::State::Behind { repo, available } => {
            crate::text::template_update_prompt(&path.display().to_string(), repo, available)
        }
        crate::template::State::Unversioned => {
            crate::text::template_unversioned_prompt(&path.display().to_string())
        }
        crate::template::State::Unused => crate::text::template_unused_prompt(&path.display().to_string()),
        _ => return None,
    };
    Some(text)
}

fn report_delivery(repo: &std::path::Path, template: &std::path::Path, color: bool) -> Result<bool, String> {
    match crate::template::deliver(repo, template) {
        Ok(version) => {
            crate::template::clear_decline(&Config::path(), repo)?;
            let line = crate::text::received_template(&repo.display().to_string(), &version);
            render::leading_blank();
            println!("{}", paint_outcome(&line, true, color));
            Ok(true)
        }
        Err(error) => {
            let line = crate::text::could_not_receive(&repo.display().to_string());
            render::leading_blank();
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
    if !crate::bootstrap::prepare_template()? {
        return Ok(());
    }
    match action {
        Some(TemplateCommand::Install { repo }) => {
            let repo = required_repo(repo)?;
            deliver_named(&repo, crate::template::Purpose::Install, color)
        }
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
        return Err(crate::text::path_requires_folder().to_string());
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
            let source = source.ok_or_else(|| crate::text::template_not_found().to_string())?;
            crate::template::copy_tree(&source, &dest)?;
            save_template_at(&dest, color)
        }
        crate::template::PathPlan::Ask => {
            if !(io::stdout().is_terminal() && !quiet) {
                return Err(crate::text::path_quiet_needs_copy().to_string());
            }
            let prompt = crate::text::template_mismatch_prompt(&dest.display().to_string());
            render::leading_blank();
            println!("{}", paint_question(&prompt, color));
            if matches!(menu::ask_path(color)?, menu::PathChoice::Replace) {
                let source = source.ok_or_else(|| crate::text::template_not_found().to_string())?;
                crate::template::copy_tree(&source, &dest)?;
                save_template_at(&dest, color)
            } else {
                Ok(())
            }
        }
        crate::template::PathPlan::NotFound => Err(crate::text::was_not_found(&dest.display().to_string())),
        crate::template::PathPlan::Mismatch => Err(crate::text::does_not_match(&dest.display().to_string())),
        crate::template::PathPlan::NoSource => Err(crate::text::template_not_found().to_string()),
    }
}

fn save_template_at(dest: &std::path::Path, color: bool) -> Result<(), String> {
    crate::template::drop_license(dest)?;
    crate::template::write_template_path(&Config::path(), dest)?;
    render::begin_body();
    println!("{}", paint_outcome(&crate::text::template_is_at(&dest.display().to_string()), true, color));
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
        render::begin_body();
        println!("{}", crate::text::template_not_found());
        return Ok(());
    };
    if pull_now {
        if let Err(error) = crate::template::pull(&folder) {
            render::begin_body();
            println!("{}", paint_outcome(crate::text::template_pull_failed(), false, color));
            println!("{}", paint_outcome(&format!("[{error}]"), false, color));
        }
    }
    let info = crate::template::info(&folder);
    render::begin_body();
    println!("{} {}", crate::text::template_label(), info.path.display());
    println!("{} {}", crate::text::version_label(), info.version.as_deref().unwrap_or_else(|| crate::text::unknown()));
    println!("{} {}", crate::text::commit_label(), info.short.as_deref().unwrap_or_else(|| crate::text::none()));
    println!("{} {}", crate::text::remote_label(), info.remote.as_deref().unwrap_or_else(|| crate::text::none()));
    if info.version_lag {
        println!("{}", paint_update(crate::text::template_changed(), color));
    }
    if info.dirty {
        println!("{}", paint_update(crate::text::template_dirty(), color));
    }
    let remote = match crate::template::remote_head(&folder) {
        Ok(head) => head,
        Err(error) => {
            println!("{}", paint_update(&crate::text::remote_check_failed(&error), color));
            None
        }
    };
    let newer = matches!((&info.head, &remote), (Some(local), Some(remote)) if local != remote);
    let ask = io::stdout().is_terminal() && !quiet;
    if newer && !pull_now {
        let prompt = crate::text::template_remote_ask();
        if ask {
            render::leading_blank();
            println!("{}", paint_question(prompt, color));
            if matches!(menu::ask_pull(color)?, menu::PullChoice::Pull) {
                match crate::template::pull(&folder) {
                    Ok(()) => {
                        let again = crate::template::info(&folder);
                        let version = again.version.as_deref().unwrap_or("unknown");
                        println!("{}", paint_outcome(&crate::text::template_version_is(version), true, color));
                        if let Some(head) = again.head {
                            crate::template::remember_head(&Config::path(), &head)?;
                        }
                        return Ok(());
                    }
                    Err(error) => {
                        println!("{}", paint_outcome(crate::text::template_pull_failed(), false, color));
                        println!("{}", paint_outcome(&format!("[{error}]"), false, color));
                    }
                }
            }
        } else {
            println!("{}", paint_update(crate::text::template_remote(), color));
        }
    }
    if let Some(head) = info.head {
        crate::template::remember_head(&Config::path(), &head)?;
    }
    Ok(())
}

fn deliver_named(target: &str, purpose: crate::template::Purpose, color: bool) -> Result<(), String> {
    let config = Config::load()?;
    let folder = crate::template::use_template(&config)?.ok_or_else(|| crate::text::template_not_found().to_string())?;
    let repo = crate::view::resolve(target, &config.repos)?;
    if !repo.is_dir() {
        return Err(crate::text::was_not_found(&repo.display().to_string()));
    }
    let version = crate::template::read_version(&folder).ok_or_else(|| crate::text::template_has_no_version().to_string())?;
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
        return Err(crate::text::repo_or_all_not_both().to_string());
    }
    let repo = if repo.is_none() && !all {
        required_repo(None).ok()
    } else {
        repo
    };
    if repo.is_none() && !all {
        return Err(crate::text::repo_or_all().to_string());
    }
    if let Some(repo) = repo {
        return deliver_named(&repo, crate::template::Purpose::Update, color);
    }
    let ask = io::stdout().is_terminal() && !quiet;
    if !ask && !force {
        return Err(crate::text::template_quiet_needs_force().to_string());
    }
    let config = Config::load()?;
    let folder = crate::template::use_template(&config)?.ok_or_else(|| crate::text::template_not_found().to_string())?;
    let version = crate::template::read_version(&folder).ok_or_else(|| crate::text::template_has_no_version().to_string())?;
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
            render::begin_body();
            println!("{}", crate::text::skip_path(&path.display().to_string()));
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
            render::leading_blank();
            println!("{}", paint_question(&prompt, color));
            match menu::ask_update(pending.len() - index, color)? {
                UpdateChoice::Exit => {
                    print_template_prompt(&delivered);
                    return Ok(());
                }
                UpdateChoice::Skip => index += 1,
                UpdateChoice::Update => {
                    if report_delivery(&path, &folder, color)? {
                        delivered.push(path);
                    } else {
                        failed = true;
                    }
                    index += 1;
                }
                UpdateChoice::All => {
                    for path in &pending[index..] {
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
        render::begin_body();
        println!("{}", crate::text::no_template_update());
    }
    if failed {
        trailing_blank();
        std::process::exit(1);
    }
    Ok(())
}

fn run_update(path: Option<String>, all: bool, quiet: bool, force: bool, color: bool) -> Result<(), String> {
    let path = update_folder(path, all)?;
    let selected = update::select_paths(path.as_deref().map(std::path::Path::new), all, &Config::path())?;
    let plans = update::plan(&selected, crate::domain::CLI_VERSION)?;
    if plans.is_empty() {
        render::begin_body();
        println!("{}", crate::text::no_managed_update());
        return Ok(());
    }
    render::begin_body();
    for plan in &plans {
        println!("{}", crate::text::plan_line(&plan.path.display().to_string(), &plan.from, &plan.to));
        if plan.fresh {
            println!("{}", crate::text::unimplemented_file());
        }
    }
    if plans.iter().any(|plan| !plan.fresh) {
        println!("{}", crate::text::section2_stays());
    } else {
        println!("{}", crate::text::section1_becomes());
    }
    println!("{COMPAT_RULES}");
    let confirmed = if force {
        true
    } else if quiet {
        return Err(crate::text::update_quiet_needs_force().to_string());
    } else {
        ask_confirm(color)?
    };
    if !confirmed {
        println!("{}", crate::text::skip_word());
        return Ok(());
    }
    update::apply(&plans, crate::domain::CLI_VERSION)?;
    println!("{}", crate::text::ok_word());
    print_management_prompt(&plans.iter().map(|plan| plan.path.clone()).collect::<Vec<_>>());
    Ok(())
}

fn print_management_prompt(updated: &[std::path::PathBuf]) {
    if updated.is_empty() {
        return;
    }
    render::leading_blank();
    println!("{}", management_ai_prompt());
}

fn print_template_prompt(delivered: &[std::path::PathBuf]) {
    if delivered.is_empty() {
        return;
    }
    render::leading_blank();
    println!("{}", template_ai_prompt());
}

fn management_ai_prompt() -> String {
    crate::text::management_prompt().to_string()
}

fn template_ai_prompt() -> String {
    crate::text::template_prompt().to_string()
}

fn ask_confirm(color: bool) -> Result<bool, String> {
    loop {
        render::leading_blank();
        println!("{}", paint_question(crate::text::confirm_rules(), color));
        if let Some(answer) = update::parse_confirm(&read_line()?) {
            return Ok(answer);
        }
        println!("{}", crate::text::invalid_option());
    }
}

fn read_line() -> Result<String, String> {
    let mut line = String::new();
    io::stdin().read_line(&mut line).map_err(|e| crate::text::read_answer(&e.to_string()))?;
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
        assert!(help.contains("backup"));
        assert!(help.contains("archive"));
        assert!(help.contains("release"));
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
        assert!(template.contains("This change is needed so that repols"));
        assert!(template.contains("backup, work status"));
        assert!(template.contains("template-changes.md"));
        assert!(template.contains("Strip exactly one leading _"));
        assert!(template.contains("Do not replace the user's AGENTS.md."));
        assert!(template.contains("end product you created"));
        assert!(template.contains("Do not move or alter child repositories"));
        assert!(template.contains("objects you leave in place"));
        assert!(template.contains("enable or disable CCIA"));
        assert!(template.contains("validate-structure.ps1"));
        assert_eq!(management.matches("Copy this prompt").count(), 1);
    }

    #[test]
    fn open_parses_the_default_the_repo_and_the_tool() {
        let saved = Cli::try_parse_from(["repols", "open", "--default", "cursor"]).unwrap();
        match saved.command {
            Some(Command::Open { default, path, admin, tool_or_repo, repo }) => {
                assert_eq!(default.as_deref(), Some("cursor"));
                assert!(path.is_none());
                assert!(!admin);
                assert!(tool_or_repo.is_none());
                assert!(repo.is_none());
            }
            other => panic!("open esperado, veio {other:?}"),
        }
        let repo = Cli::try_parse_from(["repols", "open", "mayte"]).unwrap();
        match repo.command {
            Some(Command::Open { default, path, admin, tool_or_repo, repo }) => {
                assert!(default.is_none());
                assert!(path.is_none());
                assert!(!admin);
                assert_eq!(tool_or_repo.as_deref(), Some("mayte"));
                assert!(repo.is_none());
            }
            other => panic!("open esperado, veio {other:?}"),
        }
        let once = Cli::try_parse_from(["repols", "open", "code", "mayte"]).unwrap();
        match once.command {
            Some(Command::Open { default, path, admin, tool_or_repo, repo }) => {
                assert!(default.is_none());
                assert!(path.is_none());
                assert!(!admin);
                assert_eq!(tool_or_repo.as_deref(), Some("code"));
                assert_eq!(repo.as_deref(), Some("mayte"));
            }
            other => panic!("open esperado, veio {other:?}"),
        }
        let pointed = Cli::try_parse_from(["repols", "open", "cursor", "--path", r"D:\app\dev\cursor\resources\app\bin\cursor.cmd"]).unwrap();
        match pointed.command {
            Some(Command::Open { default, path, admin, tool_or_repo, repo }) => {
                assert!(default.is_none());
                assert_eq!(path.as_deref(), Some(r"D:\app\dev\cursor\resources\app\bin\cursor.cmd"));
                assert!(!admin);
                assert_eq!(tool_or_repo.as_deref(), Some("cursor"));
                assert!(repo.is_none());
            }
            other => panic!("open esperado, veio {other:?}"),
        }
        let admin_long = Cli::try_parse_from(["repols", "open", "mayte", "--admin"]).unwrap();
        match admin_long.command {
            Some(Command::Open { default, path, admin, tool_or_repo, repo }) => {
                assert!(default.is_none());
                assert!(path.is_none());
                assert!(admin);
                assert_eq!(tool_or_repo.as_deref(), Some("mayte"));
                assert!(repo.is_none());
            }
            other => panic!("open esperado, veio {other:?}"),
        }
        let admin_short = Cli::try_parse_from(["repols", "open", "mayte", "-a"]).unwrap();
        match admin_short.command {
            Some(Command::Open { admin, tool_or_repo, .. }) => {
                assert!(admin);
                assert_eq!(tool_or_repo.as_deref(), Some("mayte"));
            }
            other => panic!("open esperado, veio {other:?}"),
        }
    }

    #[test]
    fn browse_parses_the_repository() {
        let folder = Cli::try_parse_from(["repols", "browse", "mayte"]).unwrap();
        match folder.command {
            Some(Command::Browse { target }) => assert_eq!(target.as_deref(), Some("mayte")),
            other => panic!("browse esperado, veio {other:?}"),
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
            Some(Command::List { fetch, sort, category }) => {
                assert!(!fetch);
                assert_eq!(sort, "updated");
                assert!(category.is_none());
            }
            other => panic!("list esperado, veio {other:?}"),
        }
        let cli = Cli::try_parse_from(["repols", "list", "--fetch", "--sort", "name,status"]).unwrap();
        match cli.command {
            Some(Command::List { fetch, sort, category }) => {
                assert!(fetch);
                assert_eq!(sort, "name,status");
                assert!(category.is_none());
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
    fn init_parses_the_template_flag() {
        let plain = Cli::try_parse_from(["repols", "init", "pasta"]).unwrap();
        assert!(matches!(
            plain.command,
            Some(Command::Init { template: false, no_template: false, git: false, no_git: false, category: None, .. })
        ));
        let with = Cli::try_parse_from(["repols", "init", "pasta", "--template", "--git"]).unwrap();
        assert!(matches!(
            with.command,
            Some(Command::Init { template: true, git: true, no_template: false, no_git: false, category: None, .. })
        ));
        let skip = Cli::try_parse_from(["repols", "init", "pasta", "--no-template", "--no-git"]).unwrap();
        assert!(matches!(
            skip.command,
            Some(Command::Init { template: false, no_template: true, git: false, no_git: true, category: None, .. })
        ));
        assert!(Cli::try_parse_from(["repols", "init", "pasta", "--git", "--no-git"]).is_err());
        assert!(Cli::try_parse_from(["repols", "init", "pasta", "--template", "--no-template"]).is_err());
        let bare = Cli::try_parse_from(["repols", "init"]).unwrap();
        assert!(matches!(bare.command, Some(Command::Init { path: None, .. })));
        let view = Cli::try_parse_from(["repols", "view"]).unwrap();
        assert!(matches!(view.command, Some(Command::View { target: None, .. })));
        let note = Cli::try_parse_from(["repols", "note"]).unwrap();
        assert!(matches!(note.command, Some(Command::Note { target: None, .. })));
        let browse = Cli::try_parse_from(["repols", "browse"]).unwrap();
        assert!(matches!(browse.command, Some(Command::Browse { target: None })));
        let backup = Cli::try_parse_from(["repols", "backup"]).unwrap();
        assert!(matches!(backup.command, Some(Command::Backup { target: None, .. })));
        let archive = Cli::try_parse_from(["repols", "archive"]).unwrap();
        assert!(matches!(archive.command, Some(Command::Archive { target: None, .. })));
        let install = Cli::try_parse_from(["repols", "template", "install"]).unwrap();
        match install.command {
            Some(Command::Template { action: Some(TemplateCommand::Install { repo }), .. }) => {
                assert!(repo.is_none());
            }
            other => panic!("install esperado, veio {other:?}"),
        }
        let cwd = std::path::Path::new(r"D:\proj\mayte\docs");
        assert_eq!(init_folder_in(None, cwd), cwd.display().to_string());
        assert_eq!(init_folder_in(Some("."), cwd), cwd.display().to_string());
        assert_eq!(init_folder_in(Some(".."), cwd), r"D:\proj\mayte");
        assert_eq!(init_folder_in(Some(r"D:\other"), cwd), r"D:\other");
    }

    #[test]
    fn init_asks_only_when_the_folder_lacks_the_piece_and_the_flag() {
        assert_eq!(optional_step(true, false, false, true), OptionalStep::Skip);
        assert_eq!(optional_step(false, true, false, false), OptionalStep::Do);
        assert_eq!(optional_step(false, false, true, true), OptionalStep::Skip);
        assert_eq!(optional_step(false, false, false, true), OptionalStep::Ask);
        assert_eq!(optional_step(false, false, false, false), OptionalStep::Inform);
    }

    #[test]
    fn init_folder_question_exists_in_both_languages() {
        crate::text::set_lang(crate::text::Lang::En);
        assert_eq!(crate::text::init_folder_question(), "This folder does not exist. Create the folder?");
        crate::text::set_lang(crate::text::Lang::PtBr);
        assert_eq!(crate::text::init_folder_question(), "Esta pasta não existe. Criar a pasta?");
        crate::text::set_lang(crate::text::Lang::En);
    }

    #[test]
    fn init_asks_to_update_when_the_repo_already_has_a_template_version() {
        assert_eq!(
            init_template_kind(&crate::template::State::Behind {
                repo: "1.4.0".into(),
                available: "1.7.0".into(),
            }),
            InitTemplateOffer::Update {
                from: "1.4.0".into(),
                to: "1.7.0".into(),
            }
        );
        assert_eq!(
            init_template_kind(&crate::template::State::Current { version: "1.7.0".into() }),
            InitTemplateOffer::Skip
        );
        assert_eq!(init_template_kind(&crate::template::State::Unused), InitTemplateOffer::Install);
        assert_eq!(init_template_kind(&crate::template::State::Unversioned), InitTemplateOffer::Install);
        crate::text::set_lang(crate::text::Lang::En);
        assert_eq!(
            crate::text::init_template_update_question("1.4.0", "1.7.0"),
            "This repository has template 1.4.0. Update to 1.7.0?"
        );
        crate::text::set_lang(crate::text::Lang::PtBr);
        assert_eq!(
            crate::text::init_template_update_question("1.4.0", "1.7.0"),
            "Este repositório tem o template 1.4.0. Atualizar para 1.7.0?"
        );
        crate::text::set_lang(crate::text::Lang::En);
    }

    #[test]
    fn manage_all_says_when_no_repository_was_started() {
        assert!(scan_choice_started_none(&Choice::InitAll, 0, false));
        assert!(scan_choice_started_none(&Choice::Pick(Vec::new()), 0, false));
        assert!(!scan_choice_started_none(&Choice::Stop, 0, false));
        assert!(!scan_choice_started_none(&Choice::InitAll, 1, false));
        assert!(!scan_choice_started_none(&Choice::InitAll, 0, true));
        crate::text::set_lang(crate::text::Lang::En);
        assert_eq!(crate::text::none_started(), "No repository was started.");
        crate::text::set_lang(crate::text::Lang::PtBr);
        assert_eq!(crate::text::none_started(), "Nenhum repositório foi iniciado.");
        crate::text::set_lang(crate::text::Lang::En);
    }

    #[test]
    fn nested_git_repos_are_detected_under_the_init_folder() {
        let dir = tempfile::tempdir().unwrap();
        let parent = dir.path().join("parent");
        let child = parent.join("child");
        std::fs::create_dir_all(parent.join(".git")).unwrap();
        std::fs::create_dir_all(child.join(".git")).unwrap();
        let found = scan::discover(&parent).unwrap();
        assert!(has_nested_repos(&found, &parent));
        let lone = dir.path().join("lone");
        std::fs::create_dir_all(lone.join(".git")).unwrap();
        let only_parent = scan::discover(&lone).unwrap();
        assert!(!has_nested_repos(&only_parent, &lone));
    }

    #[test]
    fn lang_parses_the_optional_code() {
        let ask = Cli::try_parse_from(["repols", "lang"]).unwrap();
        assert!(matches!(ask.command, Some(Command::Lang { code: None })));
        let set = Cli::try_parse_from(["repols", "lang", "pt-br"]).unwrap();
        match set.command {
            Some(Command::Lang { code: Some(code) }) => assert_eq!(code, "pt-br"),
            other => panic!("lang esperado, veio {other:?}"),
        }
    }

    #[test]
    fn portuguese_help_uses_the_language_file() {
        crate::text::set_lang(crate::text::Lang::PtBr);
        let help = localized_help();
        crate::text::set_lang(crate::text::Lang::En);
        assert!(help.contains("Lista os repositórios gerenciados."));
        assert!(help.contains("Define o idioma do repols."));
        assert!(help.contains("Uso:"));
        assert!(help.contains("[OPÇÕES]"));
        assert!(help.contains("[COMANDO]"));
        assert!(help.contains("Comandos:"));
        assert!(help.contains("Opções:"));
        assert!(help.contains("Imprime a ajuda"));
        assert!(help.contains("Imprime a versão"));
        assert!(!help.contains("Usage:"));
        assert!(!help.contains("Print help"));
    }

    #[test]
    fn clap_parse_error_follows_the_language() {
        crate::text::set_lang(crate::text::Lang::PtBr);
        let unknown = Cli::try_parse_from(["repols", "cursor"]).unwrap_err();
        let unexpected = Cli::try_parse_from(["repols", "list", "--unknown"]).unwrap_err();
        let conflict = Cli::try_parse_from(["repols", "init", "--git", "--no-git"]).unwrap_err();
        let unknown_text = localized_clap_error(&unknown);
        let unexpected_text = localized_clap_error(&unexpected);
        let conflict_text = localized_clap_error(&conflict);
        crate::text::set_lang(crate::text::Lang::En);
        assert_eq!(unknown.kind(), clap::error::ErrorKind::InvalidSubcommand);
        assert!(unknown_text.contains("Subcomando 'cursor' não reconhecido."));
        assert!(unexpected_text.contains("Argumento '--unknown' inesperado."));
        assert!(conflict_text.contains("não pode ser usado com"));
        assert!(!unknown_text.contains("unrecognized subcommand"));
    }

    #[test]
    fn command_help_lists_that_command_options() {
        crate::text::set_lang(crate::text::Lang::PtBr);
        let backup = localized_help_for_args(["repols", "backup", "--help"]);
        let nested = localized_help_for_args(["repols", "template", "update", "-h"]);
        let alias = localized_help_for_args(["repols", "show", "--help"]);
        let global = localized_help_for_args(["repols", "--help"]);
        let open = localized_help_for_args(["repols", "open", "--help"]);
        crate::text::set_lang(crate::text::Lang::En);
        assert!(backup.contains("Uso: repols backup"));
        assert!(backup.contains("--path"));
        assert!(backup.contains("--unregister"));
        assert!(!backup.contains("Lista os repositórios gerenciados."));
        assert!(nested.contains("Uso: repols template update"));
        assert!(nested.contains("--all"));
        assert!(alias.contains("Uso: repols view"));
        assert!(global.contains("Uso: repols [OPÇÕES] [COMANDO]"));
        assert!(global.contains("Lista os repositórios gerenciados.") || global.contains("Lists the managed repositories."));
        assert!(global.contains("--install-path"));
        assert!(global.contains("--install-git"));
        assert!(!backup.contains("--install-path"));
        assert!(!backup.contains("--install-git"));
        assert!(!nested.contains("--install-path"));
        assert!(!nested.contains("--install-git"));
        assert!(open.contains("--default"));
        assert!(open.contains("--path"));
        assert!(open.contains("--no-color"));
        assert!(!open.contains("--install-path"));
        assert!(!open.contains("--install-git"));
    }

    #[test]
    fn install_path_parses() {
        let cli = Cli::try_parse_from(["repols", "--install-path", r"R:\cli"]).unwrap();
        assert_eq!(cli.install_path.as_deref(), Some(r"R:\cli"));
        assert!(cli.command.is_none());
        let git = Cli::try_parse_from(["repols", "--install-git", "--install-path", r"R:\cli"]).unwrap();
        assert!(git.install_git);
    }

    #[test]
    fn category_and_list_flags_parse() {
        let list = Cli::try_parse_from(["repols", "list", "--sort", "category", "--category", "software"]).unwrap();
        match list.command {
            Some(Command::List { sort, category, .. }) => {
                assert_eq!(sort, "category");
                assert_eq!(category.as_deref(), Some("software"));
            }
            other => panic!("list esperado, veio {other:?}"),
        }
        let add = Cli::try_parse_from(["repols", "category", "add", "software", r"R:\repos\software"]).unwrap();
        match add.command {
            Some(Command::Category { action: Some(CategoryCommand::Add { cat, path }), .. }) => {
                assert_eq!(cat, "software");
                assert_eq!(path, r"R:\repos\software");
            }
            other => panic!("category add esperado, veio {other:?}"),
        }
        let change = Cli::try_parse_from(["repols", "category", "software", "--path", r"R:\repos\dev"]).unwrap();
        match change.command {
            Some(Command::Category { name, path, action: None }) => {
                assert_eq!(name.as_deref(), Some("software"));
                assert_eq!(path.as_deref(), Some(r"R:\repos\dev"));
            }
            other => panic!("category --path esperado, veio {other:?}"),
        }
        let init = Cli::try_parse_from(["repols", "init", "pasta", "--category", "software"]).unwrap();
        match init.command {
            Some(Command::Init { category, .. }) => assert_eq!(category.as_deref(), Some("software")),
            other => panic!("init esperado, veio {other:?}"),
        }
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
                    assert_eq!(target.as_deref(), Some("repols"));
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
        let note = Cli::try_parse_from(["repols", "note", "mayte", "lembrar", "o", "backup"]).unwrap();
        match note.command {
            Some(Command::Note { target, text, clear, quiet }) => {
                assert_eq!(target.as_deref(), Some("mayte"));
                assert_eq!(text, vec!["lembrar", "o", "backup"]);
                assert!(!clear && !quiet);
            }
            other => panic!("note esperado, veio {other:?}"),
        }
        let clear = Cli::try_parse_from(["repols", "note", "mayte", "--clear"]).unwrap();
        match clear.command {
            Some(Command::Note { clear, text, .. }) => {
                assert!(clear);
                assert!(text.is_empty());
            }
            other => panic!("note --clear esperado, veio {other:?}"),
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
        let cli = Cli::try_parse_from(["repols", "release", "table-cli", "--quiet"]).unwrap();
        match cli.command {
            Some(Command::Release { target, path, quiet }) => {
                assert_eq!(target.as_deref(), Some("table-cli"));
                assert!(path.is_none());
                assert!(quiet);
            }
            other => panic!("release esperado, veio {other:?}"),
        }
        let cli = Cli::try_parse_from(["repols", "release", "--path", r"R:\cli"]).unwrap();
        match cli.command {
            Some(Command::Release { target, path, quiet }) => {
                assert!(target.is_none());
                assert_eq!(path.as_deref(), Some(r"R:\cli"));
                assert!(!quiet);
            }
            other => panic!("release esperado, veio {other:?}"),
        }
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
                assert_eq!(repo.as_deref(), Some("cast"));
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
