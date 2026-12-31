//! Textos da tela em inglês.

use super::TaskWord;
use crate::domain::{GitHost, RepoStatus};

pub const EXIT: &str = "Exit";
pub const SELECT_REPOS: &str = "Select repos from list above";
pub const MANAGE_ALL: &str = "Manage all repos above";
pub const CANCEL: &str = "cancel";
pub const REMOVE_LIST_ONLY: &str = "remove from this list only";
pub const REMOVE_LIST_AND_FOLDER: &str = "remove from this list and the config from the repo folder";
pub const REMOVE: &str = "Remove";
pub const MAINTAIN: &str = "Maintain";
pub const SKIP: &str = "Skip";
pub const UPDATE: &str = "Update";
pub const PULL: &str = "Pull";
pub const REPLACE: &str = "Replace";
pub const DONT_ASK_AGAIN: &str = "Don't ask again";
pub const IMPLEMENT: &str = "Implement";
pub const YES: &str = "Yes";
pub const NO: &str = "No";
pub const INIT_FOLDER_QUESTION: &str = "This folder does not exist. Create the folder?";
pub const INIT_GIT_QUESTION: &str = "This folder has no .git. Initialize git?";
pub const INIT_TEMPLATE_QUESTION: &str = "Install the template into this repository?";
pub const HINT_MANAGE: &str = "Select repos you want to manage with SPACE, then press ENTER to confirm or ESC to exit.";
pub const HINT_REMOVE: &str = "Select repos you want to remove with SPACE, then press ENTER to confirm or ESC to exit.";
pub const CHOOSE_LANGUAGE: &str = "Choose the language for repols";
pub const NO_MANAGED: &str = "No managed repositories.";
pub const MANAGED: &str = "Managed:";
pub const NOT_MANAGED: &str = "Not Managed:";
pub const NONE_STARTED: &str = "No repository was started.";
pub const HEADER_TITLE: &str = "REPOSITORY MANAGER";
pub const GIT_LEGEND: &str = "GH GitHub, GL GitLab, G2 both, GX other remote git, G! no git, R:! no remote, R: remote ahead, L: local ahead, - no upstream, * dirty";
pub const TEMPLATE_LEGEND: &str = "T template up to date, T^ outdated, T* not applied, T? no version, T! not used";
pub const NONE: &str = "none";
pub const UNKNOWN: &str = "unknown";
pub const FILES: &str = "FILES";
pub const FOLDERS: &str = "FOLDERS";
pub const TEMPLATE_NOT_FOUND: &str = "template not found";
pub const PATH_DENIED_WINDOWS: &str = "repols cannot change your user PATH. Run it again as Administrator.";
pub const PATH_DENIED_LINUX: &str = "repols cannot change your user PATH. Run it again with sudo.";
pub const NO_GIT_TEMPLATES: &str = "git was not found, so repols cannot install templates into your repositories yet.";
pub const TEMPLATE_TRY_LATER: &str = "Later, `repols template` checks for the template folder again and downloads it when git is available.";
pub const NEW_TERMINAL: &str = "Open a new terminal to use the `repols` command.";
pub const INSTALL_WHERE: &str = "Where do you want to install repols?";
pub const INSTALL_USER: &str = "User folder";
pub const INSTALL_OTHER: &str = "Other folder";
pub const INSTALL_PATH_PROMPT: &str = "Install path: ";
pub const INSTALL_PATH_REQUIRED: &str = "The install path is required.";
pub const QUIET_NOT_INSTALLED: &str = "repols is not installed. Use --install-path.";
pub const HELP_INSTALL_PATH: &str = "Installs repols into this folder without asking.";
pub const HELP_INSTALL_GIT: &str = "Installs git during the first install, without asking.";
pub const HELP_CATEGORY: &str = "Lists registered categories, or records one.";
pub const HELP_CATEGORY_NAME: &str = "Registered category whose folder changes.";
pub const HELP_CATEGORY_PATH: &str = "New folder of the category.";
pub const HELP_CATEGORY_ADD: &str = "Registers a category and its folder.";
pub const HELP_INIT_CATEGORY: &str = "Writes this registered category on the new file.";
pub const HELP_LIST_CATEGORY: &str = "Shows only repositories of this registered category.";
pub const INIT_CATEGORY_QUESTION: &str = "Which category does this repository belong to?";
pub const NO_CATEGORY: &str = "no category";
pub const CATEGORY_NONE: &str = "No category is registered.";
pub const CATEGORY_ADD_USAGE: &str = "Use `repols category add <cat> <path>`.";
pub const CATEGORY_PATH_USAGE: &str = "Use `repols category <cat> --path <folder>`.";
pub const CATEGORY_NAME_REQUIRED: &str = "The category name is required.";
pub const INSTALL_GIT_QUESTION: &str = "Git is required to download the template. Install git?";
pub const NOT_IMPLEMENTED: &str = "(not implemented)";
pub const NOT_VERSIONED: &str = "not versioned (looks like the template)";
pub const NOT_USED: &str = "not used";
pub const CONFIRM_RULES: &str = "Update the rules? 1 = yes, 0 = no. Enter = 0.";
pub const INVALID_OPTION: &str = "Invalid option. Type 1 or 0.";
pub const NO_TEMPLATE_UPDATE: &str = "No repository needs a template update.";
pub const NO_MANAGED_UPDATE: &str = "No .managed-repo needs an update.";
pub const UNIMPLEMENTED_FILE: &str = "This file was not implemented. The update replaces .managed-repo.";
pub const SECTION2_STAYS: &str = "Section 2 stays where the file was already implemented. Section 1 becomes:";
pub const SECTION1_BECOMES: &str = "Section 1 becomes:";
pub const SKIP_WORD: &str = "SKIP";
pub const OK_WORD: &str = "OK";
pub const TEMPLATE_CHANGED: &str = "The template changed and the version did not.";
pub const TEMPLATE_DIRTY: &str = "The template tree is dirty.";
pub const TEMPLATE_REMOTE_ASK: &str = "The template has a new version on the remote. Do you want to: ";
pub const TEMPLATE_REMOTE: &str = "The template has a new version on the remote.";
pub const TEMPLATE_PULL_FAILED: &str = "The template could not be pulled because:";
pub const TEMPLATE_LABEL: &str = "Template:";
pub const VERSION_LABEL: &str = "Version:";
pub const COMMIT_LABEL: &str = "Commit:";
pub const REMOTE_LABEL: &str = "Remote:";
pub const PATH_REQUIRES_FOLDER: &str = "template path requires a folder or --default";
pub const PATH_QUIET_NEEDS_COPY: &str = "template path with --quiet requires --copy";
pub const REPO_OR_ALL_NOT_BOTH: &str = "pass a repository or --all, not both";
pub const REPO_OR_ALL: &str = "pass a repository or --all";
pub const TEMPLATE_QUIET_NEEDS_FORCE: &str = "template update with --quiet requires --force";
pub const UPDATE_QUIET_NEEDS_FORCE: &str = "update with --quiet requires --force";
pub const NOT_IN_LIST: &str = "not in the list";
pub const INTERRUPTED: &str = "interrupted";
pub const MENU_NEEDS_TERMINAL: &str = "the menu needs a terminal";
pub const LANG_REQUIRED: &str = "Language is not set. Use: repols lang en or repols lang pt-br.";
pub const FAIL: &str = "FAIL";
pub const OPENER_NAMES: &str = "cursor, grok, code, codex or claude";
pub const NO_DEFAULT_OPENER: &str = "No default opener. Set one with: repols open --default cursor";
pub const USE_DEFAULT_OR_PATH: &str = "Use --default or --path, not both.";
pub const DEFAULT_DOES_NOT_OPEN: &str = "--default saves the opener and does not open a repository.";
pub const OPEN_USAGE_PATH: &str = "Use: repols open <tool> --path <path>";
pub const MISSING_REPO_USAGE: &str = "Missing repository. Use: repols open <repo>";
pub const MISSING_TARGET: &str = "Missing repository.";
pub const OPEN_USAGE: &str = "Use: repols open <repo> or repols open <tool> <repo>";
pub const BROWSE_WINDOWS_ONLY: &str = "browse opens a folder in Windows Explorer.";
pub const NO_GIT: &str = "no git repository";
pub const DIRTY: &str = "dirty (*)";
pub const CLEAN: &str = "clean";
pub const NO_REMOTE: &str = "no remote configured";
pub const NO_UPSTREAM: &str = "no upstream branch";
pub const BOTH_HOSTS: &str = "GitHub and GitLab";
pub const OTHER_REMOTE: &str = "other remote git";
pub const REJECT_INSTALL: &str = "this repository already has a template version. Use `repols template update`.";
pub const REJECT_NO_VERSION: &str = "this repository has no template version. Use `repols template install`.";
pub const REJECT_CURRENT: &str = "the template in this repository is already current.";
pub const FOLDER_NOT_CREATED: &str = "the folder was not created by repols";
pub const TEMPLATE_HAS_NO_VERSION: &str = "the template has no .template-version";
pub const PROVIDE_PATH_OR_ALL_NOT_BOTH: &str = "provide a path or --all, not both";
pub const PROVIDE_PATH_OR_ALL: &str = "provide a path or --all";
pub const ABOUT: &str = "Global view of local AI-assisted git repositories";
pub const HELP_NO_COLOR: &str = "Prints without color. The bars show their width with |.";
pub const HELP_USAGE: &str = "Usage:";
pub const HELP_ARGUMENTS: &str = "Arguments:";
pub const HELP_OPTIONS: &str = "Options:";
pub const HELP_COMMANDS: &str = "Commands:";
pub const HELP_OPTIONS_TOKEN: &str = "[OPTIONS]";
pub const HELP_COMMAND_TOKEN: &str = "[COMMAND]";
pub const HELP_PRINT_HELP: &str = "Print help";
pub const HELP_PRINT_VERSION: &str = "Print version";
pub const HELP_ALIASES: &str = "aliases:";
pub const HELP_LIST: &str = "Lists the managed repositories.";
pub const HELP_FETCH: &str = "Fetches the remote before counting ahead and behind.";
pub const HELP_SORT: &str = "Order: updated, name, status, category. Several fields separated by a comma.";
pub const HELP_INIT: &str = "Creates .managed-repo and registers the repository.";
pub const HELP_INIT_TEMPLATE: &str = "Installs the template, or updates it when this repository already has a version.";
pub const HELP_INIT_NO_TEMPLATE: &str = "Does not install or update the template.";
pub const HELP_INIT_GIT: &str = "Creates .git in this folder.";
pub const HELP_INIT_NO_GIT: &str = "Leaves the folder without .git.";
pub const HELP_SCAN: &str = "Searches for git repositories and offers to manage the ones outside.";
pub const HELP_QUIET_SCAN: &str = "Does not ask. Without --force, stops without managing.";
pub const HELP_FORCE_SCAN: &str = "With --quiet, manages every repository that is outside.";
pub const HELP_UPDATE: &str = "Updates .managed-repo rules when the file version is older.";
pub const HELP_ALL: &str = "Updates every repository in the config.";
pub const HELP_QUIET_UPDATE: &str = "Does not ask. Requires --force to write.";
pub const HELP_FORCE: &str = "Writes without confirmation.";
pub const HELP_REMOVE: &str = "Removes repositories from management.";
pub const HELP_REMOVE_TARGET: &str = "Name or path of the repository to remove.";
pub const HELP_VIEW: &str = "Shows one managed repository.";
pub const HELP_TARGET: &str = "Name or path of the repository.";
pub const HELP_FETCH_VIEW: &str = "Fetches the remote before reading sync.";
pub const HELP_QUIET_VIEW: &str = "Shows the card and the question text without a menu.";
pub const HELP_WRAP: &str = "Wraps the value column to the terminal width.";
pub const HELP_MAX_COL: &str = "Maximum value column width. Also wraps.";
pub const HELP_LAST_PROMPT: &str = "Prints the full prompt and skips the card.";
pub const HELP_TEMPLATE: &str = "Shows the template and can bring or deliver it.";
pub const HELP_PULL: &str = "Brings the template from the remote without asking.";
pub const HELP_QUIET_TEMPLATE: &str = "Does not ask. With --pull, still brings the template.";
pub const HELP_INSTALL: &str = "Delivers the template to a repository that has no template version.";
pub const HELP_TEMPLATE_UPDATE: &str = "Delivers the template to a repository that is behind.";
pub const HELP_TEMPLATE_ALL: &str = "Updates every repository that is behind.";
pub const HELP_QUIET_TEMPLATE_UPDATE: &str = "Does not ask. With --all, requires --force.";
pub const HELP_FORCE_TEMPLATE: &str = "With --all and --quiet, writes without asking.";
pub const HELP_PATH: &str = "Points the template at a folder, or returns to the default.";
pub const HELP_COPY: &str = "Copies the template, including .git, without asking.";
pub const HELP_REFERENCE: &str = "Records the folder when it already matches the template.";
pub const HELP_PATH_DEFAULT: &str = "Clears the custom folder and checks the default one.";
pub const HELP_QUIET_PATH: &str = "Does not ask. Replacing a folder requires --copy.";
pub const HELP_OPEN: &str = "Opens a managed repository in an editor or agent.";
pub const HELP_OPEN_DEFAULT: &str = "Saves the tool used by `repols open <repo>`.";
pub const HELP_OPEN_PATH: &str = "Saves the executable for this name. A new name becomes an opener.";
pub const HELP_OPEN_ADMIN: &str = "Runs the editor with elevated privileges (as administrator).";
pub const HELP_BROWSE: &str = "Opens the repository folder in a new Explorer window.";
pub const HELP_NOTE: &str = "Saves the user note of a managed repository.";
pub const HELP_NOTE_TEXT: &str = "Note text. Without it, asks.";
pub const HELP_NOTE_CLEAR: &str = "Deletes the user note.";
pub const HELP_NOTE_QUIET: &str = "Does not ask. Without text, prints the current note.";
pub const NOTE_INPUT: &str = "User note: ";
pub const NOTE_DELETE: &str = "Delete the previous user note?";
pub const NOTE_CLEAR_NEEDS_NO_TEXT: &str = "--clear does not take note text";
pub const HELP_TOOL_OR_REPO: &str = "A repository, or a tool when a repository follows.";
pub const HELP_OPEN_REPO: &str = "Repository, when the previous argument is the tool.";
pub const HELP_LANG: &str = "Sets the language of repols.";
pub const HELP_LANG_CODE: &str = "en or pt-br. Without it, asks.";
pub const KEY_NAME: &str = "name";
pub const KEY_PATH: &str = "path";
pub const KEY_DESCRIPTION: &str = "description";
pub const KEY_STACK: &str = "stack";
pub const KEY_UPDATED: &str = "updated";
pub const KEY_STATUS: &str = "status";
pub const KEY_TASKS: &str = "tasks";
pub const KEY_CONTAINER: &str = "container";
pub const KEY_EXTRA: &str = "extra";
pub const KEY_GIT: &str = "git";
pub const KEY_BRANCH: &str = "branch";
pub const KEY_COMMIT: &str = "commit";
pub const KEY_REMOTE: &str = "remote";
pub const KEY_REPOLS_VER: &str = "repols ver";
pub const KEY_TEMPLATE: &str = "template";
pub const KEY_AGENT_NOTE: &str = "agent-note";
pub const KEY_USER_NOTES: &str = "user-notes";
pub const KEY_PROMPT: &str = "prompt";
pub const KEY_LLM: &str = "llm";
pub const KEY_STARTED: &str = "started";
pub const KEY_FINISHED: &str = "finished";
pub const KEY_DURATION: &str = "duration";
pub const KEY_BACKUP: &str = "backup";
pub const BACKUP_LEGEND: &str = "BK backup: none, current, outdated, paused";
pub const HELP_ARCHIVE: &str = "Lists archived repositories, or moves one to the archive folder.";
pub const HELP_ARCHIVE_PATH: &str = "Sets or changes the archive folder.";
pub const HELP_ARCHIVE_UNARCHIVE: &str = "Restores the repository to its original path.";
pub const HELP_ARCHIVE_QUIET: &str = "Does not ask.";
pub const HELP_ARCHIVE_FORCE: &str = "Archives or restores without asking.";
pub const ARCHIVE_PATH_PROMPT: &str = "Archive path: ";
pub const ARCHIVE_PATH_MISSING: &str = "archive path is not set. Use --path.";
pub const ARCHIVE_PATH_SAVED: &str = "Archive path saved.";
pub const ARCHIVE_EMPTY: &str = "No archived repositories.";
pub const ARCHIVE_QUIET_FORCE: &str = "--quiet requires --force.";
pub const ARCHIVE_UNARCHIVE_PATH: &str = "--unarchive cannot be used with --path";
pub const HELP_BACKUP: &str = "Copies a managed repository to a backup folder.";
pub const HELP_BACKUP_PATH: &str = "Sets or changes the backup folder.";
pub const HELP_BACKUP_ALL: &str = "Updates every configured backup that is not paused.";
pub const HELP_BACKUP_UNREGISTER: &str = "Removes the backup configuration. The destination folder stays.";
pub const HELP_BACKUP_PAUSE: &str = "Pauses this backup.";
pub const HELP_BACKUP_CONTINUE: &str = "Resumes this backup.";
pub const HELP_BACKUP_INCLUDE: &str = "Configures backup for child repositories.";
pub const HELP_BACKUP_NO_INCLUDE: &str = "Does not configure child repositories.";
pub const HELP_BACKUP_DELETE: &str = "Deletes destination files that left the source.";
pub const HELP_BACKUP_NO_DELETE: &str = "Keeps destination files that left the source.";
pub const HELP_BACKUP_QUIET: &str = "Does not ask.";
pub const HELP_BACKUP_FORCE: &str = "With --quiet, registers a new child with the filled path.";
pub const HELP_BACKUP_SCHEDULE: &str = "Turns the Windows lock schedule on or off.";
pub const HELP_BACKUP_SCHEDULE_STATE: &str = "on or off.";
pub const HELP_RELEASE: &str = "Runs the local release script of a managed repository.";
pub const HELP_RELEASE_PATH: &str = "Sets or changes the common release folder.";
pub const HELP_RELEASE_QUIET: &str = "Does not ask.";
pub const RELEASE_PATH_PROMPT: &str = "Release path: ";
pub const RELEASE_PATH_SAVED: &str = "Release path saved.";
pub const RELEASE_PATH_MISSING: &str = "No release path. Use --path.";
pub const RELEASE_NEEDS_REPO: &str = "provide a repository or --path";
pub const BACKUP_PATH_PROMPT: &str = "Backup path: ";
pub const BACKUP_CREATED_IGNORE: &str = "Created .bkpignore. You can edit it with the same rules as .gitignore.";
pub const BACKUP_DELETE_MISSING: &str = "Delete backup files that are no longer in the repository?";
pub const BACKUP_INCLUDE_CHILDREN: &str = "Configure backup for child repositories?";
pub const BACKUP_CHILD_EMPTY: &str = "Child backup path cannot be empty.";
pub const BACKUP_RUN_NOW: &str = "Run backup now?";
pub const BACKUP_SCHEDULE_ASK: &str = "Schedule backup --all when Windows locks?";
pub const BACKUP_SCHEDULE_ON: &str = "Backup schedule on Windows lock is on.";
pub const BACKUP_SCHEDULE_OFF: &str = "Backup schedule on Windows lock is off.";
pub const BACKUP_SCHEDULE_WINDOWS: &str = "Backup schedule is available on Windows.";
pub const BACKUP_SCHEDULE_FAILED: &str = "Could not change the Windows backup task.";
pub const BACKUP_SCHEDULE_DENIED: &str = "Could not change the Windows backup task: access denied. Open the terminal as Administrator and run `repols backup schedule on`.";
pub const BACKUP_NEEDS_REPO: &str = "provide a repository or --all";
pub const BACKUP_ALL_WITH_REPO: &str = "--all does not take a repository";
pub const BACKUP_PAUSE_CONTINUE: &str = "--pause and --continue cannot be used together";
pub const BACKUP_UNREGISTER_CONFLICT: &str = "--unregister cannot be used with --path, --pause or --continue";
pub const BACKUP_CHILDREN_CONFLICT: &str = "--include-children and --no-include-children cannot be used together";
pub const BACKUP_DELETE_CONFLICT: &str = "--delete-missing and --no-delete-missing cannot be used together";
pub const BACKUP_NONE: &str = "none";
pub const BACKUP_SCHEDULE_USAGE: &str = "schedule does not take a repository or another backup flag";
pub const MANAGEMENT_PROMPT: &str = "\
Copy this prompt into the AI of each updated repository:

