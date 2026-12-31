//! Textos da tela. `en.rs` e `pt_br.rs` têm os mesmos nomes. Este módulo escolhe o arquivo.

pub(crate) mod en;
pub(crate) mod pt_br;

use std::cell::Cell;

use crate::domain::{GitHost, RepoStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    PtBr,
}

impl Lang {
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "en" => Some(Self::En),
            "pt-br" => Some(Self::PtBr),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::PtBr => "pt-br",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskWord {
    Todo,
    Doing,
    Done,
}

thread_local! {
    static CURRENT: Cell<Lang> = const { Cell::new(Lang::En) };
}

pub fn lang() -> Lang {
    CURRENT.with(|cell| cell.get())
}

pub fn set_lang(lang: Lang) {
    CURRENT.with(|cell| cell.set(lang));
}

/// A pergunta inicial sai dos dois arquivos, porque a escolha ainda não existe.
pub fn language_question() -> String {
    format!("{} / {} ", en::CHOOSE_LANGUAGE, pt_br::CHOOSE_LANGUAGE)
}

pub fn status_label(status: &RepoStatus) -> String {
    match status {
        RepoStatus::Custom(text) => text.clone(),
        other => match lang() {
            Lang::En => en::status(other),
            Lang::PtBr => pt_br::status(other),
        }
        .to_string(),
    }
}

macro_rules! s {
    ($($fn_name:ident => $const_name:ident),* $(,)?) => {
        $(
            pub fn $fn_name() -> &'static str {
                match lang() {
                    Lang::En => en::$const_name,
                    Lang::PtBr => pt_br::$const_name,
                }
            }
        )*
    };
}

