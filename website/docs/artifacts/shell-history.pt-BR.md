# Histórico de shells Unix e REPLs { #unix-shell-and-repl-history }

## O que os históricos registram { #what-the-histories-record }

Os shells Unix e os prompts do Python e do Node.js (REPLs) salvam os comandos digitados neles em um arquivo na pasta
pessoal do usuário. No Windows, esses arquivos vêm do Git Bash, do Python e do Node.js executados no Windows e dos
sistemas de arquivos Linux das distribuições do WSL:

| Arquivo | Gravado por | Horários |
|---|---|---|
| `.bash_history` | bash (Git Bash, WSL, Cygwin e MSYS2) | Somente quando `HISTTIMEFORMAT` estava definido: uma linha `#<seconds>` antes de cada comando |
| `.sh_history` | ksh93 (um arquivo binário) ou bash no modo POSIX (texto) | Nenhum |
| `.zsh_history`, `.zhistory` | zsh | Somente com `EXTENDED_HISTORY`: o horário de início de cada comando e quanto tempo ele levou |
| `.local\share\fish\fish_history` | fish | A última execução de cada comando (`when`) e, no fish 4.8 e posteriores, a primeira (`added_when`) quando ele foi executado mais de uma vez |
| `.python_history` | O prompt do Python: GNU readline, libedit (como no macOS) ou o novo REPL do Python 3.13 e posteriores (também no Windows) | Nenhum |
| `.node_repl_history` | O prompt do Node.js (`node` sem um script) | Nenhum |

<span class="evidence-strength">Melhor conclusão:</span> alguém digitou o comando em um prompt desse programa na conta
do usuário (ou na do usuário do WSL) e, quando o shell registrou um horário, nesse horário. Uma entrada do histórico
não mostra que o comando teve êxito nem o que ele fez.

## Locais e coleta { #locations-and-collection }

```text
C:\Users\<user>\.bash_history                      Git Bash; also .python_history, .node_repl_history and the others
C:\Users\<user>\.local\share\fish\fish_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\home\<user>\.bash_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\root\.bash_history
C:\Users\<user>\AppData\Local\lxss\home\<user>\.bash_history       the first WSL release
C:\Users\<user>\AppData\Local\lxss\root\.bash_history
C:\Users\<user>\AppData\Local\wsl\<distribution>\rootfs\home\<user>\.bash_history
C:\WSL\<distribution>\rootfs\home\<user>\.bash_history              a distribution imported to a folder
```

Os mesmos nomes são lidos em cada uma dessas pastas pessoais e nos perfis de serviço e do sistema
(`C:\Windows\ServiceProfiles\<account>`, `C:\Windows\System32\config\systemprofile`). O WSL 1 guarda os arquivos de
cada distribuição em uma pasta `rootfs`. O WSL 2 os guarda em um disco `ext4.vhdx`, que o Juntei não lê: copie os
históricos de dentro dele (por exemplo, montando-o no Linux) e analise-os com `-d` ou `-f`.

A entrada por diretório e o `auto-parse` leem apenas esses nomes, sem diferenciar maiúsculas e minúsculas, em um
perfil ou em uma pasta pessoal do WSL: um `.bash_history` em `Documents`, por exemplo, não é lido. `HISTFILE`,
`PYTHON_HISTORY`, `NODE_REPL_HISTORY` e a variável `fish_history` podem salvar um histórico com outro nome ou em outro
lugar, e o Cygwin e o MSYS2 têm pastas pessoais próprias (`C:\cygwin64\home\<user>`, `C:\msys64\home\<user>`): analise
esses arquivos com `-f`, que lê qualquer arquivo e reconhece o formato pelo conteúdo quando o nome não o indica. O
Kumade coleta os históricos dos perfis de usuário e das distribuições do WSL.

## Cuidados para o analista { #analyst-cautions }

- **A maioria das entradas não tem horário.** O bash só grava carimbos de data/hora quando `HISTTIMEFORMAT` estava
  definido no shell que salvou o arquivo (a maioria das distribuições não o define), o zsh só com `EXTENDED_HISTORY`,
  e o Python, o Node.js e o ksh93 nunca. As entradas sem horário ficam na ordem em que foram salvas. Use o horário de
  modificação do arquivo e outros artefatos para posicioná-las.
