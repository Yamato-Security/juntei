# Notificações do Windows (wpndatabase.db) { #windows-notifications-wpndatabasedb }

## O que o banco de dados registra { #what-the-database-records }

Os aplicativos usam a plataforma de notificações push do Windows para exibir notificações toast, atualizar seus
blocos e selos no menu Iniciar e receber notificações push brutas. O serviço de usuário de notificações push do
Windows (`WpnUserService_<id>`) de cada usuário as guarda em um banco de dados SQLite, o `wpndatabase.db`, no perfil
do usuário:

- `Notification`: uma linha por notificação que o Windows mantém, com seu tipo (`toast`, `tile`, `badge` ou `raw`;
  `toastCondensed` marca um toast reduzido a um espaço reservado), a carga útil XML fornecida pelo aplicativo (o
  título e o texto que um toast exibiu, seu argumento de inicialização, imagens e botões), a tag e o grupo do
  aplicativo, quando chegou e quando expira;
- `NotificationHandler`: uma linha por aplicativo registrado na plataforma (seu ID de aplicativo: um
  AppUserModelID, um nome de família de pacote com seu aplicativo ou o caminho de um programa de desktop), com seu
  tipo e quando a linha foi criada e alterada pela última vez;
- `HandlerSettings` e `HandlerAssets`: as configurações e os recursos de notificação de cada aplicativo;
- `NotificationData`: valores que um aplicativo vinculou a um toast, como o valor e o título de uma barra de
  progresso;
- `WNSPushChannel`: os canais push na nuvem que os aplicativos abriram com o Windows Push Notification Services,
  com seu URI e seus horários;
- `TimedNotification` (Windows 11) e `TransientTable`: temporizadores e detalhes de entrega, geralmente vazias;
- `Metadata`: quantas notificações de cada tipo o Windows mantém por aplicativo.

Uma notificação fica na tabela até expirar ou até ser removida pelo usuário, pelo aplicativo ou pelo limite do
aplicativo. Na VM de laboratório, um toast expirava três dias após chegar, a menos que o aplicativo definisse outro
horário; dispensá-lo ou removê-lo excluía sua linha; e, acima de 20 toasts por aplicativo (`toast:maxCount`), o
Windows substituía os toasts mais antigos por linhas `toastCondensed`, que mantêm o ID, a tag, o grupo e os
horários, mas não a carga útil. Substituir um toast por outro com a mesma tag e o mesmo grupo excluía a linha antiga
e gravava uma nova, com um novo ID. Um toast agendado só era gravado quando o Windows o entregava. Blocos e selos de
aplicativos de desktop não empacotados não eram armazenados.

<span class="evidence-strength">Melhor conclusão:</span> o Windows recebeu a notificação do aplicativo no horário de
chegada, com o texto e as ações que o aplicativo lhe deu. Sua presença não mostra que o usuário a viu, leu ou agiu
a partir dela, e o texto é o que o aplicativo escreveu.

## Localização e coleta { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

O banco de dados está no modo de log de escrita antecipada (WAL) do SQLite, e o serviço o mantém aberto enquanto o
usuário está conectado. Suas alterações mais recentes ficam apenas no `wpndatabase.db-wal` até que o SQLite as copie
para o arquivo do banco de dados, o que por padrão acontece quando o log chega a cerca de 1.000 páginas: na VM de
laboratório, todos os toasts de uma sessão de teste ainda estavam apenas no arquivo `-wal`. Colete sempre o arquivo
`-wal` ao lado do banco de dados; o arquivo `-shm` é apenas um índice do log. Os horários do sistema de arquivos dos
arquivos abertos podem ficar atrasados em relação ao seu conteúdo, então não date as notificações por eles. A entrada
por diretório e o `auto-parse` leem todo `wpndatabase.db` em qualquer profundidade, com os arquivos ao lado dele; use
`-f` para um único banco de dados.

As primeiras builds do Windows 10 guardavam as notificações em outro arquivo, o `appdb.dat`, na mesma pasta. O
Juntei não o lê.

## Cuidados para o analista { #analyst-cautions }

- `ArrivalTime` é quando o Windows armazenou a notificação: na VM de laboratório, ele ficou entre os horários
  registrados logo antes e logo depois da chamada do aplicativo. Para um toast agendado, é o horário de entrega.
- `ExpiryTime` é um prazo agendado: o `ExpirationTime` do aplicativo ou, sem ele, (na VM de laboratório) três dias
  após a chegada. Um horário no passado no momento da coleta significa que o Windows ainda não havia removido a
  linha.