Read AGENTS.md and .managed-repo at the root. Follow the rules in .managed-repo. Read observacao and do not edit it. Fill every empty field. Write llm as the model that answered the user's prompt. If the user chose auto, write the model that actually answered, not the word auto. When you finish implementing this file, set implemented to true. Do not set it back to false. Set implemented_version to the same value as version. Show what you will change and apply only after a yes.";
pub const TEMPLATE_PROMPT: &str = "\
Copy this prompt into the AI of each repository that received the template:

- Read AGENTS.md and .managed-repo. The template is in .repols/template. Read the sections of .repols/template/template-changes.md above template_version. Compare them with this repository, show what you will change, and apply only after a yes. Copy a missing file whole. Merge a file this repository already has. Strip exactly one leading _ from the name. On a conflict, ask the user if the local rule of this repository wins. Merge AGENTS.md from the file already in this repository and from .repols/template/_AGENTS.md. Do not replace the user's AGENTS.md. Keep the user's text and complement it with the repols rule and the template rules. You know whether this repository is new or already has end product you created. If it is new, new product belongs in core/. If it already has end product, decide what of the existing content moves to core/. Do not move or alter child repositories (folders with their own .git); treat them as autonomous unless the user explicitly asks to move them. Update the folder and file references those moves require, in the objects you move and in the objects you leave in place. Show that plan and apply it only after a yes. When finished, write template_version and commit it together with .repols/template. and ask the user whether they want to enable or disable CCIA. Then run scripts/validation/validate-structure.ps1 or scripts/validation/validate-structure.sh. This change is needed so that repols, the repository management tool, can start managing this repository and bring benefits to the user, such as centralization, joint actions, backup, work status, and the other functions of repols.";