s! {
    exit => EXIT,
    select_repos => SELECT_REPOS,
    manage_all => MANAGE_ALL,
    cancel => CANCEL,
    remove_list_only => REMOVE_LIST_ONLY,
    remove_list_and_folder => REMOVE_LIST_AND_FOLDER,
    remove => REMOVE,
    maintain => MAINTAIN,
    skip => SKIP,
    update => UPDATE,
    pull => PULL,
    replace => REPLACE,
    dont_ask_again => DONT_ASK_AGAIN,
    implement => IMPLEMENT,
    yes => YES,
    no => NO,
    init_folder_question => INIT_FOLDER_QUESTION,
    init_git_question => INIT_GIT_QUESTION,
    init_template_question => INIT_TEMPLATE_QUESTION,
    hint_manage => HINT_MANAGE,
    hint_remove => HINT_REMOVE,
    no_managed => NO_MANAGED,
    managed => MANAGED,
    not_managed => NOT_MANAGED,
    none_started => NONE_STARTED,
    header_title => HEADER_TITLE,
    git_legend => GIT_LEGEND,
    template_legend => TEMPLATE_LEGEND,
    none => NONE,
    unknown => UNKNOWN,
    files_header => FILES,
    folders_header => FOLDERS,
    template_not_found => TEMPLATE_NOT_FOUND,
    path_denied_windows => PATH_DENIED_WINDOWS,
    path_denied_linux => PATH_DENIED_LINUX,
    no_git_templates => NO_GIT_TEMPLATES,
    template_try_later => TEMPLATE_TRY_LATER,
    new_terminal => NEW_TERMINAL,
    install_where => INSTALL_WHERE,
    install_user => INSTALL_USER,
    install_other => INSTALL_OTHER,
    install_path_prompt => INSTALL_PATH_PROMPT,
    install_path_required => INSTALL_PATH_REQUIRED,
    quiet_not_installed => QUIET_NOT_INSTALLED,
    help_install_path => HELP_INSTALL_PATH,
    help_install_git => HELP_INSTALL_GIT,
    help_category => HELP_CATEGORY,
    help_category_name => HELP_CATEGORY_NAME,
    help_category_path => HELP_CATEGORY_PATH,
    help_category_add => HELP_CATEGORY_ADD,
    help_init_category => HELP_INIT_CATEGORY,
    help_list_category => HELP_LIST_CATEGORY,
    init_category_question => INIT_CATEGORY_QUESTION,
    no_category => NO_CATEGORY,
    category_none => CATEGORY_NONE,
    category_add_usage => CATEGORY_ADD_USAGE,
    category_path_usage => CATEGORY_PATH_USAGE,
    category_name_required => CATEGORY_NAME_REQUIRED,
    install_git_question => INSTALL_GIT_QUESTION,
    not_implemented => NOT_IMPLEMENTED,
    not_versioned => NOT_VERSIONED,
    not_used => NOT_USED,
    confirm_rules => CONFIRM_RULES,
    invalid_option => INVALID_OPTION,
    no_template_update => NO_TEMPLATE_UPDATE,
    no_managed_update => NO_MANAGED_UPDATE,
    unimplemented_file => UNIMPLEMENTED_FILE,
    section2_stays => SECTION2_STAYS,
    section1_becomes => SECTION1_BECOMES,
    skip_word => SKIP_WORD,
    ok_word => OK_WORD,
    template_changed => TEMPLATE_CHANGED,
    template_dirty => TEMPLATE_DIRTY,
    template_remote_ask => TEMPLATE_REMOTE_ASK,
    template_remote => TEMPLATE_REMOTE,
    template_pull_failed => TEMPLATE_PULL_FAILED,
    template_label => TEMPLATE_LABEL,
    version_label => VERSION_LABEL,
    commit_label => COMMIT_LABEL,
    remote_label => REMOTE_LABEL,
    path_requires_folder => PATH_REQUIRES_FOLDER,
    path_quiet_needs_copy => PATH_QUIET_NEEDS_COPY,
    repo_or_all_not_both => REPO_OR_ALL_NOT_BOTH,
    repo_or_all => REPO_OR_ALL,
    template_quiet_needs_force => TEMPLATE_QUIET_NEEDS_FORCE,
    update_quiet_needs_force => UPDATE_QUIET_NEEDS_FORCE,
    not_in_list => NOT_IN_LIST,
    interrupted => INTERRUPTED,
    menu_needs_terminal => MENU_NEEDS_TERMINAL,
    lang_required => LANG_REQUIRED,
    fail => FAIL,
    opener_names => OPENER_NAMES,
    no_default_opener => NO_DEFAULT_OPENER,
    use_default_or_path => USE_DEFAULT_OR_PATH,
    default_does_not_open => DEFAULT_DOES_NOT_OPEN,
    open_usage_path => OPEN_USAGE_PATH,
    missing_repo_usage => MISSING_REPO_USAGE,
    missing_target => MISSING_TARGET,
    open_usage => OPEN_USAGE,
    browse_windows_only => BROWSE_WINDOWS_ONLY,
    no_git => NO_GIT,
    dirty => DIRTY,
    clean => CLEAN,
    no_remote => NO_REMOTE,
    no_upstream => NO_UPSTREAM,
    reject_install => REJECT_INSTALL,
    reject_no_version => REJECT_NO_VERSION,
    reject_current => REJECT_CURRENT,
    folder_not_created => FOLDER_NOT_CREATED,
    template_has_no_version => TEMPLATE_HAS_NO_VERSION,
    provide_path_or_all_not_both => PROVIDE_PATH_OR_ALL_NOT_BOTH,
    provide_path_or_all => PROVIDE_PATH_OR_ALL,
    about => ABOUT,
    help_no_color => HELP_NO_COLOR,
    help_usage => HELP_USAGE,
    help_arguments => HELP_ARGUMENTS,
    help_options => HELP_OPTIONS,
    help_commands => HELP_COMMANDS,
    help_options_token => HELP_OPTIONS_TOKEN,
    help_command_token => HELP_COMMAND_TOKEN,
    help_print_help => HELP_PRINT_HELP,
    help_print_version => HELP_PRINT_VERSION,
    help_aliases => HELP_ALIASES,
    help_list => HELP_LIST,
    help_fetch => HELP_FETCH,
    help_sort => HELP_SORT,
    help_init => HELP_INIT,
    help_init_template => HELP_INIT_TEMPLATE,
    help_init_no_template => HELP_INIT_NO_TEMPLATE,
    help_init_git => HELP_INIT_GIT,
    help_init_no_git => HELP_INIT_NO_GIT,
    help_scan => HELP_SCAN,
    help_quiet_scan => HELP_QUIET_SCAN,
    help_force_scan => HELP_FORCE_SCAN,
    help_update => HELP_UPDATE,
    help_all => HELP_ALL,
    help_quiet_update => HELP_QUIET_UPDATE,
    help_force => HELP_FORCE,
    help_remove => HELP_REMOVE,
    help_remove_target => HELP_REMOVE_TARGET,
    help_view => HELP_VIEW,
    help_target => HELP_TARGET,
    help_fetch_view => HELP_FETCH_VIEW,
    help_quiet_view => HELP_QUIET_VIEW,
    help_wrap => HELP_WRAP,
    help_max_col => HELP_MAX_COL,
    help_last_prompt => HELP_LAST_PROMPT,
    help_template => HELP_TEMPLATE,
    help_pull => HELP_PULL,
    help_quiet_template => HELP_QUIET_TEMPLATE,
    help_install => HELP_INSTALL,
    help_template_update => HELP_TEMPLATE_UPDATE,
    help_template_all => HELP_TEMPLATE_ALL,
    help_quiet_template_update => HELP_QUIET_TEMPLATE_UPDATE,
    help_force_template => HELP_FORCE_TEMPLATE,
    help_path => HELP_PATH,
    help_copy => HELP_COPY,
    help_reference => HELP_REFERENCE,
    help_path_default => HELP_PATH_DEFAULT,
    help_quiet_path => HELP_QUIET_PATH,
    help_open => HELP_OPEN,
    help_open_default => HELP_OPEN_DEFAULT,
    help_open_path => HELP_OPEN_PATH,
    help_open_admin => HELP_OPEN_ADMIN,
    help_browse => HELP_BROWSE,
    help_note => HELP_NOTE,
    help_note_text => HELP_NOTE_TEXT,
    help_note_clear => HELP_NOTE_CLEAR,
    help_note_quiet => HELP_NOTE_QUIET,
    note_input => NOTE_INPUT,
    note_delete => NOTE_DELETE,
    note_clear_needs_no_text => NOTE_CLEAR_NEEDS_NO_TEXT,
    help_tool_or_repo => HELP_TOOL_OR_REPO,
    help_open_repo => HELP_OPEN_REPO,
    help_lang => HELP_LANG,
    help_lang_code => HELP_LANG_CODE,
    key_name => KEY_NAME,
    key_path => KEY_PATH,
    key_description => KEY_DESCRIPTION,
    key_stack => KEY_STACK,
    key_updated => KEY_UPDATED,
    key_status => KEY_STATUS,
    key_tasks => KEY_TASKS,
    key_container => KEY_CONTAINER,
    key_extra => KEY_EXTRA,
    key_git => KEY_GIT,
    key_branch => KEY_BRANCH,
    key_commit => KEY_COMMIT,
    key_remote => KEY_REMOTE,
    key_repols_ver => KEY_REPOLS_VER,
    key_template => KEY_TEMPLATE,
    key_agent_note => KEY_AGENT_NOTE,
    key_user_notes => KEY_USER_NOTES,
    key_prompt => KEY_PROMPT,
    key_llm => KEY_LLM,
    key_started => KEY_STARTED,
    key_finished => KEY_FINISHED,
    key_duration => KEY_DURATION,
    key_backup => KEY_BACKUP,
    backup_legend => BACKUP_LEGEND,
    help_archive => HELP_ARCHIVE,
    help_archive_path => HELP_ARCHIVE_PATH,
    help_archive_unarchive => HELP_ARCHIVE_UNARCHIVE,
    help_archive_quiet => HELP_ARCHIVE_QUIET,
    help_archive_force => HELP_ARCHIVE_FORCE,
    archive_path_prompt => ARCHIVE_PATH_PROMPT,
    archive_path_missing => ARCHIVE_PATH_MISSING,
    archive_path_saved => ARCHIVE_PATH_SAVED,
    archive_empty => ARCHIVE_EMPTY,
    archive_quiet_force => ARCHIVE_QUIET_FORCE,
    archive_unarchive_path => ARCHIVE_UNARCHIVE_PATH,
    help_backup => HELP_BACKUP,
    help_backup_path => HELP_BACKUP_PATH,
    help_backup_all => HELP_BACKUP_ALL,
    help_backup_unregister => HELP_BACKUP_UNREGISTER,
    help_backup_pause => HELP_BACKUP_PAUSE,
    help_backup_continue => HELP_BACKUP_CONTINUE,
    help_backup_include => HELP_BACKUP_INCLUDE,
    help_backup_no_include => HELP_BACKUP_NO_INCLUDE,
    help_backup_delete => HELP_BACKUP_DELETE,
    help_backup_no_delete => HELP_BACKUP_NO_DELETE,
    help_backup_quiet => HELP_BACKUP_QUIET,
    help_backup_force => HELP_BACKUP_FORCE,
    help_backup_schedule => HELP_BACKUP_SCHEDULE,
    help_backup_schedule_state => HELP_BACKUP_SCHEDULE_STATE,
    help_release => HELP_RELEASE,
    help_release_path => HELP_RELEASE_PATH,
    help_release_quiet => HELP_RELEASE_QUIET,
    release_path_prompt => RELEASE_PATH_PROMPT,
    release_path_saved => RELEASE_PATH_SAVED,
    release_path_missing => RELEASE_PATH_MISSING,
    release_needs_repo => RELEASE_NEEDS_REPO,
    backup_path_prompt => BACKUP_PATH_PROMPT,
    backup_created_ignore => BACKUP_CREATED_IGNORE,
    backup_delete_missing => BACKUP_DELETE_MISSING,
    backup_include_children => BACKUP_INCLUDE_CHILDREN,
    backup_child_empty => BACKUP_CHILD_EMPTY,
    backup_run_now => BACKUP_RUN_NOW,
    backup_schedule_ask => BACKUP_SCHEDULE_ASK,
    backup_schedule_on => BACKUP_SCHEDULE_ON,
    backup_schedule_off => BACKUP_SCHEDULE_OFF,
    backup_schedule_windows => BACKUP_SCHEDULE_WINDOWS,
    backup_schedule_failed => BACKUP_SCHEDULE_FAILED,
    backup_schedule_denied => BACKUP_SCHEDULE_DENIED,
    backup_needs_repo => BACKUP_NEEDS_REPO,
    backup_all_with_repo => BACKUP_ALL_WITH_REPO,
    backup_pause_continue => BACKUP_PAUSE_CONTINUE,
    backup_unregister_conflict => BACKUP_UNREGISTER_CONFLICT,
    backup_children_conflict => BACKUP_CHILDREN_CONFLICT,
    backup_delete_conflict => BACKUP_DELETE_CONFLICT,
    backup_none => BACKUP_NONE,
    backup_schedule_usage => BACKUP_SCHEDULE_USAGE,
    management_prompt => MANAGEMENT_PROMPT,
    template_prompt => TEMPLATE_PROMPT,
    no_status => NO_STATUS,
}