- **O horário é quando o shell registrou o comando.** O bash e o fish anotam o horário em que o comando é inserido,
  antes de ele ser executado, e o zsh anota o horário de início com a duração. Um item do fish executado várias vezes
  fica com o horário da última execução em `when` depois que o fish reescreve o arquivo, o que ele faz a cada 25
  comandos, aproximadamente. O fish 4.8 e posteriores também guardam a primeira execução, no `added_when` do item.
- **Os históricos são salvos quando o shell é encerrado.** O bash, o Python, o Node.js e o zsh (a menos que
  `INC_APPEND_HISTORY` ou `SHARE_HISTORY` esteja definido) gravam o histórico quando a sessão termina, e o fish,
  depois de cada comando. Uma janela fechada ou um processo encerrado à força pode deixar uma sessão de fora, e os
  comandos de uma sessão ainda em andamento no momento da coleta não estão no arquivo.
- **Nem todo comando é salvo.** Os usuários podem desativar ou limpar o histórico (`unset HISTFILE`, `history -c`,
  `HISTFILE=/dev/null`, `fish --private`), deixar de fora os comandos que começam com um espaço (`HISTCONTROL` do
  bash, `HIST_IGNORE_SPACE` do zsh, o fish por padrão) ou os repetidos, e editar ou excluir o arquivo. Os shells
  também mantêm apenas as entradas mais recentes (o bash, 500 por padrão; o Node.js, 1000). A ausência de um comando
  não prova nada.
- **Comandos de várias linhas do bash.** Com carimbos de data/hora, as linhas que vêm depois de uma linha de carimbo,
  até a próxima, formam uma entrada, que é como o bash as lê quando `HISTTIMEFORMAT` está definido. Comandos que um
  shell sem `HISTTIMEFORMAT` acrescentou depois a esse arquivo têm a mesma aparência e passam a fazer parte da entrada
  anterior; leia as entradas longas linha por linha. Sem carimbos de data/hora, o bash salva um comando de várias
  linhas em uma única linha (`cmdhist`) ou, com `lithist`, em várias linhas que não podem ser distinguidas de comandos
  separados.
- **O Node.js deixa texto antigo para trás.** O Node.js grava o histórico por cima do início do arquivo sem
  encurtá-lo; por isso, quando o histórico fica menor, o final de uma linha mais antiga e mais longa permanece depois
  das novas: a última linha pode ser uma mistura de dois comandos (os testes do Juntei têm um caso assim).
- **O ksh93 grava duas vezes um comando executado com `r` ou `hist -s`.** Ele grava o que foi digitado (`r print`),
  marca isso como cancelado e grava o comando que foi executado. O Juntei mantém o comando cancelado como um registro
  sem `EntryNumber`.
- **O usuário é um nome de pasta.** `User` é a pasta de perfil do Windows (`Users\<name>`) ou a pasta pessoal do Linux
  (`home\<name>`, ou `root`), que no WSL corresponde à conta do Linux, não à do Windows. O nome de uma pasta de perfil
  pode ser diferente do nome da conta.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file shell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find history files in profiles and WSL home folders
  -f, --file <FILE>      Parse one history file, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -d evidence/ -t jsonl | jq -r 'select(.Time != null) | [.Time, .User, .Command] | @tsv'
juntei parse-file shell-history -f copied/.zsh_history -o zsh-history.csv
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para stdout. Sem
nenhuma das duas opções, apenas um resumo é exibido: os arquivos e as entradas de cada shell, quantas entradas têm
horário, o horário mais antigo e o mais recente, e os usuários. Adicione `-C` para sobrescrever uma saída existente. A
saída nunca é gravada sobre um dos arquivos de entrada, mesmo com `-C`.

O Juntei grava um registro para cada entrada do histórico, na ordem do arquivo, e lê cada formato da mesma forma que o
programa que o grava o lê de volta:

