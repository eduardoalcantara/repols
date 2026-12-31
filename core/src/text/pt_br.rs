//! Textos da tela em português do Brasil.

use super::TaskWord;
use crate::domain::{GitHost, RepoStatus};

pub const EXIT: &str = "Sair";
pub const SELECT_REPOS: &str = "Escolher repositórios da lista acima";
pub const MANAGE_ALL: &str = "Gerenciar todos os repositórios acima";
pub const CANCEL: &str = "cancelar";
pub const REMOVE_LIST_ONLY: &str = "tirar só desta lista";
pub const REMOVE_LIST_AND_FOLDER: &str = "tirar desta lista e a configuração da pasta do repositório";
pub const REMOVE: &str = "Remover";
pub const MAINTAIN: &str = "Manter";
pub const SKIP: &str = "Pular";
pub const UPDATE: &str = "Atualizar";
pub const PULL: &str = "Trazer";
pub const REPLACE: &str = "Substituir";
pub const DONT_ASK_AGAIN: &str = "Não perguntar de novo";
pub const IMPLEMENT: &str = "Implementar";
pub const YES: &str = "Sim";
pub const NO: &str = "Não";
pub const INIT_FOLDER_QUESTION: &str = "Esta pasta não existe. Criar a pasta?";
pub const INIT_GIT_QUESTION: &str = "Esta pasta não tem .git. Inicializar o git?";
pub const INIT_TEMPLATE_QUESTION: &str = "Instalar o template neste repositório?";
pub const HINT_MANAGE: &str = "Selecione os repositórios com ESPAÇO, ENTER confirma e ESC sai.";
pub const HINT_REMOVE: &str = "Selecione os repositórios para tirar com ESPAÇO, ENTER confirma e ESC sai.";
pub const CHOOSE_LANGUAGE: &str = "Escolha o idioma do repols:";
pub const NO_MANAGED: &str = "Nenhum repositório gerenciado.";
pub const MANAGED: &str = "Gerenciados:";
pub const NOT_MANAGED: &str = "Não gerenciados:";
pub const NONE_STARTED: &str = "Nenhum repositório foi iniciado.";
pub const HEADER_TITLE: &str = "GERENCIADOR DE REPOSITÓRIOS";
pub const GIT_LEGEND: &str = "GH GitHub, GL GitLab, G2 ambos, GX outro git remoto, G! sem git, R:! sem remoto, R: remoto à frente, L: local à frente, - sem upstream, * sujo";
pub const TEMPLATE_LEGEND: &str = "T template em dia, T^ desatualizado, T* não aplicado, T? sem versão, T! não usa";
pub const NONE: &str = "nenhum";
pub const UNKNOWN: &str = "desconhecida";
pub const FILES: &str = "ARQUIVOS";
pub const FOLDERS: &str = "PASTAS";
pub const TEMPLATE_NOT_FOUND: &str = "template não encontrado";
pub const PATH_DENIED_WINDOWS: &str = "o repols não pode alterar o PATH do usuário. Execute de novo com Abrir como administrador.";
pub const PATH_DENIED_LINUX: &str = "o repols não pode alterar o PATH do usuário. Execute de novo com sudo.";
pub const NO_GIT_TEMPLATES: &str = "o git não foi encontrado, então o repols ainda não pode instalar templates nos seus repositórios.";
pub const TEMPLATE_TRY_LATER: &str = "Mais tarde, `repols template` verifica de novo a pasta do template e baixa quando o git estiver disponível.";
pub const NEW_TERMINAL: &str = "Abra um terminal novo para usar o comando `repols`.";
pub const INSTALL_WHERE: &str = "Você deseja instalar o repols em qual local?";
pub const INSTALL_USER: &str = "Pasta do usuário";
pub const INSTALL_OTHER: &str = "Outra pasta";
pub const INSTALL_PATH_PROMPT: &str = "Caminho da instalação: ";
pub const INSTALL_PATH_REQUIRED: &str = "O caminho da instalação é obrigatório.";
pub const QUIET_NOT_INSTALLED: &str = "o repols não está instalado. Use --install-path.";
pub const HELP_INSTALL_PATH: &str = "Instala o repols nesta pasta sem perguntar.";
pub const HELP_INSTALL_GIT: &str = "Instala o git na primeira instalação, sem perguntar.";
pub const HELP_CATEGORY: &str = "Lista as categorias registradas, ou registra uma.";
pub const HELP_CATEGORY_NAME: &str = "Categoria registrada cujo caminho muda.";
pub const HELP_CATEGORY_PATH: &str = "Pasta nova da categoria.";
pub const HELP_CATEGORY_ADD: &str = "Registra uma categoria e a pasta dela.";
pub const HELP_INIT_CATEGORY: &str = "Grava esta categoria registrada no arquivo novo.";
pub const HELP_LIST_CATEGORY: &str = "Mostra só os repositórios desta categoria registrada.";
pub const INIT_CATEGORY_QUESTION: &str = "A qual categoria este repositório pertence?";
pub const NO_CATEGORY: &str = "sem categoria";
pub const CATEGORY_NONE: &str = "Nenhuma categoria está registrada.";
pub const CATEGORY_ADD_USAGE: &str = "Use `repols category add <cat> <path>`.";
pub const CATEGORY_PATH_USAGE: &str = "Use `repols category <cat> --path <pasta>`.";
pub const CATEGORY_NAME_REQUIRED: &str = "O nome da categoria é obrigatório.";
pub const INSTALL_GIT_QUESTION: &str = "O git é necessário para baixar o template. Instalar o git?";
pub const NOT_IMPLEMENTED: &str = "(não implementado)";
pub const NOT_VERSIONED: &str = "sem versão (parece o template)";
pub const NOT_USED: &str = "não usa";
pub const CONFIRM_RULES: &str = "Atualizar as regras? 1 = sim, 0 = não. Enter = 0.";
pub const INVALID_OPTION: &str = "Opção inválida. Digite 1 ou 0.";
pub const NO_TEMPLATE_UPDATE: &str = "Nenhum repositório precisa de atualização de template.";
pub const NO_MANAGED_UPDATE: &str = "Nenhum .managed-repo precisa de atualização.";
pub const UNIMPLEMENTED_FILE: &str = "Este arquivo não foi implementado. A atualização substitui o .managed-repo.";
pub const SECTION2_STAYS: &str = "A seção 2 fica onde o arquivo já foi implementado. A seção 1 passa a ser:";
pub const SECTION1_BECOMES: &str = "A seção 1 passa a ser:";
pub const SKIP_WORD: &str = "PULAR";
pub const OK_WORD: &str = "OK";
pub const TEMPLATE_CHANGED: &str = "O template mudou e a versão não.";
pub const TEMPLATE_DIRTY: &str = "A árvore do template está suja.";
pub const TEMPLATE_REMOTE_ASK: &str = "O template tem uma versão nova no remoto. O que você quer fazer: ";
pub const TEMPLATE_REMOTE: &str = "O template tem uma versão nova no remoto.";
pub const TEMPLATE_PULL_FAILED: &str = "O template não pôde ser trazido porque:";
pub const TEMPLATE_LABEL: &str = "Template:";
pub const VERSION_LABEL: &str = "Versão:";
pub const COMMIT_LABEL: &str = "Commit:";
pub const REMOTE_LABEL: &str = "Remoto:";
pub const PATH_REQUIRES_FOLDER: &str = "template path precisa de uma pasta ou --default";
pub const PATH_QUIET_NEEDS_COPY: &str = "template path com --quiet precisa de --copy";
pub const REPO_OR_ALL_NOT_BOTH: &str = "passe um repositório ou --all, não os dois";
pub const REPO_OR_ALL: &str = "passe um repositório ou --all";
pub const TEMPLATE_QUIET_NEEDS_FORCE: &str = "template update com --quiet precisa de --force";
pub const UPDATE_QUIET_NEEDS_FORCE: &str = "update com --quiet precisa de --force";
pub const NOT_IN_LIST: &str = "não está na lista";
pub const INTERRUPTED: &str = "interrompido";
pub const MENU_NEEDS_TERMINAL: &str = "o menu precisa de um terminal";
pub const LANG_REQUIRED: &str = "O idioma não está definido. Use: repols lang en ou repols lang pt-br.";
pub const FAIL: &str = "FALHA";
pub const OPENER_NAMES: &str = "cursor, grok, code, codex ou claude";
pub const NO_DEFAULT_OPENER: &str = "Nenhuma ferramenta padrão. Grave uma com: repols open --default cursor";
pub const USE_DEFAULT_OR_PATH: &str = "Use --default ou --path, não os dois.";
pub const DEFAULT_DOES_NOT_OPEN: &str = "--default grava a ferramenta e não abre um repositório.";
pub const OPEN_USAGE_PATH: &str = "Use: repols open <ferramenta> --path <caminho>";
pub const MISSING_REPO_USAGE: &str = "Falta o repositório. Use: repols open <repo>";
pub const MISSING_TARGET: &str = "Falta o repositório.";
pub const OPEN_USAGE: &str = "Use: repols open <repo> ou repols open <ferramenta> <repo>";
pub const BROWSE_WINDOWS_ONLY: &str = "browse abre uma pasta no Explorer do Windows.";
pub const NO_GIT: &str = "sem repositório git";
pub const DIRTY: &str = "sujo (*)";
pub const CLEAN: &str = "limpo";
pub const NO_REMOTE: &str = "sem remoto configurado";
pub const NO_UPSTREAM: &str = "sem branch upstream";
pub const BOTH_HOSTS: &str = "GitHub e GitLab";
pub const OTHER_REMOTE: &str = "outro git remoto";
pub const REJECT_INSTALL: &str = "este repositório já tem uma versão de template. Use `repols template update`.";
pub const REJECT_NO_VERSION: &str = "este repositório não tem versão de template. Use `repols template install`.";
pub const REJECT_CURRENT: &str = "o template neste repositório já está em dia.";
pub const FOLDER_NOT_CREATED: &str = "a pasta não foi criada pelo repols";
pub const TEMPLATE_HAS_NO_VERSION: &str = "o template não tem .template-version";
pub const PROVIDE_PATH_OR_ALL_NOT_BOTH: &str = "informe um caminho ou --all, não os dois";
pub const PROVIDE_PATH_OR_ALL: &str = "informe um caminho ou --all";
pub const ABOUT: &str = "Visão global dos repositórios git locais assistidos por IA";
pub const HELP_NO_COLOR: &str = "Imprime sem cor. As barras mostram a largura com |.";
pub const HELP_USAGE: &str = "Uso:";
pub const HELP_ARGUMENTS: &str = "Argumentos:";
pub const HELP_OPTIONS: &str = "Opções:";
pub const HELP_COMMANDS: &str = "Comandos:";
pub const HELP_OPTIONS_TOKEN: &str = "[OPÇÕES]";
pub const HELP_COMMAND_TOKEN: &str = "[COMANDO]";
pub const HELP_PRINT_HELP: &str = "Imprime a ajuda";
pub const HELP_PRINT_VERSION: &str = "Imprime a versão";
pub const HELP_ALIASES: &str = "apelidos:";
pub const HELP_LIST: &str = "Lista os repositórios gerenciados.";
pub const HELP_FETCH: &str = "Consulta o remoto antes de contar o que está à frente e atrás.";
pub const HELP_SORT: &str = "Ordem: updated, name, status, category. Vários campos separados por vírgula.";
pub const HELP_INIT: &str = "Cria o .managed-repo e registra o repositório.";
pub const HELP_INIT_TEMPLATE: &str = "Instala o template, ou atualiza quando este repositório já tem uma versão.";
pub const HELP_INIT_NO_TEMPLATE: &str = "Não instala nem atualiza o template.";
pub const HELP_INIT_GIT: &str = "Cria o .git nesta pasta.";
pub const HELP_INIT_NO_GIT: &str = "Deixa a pasta sem .git.";
pub const HELP_SCAN: &str = "Procura repositórios git e oferece gerenciar os de fora.";
pub const HELP_QUIET_SCAN: &str = "Não pergunta. Sem --force, para sem gerenciar.";
pub const HELP_FORCE_SCAN: &str = "Com --quiet, gerencia todo repositório de fora.";
pub const HELP_UPDATE: &str = "Atualiza as regras do .managed-repo quando a versão do arquivo é antiga.";
pub const HELP_ALL: &str = "Atualiza todo repositório da config.";
pub const HELP_QUIET_UPDATE: &str = "Não pergunta. Precisa de --force para gravar.";
pub const HELP_FORCE: &str = "Grava sem confirmação.";
pub const HELP_REMOVE: &str = "Tira repositórios do gerenciamento.";
pub const HELP_REMOVE_TARGET: &str = "Nome ou caminho do repositório a tirar.";
pub const HELP_VIEW: &str = "Mostra um repositório gerenciado.";
pub const HELP_TARGET: &str = "Nome ou caminho do repositório.";
pub const HELP_FETCH_VIEW: &str = "Consulta o remoto antes de ler a sincronização.";
pub const HELP_QUIET_VIEW: &str = "Mostra a ficha e o texto das perguntas, sem menu.";
pub const HELP_WRAP: &str = "Quebra a coluna de valor na largura do terminal.";
pub const HELP_MAX_COL: &str = "Largura máxima da coluna de valor. Também quebra.";
pub const HELP_LAST_PROMPT: &str = "Imprime o prompt inteiro e pula a ficha.";
pub const HELP_TEMPLATE: &str = "Mostra o template e pode trazê-lo ou entregá-lo.";
pub const HELP_PULL: &str = "Traz o template do remoto sem perguntar.";
pub const HELP_QUIET_TEMPLATE: &str = "Não pergunta. Com --pull, ainda traz o template.";
pub const HELP_INSTALL: &str = "Entrega o template a um repositório que não tem versão de template.";
pub const HELP_TEMPLATE_UPDATE: &str = "Entrega o template a um repositório que está atrás.";
pub const HELP_TEMPLATE_ALL: &str = "Atualiza todo repositório que está atrás.";
pub const HELP_QUIET_TEMPLATE_UPDATE: &str = "Não pergunta. Com --all, precisa de --force.";
pub const HELP_FORCE_TEMPLATE: &str = "Com --all e --quiet, grava sem perguntar.";
pub const HELP_PATH: &str = "Aponta o template para uma pasta, ou volta ao padrão.";
pub const HELP_COPY: &str = "Copia o template, inclusive o .git, sem perguntar.";
pub const HELP_REFERENCE: &str = "Grava a pasta quando ela já corresponde ao template.";
pub const HELP_PATH_DEFAULT: &str = "Limpa a pasta personalizada e confere a padrão.";
pub const HELP_QUIET_PATH: &str = "Não pergunta. Substituir uma pasta precisa de --copy.";
pub const HELP_OPEN: &str = "Abre um repositório gerenciado num editor ou agente.";
pub const HELP_OPEN_DEFAULT: &str = "Grava a ferramenta usada por `repols open <repo>`.";
pub const HELP_OPEN_PATH: &str = "Grava o executável deste nome. Um nome novo vira uma ferramenta.";
pub const HELP_OPEN_ADMIN: &str = "Executa o editor no modo elevado (como administrador).";
pub const HELP_BROWSE: &str = "Abre a pasta do repositório numa nova janela do Explorer.";
pub const HELP_NOTE: &str = "Grava a nota do usuário de um repositório gerenciado.";
pub const HELP_NOTE_TEXT: &str = "Texto da nota. Sem ele, pergunta.";
pub const HELP_NOTE_CLEAR: &str = "Apaga a nota do usuário.";
pub const HELP_NOTE_QUIET: &str = "Não pergunta. Sem texto, imprime a nota atual.";
pub const NOTE_INPUT: &str = "Nota do usuário: ";
pub const NOTE_DELETE: &str = "Apagar a nota anterior do usuário?";
pub const NOTE_CLEAR_NEEDS_NO_TEXT: &str = "--clear não recebe texto da nota";
pub const HELP_TOOL_OR_REPO: &str = "Um repositório, ou uma ferramenta quando um repositório vem depois.";
pub const HELP_OPEN_REPO: &str = "Repositório, quando o argumento anterior é a ferramenta.";
pub const HELP_LANG: &str = "Define o idioma do repols.";
pub const HELP_LANG_CODE: &str = "en ou pt-br. Sem valor, pergunta.";
pub const KEY_NAME: &str = "nome";
pub const KEY_PATH: &str = "caminho";
pub const KEY_DESCRIPTION: &str = "descrição";
pub const KEY_STACK: &str = "stack";
pub const KEY_UPDATED: &str = "atualizado";
pub const KEY_STATUS: &str = "status";
pub const KEY_TASKS: &str = "tarefas";
pub const KEY_CONTAINER: &str = "contêiner";
pub const KEY_EXTRA: &str = "extra";
pub const KEY_GIT: &str = "git";
pub const KEY_BRANCH: &str = "ramo";
pub const KEY_COMMIT: &str = "commit";
pub const KEY_REMOTE: &str = "remoto";
pub const KEY_REPOLS_VER: &str = "versão repols";
pub const KEY_TEMPLATE: &str = "template";
pub const KEY_AGENT_NOTE: &str = "nota do agente";
pub const KEY_USER_NOTES: &str = "nota do usuário";
pub const KEY_PROMPT: &str = "prompt";
pub const KEY_LLM: &str = "llm";
pub const KEY_STARTED: &str = "início";
pub const KEY_FINISHED: &str = "fim";
pub const KEY_DURATION: &str = "duração";
pub const KEY_BACKUP: &str = "backup";
pub const BACKUP_LEGEND: &str = "BK backup: nenhum, em dia, atrasado, pausado";
pub const HELP_ARCHIVE: &str = "Lista os repositórios arquivados, ou move um para a pasta de arquivados.";
pub const HELP_ARCHIVE_PATH: &str = "Grava ou troca a pasta de arquivados.";
pub const HELP_ARCHIVE_UNARCHIVE: &str = "Devolve o repositório ao caminho de origem.";
pub const HELP_ARCHIVE_QUIET: &str = "Não pergunta.";
pub const HELP_ARCHIVE_FORCE: &str = "Arquiva ou restaura sem perguntar.";
pub const ARCHIVE_PATH_PROMPT: &str = "Pasta de arquivados: ";
pub const ARCHIVE_PATH_MISSING: &str = "a pasta de arquivados não está definida. Use --path.";
pub const ARCHIVE_PATH_SAVED: &str = "Pasta de arquivados gravada.";
pub const ARCHIVE_EMPTY: &str = "Nenhum repositório arquivado.";
pub const ARCHIVE_QUIET_FORCE: &str = "--quiet exige --force.";
pub const ARCHIVE_UNARCHIVE_PATH: &str = "--unarchive não pode ser usado com --path";
pub const HELP_BACKUP: &str = "Copia um repositório gerenciado para uma pasta de backup.";
pub const HELP_BACKUP_PATH: &str = "Grava ou troca a pasta de backup.";
pub const HELP_BACKUP_ALL: &str = "Atualiza todo backup configurado que não está pausado.";
pub const HELP_BACKUP_UNREGISTER: &str = "Tira a configuração de backup. A pasta de destino fica.";
pub const HELP_BACKUP_PAUSE: &str = "Pausa este backup.";
pub const HELP_BACKUP_CONTINUE: &str = "Retoma este backup.";
pub const HELP_BACKUP_INCLUDE: &str = "Configura o backup dos repositórios filhos.";
pub const HELP_BACKUP_NO_INCLUDE: &str = "Não configura os repositórios filhos.";
pub const HELP_BACKUP_DELETE: &str = "Apaga no destino o arquivo que saiu da fonte.";
pub const HELP_BACKUP_NO_DELETE: &str = "Mantém no destino o arquivo que saiu da fonte.";
pub const HELP_BACKUP_QUIET: &str = "Não pergunta.";
pub const HELP_BACKUP_FORCE: &str = "Com --quiet, registra filho novo com o caminho preenchido.";
pub const HELP_BACKUP_SCHEDULE: &str = "Liga ou desliga o agendamento no bloqueio do Windows.";
pub const HELP_BACKUP_SCHEDULE_STATE: &str = "on ou off.";
pub const HELP_RELEASE: &str = "Executa o script de release local de um repositório gerenciado.";
pub const HELP_RELEASE_PATH: &str = "Grava ou troca a pasta comum de release.";
pub const HELP_RELEASE_QUIET: &str = "Não pergunta.";
pub const RELEASE_PATH_PROMPT: &str = "Caminho do release: ";
pub const RELEASE_PATH_SAVED: &str = "Caminho do release gravado.";
pub const RELEASE_PATH_MISSING: &str = "Não há caminho de release. Use --path.";
pub const RELEASE_NEEDS_REPO: &str = "informe um repositório ou --path";
pub const BACKUP_PATH_PROMPT: &str = "Caminho do backup: ";
pub const BACKUP_CREATED_IGNORE: &str = ".bkpignore criado. Você pode editá-lo com as mesmas regras do .gitignore.";
pub const BACKUP_DELETE_MISSING: &str = "Apagar no backup os arquivos que não estão mais no repositório?";
pub const BACKUP_INCLUDE_CHILDREN: &str = "Configurar o backup dos repositórios filhos?";
pub const BACKUP_CHILD_EMPTY: &str = "O caminho de backup do filho não pode ficar em branco.";
pub const BACKUP_RUN_NOW: &str = "Executar o backup agora?";
pub const BACKUP_SCHEDULE_ASK: &str = "Agendar backup --all quando o Windows bloquear?";
pub const BACKUP_SCHEDULE_ON: &str = "O agendamento de backup no bloqueio do Windows está ligado.";
pub const BACKUP_SCHEDULE_OFF: &str = "O agendamento de backup no bloqueio do Windows está desligado.";
pub const BACKUP_SCHEDULE_WINDOWS: &str = "O agendamento de backup está disponível no Windows.";
pub const BACKUP_SCHEDULE_FAILED: &str = "Não foi possível alterar a tarefa de backup do Windows.";
pub const BACKUP_SCHEDULE_DENIED: &str = "Não foi possível alterar a tarefa de backup do Windows: acesso negado. Abra o terminal como administrador e execute `repols backup schedule on`.";
pub const BACKUP_NEEDS_REPO: &str = "informe um repositório ou --all";
pub const BACKUP_ALL_WITH_REPO: &str = "--all não recebe um repositório";
pub const BACKUP_PAUSE_CONTINUE: &str = "--pause e --continue não podem ser usados juntos";
pub const BACKUP_UNREGISTER_CONFLICT: &str = "--unregister não pode ser usado com --path, --pause ou --continue";
pub const BACKUP_CHILDREN_CONFLICT: &str = "--include-children e --no-include-children não podem ser usados juntos";
pub const BACKUP_DELETE_CONFLICT: &str = "--delete-missing e --no-delete-missing não podem ser usados juntos";
pub const BACKUP_NONE: &str = "nenhum";
pub const BACKUP_SCHEDULE_USAGE: &str = "schedule não recebe repositório nem outra flag de backup";
pub const MANAGEMENT_PROMPT: &str = "\
Copie este prompt para a IA de cada repositório atualizado:

