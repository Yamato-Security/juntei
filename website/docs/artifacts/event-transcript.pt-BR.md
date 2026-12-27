# Dados de diagnóstico (EventTranscript.db) { #diagnostic-data-eventtranscriptdb }

## O que o banco de dados registra { #what-the-database-records }

O Windows envia dados de diagnóstico para a Microsoft pelo serviço “Connected User Experiences and Telemetry”
(`DiagTrack`). Com **Ativar o Visualizador de Dados de Diagnóstico** (Configurações > Privacidade e segurança >
Diagnóstico e comentários, em Exibir dados de diagnóstico), o serviço também guarda uma cópia de cada evento em um
banco de dados SQLite, o `EventTranscript.db`, para o aplicativo Visualizador de Dados de Diagnóstico exibir. A opção
vem desativada por padrão, então a maioria dos computadores não tem o banco de dados.

Cada evento tem um nome (como `Win32kTraceLogging.AppInteractivitySummary` ou
`Microsoft.NotepadApp.ProcessLaunchStart`), um horário, o SID do usuário a que se refere (vazio para o sistema), o
binário que o registrou, o produtor (Windows, Microsoft Edge e outros) e uma carga útil JSON: `data` contém os campos
próprios do evento, e `ext`, o dispositivo, o sistema operacional, o aplicativo e o usuário de onde ele veio. Tags
de privacidade classificam os eventos: Browsing History (histórico de navegação), Product and Service Usage (uso de
produtos e serviços), Product and Service Performance (desempenho de produtos e serviços), Software Setup and
Inventory (instalação e inventário de software), Device Connectivity and Configuration (conectividade e configuração
de dispositivos) e outras. Entre os eventos úteis para uma investigação estão:

- `Win32kTraceLogging.AppInteractivitySummary`: um aplicativo em primeiro plano, com seu `AggregationStartTime`, por
  quanto tempo esteve em foco e os segundos de entrada de teclado, mouse e outras, por ID e versão do aplicativo;
- os eventos `…HistoryJournal…` do Microsoft Edge (com a tag Browsing History): as páginas acessadas, com
  `navigationUrl`, o título da página, a guia e o referenciador;
- inicializações de aplicativos (`Microsoft.NotepadApp.ProcessLaunchStart` e outros), eventos de instalação e
  atualização de software, dispositivos e seus drivers.

<span class="evidence-strength">Melhor conclusão:</span> o cliente de telemetria registrou este evento, com esta
carga útil, no horário do evento segundo o seu próprio relógio. O que um evento mostra depende do seu produtor e da
sua carga útil: muitos eventos são resumos periódicos ou relatórios de estado, não ações.

## Localização e coleta { #location-and-collection }

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```

O banco de dados só existe enquanto o visualizador está ativado: desativá-lo exclui o banco de dados. O serviço o
mantém aberto no modo de log de escrita antecipada (WAL) do SQLite, então seus eventos mais recentes ficam apenas no
`EventTranscript.db-wal` até que o SQLite os copie para o arquivo do banco de dados. Colete sempre o arquivo `-wal`;
o arquivo `-shm` é apenas um índice do log e não é necessário. Copie os arquivos de uma cópia de sombra de volume ou
com um coletor que leia arquivos bloqueados. A entrada por diretório e o `auto-parse` leem todo `EventTranscript.db`
em qualquer profundidade, com os arquivos ao lado dele; use `-f` para um único banco de dados.

As configurações ficam no Registro: `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey`
(`EnableEventTranscript` 1 enquanto o visualizador está ativado) e o nível de dados de diagnóstico em
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection` (`AllowTelemetry` 3 para os dados de
diagnóstico opcionais). O Juntei não os lê.

## Cuidados para o analista { #analyst-cautions }

- `Time` é a coluna `timestamp` do evento, um FILETIME em UTC. É o mesmo instante que o `time` da carga útil em
  todos os bancos de dados testados. Mas é o relógio do cliente de telemetria, que pode diferir do relógio do
  sistema: em uma VM de laboratório que havia sido pausada e retomada, todos os horários dos eventos estavam 4 dias e
  10 horas atrás do relógio do sistema, porque o Windows adiantou o relógio do sistema após cada retomada e o relógio
  do cliente de telemetria não acompanhou. Compare alguns eventos com outras fontes antes de confiar nos horários. Um
  evento `AppInteractivitySummary` ajuda: seu horário é o fim da sua agregação, então seu `AggregationStartTime` mais
  `AggregationDurationMS` deve ficar perto do horário do evento, e seu `AggregationStartTime` veio do relógio do
  sistema no banco de dados da VM de laboratório.
