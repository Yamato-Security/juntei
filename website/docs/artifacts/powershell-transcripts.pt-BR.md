# Transcrições do PowerShell { #powershell-transcripts }

## O que as transcrições registram { #what-the-transcripts-record }

O PowerShell grava uma transcrição quando um usuário executa `Start-Transcript` e, para cada sessão, quando a
transcrição é ativada por política (a configuração de Política de Grupo **Turn on PowerShell Transcription**, ou
`powershell.config.json` no PowerShell 7). Uma transcrição é um arquivo de texto com:

- um cabeçalho para cada sessão: o horário de início, o usuário e o usuário de execução (RunAs), a configuração de
  sessão, o computador e a versão do sistema operacional dele, o aplicativo host com a linha de comando completa, o ID
  do processo e a tabela de versões do PowerShell;
- cada comando, como o prompt seguido do texto do comando, e a saída dele como o console a exibiu, incluindo erros;
- com cabeçalhos de invocação (`Start-Transcript -IncludeInvocationHeader`, ou **Include invocation headers** na
  política), o horário em que cada comando começou;
- um rodapé com o horário de término quando a transcrição é interrompida.

<span class="evidence-strength">Melhor conclusão:</span> o usuário do cabeçalho executou uma sessão do PowerShell no
computador a partir do horário de início, e os comandos registrados foram executados nela com a saída mostrada. Com
cabeçalhos de invocação, cada comando começou no horário registrado.

## Locais e coleta { #locations-and-collection }

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

O `Start-Transcript` sem `-Path` grava na pasta Documentos do usuário (`$HOME` no Linux e no macOS). A transcrição por
política grava em uma pasta para cada dia (`yyyyMMdd`) dentro do diretório de saída da política. Sem esse diretório,
grava na pasta Documentos do usuário, diretamente ou em uma pasta para cada dia. O diretório de saída costuma ser um
compartilhamento de rede: leia o caminho dele em `OutputDirectory`, em
`HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription` (`PowerShellCore` no PowerShell 7), e colete-o
também. O Windows PowerShell 2.0 a 4.0 nomeava o arquivo como `PowerShell_transcript.<time>.txt`.

A entrada por diretório e o `auto-parse` encontram arquivos chamados `PowerShell_transcript.*.txt` em qualquer pasta,
sem diferenciar maiúsculas e minúsculas. Uma transcrição salva com `-Path` pode ter qualquer nome: analise-a com `-f`,
que lê qualquer arquivo que tenha um cabeçalho ou rodapé de transcrição ou um horário de início de comando. O Kumade
coleta as transcrições com `--command-output`.

## Cuidados para o analista { #analyst-cautions }

- **Os horários são locais e não têm deslocamento.** O PowerShell grava o horário local do computador, com precisão de
  segundos. Descubra o fuso horário do computador (`TimeZoneInformation` no hive `SYSTEM`) antes de comparar com
  artefatos em UTC.
- **Sem cabeçalhos de invocação, os comandos não têm horário.** Somente o início e o fim da sessão têm horário, e os
  comandos aparecem na ordem em que foram executados.
- **Nem todo comando é gravado.** Um script executado com `-Command`, `-File` ou `-EncodedCommand` grava a saída, mas
  não os comandos. O script fica em `HostApplication` no caso de `-Command`, e como texto UTF-16LE em base64 no caso de
  `-EncodedCommand`. Os comandos digitados em `Enter-PSSession` são gravados com o prompt remoto (`[SRV01]: PS C:\>`);
  o que o `Invoke-Command` executou no outro computador, não.
- **Uma sessão pode terminar sem rodapé.** Fechar a janela ou encerrar o processo não deixa horário de término, e a
  saída do último comando pode ficar incompleta.
- **As transcrições podem ser alteradas ou removidas.** Elas são texto simples em uma pasta em que o usuário pode
  gravar, a menos que o diretório de saída esteja protegido. O Windows PowerShell 2.0 (`powershell.exe -Version 2`,
  onde estiver instalado) ignora a política. A ausência de uma transcrição não mostra que o PowerShell não foi
  executado.