Leia AGENTS.md e .managed-repo na raiz. Siga as regras de .managed-repo. Leia observacao e não a edite. Preencha todo campo vazio. Escreva llm com o modelo que respondeu o prompt do usuário. Se o usuário escolheu auto, escreva o modelo que de fato respondeu, e não a palavra auto. Quando terminar de implementar este arquivo, defina implemented como true. Não volte a definir false. Defina implemented_version com o mesmo valor de version. Mostre o que vai mudar e aplique só depois de um sim.";
pub const TEMPLATE_PROMPT: &str = "\
Copie este prompt para a IA de cada repositório que recebeu o template:

- Leia AGENTS.md e .managed-repo. O template está em .repols/template. Leia as seções de .repols/template/template-changes.md acima de template_version. Compare com este repositório, mostre o que vai mudar e aplique só depois de um sim. Copie inteiro um arquivo que falta. Mescle um arquivo que este repositório já tem. Tire exatamente um _ do início do nome. Num conflito, pergunte ao usuário se a regra local deste repositório vence. Mescle o AGENTS.md que este repositório já tem com .repols/template/_AGENTS.md. Não substitua o AGENTS.md do usuário. Conserve o texto do usuário e complemente com a regra do repols e com as regras do template. Você sabe se este repositório é novo ou se já tem conteúdo fim que você criou. Se for novo, o produto novo fica em core/. Se já tem conteúdo fim, decida o que do conteúdo existente vai para core/. Não mova nem altere repositórios filhos (pastas com .git próprio); trate-os como autônomos, salvo se o usuário pedir explicitamente para movê-los. Atualize as referências de pasta e arquivo que esses movimentos exigem, nos objetos que você move e nos que deixa no lugar. Mostre esse plano e aplique só depois de um sim. Ao terminar, grave template_version e faça o commit junto com .repols/template. e pergunte ao usuário se ele quer ativar ou desativar o CCIA. Depois rode scripts/validation/validate-structure.ps1 ou scripts/validation/validate-structure.sh. Isso é necessário para que o repols, ferramenta de gerenciamento de repositórios, passe a gerenciar este repositório e traga benefícios ao usuário, como centralização, ações em conjunto, backup, status de trabalho e as outras funções do repols.";

