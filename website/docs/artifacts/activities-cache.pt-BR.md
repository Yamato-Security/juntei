# Linha do tempo do Windows (ActivitiesCache.db) { #windows-timeline-activitiescachedb }

## O que o banco de dados registra { #what-the-database-records }

O Windows 10 versão 1803 adicionou a Linha do tempo (Timeline), o histórico de atividades que a Visão de Tarefas
mostrava abaixo das janelas abertas. O serviço de usuário da plataforma de dispositivos conectados (`CDPUserSvc`)
registra “atividades” em um banco de dados SQLite, o `ActivitiesCache.db`, um por conta que entra no computador:

- um aplicativo, arquivo ou página web aberto (`ActivityType` 5, `Open`), com o caminho e o URI de conteúdo do
  documento quando o aplicativo os informa;
- um aplicativo em uso, em primeiro plano (`ActivityType` 6, `AppInUse`), com seu início, seu fim e os segundos em
  que o usuário esteve ativo nele;
- uma operação de copiar ou colar (`ActivityType` 16, `CopyPaste`) e, com a área de transferência na nuvem, o
  próprio texto copiado (`ActivityType` 10, `Clipboard`);
- configurações do Windows que ele guarda ali (`ActivityType` 11, `Settings`), como luz noturna, caneta e
  configurações rápidas, em uma carga útil binária.

A tabela `Activity` contém as atividades. `ActivityOperation` contém alterações na fila de upload para a nuvem da
conta: uma linha por inserção, atualização ou exclusão na fila. `Activity_PackageId` lista os nomes de aplicativo
pelos quais cada atividade pode ser encontrada.

Com “Enviar meu histórico de atividades para a Microsoft” ativado, as atividades eram enviadas para a nuvem, e as
atividades dos outros dispositivos da conta chegavam a este banco de dados. Em julho de 2021, novas atividades de
contas Microsoft deixaram de ser enviadas para a nuvem; as contas corporativas ou de estudante continuaram
sincronizando. O Windows 11 não tem a visualização da Linha do tempo, e sua atualização de janeiro de 2024
(KB5034204) removeu a opção de enviar o histórico de atividades do Windows 11 22H2 e 23H2. O Windows 11 ainda grava
o banco de dados, com registros menos numerosos e de vida mais curta.

<span class="evidence-strength">Melhor conclusão:</span> o histórico de atividades da conta registrou a atividade,
com o aplicativo, o documento e os horários registrados. Uma atividade sincronizada de outro dispositivo da mesma
conta também está no banco de dados: sua presença por si só não mostra que algo foi executado no computador de onde
o banco de dados veio.

## Localização e coleta { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

A pasta da conta nomeia a conta: `L.<name>` para uma conta local, `AAD.<identifier>` para uma conta corporativa ou
de estudante (Microsoft Entra ID) e um identificador para uma conta Microsoft. Um perfil pode conter várias.

O banco de dados está no modo de log de escrita antecipada (WAL) do SQLite, e o serviço o mantém aberto enquanto o
usuário está conectado. Suas alterações mais recentes ficam apenas no `ActivitiesCache.db-wal` até que o SQLite as
copie para o arquivo do banco de dados, e no Windows 11 o próprio arquivo pode ser uma única página vazia, com
todas as tabelas no arquivo `-wal`. Colete sempre o arquivo `-wal` ao lado do banco de dados; o arquivo `-shm` é
apenas um índice do log e não é necessário para lê-lo. A entrada por diretório e o `auto-parse` leem todo
`ActivitiesCache.db` em qualquer profundidade, com os arquivos ao lado dele; use `-f` para um único banco de dados.

## Cuidados para o analista { #analyst-cautions }

- Uma atividade sincronizada pode vir de outro dispositivo da conta. `PlatformDeviceID` identifica o dispositivo
  que registrou uma atividade: em um computador que nunca sincronizou, todas as atividades têm o mesmo valor. Um
  horário `CreatedInCloud` preenchido significa que o registro passou pela nuvem da conta. `IsLocalOnly` 1 marca
  uma atividade mantida neste dispositivo e nunca enviada.