- **O Juntei reconhece o prompt padrão do PowerShell** (`PS <location>>`). Depois de um horário de início de comando, a
  linha seguinte é o comando, seja qual for o prompt. Sem cabeçalhos de invocação, um prompt personalizado deixa os
  comandos na saída, e uma saída que começa com um prompt padrão (como um exemplo na saída do `Get-Help`) é lida como
  comando.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PowerShell_transcript.*.txt
  -f, --file <FILE>      Parse one transcript, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -d evidence/ -t jsonl | jq -r 'select(.EntryType == "Command") | .Command'
juntei parse-file powershell-transcript -f transcript-copy.txt -o transcript.csv
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para stdout. Sem
nenhuma das duas opções, apenas um resumo é exibido: os arquivos, as sessões e os registros contados, as sessões sem
fim, e os usuários, computadores e aplicativos host. Adicione `-C` para sobrescrever uma saída existente. A saída nunca
é gravada sobre um dos arquivos de entrada, mesmo com `-C`.

O Juntei grava um registro para cada início de sessão, comando, fim de sessão e bloco de texto fora de uma sessão, na
ordem do arquivo:

- **Os cabeçalhos são lidos por posição.** O Windows PowerShell 5.1 grava o título e os rótulos no idioma do sistema
  (em alemão, grava `Startzeit` e `Befehlsstartzeit`), por isso os valores são obtidos pela posição no cabeçalho. O
  cabeçalho mais curto do Windows PowerShell 2.0 a 4.0 e o `-UseMinimalHeader` também são lidos.
- **Um comando é mantido com as linhas de continuação.** Quando o texto do comando está incompleto (um parêntese, uma
  chave ou um colchete abertos, uma string, here-string ou comentário não fechados, ou uma linha que termina com acento
  grave ou pipe), as linhas seguintes fazem parte dele até que esteja completo. Um texto que nunca se completa mantém
  apenas a primeira linha. As linhas que começam com `>> ` depois de um comando, que o PowerShell grava para comandos
  adicionais antes da saída, fazem parte dele.
- **A saída antes do primeiro comando pertence ao início da sessão**: a linha que nomeia o arquivo de transcrição, ou
  toda a saída de um script.
- **Um arquivo pode ter vários cabeçalhos.** O `-Append` adiciona sessões ao mesmo arquivo, e um processo pode gravar o
  cabeçalho de novo (o PowerShell 7 fez isso nos testes com transcrição por política): cada cabeçalho inicia um novo
  número de sessão.

Danos não interrompem a execução. Um arquivo vazio, ou um arquivo sem cabeçalho ou rodapé de transcrição nem horário de
início de comando, é relatado e ignorado. Um arquivo maior que 256 MiB não é lido.

## Codificação { #encoding }

O PowerShell grava UTF-8 (o Windows PowerShell, com marca de ordem de bytes) ou mantém a codificação do arquivo ao qual
anexa. O Juntei lê UTF-8 com ou sem marca de ordem de bytes, UTF-16LE e UTF-16BE com marca de ordem de bytes, e
UTF-16LE sem ela. Bytes inválidos viram U+FFFD, e `Problems` informa isso. Os finais de linha CRLF e LF são removidos.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `Time` | O horário gravado: o horário de início da sessão, o horário de início do comando (com cabeçalhos de invocação) ou o horário de término, como `YYYY-MM-DD HH:MM:SS` no horário local do computador. Vazio para um comando sem horário de início e para texto fora de uma sessão. |
| `TimeZone` | `Local` quando há um `Time`. A transcrição não informa o deslocamento. |
| `EntryType` | `TranscriptStart`, `Command`, `TranscriptEnd`, ou `Output` para texto fora de qualquer sessão. `InvocationHeader` identifica um horário de início sem o texto do comando. |
| `Session` | O número da sessão no arquivo, a partir de 1. Vazio fora de uma sessão. |
| `SessionStart` | O horário de início da sessão. |
| `Prompt` | O prompt antes do comando, como foi gravado: `PS C:\Users\alice>`, `PS>`, `PS C:\>>` (um prompt aninhado) ou `[SRV01]: PS C:\>`. |
| `Location` | A pasta atual no prompt. |
| `RemoteComputer` | O computador de uma sessão remota, tirado do prompt. |
| `Command` | O comando como foi gravado, com as linhas de continuação e as linhas `>> `. |
| `Output` | A saída que vem a seguir, até o próximo comando, cabeçalho ou rodapé, sem as linhas em branco antes e depois dela. Em `TranscriptStart`, a saída antes do primeiro comando. |
| `User` | O usuário do cabeçalho (`Username`). |
| `RunAsUser` | O usuário de execução do cabeçalho. |
| `ConfigurationName` | A configuração de sessão, como um endpoint JEA. Geralmente vazio. |
| `Machine` | O nome do computador. |
| `OperatingSystem` | A versão do sistema operacional depois do nome do computador, como `Microsoft Windows NT 10.0.19045.0`. |
| `HostApplication` | O programa e a linha de comando dele, em quantas linhas ela tiver. |
| `ProcessID` | O ID do processo da sessão. |
| `PowerShellVersion` | `PSVersion` no cabeçalho. |
| `PowerShellEdition` | `Desktop` (Windows PowerShell) ou `Core` (PowerShell 7). |
| `Details` | Em `TranscriptStart`, o título e os outros valores de versão (`BuildVersion`, `CLRVersion`, `GitCommitId`, `OS`, `Platform` e outros); em `TranscriptEnd`, o título. Pares `Label: value` separados por `; ` no CSV, um objeto no JSON. |
| `SourceFile` | O arquivo lido, relativo ao diretório de entrada, ou o nome dele com `-f`. |
| `FirstLine`, `LastLine` | A primeira e a última linha do registro no arquivo. |
| `Problems` | Um horário que não é uma data, um cabeçalho cortado, texto antes do primeiro cabeçalho do arquivo, um horário de início de comando sem o comando, texto inválido ou um caminho que não é Unicode. Não suprima. |