pub fn status(status: &RepoStatus) -> &'static str {
    match status {
        RepoStatus::Active => "ACTIVE",
        RepoStatus::Late => "LATE",
        RepoStatus::Inactive => "INACTIVE",
        RepoStatus::Forgotten => "FORGOTTEN",
        RepoStatus::NoInfo => "NO INFO",
        RepoStatus::NoTasks => "NO TASKS",
        RepoStatus::NotFound => "NOT FOUND",
        RepoStatus::Custom(_) => "",
    }
}

pub fn host_words(host: GitHost) -> &'static str {
    match host {
        GitHost::GitHub => "GitHub",
        GitHost::GitLab => "GitLab",
        GitHost::Other => BOTH_HOSTS,
        GitHost::External => OTHER_REMOTE,
        GitHost::NoGit => NO_GIT,
    }
}

pub fn task_word(word: TaskWord) -> &'static str {
    match word {
        TaskWord::Todo => "to-do",
        TaskWord::Doing => "doing",
        TaskWord::Done => "done",
    }
}

pub fn task_bar_full(count: u32, word: TaskWord) -> String {
    format!(" {count} tasks {} ", task_word(word))
}

pub fn task_bar_typed(count: u32, word: TaskWord) -> String {
    format!(" {count} {} ", task_word(word))
}