pub fn status(status: &RepoStatus) -> &'static str {
    match status {
        RepoStatus::Active => "ATIVO",
        RepoStatus::Late => "ATRASADO",
        RepoStatus::Inactive => "INATIVO",
        RepoStatus::Forgotten => "ESQUECIDO",
        RepoStatus::NoInfo => "SEM INFO",
        RepoStatus::NoTasks => "SEM TAREFAS",
        RepoStatus::NotFound => "NÃO ENCONTRADO",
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
        TaskWord::Todo => "a fazer",
        TaskWord::Doing => "fazendo",
        TaskWord::Done => "feita",
    }
}

pub fn task_bar_full(count: u32, word: TaskWord) -> String {
    let tarefa = if count == 1 { "tarefa" } else { "tarefas" };
    let state = match word {
        TaskWord::Done if count == 1 => "feita",
        TaskWord::Done => "feitas",
        other => task_word(other),
    };
    format!(" {count} {tarefa} {state} ")
}

pub fn task_bar_typed(count: u32, word: TaskWord) -> String {
    let state = match word {
        TaskWord::Done if count == 1 => "feita",
        TaskWord::Done => "feitas",
        other => task_word(other),
    };
    format!(" {count} {state} ")
}

pub fn task_brief(count: u32, word: TaskWord) -> String {
    let state = match word {
        TaskWord::Done if count == 1 => "feita",
        TaskWord::Done => "feitas",
        other => task_word(other),
    };
    format!("{count} {state}")
}