Cada registro de uma sessão repete os valores do cabeçalho dela, de `User` a `PowerShellEdition`. JSON e JSONL mantêm
os mesmos campos: `Session`, `FirstLine` e `LastLine` são números, `Problems` é uma lista, `Details` é um objeto e
valores vazios são `null`.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `ShellHistory/PowerShellTranscripts.csv` (ou `.json`/`.jsonl`) e os adiciona à
linha do tempo combinada `-j`. O `-Z` não altera esses horários: eles não têm deslocamento para converter. O
`super-timeline` com `--assume-offset` gera um evento a partir de cada `Time`: `PowerShell transcript start`,
`PowerShell command (transcript)` e `PowerShell transcript end`. Comandos sem horário de início não geram evento e são
contados como registros sem horário.

Quando resta apenas o cabeçalho da invocação, `PowerShell invocation header (command missing)` preserva o horário. Esse dado por si só não permite saber qual comando foi executado nem se a execução teve êxito.

## Estratégia de investigação { #investigation-strategy }

1. Colete as transcrições da pasta Documentos de cada perfil, do diretório de saída da política e das pastas indicadas
   por `$Transcript` ou `-Path`.
2. Leia `HostApplication` em busca de scripts executados com `-Command` e decodifique `-EncodedCommand`.
3. Procure nos comandos downloads, comandos codificados, alterações no Defender e em outras configurações de segurança,
   acesso a credenciais e sessões remotas, e leia a saída para ver o que funcionou e o que falhou.
4. Corrobore com os logs de eventos do PowerShell (log de blocos de script, evento 4104), o
   [Histórico do PowerShell](powershell-history.md), os eventos de criação de processos e o Prefetch.

## Versões testadas { #tested-versions }

Os testes usam arquivos públicos e transcrições escritas para eles:

- As transcrições do Windows PowerShell 5.1 do plaso, em inglês e em alemão, conferidas com os valores que o próprio
  plaso espera: os valores do cabeçalho, e os comandos e a saída.
- Transcrições que o PowerShell 7.6.6 gravou no Linux: uma sessão interativa com cabeçalhos de invocação, uma execução
  com `-Command`, um cabeçalho mínimo seguido de uma sessão anexada, uma sessão encerrada matando o processo e
  transcrição por política.
- Arquivos escritos para os testes no layout do Windows PowerShell: comandos em várias linhas, prompts remotos e
  aninhados, uma sessão anexada com uma data que não existe, uma transcrição de política em UTF-16LE de um script
  executado como SYSTEM, o cabeçalho do Windows PowerShell 2.0 a 4.0, um arquivo sem o início e outro cortado no
  cabeçalho.

## Mais detalhes { #further-details }

- [Histórico do PowerShell](powershell-history.md): o histórico do PSReadLine dos comandos digitados
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings: Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config: transcrição](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows: log de blocos de script](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [Analisador de transcrições do PowerShell do plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
