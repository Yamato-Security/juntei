# Logs de proteção do Microsoft Defender { #microsoft-defender-protection-logs }

## O que os logs registram { #what-the-logs-record }

O Microsoft Defender grava seus próprios logs de texto para solução de problemas, separados dos logs de
eventos. Muitas vezes eles ainda guardam o que foi executado e o que foi encontrado depois que os logs de
eventos foram sobrescritos ou apagados. O `parse-file defender-logs` lê:

- **Logs de proteção** (`MPLog-<date>-<time>.log`):
  - os programas para os quais o Defender verificou arquivos, com o ID de processo de cada programa e o
    arquivo que levou mais tempo (`EstimatedImpact`), e as contagens de uma verificação de processo
    (`ProcessCounts`);
  - detecções (`DetectionAdd`, `DetectionEvent`), o que foi feito a respeito delas (`DetectionClean`,
    `ThreatAction`) e as verificações que as encontraram (`ResourceScan`);
  - linhas de comando que o Defender relatou (`Threat`, `Lowfi`) e verificações e detecções na memória
    de processos (`EmsScan`, `EmsDetection`);
  - arquivos consultados na nuvem, com seus SHA-1 e SHA-256 (`SdnQuery`), arquivos que o filtro do
    sistema de arquivos bloqueou ou não conseguiu verificar (`BlockedFile`, `UnsuccessfulScan`), arquivos
    cujo veredito o Defender deixou de manter em cache (`FilterCachingDisabled`) e os nomes originais de
    arquivos (`OriginalFileName`);
  - telemetria do monitoramento de comportamento: um processo com seu ID, o caminho da imagem, o SHA-256
    e a assinatura de comportamento a que ele correspondeu (`BmTelemetry`);
  - exclusões de caminho e de processo (`Exclusion`, `ProcessExclusion`), configurações e alterações da
    proteção em tempo real (`RtpPerf`, `RtpConfigChange`) e os cabeçalhos dos logs do serviço (`LogHeader`).
- **Logs de detecção** (`MPDetection-<date>-<time>.log`): os inícios e as paradas do serviço e as
  versões do produto, do mecanismo e das assinaturas (`ServiceStarted`, `ServiceStopped`, `Version`).

A maioria das linhas desses logs são mensagens de solução de problemas do próprio Defender. O Juntei
exporta as entradas listadas acima.

<span class="evidence-strength">Melhor conclusão:</span> o Defender registrou a entrada no horário
registrado. Um programa em uma entrada `EstimatedImpact` ou `BmTelemetry` estava em execução quando o
Defender fez a verificação para ele. Uma detecção é o veredito do produto; ela não mostra que a ameaça
foi executada, e uma entrada de remediação não mostra que ela foi removida por completo.

## Localização e coleta { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

A entrada por diretório e o `auto-parse` encontram os logs pelo nome, em qualquer pasta. Os outros
arquivos do Defender em `Support`, como o `MpCmdRun.log`, estão em outros formatos e não são lidos. O
Defender inicia novos logs com o tempo e mantém apenas alguns deles, então o período que eles cobrem
varia. Colete a pasta `Support` inteira. O Kumade a coleta por padrão junto com o restante da pasta do
Defender.

O histórico de detecções e a quarentena são artefatos separados: consulte
[Histórico de detecções do Defender](defender-history.md) e [Quarentena do Defender](defender-quarantine.md).

## Cuidados para o analista { #analyst-cautions }

- **Horários.** `TimeZone` indica como cada `Time` foi gravado:
  - `UTC`: a linha grava um horário terminado em `Z`, ou com um deslocamento, que o Juntei converte para
    UTC. Logs mais recentes também gravam horários sem o `Z`: eles são lidos como UTC dentro de um log do
    serviço cujo cabeçalho (`Current time: … UTC`) está a até 60 segundos da sua primeira linha com
    horário.
  - `Local`: os blocos de verificação de recursos e de ação contra ameaças gravam o horário local do
    computador, com o mês primeiro (`03-10-2022 14:49:22`). Nesse caso, `Time` fica sem deslocamento: o
    `super-timeline` só o usa com `--assume-offset`.
  - `Unknown`: outro horário gravado sem o fuso, como o de um log de detecção ou o de uma linha de um log
    cujo cabeçalho não mostra que ele é UTC.

  O Juntei nunca tira um horário dos horários do próprio arquivo.