pub fn task_brief(count: u32, word: TaskWord) -> String {
    format!("{count} {}", task_word(word))
}

pub fn root_title(folders: usize, files: usize) -> String {
    format!("ROOT ({folders} folders, {files} files)")
}

pub fn all_remaining(n: usize) -> String {
    format!("All ({n})")
}

pub fn language_set(code: &str) -> String {
    format!("Language is {code}.")
}

pub fn unknown_lang(code: &str) -> String {
    format!("Unknown language '{code}'. Use en or pt-br.")
}

pub fn clap_unrecognized_subcommand(name: &str) -> String {
    format!("Unrecognized subcommand '{name}'. Use --help.")
}

pub fn clap_unexpected_argument(name: &str) -> String {
    format!("Unexpected argument '{name}'. Use --help.")
}

pub fn clap_argument_conflict(arg: &str, other: &str) -> String {
    format!("The argument '{arg}' cannot be used with '{other}'.")
}

pub fn clap_missing_required(args: &str) -> String {
    format!("Missing required arguments: {args}.")
}

pub fn clap_invalid_value(value: &str, arg: &str) -> String {
    format!("Invalid value '{value}' for '{arg}'.")
}

pub fn clap_parse_fallback(detail: &str) -> String {
    format!("{detail}. Use --help.")
}