- O `StartTime` de uma atividade `Open` é quando o aplicativo informou a atividade, normalmente quando o arquivo ou
  a página foi aberto. O `EndTime` de uma atividade `AppInUse` fecha um período em primeiro plano que pode incluir
  pausas curtas (o `MergedGap` da carga útil, 600 segundos nas amostras). `ActiveDurationSeconds` conta os segundos
  em que o usuário esteve ativo nele e pode ser menor que `EndTime` menos `StartTime`.
- `LastModifiedTime` e `LastModifiedOnClient` são quando o registro foi alterado pela última vez pelo serviço e no
  dispositivo que o registrou, respectivamente. Uma atividade de uso é atualizada enquanto dura, então esses
  horários ficam perto do seu fim, não do seu início.
- `ExpirationTime` é quando o Windows exclui o registro. Normalmente é posterior aos outros horários: 30 dias após
  a atividade para arquivos abertos e aplicativos em uso, 7 dias para operações de copiar e colar, anos para
  configurações nas amostras. Registros expirados são excluídos, então arquivos abertos e aplicativos em uso cobrem
  aproximadamente os últimos 30 dias.
- O shell registra todo programa iniciado e em uso. Os arquivos e páginas abertos só aparecem para aplicativos que
  os informam, como o Bloco de Notas, o Office e o Edge legado.
- Atividades `Clipboard` contêm texto copiado, que pode ser uma senha ou outros dados sensíveis.
- `App` é o identificador do aplicativo como registrado. Um caminho que começa com o GUID de uma pasta conhecida
  (`{1AC14E77-…}\notepad.exe`) é resolvido em `AppPath` para o local padrão dessa pasta
  (`%windir%\system32\notepad.exe`); a pasta real pode ser outra.
- `ActivityStatus` 3 e um `OperationType` 3 (`Deleted`) pendente registram uma exclusão que ainda não havia sido
  concluída.
- O arquivo `-wal` mantém versões mais antigas das páginas. Linhas excluídas de `Activity` e `ActivityOperation`
  que sobrevivem ali ou no espaço livre são recuperadas com `Status` `Deleted`, uma confiança e o local onde foram
  encontradas. Versões anteriores de atividades que ainda estão na tabela (um período de uso antes de crescer) não
  são gravadas. A confiança da recuperação costuma ser `Low`, porque as colunas GUID contêm bytes, algo que o
  SQLite não espera em uma coluna declarada como `GUID`.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para stdout.
Sem nenhuma das duas opções, apenas um resumo é exibido. Adicione `-C` para sobrescrever uma saída existente. A
saída nunca é gravada sobre o banco de dados nem sobre seu arquivo `-wal` ou `-shm`, mesmo com `-C`.

O Juntei lê o banco de dados sem o SQLite e sem alterá-lo, aplicando os frames confirmados do seu arquivo `-wal`
como o SQLite faria. Ele grava um registro por linha de `Activity` e por linha de `ActivityOperation`, com as
linhas de `Activity_PackageId` da mesma atividade, e depois as linhas excluídas recuperadas. As tabelas e suas
colunas são encontradas pelo nome, então tanto os esquemas mais antigos do Windows 10, com menos colunas, quanto os
mais novos, com mais, são lidos; colunas que ele não interpreta mantêm seus valores em `OtherColumns`.