macro_rules! fwd {
    ($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty) => {
        pub fn $name($($arg: $ty),*) -> $ret {
            match lang() {
                Lang::En => en::$name($($arg),*),
                Lang::PtBr => pt_br::$name($($arg),*),
            }
        }
    };
}

fwd!(task_bar_full(count: u32, word: TaskWord) -> String);
fwd!(task_bar_typed(count: u32, word: TaskWord) -> String);
fwd!(task_brief(count: u32, word: TaskWord) -> String);
fwd!(root_title(folders: usize, files: usize) -> String);
fwd!(all_remaining(n: usize) -> String);
fwd!(language_set(code: &str) -> String);
fwd!(unknown_lang(code: &str) -> String);
fwd!(clap_unrecognized_subcommand(name: &str) -> String);
fwd!(clap_unexpected_argument(name: &str) -> String);
fwd!(clap_argument_conflict(arg: &str, other: &str) -> String);
fwd!(clap_missing_required(args: &str) -> String);
fwd!(clap_invalid_value(value: &str, arg: &str) -> String);
fwd!(clap_parse_fallback(detail: &str) -> String);
fwd!(missing_no_file(path: &str) -> String);
fwd!(missing_absent(path: &str) -> String);
fwd!(update_prompt(path: &str, from: &str, to: &str) -> String);
fwd!(managed_ok(path: &str) -> String);
fwd!(managed_fail(path: &str) -> String);
fwd!(removed_list(path: &str) -> String);
fwd!(removed_list_and_folder(path: &str) -> String);
fwd!(could_not_remove(path: &str) -> String);
fwd!(updated_ok(path: &str) -> String);
fwd!(could_not_update(path: &str) -> String);
fwd!(from_updated_at(minute: &str) -> String);
fwd!(from_last_commit(minute: &str) -> String);
fwd!(needs_update_to(version: &str) -> String);
fwd!(implemented_note(version: &str) -> String);
fwd!(delivered_note(repo: &str, delivered: &str) -> String);
fwd!(behind_note(repo: &str, available: &str) -> String);
fwd!(remote_ahead(remote: u32, local: u32) -> String);
fwd!(no_match_empty() -> String);
fwd!(no_match(target: &str) -> String);
fwd!(many_matches(target: &str) -> String);
fwd!(unknown_opener(name: &str) -> String);
fwd!(not_a_file(path: &str) -> String);
fwd!(not_a_folder(path: &str) -> String);
fwd!(not_a_folder_label(path: &str) -> String);
fwd!(init_folder_failed(path: &str, error: &str) -> String);
fwd!(exited_with(program: &str, code: &str) -> String);
fwd!(program_not_found(program: &str) -> String);
fwd!(could_not_start(program: &str, error: &str) -> String);
fwd!(default_opener_is(name: &str) -> String);
fwd!(opener_path_is(name: &str, path: &str) -> String);
fwd!(opening_with(dir: &str, program: &str) -> String);
fwd!(opening_explorer(path: &str) -> String);
fwd!(note_saved(path: &str) -> String);
fwd!(note_deleted(path: &str) -> String);
fwd!(note_missing(path: &str) -> String);
fwd!(received_template(repo: &str, version: &str) -> String);
fwd!(could_not_receive(repo: &str) -> String);
fwd!(template_update_prompt(path: &str, from: &str, to: &str) -> String);
fwd!(init_template_update_question(from: &str, to: &str) -> String);
fwd!(template_unversioned_prompt(path: &str) -> String);
fwd!(template_unused_prompt(path: &str) -> String);
fwd!(template_mismatch_prompt(path: &str) -> String);
fwd!(was_not_found(path: &str) -> String);
fwd!(does_not_match(path: &str) -> String);
fwd!(template_is_at(place: &str) -> String);
fwd!(template_version_is(version: &str) -> String);
fwd!(remote_check_failed(error: &str) -> String);
fwd!(plan_line(path: &str, from: &str, to: &str) -> String);
fwd!(skip_path(path: &str) -> String);
fwd!(ok_path(path: &str) -> String);
fwd!(no_managed_repo(path: &str) -> String);
fwd!(folder_not_found(path: &str) -> String);
fwd!(already_exists(path: &str) -> String);
fwd!(read_config(error: &str) -> String);
fwd!(invalid_config(error: &str) -> String);
fwd!(create_config_folder(error: &str) -> String);
fwd!(serialize_config(error: &str) -> String);
fwd!(write_config(error: &str) -> String);
fwd!(read_file(path: &str, error: &str) -> String);
fwd!(invalid_managed(error: &str) -> String);
fwd!(write_file(path: &str, error: &str) -> String);
fwd!(remove_dir(path: &str, error: &str) -> String);
fwd!(git_failed(args: &str) -> String);
fwd!(copied_to(path: &str) -> String);
fwd!(install_forbidden(path: &str) -> String);
fwd!(quiet_path_missing(path: &str) -> String);
fwd!(add_path_yourself(path: &str) -> String);
fwd!(config_created(path: &str) -> String);
fwd!(template_downloaded(path: &str) -> String);
fwd!(template_download_failed(error: &str) -> String);
fwd!(backup_child_path(path: &str) -> String);
fwd!(backup_child_unmanaged(path: &str) -> String);
fwd!(backup_child_run(path: &str) -> String);
fwd!(backup_missing(path: &str) -> String);
fwd!(backup_path_saved(path: &str) -> String);
fwd!(backup_updated(path: &str) -> String);
fwd!(backup_paused(path: &str) -> String);
fwd!(backup_continued(path: &str) -> String);
fwd!(backup_unregistered(path: &str) -> String);
fwd!(backup_file_updated(path: &str) -> String);
fwd!(backup_file_missing(path: &str, deleted: bool) -> String);
fwd!(backup_file_copy_failed(path: &str, error: &str) -> String);
fwd!(backup_totals(checked: usize, updated: usize, gone: usize, deleted: bool, errors: usize) -> String);
fwd!(backup_child_quiet(path: &str) -> String);
fwd!(backup_dest_failed(path: &str, error: &str) -> String);
fwd!(backup_active_view(dest: &str) -> String);
fwd!(backup_outdated_view(dest: &str) -> String);
fwd!(backup_paused_view(dest: &str) -> String);
fwd!(archive_confirm(repo: &str) -> String);
fwd!(archive_path_failed(path: &str, error: &str) -> String);
fwd!(archive_already(repo: &str) -> String);
fwd!(archive_done(repo: &str) -> String);
fwd!(archive_restore_confirm(repo: &str) -> String);
fwd!(archive_restored(repo: &str) -> String);
fwd!(archive_not_archived(repo: &str) -> String);
fwd!(archive_origin_busy(path: &str) -> String);
fwd!(archive_move_failed(path: &str, error: &str) -> String);
fwd!(archive_hidden(count: usize) -> String);
fwd!(release_path_failed(path: &str, error: &str) -> String);
fwd!(release_no_template(repo: &str) -> String);
fwd!(release_script_missing(path: &str) -> String);
fwd!(release_path_off_path(path: &str) -> String);
fwd!(release_path_missing_disk(path: &str) -> String);
fwd!(release_path_added(path: &str) -> String);
fwd!(release_path_already(path: &str) -> String);
fwd!(release_path_denied(path: &str) -> String);
fwd!(release_ok(repo: &str) -> String);
fwd!(release_failed(repo: &str, code: i32) -> String);
fwd!(release_prompt(repo: &str) -> String);
fwd!(could_not_copy(error: &str) -> String);
fwd!(category_exists(name: &str) -> String);
fwd!(category_unknown(name: &str) -> String);
fwd!(category_folder_missing(path: &str) -> String);
fwd!(category_added(name: &str, path: &str) -> String);
fwd!(category_path_saved(name: &str, path: &str) -> String);
fwd!(terminal(error: &str) -> String);
fwd!(read_answer(error: &str) -> String);