- **Uma entrada de monitoramento de comportamento é datada pela criação do seu processo**, a partir do
  FILETIME que o Defender grava (`ProcessCreationTime`). O bloco também mantém o horário local que o
  Defender gravou (`CreationTime` em `Details`).
- **As contagens de uma verificação de processo não têm horário próprio.** `ProcessCounts` recebe o
  horário da linha com horário anterior a ela, o início da verificação.
- **As linhas de exclusão também listam as exclusões do próprio Defender.** Toda vez que a proteção em
  tempo real inicia, o Defender grava suas exclusões, incluindo as internas para os seus próprios
  programas e para o Relatório de Erros do Windows. O horário de uma linha de exclusão é quando o
  Defender a gravou, não quando a exclusão foi adicionada.
- **Os caminhos ficam como o Defender os gravou**: um caminho com letra de unidade, um caminho
  `\Device\HarddiskVolume<n>` ou um caminho `\\?\`, às vezes com um membro de arquivo compactado (`->`).

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para
stdout. Sem nenhuma das duas opções, apenas um resumo é exibido: os logs e as entradas contados, as
ameaças nomeadas com mais frequência e as exclusões registradas. Adicione `-C` para sobrescrever uma saída
existente. A saída nunca é gravada sobre um dos arquivos de entrada, mesmo com `-C`.

O Juntei grava um registro por entrada, na ordem dos arquivos e das linhas. Danos não interrompem a
execução. Um log vazio, como um log de detecção que contém apenas a marca de ordem de bytes, é relatado e
ignorado. Um bloco truncado, ou um texto que não é UTF-16 nem UTF-8 válido, mantém seus registros, e
`Problems` informa o que estava errado.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `Time` | O horário da entrada: UTC (RFC 3339, terminando em `Z`), ou um horário sem deslocamento (`YYYY-MM-DD HH:MM:SS`) quando o log não grava o fuso. A precisão é a que foi gravada. Vazio quando a entrada não tem horário, como um log da proteção em tempo real gravado antes de a proteção iniciar (`RTP Start:N/A`). |
| `TimeZone` | `UTC`, `Local` ou `Unknown`. Consulte os cuidados acima. |
| `Log` | `MPLog` ou `MPDetection`. |
| `EntryType` | `EstimatedImpact`, `ProcessCounts`, `DetectionAdd`, `DetectionEvent`, `DetectionClean`, `ThreatAction`, `ResourceScan`, `Threat`, `Lowfi`, `EmsScan`, `EmsDetection`, `SdnQuery`, `BlockedFile`, `UnsuccessfulScan`, `FilterCachingDisabled`, `OriginalFileName`, `BmTelemetry`, `Exclusion`, `ProcessExclusion`, `RtpPerf`, `RtpConfigChange`, `LogHeader`, `ServiceStarted`, `ServiceStopped` ou `Version`. |
| `ThreatName` | O nome da ameaça ou da assinatura, como `Trojan:BAT/Vigorf.A`. |
| `Process` | O processo: o programa para o qual o Defender fez a verificação, o processo que abriu um arquivo bloqueado, o processo verificado na memória ou o caminho da imagem de uma entrada de monitoramento de comportamento. |
| `ProcessID` | O ID de processo que o Defender gravou. |
| `Path` | O arquivo de que a entrada trata: o arquivo detectado, verificado, bloqueado, consultado ou excluído. |
| `CommandLine` | A linha de comando de uma entrada `Threat` ou `Lowfi`. Se o alvo da detecção começar com `CmdLine:`, o campo também mostra o comando até o marcador opcional `;internalCmdLine:`. O alvo completo fica em `Details`. |
| `SHA1` | O SHA-1 de um arquivo: o de uma consulta na nuvem ou o do arquivo sobre o qual uma ação contra ameaça agiu. |
| `SHA256` | O SHA-256 de um arquivo: o de uma consulta na nuvem ou o da imagem de uma entrada de monitoramento de comportamento. |
| `Action` | O que foi feito, como `MP_THREAT_ACTION_QUARANTINE` ou `quarantine`. |
| `Details` | Todos os outros valores, com o rótulo que o Defender gravou, na ordem em que foram gravados (`Label: value; …` no CSV). No JSON, um objeto com esses valores; um rótulo gravado mais de uma vez, como os recursos de um bloco, tem todos os seus valores em uma lista. |
| `SourceFile` | O arquivo lido, relativo ao diretório de entrada, ou o seu nome com `-f`. |
| `Line` | A linha em que a entrada começa. |
| `Problems` | Um bloco truncado, texto inválido ou um caminho que não é Unicode. Não suprima. |

Um valor que tem uma coluna própria não é repetido em `Details`. Quando uma entrada grava um rótulo mais
de uma vez, o primeiro valor fica na coluna e os demais ficam em `Details`. JSON e JSONL mantêm os mesmos
campos: `Line` é um número, `Problems` é uma lista e valores vazios são `null`.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `SecurityProducts/DefenderLogs.csv` (ou `.json`/`.jsonl`) e os
adiciona à linha do tempo combinada `-j`. Com `-Z`, os horários em UTC são exibidos nesse deslocamento;
os horários locais e desconhecidos ficam como estão. O `super-timeline` gera um evento a partir do `Time`
de cada registro, rotulado com o que o Defender registrou, como `Defender detection added`,
`Defender scanned files for a process` ou `Process created (Defender behavior monitoring)`. Um horário
sem deslocamento só vira evento com `--assume-offset`.

## Estratégia de investigação { #investigation-strategy }

1. Liste as detecções (`DetectionAdd`, `DetectionEvent`), suas ameaças e caminhos, e o que foi feito a
   respeito delas (`DetectionClean`, `ThreatAction`). Compare-as com o
   [histórico de detecções](defender-history.md): os logs podem manter detecções cujos arquivos de
   histórico já desapareceram.
2. Leia as linhas de comando de `Threat` e `Lowfi`: o Defender relata linhas de comando suspeitas, como as
   que despejam credenciais ou agendam uma tarefa. Um relato de baixa fidelidade (`Lowfi`) não bloqueia
   nada.
3. Liste os programas das entradas `EstimatedImpact` e `BmTelemetry`: cada um estava em execução naquele
   horário, com o seu ID de processo. Procure ferramentas que não deixaram nenhum outro vestígio.
4. Use os valores SHA-1 e SHA-256 das entradas `SdnQuery` e `BmTelemetry` como indicadores e procure-os
   nos logs de outros computadores.
5. Verifique se as entradas `Exclusion` e `ProcessExclusion` têm caminhos que não são do próprio
   Defender: uma exclusão adicionada por um atacante impede que as ferramentas dele sejam verificadas.
6. Corrobore com os logs de eventos do Defender, Prefetch, Amcache e o Diário USN.

## Versões testadas { #tested-versions }

Os testes usam arquivos públicos e contam as entradas no próprio texto dos logs:

- Logs de proteção do Windows 10 e do Windows Server 2022 após execuções do APT Simulator, e os logs do
  CTF da Belkasoft, do DFIRArtifactMuseum. O analisador lê todas as linhas que o `mplog_parser` da
  Intrinsec lê nos três logs de proteção, e também as entradas que ele deixa passar (linhas numeradas
  como `DETECTION_ADD#1`, eventos de detecção de outras origens, mais verificações malsucedidas e
  verificações EMS).
- Um log de detecção do mesmo CTF, e um vazio.
- Um log de proteção escrito para os testes do analisador nos formatos de linha que a CrowdStrike, a
  Intrinsec e o artefacts.help documentam, com as entradas que faltam nos logs públicos.
- Blocos truncados, um último byte ímpar em UTF-16 e outros arquivos da pasta `Support`.

## Mais detalhes { #further-details }

- [Histórico de detecções do Defender](defender-history.md): um arquivo para cada detecção
- [Quarentena do Defender](defender-quarantine.md): os arquivos em quarentena
- [CrowdStrike: como usar o Microsoft Protection Logging em investigações forenses](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [mplog_parser da Intrinsec](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