pub fn missing_no_file(path: &str) -> String {
    format!("{path} has no .managed-repo. Do you want to: ")
}

pub fn missing_absent(path: &str) -> String {
    format!("{path} was not found. Do you want to: ")
}

pub fn update_prompt(path: &str, from: &str, to: &str) -> String {
    format!("{path} needs a management update from {from} to {to}. Do you want to: ")
}

pub fn managed_ok(path: &str) -> String {
    format!("{path} is now managed by me.")
}

pub fn managed_fail(path: &str) -> String {
    format!("{path} could not be managed because:")
}

pub fn removed_list(path: &str) -> String {
    format!("{path} was removed from the list.")
}

pub fn removed_list_and_folder(path: &str) -> String {
    format!("{path} was removed from the list and the repo folder.")
}

pub fn could_not_remove(path: &str) -> String {
    format!("{path} could not be removed because:")
}

pub fn updated_ok(path: &str) -> String {
    format!("{path} is updated.")
}

pub fn could_not_update(path: &str) -> String {
    format!("{path} could not be updated because:")
}

pub fn from_updated_at(minute: &str) -> String {
    format!("{minute} (from updated_at)")
}

pub fn from_last_commit(minute: &str) -> String {
    format!("{minute} (from last commit)")
}

pub fn needs_update_to(version: &str) -> String {
    format!("(needs update to {version})")
}