pub fn root_title(folders: usize, files: usize) -> String {
    let pasta = if folders == 1 { "pasta" } else { "pastas" };
    let arquivo = if files == 1 { "arquivo" } else { "arquivos" };
    format!("RAIZ ({folders} {pasta}, {files} {arquivo})")
}

pub fn all_remaining(n: usize) -> String {
    format!("Todos ({n})")
}

pub fn language_set(code: &str) -> String {
    format!("Idioma: {code}.")
}

pub fn unknown_lang(code: &str) -> String {
    format!("Idioma desconhecido '{code}'. Use en ou pt-br.")
}

pub fn clap_unrecognized_subcommand(name: &str) -> String {
    format!("Subcomando '{name}' não reconhecido. Use --help.")
}

pub fn clap_unexpected_argument(name: &str) -> String {
    format!("Argumento '{name}' inesperado. Use --help.")
}

pub fn clap_argument_conflict(arg: &str, other: &str) -> String {
    format!("O argumento '{arg}' não pode ser usado com '{other}'.")
}

pub fn clap_missing_required(args: &str) -> String {
    format!("Faltam argumentos obrigatórios: {args}.")
}

pub fn clap_invalid_value(value: &str, arg: &str) -> String {
    format!("Valor '{value}' inválido para '{arg}'.")
}

