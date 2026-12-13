# BOOTSTRAP_FLOW — executável solto

## Relação

O idioma ainda não foi escolhido, então cada aviso sai nas duas línguas, como a pergunta de [`lang_flow.md`](lang_flow.md). O template baixado aqui é o de [`template_flow.md`](template_flow.md).

## Visão geral

1. Vale quando o executável em uso não tem `repols.json` na mesma pasta. É o caso de um `repols.exe` aberto em `Downloads`.
2. Não vale para o binário compilado dentro deste repositório. O `target/` fica debaixo do `Cargo.toml` com `name = "repols"`, e esse executável segue direto para o comando.
3. O repols tenta alterar o PATH do usuário. No Windows isso é a variável de ambiente do usuário. No Linux, um bloco em `~/.profile`. Se essa gravação não for permitida, o programa para e pede para executar de novo como administrador, no Windows, ou com `sudo`, no Linux. Nada é copiado antes disso.
4. Com permissão, copia o executável para a pasta da config: `%APPDATA%\repols\` no Windows e `~/.config/repols/` no Linux. Cria `repols.json` nessa pasta quando ele ainda não existe. Um arquivo que já tenha repositórios registrados permanece.
5. Se o git estiver no PATH e a pasta padrão do template ainda não existir, clona `https://github.com/eduardoalcantara/repols-template.git`. Sem git, avisa que os templates ainda não podem ser instalados nos repositórios e que `repols template` tenta de novo.
6. `repols template`, quando não há pasta de template e a config não aponta outra, repete essa verificação: baixa se o git existir, ou avisa e para se não existir.
7. A pasta entra no PATH do usuário. Um terminal já aberto continua com o PATH antigo. O aviso pede um terminal novo quando a pasta foi acrescentada agora.