pub fn implemented_note(version: &str) -> String {
    format!("(implemented {version})")
}

pub fn delivered_note(repo: &str, delivered: &str) -> String {
    format!("{repo} ({delivered} delivered in .repols/template)")
}

pub fn behind_note(repo: &str, available: &str) -> String {
    format!("{repo} (update to {available} available)")
}

pub fn remote_ahead(remote: u32, local: u32) -> String {
    format!("remote ahead {remote}, local ahead {local}")
}

pub fn no_match_empty() -> String {
    "No managed repository matches ''.".to_string()
}

pub fn no_match(target: &str) -> String {
    format!("No managed repository matches '{target}'.")
}

pub fn many_matches(target: &str) -> String {
    format!("More than one repository matches '{target}':")
}

pub fn unknown_opener(name: &str) -> String {
    format!("Unknown opener '{name}'. Use {OPENER_NAMES}, or register it with: repols open {name} --path <path>.")
}

pub fn not_a_file(path: &str) -> String {
    format!("{path} is not a file.")
}

pub fn not_a_folder(path: &str) -> String {
    format!("{path} is not a folder.")
}

pub fn not_a_folder_label(path: &str) -> String {
    format!("not a folder: {path}")
}

pub fn init_folder_failed(path: &str, error: &str) -> String {
    format!("could not create {path}: {error}")
}

pub fn exited_with(program: &str, code: &str) -> String {
    format!("{program} exited with status {code}.")
}

pub fn program_not_found(program: &str) -> String {
    format!("{program} was not found.")
}

pub fn could_not_start(program: &str, error: &str) -> String {
    format!("could not start {program}: {error}")
}

pub fn default_opener_is(name: &str) -> String {
    format!("Default opener is {name}.")
}

pub fn opener_path_is(name: &str, path: &str) -> String {
    format!("Opener {name} is {path}.")
}

pub fn opening_with(dir: &str, program: &str) -> String {
    format!("Opening {dir} with {program}.")
}

pub fn opening_explorer(path: &str) -> String {
    format!("Opening {path} in Explorer.")
}