pub fn host_words(host: GitHost) -> &'static str {
    match lang() {
        Lang::En => en::host_words(host),
        Lang::PtBr => pt_br::host_words(host),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Guard(Lang);

    impl Guard {
        fn set(next: Lang) -> Self {
            let previous = super::lang();
            set_lang(next);
            Self(previous)
        }
    }

    impl Drop for Guard {
        fn drop(&mut self) {
            set_lang(self.0);
        }
    }

    #[test]
    fn parse_accepts_only_the_two_codes() {
        assert_eq!(Lang::parse("en"), Some(Lang::En));
        assert_eq!(Lang::parse("PT-BR"), Some(Lang::PtBr));
        assert_eq!(Lang::parse("pt"), None);
        assert_eq!(Lang::En.code(), "en");
        assert_eq!(Lang::PtBr.code(), "pt-br");
    }

    #[test]
    fn portuguese_labels_differ_and_the_guard_restores_english() {
        assert_eq!(status_label(&RepoStatus::Active), "ACTIVE");
        assert_eq!(exit(), "Exit");
        assert!(release_prompt("my-repo").contains("Copy this prompt into the AI of my-repo"));
        assert!(release_prompt("my-repo").contains("--local-dest"));
        {
            let _guard = Guard::set(Lang::PtBr);
            assert_eq!(status_label(&RepoStatus::NotFound), "NÃO ENCONTRADO");
            assert_eq!(exit(), "Sair");
            assert!(language_question().contains("Choose the language"));
            assert!(language_question().contains("Escolha o idioma"));
            assert!(release_prompt("my-repo").contains("Copie este prompt para a IA de my-repo"));
            assert!(release_prompt("my-repo").contains("--local-dest"));
        }
        assert_eq!(status_label(&RepoStatus::Active), "ACTIVE");
    }
}