pub fn clap_parse_fallback(detail: &str) -> String {
    format!("{detail}. Use --help.")
}

pub fn missing_no_file(path: &str) -> String {
    format!("{path} não tem .managed-repo. O que você quer fazer: ")
}

pub fn missing_absent(path: &str) -> String {
    format!("{path} não foi encontrado. O que você quer fazer: ")
}

pub fn update_prompt(path: &str, from: &str, to: &str) -> String {
    format!("{path} precisa de atualização do gerenciamento de {from} para {to}. O que você quer fazer: ")
}

pub fn managed_ok(path: &str) -> String {
    format!("{path} agora é gerenciado por mim.")
}

pub fn managed_fail(path: &str) -> String {
    format!("{path} não pôde ser gerenciado porque:")
}

pub fn removed_list(path: &str) -> String {
    format!("{path} foi tirado da lista.")
}

pub fn removed_list_and_folder(path: &str) -> String {
    format!("{path} foi tirado da lista e da pasta do repositório.")
}

pub fn could_not_remove(path: &str) -> String {
    format!("{path} não pôde ser tirado porque:")
}

pub fn updated_ok(path: &str) -> String {
    format!("{path} foi atualizado.")
}

pub fn could_not_update(path: &str) -> String {
    format!("{path} não pôde ser atualizado porque:")
}