- `BootTime` é a inicialização em que a notificação chegou (`BootId`, um FILETIME que coincidiu com o horário de
  inicialização informado pelo WMI na VM de laboratório). `ExpiresOnReboot` é definido quando o aplicativo pediu
  que a notificação saísse da central de notificações na próxima reinicialização.
- O `HandlerCreatedTime` de um manipulador é quando o aplicativo se registrou pela primeira vez na plataforma (na VM
  de laboratório, o primeiro toast de um novo ID de aplicativo) e o `HandlerModifiedTime`, quando sua linha foi
  alterada pela última vez. Eles são gravados como texto em UTC. Um manipulador sobrevive às suas notificações,
  então pode mostrar que um aplicativo enviou notificações muito depois de elas terem desaparecido.
- O título, o corpo e as imagens são o que o aplicativo colocou na carga útil. O ID de aplicativo é escolhido pelo
  programa que disparou a notificação: qualquer programa pode disparar toasts com o ID do PowerShell ou com um ID
  inventado, como fazem os dados de teste do laboratório.
- `DisplayTimestamp` é um horário que o aplicativo escolheu exibir, não quando a notificação chegou. Um valor sem
  fuso horário é mantido como escrito.
- Linhas `toastCondensed` não têm texto. O toast completo que elas substituíram pode sobreviver como uma linha
  excluída.
- Notificações removidas pelo usuário ou pelo aplicativo não estão na tabela. Linhas excluídas que sobrevivem no
  espaço livre ou em páginas mais antigas do arquivo `-wal` são recuperadas com `Status` `Deleted`, uma confiança e
  o local onde foram encontradas. Sua confiança costuma ser `Low`; uma forma que cabe em uma linha, mas não contém um
  horário válido, indica isso em `Problems`. Versões anteriores de linhas que ainda estão ativas (o mesmo ID e tipo)
  não são gravadas.
- As chaves de `HandlerSettings` não são documentadas pela Microsoft e são mantidas como armazenadas. Um novo
  aplicativo de desktop na VM de laboratório tinha `s:toast` e `s:banner` definidos como 1.
- Os URIs dos canais push carregam tokens de acesso ao serviço de nuvem do aplicativo. Trate-os como sensíveis.
- `DataVersion` é mantido como armazenado. Na VM de laboratório, o Windows o regravou em todas as linhas após um
  toast com dados vinculados.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para stdout.
Sem nenhuma das duas opções, apenas um resumo é exibido. Adicione `-C` para sobrescrever uma saída existente. A
saída nunca é gravada sobre o banco de dados nem sobre seu arquivo `-wal` ou `-shm`, mesmo com `-C`.

O Juntei lê o banco de dados sem o SQLite e sem alterá-lo, aplicando os frames confirmados do seu arquivo `-wal`
como o SQLite faria. Ele grava um único arquivo com uma coluna `RecordType`:

- `Notification`: um registro por linha de `Notification`, com o ID de aplicativo, o tipo e os horários do seu
  manipulador e os seus valores de `NotificationData`;
- `Handler`: um registro por linha de `NotificationHandler`, inclusive para aplicativos sem notificações, com
  quantas notificações ativas ele tem e suas configurações e recursos;
- `PushChannel` e `TimedNotification`: um registro por linha dessas tabelas, com o ID de aplicativo do manipulador;

e depois as linhas excluídas recuperadas. Manipuladores e canais são poucos, e mantê-los no mesmo arquivo que as
notificações reúne o contexto de cada aplicativo em uma única tabela; filtre por `RecordType` para separá-los. As
tabelas e suas colunas são encontradas pelo nome, então tanto o esquema do Windows 10 quanto o do Windows 11 são
lidos; colunas que ele não interpreta mantêm seus valores em `OtherColumns`.

O XML da carga útil é lido sem sua declaração de tipo de documento, dentro de limites de tamanho, profundidade e
número de elementos. O título é o primeiro texto da primeira associação (binding) que tem texto, e o corpo, o
restante do texto dessa associação; um texto colocado como atribuição fica à parte. Um bloco repete seu texto em uma
associação por tamanho, então só a primeira é lida; os modelos de todas são listados. Uma carga útil malformada
mantém o que foi lido antes do dano, com uma observação em `Problems`. As notificações brutas carregam os dados
próprios do aplicativo, que são mantidos como armazenados e não são lidos como XML.