- Por padrão, o banco de dados guarda até 1 GB ou 30 dias de eventos, o que vier primeiro, e os eventos mais antigos
  são removidos (documentação da Microsoft sobre o Visualizador de Dados de Diagnóstico; o aplicativo visualizador
  pode alterar os limites). `TelClientSynthetic.EventTranscriptEnabled_0` registra quando o visualizador foi ativado:
  foi o primeiro evento na VM de laboratório.
- `UserSID` fica vazio nos eventos do sistema. SIDs conhecidos são nomeados em `User`; o SID de uma conta local ou de
  domínio não é resolvido para um nome, porque o banco de dados não guarda nenhum. Os `ext.user.localId` e
  `ext.device.localId` da carga útil são identificadores do usuário e do dispositivo para a telemetria, não nomes.
- `LoggingBinary` é o programa ou a DLL que registrou o evento (`svchost_?<dll>?` para um serviço em `svchost.exe`,
  um nome completo de pacote para um aplicativo empacotado, `?unknown?` quando o Windows não sabia). Nem sempre é o
  programa de que o evento trata: leia a carga útil.
- As tags vêm das próprias tabelas do banco de dados (`event_tags` e `tag_descriptions`), em inglês quando o banco
  de dados tem um nome em inglês.
- Uma carga útil é mantida como o objeto JSON que é. Uma carga útil que não é um objeto JSON, ou que tem mais de
  1 MiB, é mantida como texto (cortada em 1 MiB) e nomeada em `Problems`.
- O arquivo `-wal` mantém versões mais antigas das páginas. Eventos excluídos que sobrevivem ali ou no espaço livre
  são recuperados com `Status` `Deleted`, uma confiança e o local onde foram encontrados. Cópias de eventos que ainda
  estão na tabela não são gravadas; registros recuperados por carving sem horário (reconstruídos a partir da
  estrutura da tabela) ficam de fora e são contados nos problemas do banco de dados.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para stdout.
Sem nenhuma das duas opções, apenas um resumo é exibido. Adicione `-C` para sobrescrever uma saída existente. A
saída nunca é gravada sobre o banco de dados nem sobre seu arquivo `-wal` ou `-shm`, mesmo com `-C`.

O Juntei lê o banco de dados sem o SQLite e sem alterá-lo, aplicando os frames confirmados do seu arquivo `-wal`
como o SQLite faria. Ele grava um registro por linha de `events_persisted`, com o produtor, o grupo de provedores, as
tags e as categorias tirados das suas tabelas, e depois os eventos excluídos recuperados. As colunas são encontradas
pelo nome, então os nomes de produtor do `user_version` 11 (`producer_id_text`) e do 12 (`producer_id_name`) são
ambos lidos, e um banco de dados sem as tabelas de consulta mantém seus IDs. São lidos até 5.000.000 de eventos de um
banco de dados.