pub fn from_updated_at(minute: &str) -> String {
    format!("{minute} (de updated_at)")
}

pub fn from_last_commit(minute: &str) -> String {
    format!("{minute} (do último commit)")
}

pub fn needs_update_to(version: &str) -> String {
    format!("(precisa atualizar para {version})")
}

pub fn implemented_note(version: &str) -> String {
    format!("(implementado {version})")
}

pub fn delivered_note(repo: &str, delivered: &str) -> String {
    format!("{repo} ({delivered} entregue em .repols/template)")
}

pub fn behind_note(repo: &str, available: &str) -> String {
    format!("{repo} (atualização para {available} disponível)")
}

pub fn remote_ahead(remote: u32, local: u32) -> String {
    format!("remoto à frente {remote}, local à frente {local}")
}

pub fn no_match_empty() -> String {
    "Nenhum repositório gerenciado corresponde a ''.".to_string()
}

pub fn no_match(target: &str) -> String {
    format!("Nenhum repositório gerenciado corresponde a '{target}'.")
}

pub fn many_matches(target: &str) -> String {
    format!("Mais de um repositório corresponde a '{target}':")
}

pub fn unknown_opener(name: &str) -> String {
    format!("Abertura desconhecida '{name}'. Use {OPENER_NAMES}, ou registre com: repols open {name} --path <caminho>.")
}

pub fn not_a_file(path: &str) -> String {
    format!("{path} não é um arquivo.")
}

pub fn not_a_folder(path: &str) -> String {
    format!("{path} não é uma pasta.")
}

pub fn not_a_folder_label(path: &str) -> String {
    format!("não é uma pasta: {path}")
}

pub fn init_folder_failed(path: &str, error: &str) -> String {
    format!("não foi possível criar {path}: {error}")
}

pub fn exited_with(program: &str, code: &str) -> String {
    format!("{program} saiu com status {code}.")
}

pub fn program_not_found(program: &str) -> String {
    format!("{program} não foi encontrado.")
}

pub fn could_not_start(program: &str, error: &str) -> String {
    format!("não foi possível iniciar {program}: {error}")
}