- **bash**: um comando por linha. Uma linha que começa com `#` seguido de um dígito é um carimbo de data/hora (o
  `HIST_TIMESTAMP_START` do bash 5.3), e as linhas depois dela formam um comando. Um carimbo de data/hora igual a 0,
  grande demais, anterior a 2004 (quando o bash começou a gravá-los) ou com algo além de dígitos depois do `#` não dá
  horário, pois pode ser uma linha de um comando, e `Problems` informa isso. Um carimbo de data/hora sem um comando
  depois dele vira um registro sem comando. O CR antes de uma quebra de linha é removido. O bash não lê uma última
  linha sem quebra de linha; o Juntei a mostra e registra isso.
- **zsh**: uma linha que termina com `\` continua na linha seguinte. `: <start>:<elapsed>;<command>` dá o horário de
  início e a duração (um horário de término, gravado por versões antigas, também dá a duração). Os bytes metafied do
  zsh são decodificados, e `\:` no início é um `:`. Uma linha que começa com `:` mas não está nessa forma é mostrada
  inteira (o zsh lê dela um comando vazio).
- **fish**: cada item `- cmd:` com as linhas `when`, `added_when` e `paths`; `\\` e `\n` são os únicos escapes. As
  linhas que o fish ignora são mantidas como registros sem `EntryNumber`, com o motivo.
- **Python**: um comando por linha. O novo REPL termina com CR cada linha de um comando de várias linhas, exceto a
  última; essas linhas formam um comando. Um arquivo que começa com `_HiStOrY_V2_` é da libedit, cujos escapes
  (`\040`, `\M-`, `\^`) são decodificados.
- **Node.js**: um comando por linha, do mais recente para o mais antigo: a primeira linha tem o maior `EntryNumber`. O
  Node.js 24 e posteriores mantêm um comando de várias linhas em uma só linha, com as linhas dele em ordem inversa e
  CR entre elas; o Juntei as mostra na ordem em que foram digitadas.
- **ksh93**: um `.sh_history` que começa com o byte 0x81 é o histórico binário do ksh93: os comandos terminam com NUL,
  entre marcas de número de comando e de cancelamento. Um `.sh_history` sem esse byte é lido como o do bash.

Com `-f`, um arquivo cujo nome não é um desses é lido pelo conteúdo: as linhas estendidas do zsh, os carimbos de
data/hora do bash, os itens do fish, a primeira linha da libedit ou o primeiro byte do ksh93. Qualquer outro texto é
lido como um comando por linha, e `Problems` informa que o formato não foi reconhecido.

Danos não interrompem a execução. UTF-8 inválido vira U+FFFD, um comando com mais de 1 MiB é cortado e um arquivo
maior que 256 MiB é lido até esse tamanho, cada caso com uma nota em `Problems`. Um arquivo sem entradas (vazio, ou só
com um cabeçalho) é relatado e ignorado.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `Time` | Quando o shell registrou o comando (UTC): o carimbo de data/hora do bash, o horário de início do zsh ou o `when` do fish (a última execução). Vazio quando o arquivo não tem horário para a entrada. |
| `DurationSeconds` | Quanto tempo o comando levou, segundo o histórico estendido do zsh. |
| `FirstRunTime` | O `added_when` do fish: quando o comando foi executado pela primeira vez, mantido quando o fish junta execuções repetidas em um só item (UTC). |
| `Shell` | `bash`, `sh` (o `.sh_history` em texto do bash), `ksh`, `zsh`, `fish`, `python` ou `node`. Vazio quando um arquivo lido com `-f` não tinha um formato reconhecível. |
| `Command` | O comando como o programa o lê de volta, com as quebras de linha de um comando de várias linhas. Vazio para um carimbo de data/hora sem comando. |
| `EntryNumber` | O número da entrada como o programa a conta, a partir de 1 para a mais antiga. Vazio para os registros que o programa não conta: um carimbo de data/hora do bash sem comando, linhas que o fish ignora, um comando do ksh93 cancelado ou cortado. |
| `LineNumber` | A primeira linha da entrada no arquivo. Vazio para o arquivo binário do ksh93. |
| `Offset` | O deslocamento em bytes da primeira linha da entrada, ou do comando do ksh93. |
| `User` | O usuário, obtido da pasta de perfil (`Users\<name>`, `SYSTEM` para o perfil do sistema) ou da pasta pessoal do WSL (`home\<name>`, `root`). |
| `UserSource` | `ProfilePath` (uma pasta de perfil do Windows) ou `HomePath` (uma pasta pessoal do Linux em uma distribuição do WSL). |
| `Profile` | A pasta de perfil do Windows em que está o arquivo ou a distribuição do WSL. |
| `Distribution` | A distribuição do WSL: o nome do pacote (`CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc`), a pasta em `AppData\Local\wsl` ou em outra pasta `WSL`, ou `lxss` para a primeira versão do WSL. |
| `Paths` | Os caminhos que o fish salvou com o comando. Separados por `; ` no CSV. |
| `SourceFile` | O arquivo lido, relativo ao diretório de entrada, ou o nome dele com `-f`. |
| `Problems` | Tudo o que não está como o programa grava: um carimbo de data/hora estranho, uma linha que o programa ignora, um comando cancelado ou cortado, uma linha sem quebra de linha no final do arquivo, texto inválido, um formato reconhecido pelo conteúdo. Não suprima. |

JSON e JSONL mantêm os mesmos campos: `DurationSeconds`, `EntryNumber`, `LineNumber` e `Offset` são números, `Paths` e
`Problems` são listas e valores vazios são `null`.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `ShellHistory/ShellHistory.csv` (ou `.json`/`.jsonl`) e os adiciona à linha do
tempo combinada `-j`. O `-Z` mostra os horários no deslocamento escolhido. O `super-timeline` gera um evento a partir
de cada entrada com horário, `<shell> command (history)` (como `bash command (history)`), com o comando como caminho,
e a partir de cada `FirstRunTime`, `<shell> command first run (history)`. Um carimbo de data/hora do bash sem comando
gera um evento `Shell history time stamp without a command`. Entradas sem horário não geram evento.

## Estratégia de investigação { #investigation-strategy }

1. Colete os históricos de todos os perfis, dos perfis de serviço e do sistema e de todas as distribuições do WSL, e
   copie-os de dentro dos discos do WSL 2.
2. Procure downloads (`curl`, `wget`), acesso remoto (`ssh`, `scp`), arquivos compactados, arquivos de credenciais,
   alterações nas configurações do histórico e arquivos excluídos.
3. Posicione os comandos sem horário entre os que têm horário, o horário de modificação do arquivo e outros artefatos.
4. Corrobore com o [Histórico do PowerShell](powershell-history.md), os eventos de criação de processos, o
   [Prefetch](prefetch.md) e o [Amcache](amcache.md) para programas executados no Windows, e com os arquivos que os
   comandos criaram.

## Versões testadas { #tested-versions }

Os testes usam arquivos públicos e arquivos escritos para eles:

- As amostras de bash, zsh e fish do plaso, conferidas com os valores que o próprio plaso espera.
- Históricos que o GNU bash 5.3 (com e sem carimbos de data/hora, e no modo POSIX), o zsh 5.9 (com e sem
  `EXTENDED_HISTORY`), o fish 4.9, o ksh 93u+m 1.0.10, o Python 3.14 (o novo REPL e o GNU readline), a libedit 3.1 e o
  Node.js 22 e 24 gravaram no Linux, cada um lido de volta pelo programa que o gravou, o que dá os mesmos comandos e
  horários que o Juntei.
- Arquivos escritos para os testes: arquivos danificados e incomuns em cada formato.

## Mais detalhes { #further-details }

- [Histórico do PowerShell](powershell-history.md): o histórico do PSReadLine do PowerShell
- [Manual do GNU Bash: Bash History
  Facilities](https://www.gnu.org/software/bash/manual/html_node/Bash-History-Facilities.html)
- [Manual do zsh: opções de histórico](https://zsh.sourceforge.io/Doc/Release/Options.html#History)
- [Documentação do fish: history](https://fishshell.com/docs/current/cmds/history.html)
- [Documentação do Python: o histórico do interpretador
  interativo](https://docs.python.org/3/library/site.html#rlcompleter-config)
- [Documentação do Node.js: histórico persistente do REPL](https://nodejs.org/api/repl.html#persistent-history)
- [Microsoft — sistema de arquivos do WSL](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
- [Analisador de histórico do bash do
  plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/bash_history.py)