pub fn note_saved(path: &str) -> String {
    format!("{path}: user note saved.")
}

pub fn note_deleted(path: &str) -> String {
    format!("{path}: user note deleted.")
}

pub fn note_missing(path: &str) -> String {
    format!("{path}: no user note.")
}

pub fn received_template(repo: &str, version: &str) -> String {
    format!("{repo} received the template {version} in .repols/template.")
}

pub fn could_not_receive(repo: &str) -> String {
    format!("{repo} could not receive the template because:")
}

pub fn template_update_prompt(path: &str, from: &str, to: &str) -> String {
    format!("{path} needs a template update from {from} to {to}. Do you want to: ")
}

pub fn init_template_update_question(from: &str, to: &str) -> String {
    format!("This repository has template {from}. Update to {to}?")
}

pub fn template_unversioned_prompt(path: &str) -> String {
    format!("{path} seems to use the template without a version. Do you want to: ")
}

pub fn template_unused_prompt(path: &str) -> String {
    format!("{path} does not use the template. Do you want to: ")
}

pub fn template_mismatch_prompt(path: &str) -> String {
    format!("{path} does not match the template. Do you want to: ")
}

pub fn was_not_found(path: &str) -> String {
    format!("{path} was not found.")
}

pub fn does_not_match(path: &str) -> String {
    format!("{path} does not match the template.")
}

pub fn template_is_at(place: &str) -> String {
    format!("The template is at {place}.")
}

pub fn template_version_is(version: &str) -> String {
    format!("The template is at {version}.")
}

pub fn remote_check_failed(error: &str) -> String {
    format!("The remote could not be checked because: {error}")
}

pub fn plan_line(path: &str, from: &str, to: &str) -> String {
    format!("{path}: {from} -> {to}")
}

pub fn skip_path(path: &str) -> String {
    format!("SKIP {path}")
}

pub fn ok_path(path: &str) -> String {
    format!("OK   {path}")
}

pub fn no_managed_repo(path: &str) -> String {
    format!("no .managed-repo: {path}")
}

pub fn folder_not_found(path: &str) -> String {
    format!("folder not found: {path}")
}

pub fn already_exists(path: &str) -> String {
    format!(".managed-repo already exists: {path}")
}

pub fn read_config(error: &str) -> String {
    format!("read config: {error}")
}

pub fn invalid_config(error: &str) -> String {
    format!("invalid config: {error}")
}

pub fn create_config_folder(error: &str) -> String {
    format!("create config folder: {error}")
}

pub fn serialize_config(error: &str) -> String {
    format!("serialize config: {error}")
}

pub fn write_config(error: &str) -> String {
    format!("write config: {error}")
}

pub fn read_file(path: &str, error: &str) -> String {
    format!("read {path}: {error}")
}

pub fn invalid_managed(error: &str) -> String {
    format!("invalid .managed-repo: {error}")
}

pub fn write_file(path: &str, error: &str) -> String {
    format!("write {path}: {error}")
}

pub fn remove_dir(path: &str, error: &str) -> String {
    format!("remove {path}: {error}")
}

pub fn git_failed(args: &str) -> String {
    format!("git {args} failed")
}

pub fn copied_to(path: &str) -> String {
    format!("repols was copied to {path}.")
}

pub fn install_forbidden(path: &str) -> String {
    format!("{path} cannot receive the repols install.")
}

pub fn quiet_path_missing(path: &str) -> String {
    format!("{path} is not on PATH. Use --install-path.")
}

pub fn add_path_yourself(path: &str) -> String {
    format!("Add {path} to your PATH.")
}

pub fn config_created(path: &str) -> String {
    format!("The config file was created at {path}.")
}

pub fn template_downloaded(path: &str) -> String {
    format!("The template was downloaded to {path}.")
}

pub fn template_download_failed(error: &str) -> String {
    format!("The template could not be downloaded: {error}")
}

pub fn could_not_copy(error: &str) -> String {
    format!("repols could not copy itself: {error}")
}

pub fn terminal(error: &str) -> String {
    format!("terminal: {error}")
}

pub fn read_answer(error: &str) -> String {
    format!("read answer: {error}")
}

pub const NO_STATUS: &str = "no status";