O resumo conta os bancos de dados (e em quantos um arquivo `-wal` foi aplicado), as contas, as atividades, as
operações pendentes e as linhas excluídas recuperadas, as atividades por tipo, as atividades apenas locais, as
criadas na nuvem, os identificadores de dispositivo, o intervalo dos horários de início, os registros sem nenhum
horário e os problemas. Um banco de dados cujo arquivo `-wal` está ausente, ilegível ou danificado é relatado e
lido até onde for possível. Um arquivo chamado `ActivitiesCache.db` que não é um banco de dados da Linha do tempo é
relatado e ignorado; os demais bancos de dados continuam sendo lidos.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `SourceFile` | O banco de dados lido, relativo ao diretório de entrada, ou o seu nome com `-f`. |
| `User`, `UserSource` | O usuário: a pasta do perfil no caminho do banco de dados (`ProfilePath`) ou, na falta dela, o nome em uma pasta de conta `L.<name>` (`AccountFolder`). |
| `AccountFolder` | A pasta em `ConnectedDevicesPlatform` que contém o banco de dados: `L.<name>`, `AAD.<identifier>` ou um identificador de conta Microsoft. |
| `RecordType` | `Activity` ou `ActivityOperation` (uma alteração na fila de upload). |
| `Status` | `Live` indica linhas atuais e `Deleted` indica linhas excluídas recuperadas. `Uncommitted` marca as linhas de uma transação sem commit e `InvalidWAL`, as linhas de um quadro de log inválido. As duas permanecem na exportação e ficam fora da contagem de exclusões e do `super-timeline`. |
| `StartTime`, `EndTime` | Quando a atividade começou e terminou (UTC). `EndTime` fica vazio quando não está definido. |
| `ActiveDurationSeconds` | O `activeDurationSeconds` da carga útil: os segundos em que o usuário esteve ativo em um aplicativo em uso. |
| `ActivityType`, `ActivityTypeName` | O número do tipo e, quando conhecido, seu nome: 5 `Open`, 6 `AppInUse`, 10 `Clipboard`, 11 `Settings`, 16 `CopyPaste`. Outros números não têm nome. |
| `App`, `AppPlatform` | O aplicativo de `AppId`: a primeira entrada não vazia por plataforma (`packageId`, `x_exe_path`, `windows_win32`, `windows_universal`, `alternateId`, depois qualquer outra), e essa plataforma. |
| `AppPath` | `App`, com um GUID de pasta conhecida no início resolvido para o caminho padrão da pasta; um caminho completo como está; vazio para um nome de aplicativo como `Microsoft.Windows.Explorer`. |
| `AppDisplayName`, `DisplayText`, `Description`, `ContentURI` | `appDisplayName`, `displayText`, `description` (muitas vezes o caminho do documento) e `contentUri` (o arquivo ou a página, com os identificadores de volume e de objeto no caso de um arquivo) da carga útil. |
| `PayloadType`, `UserTimezone` | O `type` da carga útil (`UserEngaged` para um aplicativo em uso) e `userTimezone`, a configuração de fuso horário no momento do registro. |
| `ClipboardText` | O texto de `ClipboardPayload`, decodificado de base64. |
| `Group`, `Tag` | `Group` (`Copy` ou `Paste` para uma operação de copiar ou colar) e `Tag`, como armazenados. |
| `ActivityStatus`, `ActivityStatusName` | 1 `Active`, 2 `Updated`, 3 `Deleted`, 4 `Ignored`. |
| `OperationType`, `OperationTypeName` | Para uma operação pendente, com os mesmos nomes: o que o upload faz. |
| `OperationOrder` | A posição de uma operação pendente na fila de upload. O SQLite reutiliza os números quando a fila fica vazia. |
| `IsLocalOnly` | 1 para uma atividade mantida apenas neste dispositivo. |
| `CreatedInCloud` | Quando o serviço de nuvem criou o registro (UTC); vazio para um registro que nunca passou por ele. |
| `PlatformDeviceID` | O identificador do dispositivo que registrou a atividade. |
| `LastModifiedTime` | Quando o serviço alterou o registro pela última vez (UTC). |
| `LastModifiedOnClient`, `OriginalLastModifiedOnClient` | Quando o registro foi alterado pela última vez no dispositivo que o registrou, e o horário anterior desse tipo guardado com ele (UTC). |
| `ExpirationTime`, `LocalExpirationTime` | Quando o Windows exclui o registro, em todos os lugares e apenas neste dispositivo (UTC). |
| `CreatedTime`, `OperationExpirationTime` | Quando uma operação pendente foi colocada na fila e quando ela expira (UTC). |
| `ID` | O identificador da atividade, um GUID lido como o Windows o armazena (os três primeiros grupos em little-endian). Ferramentas que imprimem os bytes na ordem do arquivo mostram esses grupos invertidos. |
| `ParentActivityID` | A atividade à qual esta pertence, como o período de uso de uma cópia; vazio quando não há nenhuma. |
| `AppActivityID`, `GroupAppActivityID`, `MatchID`, `EnterpriseID` | Identificadores que o aplicativo ou o serviço deu à atividade, como armazenados. |
| `PackageID-Hash` | `PackageIdHash`, um hash da identidade do aplicativo. |
| `Priority`, `ETag`, `UserActionState`, `IsRead` | Como armazenados. `ETag` cresce a cada alteração no banco de dados: lacunas mostram linhas alteradas ou excluídas desde então. |
| `AppID` | O JSON de `AppId` como armazenado. |
| `PackageIDs` | As linhas de `Activity_PackageId` da atividade, como `platform: name`, unidas com ` \| ` no CSV. |
| `Payload`, `ClipboardPayload`, `OriginalPayload` | As cargas úteis como armazenadas (JSON, ou o texto base64 de uma atividade de configurações). |
| `OtherColumns` | Colunas da linha que não são interpretadas, com seus valores (por exemplo, `DdsDeviceId`, `CorrelationVector`, `ThrottleReleaseTime`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Para uma linha recuperada: o grau de certeza da correspondência com sua tabela, onde seu registro foi encontrado (página, deslocamento, espaço livre ou um frame mais antigo do `-wal`) e as colunas cujos valores se perderam. |
| `Problems` | Valores que não decodificaram, horários que não são horários e danos. Não suprima. |

Os horários são gravados como armazenados: segundos Unix, em UTC. Zero significa não definido e resulta em um campo
vazio. Um valor que não é um horário (negativo, ou grande demais para ser segundos) fica fora do seu campo e é
nomeado em `Problems`.

JSON e JSONL têm os mesmos campos na mesma ordem com valores tipados: números continuam sendo números e valores
ausentes são `null`. `PackageIDs` é uma lista de objetos com `Platform`, `PackageName` e `ExpirationTime`,
`OtherColumns` é um objeto e `LostColumns` é uma lista.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `ProcessExecution/ActivitiesCache.csv` (ou `.json`/`.jsonl`) e os adiciona à
linha do tempo combinada `-j`. O `super-timeline` gera um evento por horário definido:

| Campo | Evento |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>` é o nome do tipo ou `type <number>`. Os horários de atividade de uma operação pendente são rotulados como
`Windows Timeline pending operation: activity start (<type>)` e assim por diante. O início e o fim são
`recorded_activity`; os horários de modificação e da nuvem, `activity_metadata`; as expirações,
`configuration_metadata`, horários agendados que não descrevem nada que tenha acontecido. O caminho do evento é o
URI de conteúdo ou, na falta dele, o aplicativo. Um registro sem nenhum horário permanece na saída analisada e é
contado como sem horário.

## Estratégia de investigação { #investigation-strategy }

1. Verifique primeiro `AccountFolder` e `PlatformDeviceID`: conte os identificadores de dispositivo e separe as
   atividades de outros dispositivos e as que têm `CreatedInCloud` antes de ler o restante como atividade neste
   computador.
2. Filtre `ActivityTypeName` por `Open` e leia `Description` e `ContentURI` para ver os arquivos abertos, com o
   aplicativo em `App` ou `AppPath`.
3. Use os períodos `AppInUse`, `ActiveDurationSeconds` e seu `EndTime` para ver por quanto tempo um programa foi
   usado, e depois associe o `ParentActivityID` das atividades `CopyPaste` ao período ao qual pertencem.
4. Examine as linhas com `Status` `Deleted` e com `ActivityStatusName` `Deleted`: atividades removidas da Linha do
   tempo ou pelo serviço.
5. Corrobore com [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) e
   o `$MFT`. Os identificadores de volume e de objeto do URI de conteúdo podem ser comparados com os
   identificadores de objeto que os arquivos LNK registram.

## Versões testadas { #tested-versions }

Os testes usam bancos de dados públicos do DFIR Artifact Museum, com resultados lidos de forma independente pelo
módulo `sqlite3` do Python, pelo dissect.database e pelo Plaso:

- Windows 10 (versão de esquema 29) com tudo no arquivo do banco de dados, e Windows 10 (versão de esquema 28) com
  a maioria das atividades no arquivo `-wal`.
- Windows 11 (versão de esquema 29), cujo arquivo de banco de dados é uma página vazia e cujas tabelas estão todas
  no arquivo `-wal`.
- Bancos de dados sintéticos: o esquema do Windows 10 1803, operações pendentes, texto da área de transferência,
  atividades e operações excluídas, colunas e tipos desconhecidos, e arquivos danificados, ausentes e de outro
  tipo.

## Mais detalhes { #further-details }

- [Microsoft — Histórico de atividades do Windows e sua privacidade](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — log de escrita antecipada](https://www.sqlite.org/wal.html)
- [Plaso — analisador da Linha do tempo do Windows](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — definição de ActivitiesCache do SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — banco de dados ActivitiesCache](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — artefatos forenses da Linha do tempo do Windows 10](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