pub fn default_opener_is(name: &str) -> String {
    format!("A ferramenta padrão é {name}.")
}

pub fn opener_path_is(name: &str, path: &str) -> String {
    format!("A ferramenta {name} é {path}.")
}

pub fn opening_with(dir: &str, program: &str) -> String {
    format!("Abrindo {dir} com {program}.")
}

pub fn opening_explorer(path: &str) -> String {
    format!("Abrindo {path} no Explorer.")
}

pub fn note_saved(path: &str) -> String {
    format!("{path}: nota do usuário gravada.")
}

pub fn note_deleted(path: &str) -> String {
    format!("{path}: nota do usuário apagada.")
}

pub fn note_missing(path: &str) -> String {
    format!("{path}: sem nota do usuário.")
}

pub fn received_template(repo: &str, version: &str) -> String {
    format!("{repo} recebeu o template {version} em .repols/template.")
}

pub fn could_not_receive(repo: &str) -> String {
    format!("{repo} não pôde receber o template porque:")
}

pub fn template_update_prompt(path: &str, from: &str, to: &str) -> String {
    format!("{path} precisa de atualização de template de {from} para {to}. O que você quer fazer: ")
}

pub fn init_template_update_question(from: &str, to: &str) -> String {
    format!("Este repositório tem o template {from}. Atualizar para {to}?")
}

pub fn template_unversioned_prompt(path: &str) -> String {
    format!("{path} parece usar o template sem versão. O que você quer fazer: ")
}

pub fn template_unused_prompt(path: &str) -> String {
    format!("{path} não usa o template. O que você quer fazer: ")
}

pub fn template_mismatch_prompt(path: &str) -> String {
    format!("{path} não corresponde ao template. O que você quer fazer: ")
}

pub fn was_not_found(path: &str) -> String {
    format!("{path} não foi encontrado.")
}

pub fn does_not_match(path: &str) -> String {
    format!("{path} não corresponde ao template.")
}

pub fn template_is_at(place: &str) -> String {
    format!("O template está em {place}.")
}

pub fn template_version_is(version: &str) -> String {
    format!("O template está em {version}.")
}

pub fn remote_check_failed(error: &str) -> String {
    format!("O remoto não pôde ser conferido porque: {error}")
}

pub fn plan_line(path: &str, from: &str, to: &str) -> String {
    format!("{path}: {from} -> {to}")
}

pub fn skip_path(path: &str) -> String {
    format!("PULAR {path}")
}

pub fn ok_path(path: &str) -> String {
    format!("OK   {path}")
}

pub fn no_managed_repo(path: &str) -> String {
    format!("sem .managed-repo: {path}")
}

pub fn folder_not_found(path: &str) -> String {
    format!("pasta não encontrada: {path}")
}

pub fn already_exists(path: &str) -> String {
    format!(".managed-repo já existe: {path}")
}

pub fn read_config(error: &str) -> String {
    format!("ler config: {error}")
}

pub fn invalid_config(error: &str) -> String {
    format!("config inválida: {error}")
}

pub fn create_config_folder(error: &str) -> String {
    format!("criar pasta da config: {error}")
}

pub fn serialize_config(error: &str) -> String {
    format!("serializar config: {error}")
}

pub fn write_config(error: &str) -> String {
    format!("gravar config: {error}")
}

pub fn read_file(path: &str, error: &str) -> String {
    format!("ler {path}: {error}")
}

pub fn invalid_managed(error: &str) -> String {
    format!(".managed-repo inválido: {error}")
}

pub fn write_file(path: &str, error: &str) -> String {
    format!("gravar {path}: {error}")
}

pub fn remove_dir(path: &str, error: &str) -> String {
    format!("remover {path}: {error}")
}

pub fn git_failed(args: &str) -> String {
    format!("git {args} falhou")
}

pub fn copied_to(path: &str) -> String {
    format!("o repols foi copiado para {path}.")
}

pub fn install_forbidden(path: &str) -> String {
    format!("{path} não pode receber a instalação do repols.")
}

pub fn quiet_path_missing(path: &str) -> String {
    format!("{path} não está no PATH. Use --install-path.")
}

pub fn add_path_yourself(path: &str) -> String {
    format!("Coloque {path} no seu PATH.")
}

pub fn config_created(path: &str) -> String {
    format!("O arquivo de configuração foi criado em {path}.")
}

pub fn template_downloaded(path: &str) -> String {
    format!("O template foi baixado em {path}.")
}

pub fn template_download_failed(error: &str) -> String {
    format!("O template não pôde ser baixado: {error}")
}

pub fn could_not_copy(error: &str) -> String {
    format!("o repols não conseguiu se copiar: {error}")
}

pub fn terminal(error: &str) -> String {
    format!("terminal: {error}")
}

pub fn read_answer(error: &str) -> String {
    format!("ler resposta: {error}")
}

pub const NO_STATUS: &str = "sem status";