pub fn backup_child_path(path: &str) -> String {
    format!("Backup path for {path}: ")
}
pub fn backup_child_unmanaged(path: &str) -> String {
    format!("{path} is not managed. Backup only applies to managed repositories.")
}
pub fn backup_child_run(path: &str) -> String {
    format!("Run backup for {path} now?")
}
pub fn backup_missing(path: &str) -> String {
    format!("{path} has no backup path. Use --path.")
}
pub fn backup_path_saved(path: &str) -> String {
    format!("{path}: backup path saved.")
}
pub fn backup_updated(path: &str) -> String {
    format!("{path}: backup updated.")
}
pub fn backup_paused(path: &str) -> String {
    format!("{path}: backup paused.")
}
pub fn backup_continued(path: &str) -> String {
    format!("{path}: backup continued.")
}
pub fn backup_unregistered(path: &str) -> String {
    format!("{path}: backup unregistered.")
}
pub fn backup_file_updated(path: &str) -> String {
    format!("...{path} updated at the destination.")
}
pub fn backup_file_missing(path: &str, deleted: bool) -> String {
    let fate = if deleted { "deleted at the destination" } else { "kept at the destination" };
    format!("...{path} is no longer in the source and was {fate}.")
}
pub fn backup_file_copy_failed(path: &str, error: &str) -> String {
    format!("...{path} could not be copied to the destination: {error}")
}
pub fn backup_totals(checked: usize, updated: usize, gone: usize, deleted: bool, errors: usize) -> String {
    let kind = if deleted { "deleted" } else { "zombies" };
    format!("totals: {checked} files checked, {updated} files updated, {gone} files {kind}, {errors} files with transfer error.")
}
pub fn backup_child_quiet(path: &str) -> String {
    format!("WARN {path}: child repository has no backup configuration.")
}
pub fn backup_dest_failed(path: &str, error: &str) -> String {
    format!("cannot create {path}: {error}")
}
pub fn backup_active_view(dest: &str) -> String {
    format!("active {dest}")
}
pub fn backup_outdated_view(dest: &str) -> String {
    format!("outdated {dest}")
}
pub fn backup_paused_view(dest: &str) -> String {
    format!("paused {dest}")
}
pub fn archive_confirm(repo: &str) -> String {
    format!("Do you confirm to send {repo} to the archive folder?")
}
pub fn archive_path_failed(path: &str, error: &str) -> String {
    format!("cannot create {path}: {error}")
}
pub fn archive_already(repo: &str) -> String {
    format!("{repo} is already archived.")
}
pub fn archive_done(repo: &str) -> String {
    format!("{repo} archived.")
}
pub fn archive_restore_confirm(repo: &str) -> String {
    format!("Restore {repo} from the archive?")
}
pub fn archive_restored(repo: &str) -> String {
    format!("{repo} restored.")
}
pub fn archive_not_archived(repo: &str) -> String {
    format!("{repo} is not archived.")
}
pub fn archive_origin_busy(path: &str) -> String {
    format!("{path} already exists.")
}
pub fn archive_move_failed(path: &str, error: &str) -> String {
    format!("cannot move {path}: {error}")
}
pub fn archive_hidden(count: usize) -> String {
    let s = if count == 1 { "" } else { "s" };
    format!("there are more {count} repo{s} archived not shown in this list.")
}
pub fn release_path_failed(path: &str, error: &str) -> String {
    format!("cannot create {path}: {error}")
}
pub fn release_no_template(repo: &str) -> String {
    format!("{repo} has not implemented the repols template.")
}
pub fn release_script_missing(path: &str) -> String {
    format!("{path} was not found.")
}
pub fn release_path_off_path(path: &str) -> String {
    format!("{path} is not on the user PATH. Adding it.")
}
pub fn release_path_missing_disk(path: &str) -> String {
    format!("{path} was not found. Creating it.")
}
pub fn release_path_added(path: &str) -> String {
    format!("{path} was added to the user PATH. Open a new terminal to use it.")
}
pub fn release_path_already(path: &str) -> String {
    format!("{path} is already on the user PATH.")
}
pub fn release_path_denied(path: &str) -> String {
    format!("{path} is not on the system PATH. Adding it requires elevation, or you can add the path to PATH yourself.")
}
pub fn release_ok(repo: &str) -> String {
    format!("Release of {repo} finished.")
}
pub fn release_failed(repo: &str, code: i32) -> String {
    format!("Release of {repo} failed with exit code {code}.")
}
pub fn release_prompt(repo: &str) -> String {
    format!(
        "Copy this prompt into the AI of {repo}:\n\n- Create core/scripts/release.ps1 (on Windows) or core/scripts/release.sh (on Linux). The script must accept the --local-dest parameter with the release destination folder. Ask the user what should be compiled and which files should be moved to the destination folder. The script must exit with code 0 on success. Show what will change and apply only after a yes."
    )
}
pub fn category_exists(name: &str) -> String {
    format!("{name} is already registered. Use `repols category {name} --path`.")
}
pub fn category_unknown(name: &str) -> String {
    format!("{name} is not a registered category.")
}
pub fn category_folder_missing(path: &str) -> String {
    format!("{path} is not a folder.")
}
pub fn category_added(name: &str, path: &str) -> String {
    format!("{name} registered at {path}.")
}
pub fn category_path_saved(name: &str, path: &str) -> String {
    format!("{name} now uses {path}.")
}