O resumo conta os bancos de dados (e em quantos um arquivo `-wal` foi aplicado), os usuários, as versões de esquema,
as notificações por tipo, os aplicativos com notificações, os manipuladores, os canais push, as linhas excluídas
recuperadas, o intervalo dos horários de chegada, os registros sem nenhum horário e os problemas. Um banco de dados
cujo arquivo `-wal` está ausente, ilegível ou danificado é relatado e lido até onde for possível. Um arquivo chamado
`wpndatabase.db` que não é um banco de dados de notificações é relatado e ignorado; os demais bancos de dados
continuam sendo lidos.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `SourceFile` | O banco de dados lido, relativo ao diretório de entrada, ou o seu nome com `-f`. |
| `User`, `UserSource` | O usuário: a pasta do perfil no caminho do banco de dados (`ProfilePath`). Vazio para um banco de dados fora de uma pasta de perfil. |
| `RecordType` | `Notification`, `Handler`, `PushChannel` ou `TimedNotification`. |
| `Status` | `Live` indica linhas atuais e `Deleted` indica linhas excluídas recuperadas. `Uncommitted` marca as linhas de uma transação sem commit e `InvalidWAL`, as linhas de um quadro de log inválido. As duas permanecem na exportação e ficam fora da contagem de exclusões e do `super-timeline`. |
| `ArrivalTime`, `ExpiryTime` | Quando a notificação chegou e quando expira (UTC). |
| `NotificationType` | `toast`, `tile`, `badge`, `raw` ou `toastCondensed`, como armazenado. |
| `AppID`, `HandlerType` | O ID de aplicativo e o tipo do manipulador: `app:desktop` (um programa de desktop ou um ID de aplicativo que ele registrou), `app:immersive` (um aplicativo empacotado) ou `app:system` (um componente do Windows). |
| `Title`, `Body`, `Attribution` | O texto da carga útil: a primeira linha; as demais linhas, unidas por quebras de linha; o texto colocado como atribuição. |
| `Launch`, `ActivationType`, `Scenario` | O argumento `launch` do elemento raiz (o que clicar no toast abre ou passa ao aplicativo), `activationType` e `scenario` (como `reminder`, `alarm` ou `incomingCall`). |
| `Template` | O modelo de cada associação, unidos com `, `: `ToastGeneric` para a maioria dos toasts e os tamanhos de um bloco, como `TileSmall, TileMedium, TileWide`. |
| `ImageSources` | O `src` de cada imagem, unidos com ` \| ` no CSV. |
| `Actions` | O `Content`, os `Args` (seus `arguments`) e o `ActivationType` de cada botão ou item de menu; `content (arguments)` unidos com ` \| ` no CSV. |
| `BadgeValue` | O `value` de um selo: um número ou o nome de um glifo. |
| `DisplayTimestamp` | O `displayTimestamp` da carga útil em UTC, ou como escrito quando não tem fuso horário. |
| `Tag`, `Group` | A tag e o grupo do aplicativo para a notificação, como armazenados. Uma nova notificação com a mesma tag e o mesmo grupo substitui a antiga. |
| `NotificationData` | Os valores vinculados aos `{placeholders}` da carga útil, por chave. |
| `ExpiresOnReboot` | Se a notificação é removida na próxima inicialização. |
| `BootTime` | `BootId`: o início da inicialização em que a notificação chegou (UTC). |
| `HandlerCreatedTime`, `HandlerModifiedTime` | Quando a linha do manipulador foi criada e alterada pela última vez (UTC). Nos registros de notificações e de canais, descrevem o manipulador do registro. |
| `NotificationCount` | Nos registros de manipuladores: as notificações ativas do manipulador. |
| `HandlerSettings`, `HandlerAssets` | Nos registros de manipuladores: as linhas de `HandlerSettings` e `HandlerAssets` do manipulador, por chave. |
| `WNSID`, `ParentID` | O `WNSId` do manipulador (nas amostras, `NonImmersivePackage` para um programa de desktop; `System` ou um nome de pacote para um componente do Windows; vazio para aplicativos empacotados) e `ParentId`. |
| `ChannelID`, `ChannelURI` | O ID e o URI de um canal push. |
| `ChannelCreatedTime`, `ChannelExpiryTime` | Quando o canal push foi aberto e quando expira (UTC). |
| `URL` | O `Url` de uma notificação temporizada. |
| `NotificationID`, `Order` | O `Id` da notificação (mantido quando o Windows a condensa) e `Order`, a chave da linha (uma nova a cada nova linha). |
| `HandlerID` | O `RecordId` do manipulador. |
| `ActivityID` | O GUID `ActivityId` da notificação; vazio quando é todo zeros. |
| `PayloadType`, `DataVersion` | Como armazenados. |
| `TransientTable` | As linhas de `TransientTable` da notificação, como objetos. |
| `Payload` | A carga útil como armazenada: texto XML, texto UTF-16 com marca de ordem de bytes decodificado ou dígitos hexadecimais para outros bytes. |
| `OtherColumns` | Colunas da linha que não são interpretadas, com seus valores (por exemplo, `WNFEventName` e `ContainerSid` de um manipulador, `DeviceVersion` de um canal push e `TimerEventId` e `WnfStateName` de uma notificação temporizada). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Para uma linha recuperada: o grau de certeza da correspondência com sua tabela, onde seu registro foi encontrado (página, deslocamento, espaço livre ou um frame mais antigo do `-wal`) e as colunas cujos valores se perderam. |
| `Problems` | Valores que não decodificaram, horários que não são horários, danos na carga útil, manipuladores ausentes e outros danos. Não suprima. |