pub fn backup_child_path(path: &str) -> String {
    format!("Caminho do backup de {path}: ")
}
pub fn backup_child_unmanaged(path: &str) -> String {
    format!("{path} não é gerenciado. O backup só vale para repositório gerenciado.")
}
pub fn backup_child_run(path: &str) -> String {
    format!("Executar o backup de {path} agora?")
}
pub fn backup_missing(path: &str) -> String {
    format!("{path} não tem caminho de backup. Use --path.")
}
pub fn backup_path_saved(path: &str) -> String {
    format!("{path}: caminho de backup gravado.")
}
pub fn backup_updated(path: &str) -> String {
    format!("{path}: backup atualizado.")
}
pub fn backup_paused(path: &str) -> String {
    format!("{path}: backup pausado.")
}
pub fn backup_continued(path: &str) -> String {
    format!("{path}: backup retomado.")
}
pub fn backup_unregistered(path: &str) -> String {
    format!("{path}: backup removido do registro.")
}
pub fn backup_file_updated(path: &str) -> String {
    format!("...{path} atualizado no destino.")
}
pub fn backup_file_missing(path: &str, deleted: bool) -> String {
    let fate = if deleted { "excluído no destino" } else { "mantido no destino" };
    format!("...{path} não existe mais na origem e foi {fate}.")
}
pub fn backup_file_copy_failed(path: &str, error: &str) -> String {
    format!("...{path} não pôde ser copiado para o destino: {error}")
}
pub fn backup_totals(checked: usize, updated: usize, gone: usize, deleted: bool, errors: usize) -> String {
    let kind = if deleted { "apagados" } else { "zumbis" };
    format!("totais: {checked} arquivos verificados, {updated} arquivos atualizados, {gone} arquivos {kind}, {errors} arquivos com erro de transferência.")
}
pub fn backup_child_quiet(path: &str) -> String {
    format!("WARN {path}: repositório filho sem configuração de backup.")
}
pub fn backup_dest_failed(path: &str, error: &str) -> String {
    format!("não foi possível criar {path}: {error}")
}
pub fn backup_active_view(dest: &str) -> String {
    format!("ativo {dest}")
}
pub fn backup_outdated_view(dest: &str) -> String {
    format!("atrasado {dest}")
}
pub fn backup_paused_view(dest: &str) -> String {
    format!("pausado {dest}")
}
pub fn archive_confirm(repo: &str) -> String {
    format!("Confirma enviar {repo} para a pasta de arquivados?")
}
pub fn archive_path_failed(path: &str, error: &str) -> String {
    format!("não foi possível criar {path}: {error}")
}
pub fn archive_already(repo: &str) -> String {
    format!("{repo} já está arquivado.")
}
pub fn archive_done(repo: &str) -> String {
    format!("{repo} arquivado.")
}
pub fn archive_restore_confirm(repo: &str) -> String {
    format!("Restaurar {repo} do arquivo?")
}
pub fn archive_restored(repo: &str) -> String {
    format!("{repo} restaurado.")
}
pub fn archive_not_archived(repo: &str) -> String {
    format!("{repo} não está arquivado.")
}
pub fn archive_origin_busy(path: &str) -> String {
    format!("{path} já existe.")
}
pub fn archive_move_failed(path: &str, error: &str) -> String {
    format!("não foi possível mover {path}: {error}")
}
pub fn archive_hidden(count: usize) -> String {
    let s = if count == 1 { "" } else { "s" };
    format!("há mais {count} repo{s} arquivado{s} fora desta lista.")
}
pub fn release_path_failed(path: &str, error: &str) -> String {
    format!("não foi possível criar {path}: {error}")
}
pub fn release_no_template(repo: &str) -> String {
    format!("{repo} ainda não implementou o template do repols.")
}
pub fn release_script_missing(path: &str) -> String {
    format!("{path} não foi encontrado.")
}
pub fn release_path_off_path(path: &str) -> String {
    format!("{path} não está no PATH do usuário. Acrescentando.")
}
pub fn release_path_missing_disk(path: &str) -> String {
    format!("{path} não foi encontrado. Criando.")
}
pub fn release_path_added(path: &str) -> String {
    format!("{path} entrou no PATH do usuário. Abra um terminal novo para usar.")
}
pub fn release_path_already(path: &str) -> String {
    format!("{path} já está no PATH do usuário.")
}
pub fn release_path_denied(path: &str) -> String {
    format!("{path} não está no PATH do sistema. Colocá-lo pede elevação, ou você pode acrescentar o caminho no PATH à mão.")
}
pub fn release_ok(repo: &str) -> String {
    format!("Release de {repo} concluído.")
}
pub fn release_failed(repo: &str, code: i32) -> String {
    format!("Release de {repo} falhou com código {code}.")
}
pub fn release_prompt(repo: &str) -> String {
    format!(
        "Copie este prompt para a IA de {repo}:\n\n- Crie core/scripts/release.ps1 (no Windows) ou core/scripts/release.sh (no Linux). O script deve receber o parâmetro --local-dest com o caminho de destino do release. Pergunte ao usuário o que deve ser compilado e quais arquivos devem ser movidos para a pasta de destino. O script deve terminar com código 0 em caso de sucesso. Mostre o que vai mudar e aplique só depois de um sim."
    )
}
pub fn category_exists(name: &str) -> String {
    format!("{name} já está registrada. Use `repols category {name} --path`.")
}
pub fn category_unknown(name: &str) -> String {
    format!("{name} não é uma categoria registrada.")
}
pub fn category_folder_missing(path: &str) -> String {
    format!("{path} não é uma pasta.")
}
pub fn category_added(name: &str, path: &str) -> String {
    format!("{name} registrada em {path}.")
}
pub fn category_path_saved(name: &str, path: &str) -> String {
    format!("{name} passa a usar {path}.")
}