O resumo conta os bancos de dados (e em quantos um arquivo `-wal` foi aplicado), os eventos, os nomes de eventos, os
eventos por produtor, os SIDs de usuário, o intervalo dos horários dos eventos, os eventos sem horário, os eventos
excluídos recuperados, as linhas de frames de log sem commit ou inválidos e os problemas. Um banco de dados cujo
arquivo `-wal` está ausente, ilegível ou danificado é relatado e lido até onde for possível. Um arquivo chamado
`EventTranscript.db` que não é este banco de dados é relatado e ignorado; os demais bancos de dados continuam sendo
lidos.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `SourceFile` | O banco de dados lido, relativo ao diretório de entrada, ou o seu nome com `-f`. |
| `Status` | `Live` indica linhas atuais e `Deleted` indica linhas excluídas recuperadas. `Uncommitted` marca as linhas de uma transação sem commit e `InvalidWAL`, as linhas de um quadro de log inválido. As duas permanecem na exportação e ficam fora da contagem de exclusões e do `super-timeline`. |
| `Time` | O horário do evento (UTC), de `timestamp`, segundo o relógio do cliente de telemetria. |
| `EventName`, `EventNameHash` | `full_event_name` (o nome do provedor e o do evento) e seu hash, que as tabelas de tags usam. |
| `Producer`, `ProducerID` | O nome do produtor em `producers` (Windows, Microsoft Edge e outros) e seu ID. |
| `ProviderGroupGUID`, `ProviderGroupID` | O GUID do grupo de provedores em `provider_groups`, e seu ID. |
| `LoggingBinary`, `FriendlyLoggingBinary` | O binário que registrou o evento e seu nome amigável, sem os caracteres NUL com que algumas linhas terminam. |
| `UserSID`, `User`, `UserSource` | O SID a que o evento se refere, como armazenado. `User` nomeia apenas SIDs conhecidos (`UserSource` `WellKnownSID`); vazio para qualquer outro SID. |
| `Tags` | As tags de privacidade do evento, de `event_tags` e `tag_descriptions` (separadas por `, ` no CSV). Uma tag sem descrição mantém seu número. |
| `Categories` | As categorias do evento, de `event_categories` e `categories`, quando o banco de dados tem alguma. |
| `EventKeywords`, `IsCore`, `CompressedPayloadSize` | Como armazenados: os bits de palavra-chave do evento, se ele é um evento principal (core) e o tamanho compactado da carga útil quando enviada. |
| `Payload` | A carga útil JSON: texto JSON compacto no CSV, o próprio objeto no JSON e no JSONL. Texto quando não é um objeto JSON ou é longa demais (veja `Problems`). |
| `RowID` | O ID de linha do evento. |
| `OtherColumns` | Colunas da linha que não são interpretadas e têm valor (`extra1` a `extra3`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Para uma linha recuperada: o grau de certeza da correspondência com sua tabela, onde seu registro foi encontrado (página, deslocamento, espaço livre ou um frame mais antigo do `-wal`) e as colunas cujos valores se perderam. |
| `Problems` | Horários que não são horários, IDs que não estão na sua tabela, cargas úteis que não são objetos JSON ou foram cortadas, e danos. Não suprima. |

Um horário 0 resulta em um campo vazio; um horário que não é um FILETIME posterior a 1980 fica fora do seu campo e é
nomeado em `Problems`. JSON e JSONL têm os mesmos campos na mesma ordem com valores tipados: números continuam sendo
números e valores ausentes são `null`. `Tags`, `Categories` e `LostColumns` são listas; `Payload` e `OtherColumns`,
objetos. O `auto-parse -Z` converte `Time` e deixa a carga útil como está armazenada.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `SystemInformation/EventTranscript.csv` (ou `.json`/`.jsonl`) e os adiciona à
linha do tempo combinada `-j`. O `super-timeline` gera um evento por evento com horário:

| Campo | Evento |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

Ele é `recorded_activity`. O caminho do evento é o binário que o registrou; seu usuário é o nome conhecido ou, na
falta dele, o SID. A carga útil permanece apenas na saída analisada. Um evento sem horário permanece na saída
analisada e é contado como sem horário.

## Estratégia de investigação { #investigation-strategy }

1. Verifique primeiro o relógio: compare os horários do primeiro e do último evento com o horário da coleta, e o
   `AggregationStartTime` de um evento `AppInteractivitySummary` com o horário desse evento.
2. Filtre `Tags` por Browsing History e leia `Payload.data.navigationUrl` para ver as páginas que o Edge acessou.
3. Leia os eventos `AppInteractivitySummary` para ver os aplicativos em primeiro plano, por quanto tempo e com quanta
   entrada, e os eventos de inicialização de aplicativos para ver os programas iniciados.
4. Examine as `Tags` Software Setup and Inventory para ver software instalado, atualizado ou removido.
5. Corrobore com [Navegadores web](browser.md), [Linha do tempo do Windows](activities-cache.md), [SRUM](srum.md),
   [Prefetch](prefetch.md) e logs de eventos.

## Versões testadas { #tested-versions }

- O banco de dados público do Plaso: Windows 10 build 19041, `user_version` 11, 2.526 eventos do Windows e do
  Microsoft Edge; os valores coincidem com os do teste do Plaso.
- O banco de dados de uma VM de laboratório: Windows 11 build 26300, `user_version` 12, com seu arquivo `-wal`. Seis
  dos seus eventos estão nos testes, com os identificadores substituídos.
- Bancos de dados sintéticos: tags em dois idiomas, categorias, produtores e grupos de provedores que não apontam
  para nada, cargas úteis que não são JSON ou são longas demais, horários ausentes, eventos excluídos e sem commit, a
  tabela de eventos sem suas tabelas de consulta, e arquivos danificados, ausentes e de outro tipo.

Os resultados foram comparados com uma leitura independente pelo módulo `sqlite3` do Python. Consulte
[Validação dos analisadores](../resources/validation.md#diagnostic-data).

## Mais detalhes { #further-details }

- [Microsoft — Visualizador de Dados de Diagnóstico: visão geral](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — log de escrita antecipada](https://www.sqlite.org/wal.html)
- [Plaso — analisador EventTranscript](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