`ArrivalTime`, `ExpiryTime`, `BootTime` e os horários dos canais push são armazenados como FILETIMEs e gravados em
UTC com sua precisão de 100 nanossegundos. Os horários de um manipulador são armazenados como texto que o SQLite
grava em UTC (`YYYY-MM-DD HH:MM:SS`). Zero significa não definido e resulta em um campo vazio. Um valor que não é
um horário fica fora do seu campo e é nomeado em `Problems`.

JSON e JSONL têm os mesmos campos na mesma ordem com valores tipados: números continuam sendo números,
`ExpiresOnReboot` é `true` ou `false` e valores ausentes são `null`. `ImageSources`, `Actions`, `TransientTable` e
`LostColumns` são listas, e `NotificationData`, `HandlerSettings`, `HandlerAssets` e `OtherColumns` são objetos
cujas chaves são mantidas como armazenadas.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `Communication/Notifications.csv` (ou `.json`/`.jsonl`) e os adiciona à
linha do tempo combinada `-j`. O `super-timeline` gera um evento por horário definido:

| Registro | Campo | Evento |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified` (somente quando difere da criação) |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

`<type>` é o tipo da notificação. A chegada é `recorded_activity`; a criação e a última alteração do manipulador
e a criação do canal, `activity_metadata`; as expirações, `configuration_metadata`, horários agendados que não descrevem nada que
tenha acontecido. O caminho do evento é o ID de aplicativo. Os horários de um manipulador aparecem uma única vez, no
seu próprio registro, não em cada notificação. `BootTime` e `DisplayTimestamp` não geram eventos. Um registro sem
nenhum horário permanece na saída analisada e é contado como sem horário.

## Estratégia de investigação { #investigation-strategy }

1. Liste os registros `Handler`: quais aplicativos estavam registrados para notificações, e desde quando. Um
   programa de desktop inesperado ou um ID de aplicativo que parece inventado merece um exame mais atento.
2. Leia os registros `Notification` por `ArrivalTime`: prévias de chats e e-mails, alertas de produtos de
   segurança, notificações de navegadores, lembretes e os argumentos de inicialização que os toasts abririam.
3. Verifique as linhas com `Status` `Deleted` em busca de notificações removidas desde então, e as linhas
   `toastCondensed` em busca de aplicativos que enviaram muitos toasts.
4. Compare `ExpiryTime` com o horário da coleta: a tabela contém apenas as notificações que ainda não haviam
   expirado nem sido removidas, e apenas as mais recentes de cada aplicativo.
5. Corrobore com os dados dos próprios aplicativos, a tabela de notificações push do [SRUM](srum.md), os logs de
   eventos e o [Prefetch](prefetch.md) dos programas nomeados em `AppID`.

## Versões testadas { #tested-versions }

Os testes usam o banco de dados público do Windows 10 do Plaso (versão de esquema 7) e bancos de dados criados para
eles. Dois reproduzem as linhas que o Windows 11 build 26300 (versão de esquema 8) armazenou em uma VM de
laboratório para toasts fictícios disparados pelo PowerShell com três IDs de aplicativo: um com as alterações ainda
no arquivo `-wal`, outro após a condensação, remoções e um checkpoint. Bancos de dados sintéticos contêm todos os
tipos de notificação, valores incomuns e cargas úteis danificadas, uma transação revertida, uma tabela mínima e o
banco de dados de outro programa; os testes também danificam páginas, cortam arquivos e quebram logs. Os resultados
foram conferidos com uma leitura independente feita com o módulo `sqlite3` do Python e o ElementTree, com todo
estado confirmado de cada arquivo `-wal` e com os valores de teste do Plaso, e, na VM de laboratório, com os
horários em que os toasts foram disparados e com o horário de inicialização.

## Mais detalhes { #further-details }

- [Microsoft — Esquemas de blocos, toasts e selos](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — Esquema de toast](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — Esquema de conteúdo das notificações de aplicativo](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — Barra de progresso e associação de dados em toasts](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — Visão geral do Windows Push Notification Services (WNS)](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — log de escrita antecipada](https://www.sqlite.org/wal.html)
- [Plaso — analisador de notificações push do Windows](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — definição do serviço de notificações do SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
