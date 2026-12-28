# Super linha do tempo { #super-timeline }

O `super-timeline` converte artefatos analisados em eventos com um esquema comum. A saída **não é ordenada
por padrão**: ela segue a ordem em que os arquivos de entrada foram descobertos e a ordem de projeção de cada
analisador, independentemente da ordem em que os workers terminam. Adicione `--sort` para obter ordem
cronológica e consolidação de duplicatas. Um registro do Prefetch pode conter vários horários de execução; um
registro da MFT pode conter oito ou mais carimbos de data/hora de arquivo. Cada um deles vira um evento com
rótulo próprio. Assim fica mais fácil comparar evidências de fontes diferentes sem perder o que cada carimbo
de data/hora realmente significa.

Comece pelos resultados do [`auto-parse`](auto-parse.md), e não pelo diretório de evidências original:

```bash
juntei auto-parse -d evidence/ -o parsed/
juntei super-timeline -d parsed/ -o SuperTimeline.csv
```

Guarde os arquivos analisados, os manifestos e as evidências originais. A linha do tempo é uma projeção para
análise; ela não substitui esses registros nem cria um arquivo de armazenamento nativo do Plaso.

## Uso { #usage }

```bash
# Native CSV (default)
juntei super-timeline -d parsed/ -o SuperTimeline.csv

# Chronological CSV with duplicate consolidation
juntei super-timeline -d parsed/ -o SortedTimeline.csv --sort

# Native JSON Lines
juntei super-timeline -d parsed/ -o SuperTimeline.jsonl -t jsonl

# Combine native records and an existing Hayabusa JSONL timeline
juntei super-timeline -f NativeRecords.jsonl --hayabusa Hayabusa.jsonl \
  -o SuperTimeline.jsonl -t jsonl

# Timesketch import profile; also available with CSV
juntei super-timeline -d parsed/ -o Timesketch.jsonl -t jsonl --profile timesketch

# Default: compact rows, gzip output (SuperTimeline.csv.gz)
juntei super-timeline -d parsed/ -o SuperTimeline.csv.gz

# Full detail, plain CSV
juntei super-timeline -d parsed/ -o FullTimeline.csv --full --no-compression

# One row for a record's events at the same time, listing every meaning
juntei super-timeline -d parsed/ -o SuperTimeline.csv --merge-times

# One standalone CSV needs an artifact identifier and, if unavailable, a computer name
juntei super-timeline -f MFT.csv --input-artifact mft --computer HOST01 \
  -o Host01Timeline.csv

# Reduce the time range, memory used by sorting, or number of workers
juntei super-timeline -d parsed/ -o IncidentTimeline.jsonl -t jsonl \
  --timeline-start "2026-10-20T06:00:00Z" --timeline-end "2026-10-20T14:00:00Z" \
  --sort --memory-limit 64 -T 4 --temp-dir scratch/
```

`--hayabusa FILE` pode ser repetido ou usado sozinho. Ele importa os carimbos de data/hora de eventos/alertas
já existentes e o contexto das regras, sem executar o Hayabusa. Eventos informativos cujo `Details` é uma
cadeia de caracteres também são compatíveis. `--artifact mft,prefetch` restringe a projeção aos identificadores
de artefato selecionados. Os limites de tempo são inclusivos e exigem um deslocamento UTC explícito ou `Z`.

### Escolha da entrada { #choosing-an-input }

| Entrada | Como é identificada |
|---|---|
| `-d DIR` | O `manifest.json` informa as tarefas primárias bem-sucedidas, os IDs de artefato, os computadores e os arquivos de saída exatos. As tarefas secundárias de `auto-parse -j` são excluídas para que as duas cópias não sejam importadas. As linhas de tarefas WMI primárias com status `partial` também entram na contagem de registros sem horário. |
| `-f FILE` | O JSON/JSONL nativo usa os campos `Artifact` e `Comp` embutidos nos registros. Exportações sem essa identificação precisam de `--input-artifact`; um CSV avulso sempre exige essa opção. |
| `--computer NAME` | Valor de reserva quando o registro de entrada não tem nome de computador; sem essa opção, um computador desconhecido aparece explicitamente como `Unknown`. |
| `--hayabusa FILE` | JSONL com carimbos de data/hora do Hayabusa, metadados das regras, computador e, quando presente, `EvtxFile`. |

Os manifestos atuais permitem mover o diretório de resultados analisados: os caminhos de saída absolutos
registrados são resolvidos dentro do novo diretório. As entradas precisam continuar dentro dele, inclusive os
destinos de links simbólicos. Os diretórios legados por artefato do Amcache, do SRUM e das Jump Lists são
compatíveis; diretórios de categoria precisam de `OutputFiles` explícitos.

Há suporte a manifestos atuais com caminhos relativos à saída e a exportações de várias tabelas em layout plano. O comando reconhece todos os artefatos agendados pela análise automática, incluindo as tabelas mais recentes de navegadores, WebCache, Outlook e UAL.

Quando um manifesto identifica uma imagem VHDX ou E01, as referências de origem incluem a imagem e o caminho interno, e o nome da imagem é mantido no contexto do evento. A área temporária de preparação não é necessária para ler os resultados analisados.

Uma fonte bruta é obtida do registro ou de um comando inequívoco do manifesto. Com `-d`, as referências de origem bruta são relativas ao diretório de evidências, e `Details.ParsedFile` é relativo ao diretório de resultados analisados. As tabelas CSV do SRUM só são atribuídas a um banco de dados quando o host tem um único SRUDB.dat coletado que pode ser identificado sem ambiguidade. Caso contrário, `SourceFile` aponta para o arquivo analisado e `Details.RawSourceAvailable` é `false`.

Uma entrada avulsa é referenciada pelo nome do arquivo. Entradas com o mesmo nome de arquivo recebem
referências `./Inputs/<ID>/<filename>` distintas. Caminhos absolutos de origem bruta fora das raízes de
evidências conhecidas recebem identificadores `./Sources/<ID>/<filename>`. Essas referências opacas mantêm as
origens distinguíveis sem exportar os nomes absolutos dos diretórios do analista; para chegar à fonte
original, consulte o registro nativo por meio de `ParsedFile` e `InputRecord`. Os caminhos registrados nas
evidências, como os caminhos de executáveis do Windows, permanecem inalterados.

As entradas atuais do Juntei usam rótulos abreviados como `Comp`, `Filename`, `Args` e `Attr`. O CSV da MFT também aceita os cabeçalhos atuais `File`, `SN`, `ParentEntryNum`, `ParentSN`, `Type`, `USN`, `LogfileSN` e `HasADS`, mantendo intactas as gerações de números de sequência e as distinções DOS/ADS. Rótulos de exportações mais antigas continuam aceitos, e `SourceField` mantém a grafia usada na entrada real. A entrada do Hayabusa mantém seu próprio campo `Computer`. Os metadados de setores de inicialização e de descritores de segurança, que não têm carimbos de data/hora de eventos, permanecem nos resultados originais analisados; eles não geram eventos na linha do tempo.

## Campos comuns dos eventos { #common-event-fields }

| Campo | Significado |
|---|---|
| `Timestamp` | UTC no formato RFC 3339, sempre com nove dígitos fracionários para que a ordenação seja consistente. Os zeros de preenchimento não acrescentam precisão. |
| `Comp` | Computador associado ao registro de entrada. |
| `Artifact` | Identificador estável do artefato, como `mft`, `prefetch`, `srum` ou `hayabusa`. |
| `TimestampType` | Descrição do que o carimbo de data/hora significa, como `MFT SI Data modified`. |
| `User` | Conta ou SID registrado, quando o adaptador dispõe dessa informação; pode ficar vazio. |
| `Path` | Arquivo, chave do Registro ou outro objeto específico do artefato a que o evento se refere. |
| `Message` | Descrição curta para um visualizador de linha do tempo. O perfil nativo o deixa vazio quando ele apenas repetiria `TimestampType: Path`; o perfil do Timesketch sempre o preenche. |
| `SourceFile` | Referência à origem bruta relativa às evidências ou, quando a raiz é desconhecida, um identificador relativo de origem; caso contrário, o arquivo analisado usado como alternativa, conforme descrito acima. |
| `SourceField` | Campo analisado exato, ou localização aninhada, de onde vem o carimbo de data/hora. |
| `RecordID` | Identidade do registro, específica de cada artefato. Não é necessariamente um Record ID do EVTX. |
| `Details` | Contexto estruturado com o carimbo de data/hora original, a precisão, a base de tempo, o papel do horário, o arquivo analisado, o registro/a localização de entrada e os metadados de recuperação/regra disponíveis. Valores iguais ao padrão são omitidos, conforme a lista abaixo. |

No CSV, `Details` é uma célula JSON entre aspas. No JSONL, é um objeto. O perfil do Timesketch troca
`Timestamp`, `TimestampType` e `Message` por `datetime`, `timestamp_desc` e `message`, respectivamente, e
mantém os demais campos de procedência. Esses são os
[três campos obrigatórios na importação do Timesketch](https://timesketch.org/guides/user/import-from-json-csv/).

`Details` traz, de propósito, um contexto selecionado, e não os dados binários completos nem todos os campos
do registro nativo. Cadeias de caracteres longas, arrays e objetos têm o tamanho limitado e são marcados com
`ProjectionOmitted`. Para inspecionar o registro nativo completo, consulte `Details.ParsedFile`, `InputRecord`
e, quando presente, `Location`. No CSV, o número do registro conta os registros CSV depois do cabeçalho, e não
as linhas físicas dentro de células entre aspas. No JSONL, é o número da linha; no JSON, é o número do
documento de nível superior mais uma localização aninhada.

A saída consolidada de `-j` e `super-timeline -d` agrupam registros idênticos do mesmo caminho e
volume em uma coleta. Prevalece o registro atual ou, na falta dele, a cópia histórica mais recente.
`AlsoInShadowCopies` lista as outras origens e `DuplicateOf` aponta para a origem mantida nas
tabelas individuais. Use `-f` com uma tabela para ver todas as linhas. `--include-collection-times`
preserva os horários próprios dos arquivos de atalhos e listas de atalhos de conteúdo idêntico.

### Valores omitidos de `Details` { #values-left-out-of-details }

Para manter a linha do tempo pequena, `Details` omite um valor que está no padrão ou que repete outra coluna.
Uma chave ausente significa:

| Chave | Quando ausente |
|---|---|
| `Location` | Vazio. |
| `RawSourceAvailable` | `true`. |
| `TimeBasis` | `Explicit UTC offset`: o valor original tinha um deslocamento UTC ou `Z`. |
| `Image` | A imagem indicada no início de `SourceFile`, antes de `!/`. |
| `OriginalTimestamp` | `Timestamp` com tantos dígitos fracionários quantos `TimePrecision` indicar, terminando em `Z`. |
| MFT `EntryNum`, `SN` | Os números de entrada e de sequência contidos em `RecordID` (`MFT:<entry>:<sequence>`). |
| MFT `HasADS`, `uSecZeros`, `SI<FN`, `Copied` | `False`. |
| MFT `InUse` | `True`. |
| MFT `SI-Flags` | `None`. |

Esses valores padrão da MFT se aplicam ao CSV da MFT do Juntei, que sempre tem essas colunas. Os registros
JSON nativos da MFT não têm esses campos, então seus eventos nunca os listam.

`TimePrecision` indica a unidade do último dígito registrado: `1s`, `100ms`, `10ms`, `1ms`, `100us`,
`10us`, `1us`, `100ns`, `10ns` ou `1ns`, ou `day` para uma data. Ele descreve o valor registrado, e não a
resolução do relógio que o gravou.

## Como interpretar os horários { #what-the-times-mean }

Um carimbo de data/hora é uma evidência sobre um objeto registrado. Por si só, ele não prova uma execução nem
um ataque. Os adaptadores preservam intencionalmente estas distinções:

| Artefatos | Interpretação na linha do tempo |
|---|---|
| MFT | Horários de modificação, acesso, alteração de metadados e criação, com SI e FN em eventos separados; cada atributo FN nomeado permanece distinto. Com `--sort`, os campos SI repetidos nas linhas de cada nome de arquivo são consolidados. Nas linhas de ADS, os horários compartilhados com o arquivo base são excluídos nos dois modos. Os nomes recuperados do slack de registros FILE geram eventos próprios de FN recuperado. Um nome curto 8.3 cujos horários FN coincidem todos com os do nome longo no mesmo diretório é gravado como `Details.ShortName` nos eventos do nome longo, em vez de gerar eventos próprios. Um nome curto com qualquer horário diferente mantém seus próprios eventos, assim como cada nome curto quando o diretório contém vários hard links da entrada com nomes curtos. |
| I30 | Metadados FN/de índice armazenados, com contexto de slack/recuperação quando disponível. Não são carimbos de data/hora da gravação no índice do diretório. |
| Diário USN | Carimbo de data/hora do registro do diário e motivos da atualização. Um registro pode descrever várias alterações; ele não registra necessariamente o momento exato em que elas começaram. |
| LogFile | Instantâneos de carimbos de data/hora armazenados nos dados de redo/undo e metadados de nome de arquivo. Redo e undo permanecem separados. LSNs e deslocamentos de arquivo são identificadores e nunca são convertidos em datas. |
| Prefetch | Horários de execução registrados. Com `--sort`, eles são consolidados com os da exportação correspondente da linha do tempo do Prefetch. Os metadados de criação do volume referenciado recebem um rótulo separado. |
| Bancos de dados SQLite de navegadores | Visitas registradas, metadados de última visita de páginas recuperadas, início/fim de downloads, criação/acesso/expiração de cookies e primeiro/último uso no histórico de formulários ou marcas de exclusão. O fim de um download não prova, por si só, sucesso nem execução; a expiração de um cookie é um prazo configurado. O estado da recuperação, a confiança e a origem permanecem no contexto. |
| WebCache do Internet Explorer e do Edge legado | Acesso, criação/modificação, expiração e sincronização das entradas armazenadas, início de downloads, metadados de cookies e acesso/limpeza de contêineres. O controle interno do cache não é, automaticamente, evidência de que um usuário abriu uma página. |
| PST, OST, MSG e OFT do Outlook | Envio/entrega de mensagens; criação/modificação de pastas, itens e anexos; início/fim/lembretes de calendário; início/vencimento/conclusão/lembretes de tarefas; e propriedades declaradas explicitamente com tipo de horário. Horários agendados não provam que uma reunião aconteceu, que um lembrete disparou nem que um programa foi executado. Um horário de entrega armazenado não prova que a mensagem foi lida. |
| Registro de acesso do usuário (UAL) | Metadados do primeiro/último acesso, inserção/criação no banco de dados, primeira/última vez em que foi visto e horário de inicialização do sistema operacional armazenado. Função, conta, endereço de origem e contadores diários permanecem no contexto. As datas/contagens diárias não viram logons inventados à meia-noite; as linhas de identidade e DNS sem horário permanecem nos resultados originais analisados. |
| Análise de Política de Grupo | Criação e alteração de GPOs e de filtros WMI e a última alteração de cada atributo de GPO, de vínculo e de filtro WMI segundo os metadados de replicação (com sua versão e o controlador de domínio). As edições de preferências e o processamento da Política de Grupo são eventos dos arquivos de Política de Grupo e do estado das políticas no Registro. Um horário de alteração não diz quem fez a alteração; os horários dos arquivos do SYSVOL ficam a cargo do `$MFT`. |
| [Política de Grupo](../artifacts/group-policy.md#timeline) (`group-policy`, `registry-group-policy`) | A linha do tempo distingue a edição da preferência em UTC, a última gravação na chave e o início e fim do processamento. O horário de atualização sem deslocamento confiável e os scripts cadastrados sem horário ficam de fora. |
| [Active Directory (NTDS)](../artifacts/ntds.md#timeline-behavior) | Criação e exclusão de objetos, alterações de senha, expiração da conta, alterações de associação a grupos e último logon, neste controlador de domínio e replicado. O último logon replicado pode ter até 14 dias de atraso. |
| [AD CS (CertLog)](../artifacts/certlog.md#timeline-behavior) | Envio e resolução da solicitação, revogação, primeira tentativa de publicação da CRL e última tentativa se o horário for diferente. O período de validade do certificado não comprova quando ele foi usado. |
| [BITS](../artifacts/bits.md#timeline-behavior) | Criação do trabalho, última alteração e fim da transferência. A data e hora do arquivo de origem ficam nos detalhes. |
| Amcache | Últimas gravações das chaves de inventário, contexto da chave do volume pai, datas de instalação registradas e metadados de link do PE. A presença no inventário ou o LinkDate, por si sós, não provam execução. |
| ShimCache | Modificação de arquivo armazenada, metadados de atualização do cache e última gravação da chave do cache. Nenhum deles é, automaticamente, um carimbo de data/hora de execução. |
| SRUM | Carimbo de data/hora/intervalo do provedor, início da conexão, campos explícitos de intervalo de início/fim e metadados do identificador do aplicativo. Bytes, duração e outros contadores não são datas. |
| LNK | Carimbos de data/hora MAC (modificação, acesso e criação) do destino, criação do identificador de rastreamento e horários dos itens de shell. Eles descrevem os metadados armazenados sobre o destino, e não necessariamente quando o atalho foi aberto. |
| Jump Lists | Metadados de último uso das entradas, criação do identificador de rastreamento e horários do destino dos LNK embutidos. Por padrão, os horários do próprio arquivo contêiner no lado da coleta são omitidos. |
| Abas do Bloco de Notas | O horário de arquivo armazenado de cada aba, rotulado `Notepad tab stored file modification`, com o caminho do arquivo: o horário da última gravação do arquivo quando o Bloco de Notas o leu ou o salvou, que o Bloco de Notas guarda enquanto a aba tem alterações não salvas. Não é quando o texto foi digitado, e os horários dos próprios arquivos de aba vêm do `$MFT`. |
| Cache de bitmaps do RDP | Nenhum evento: os blocos em cache não têm horários. Seus registros permanecem na entrada analisada. |
| Notificações do Windows | Quando cada notificação chegou e quando está programada para expirar; quando o manipulador de um aplicativo foi criado (o aplicativo se registrou para notificações) e alterado pela última vez; quando um canal push foi aberto e quando expira. Uma chegada mostra que o Windows recebeu a notificação, não que o usuário a viu; as expirações são prazos agendados. |
| Linha do tempo do Windows | O início e o fim de uma atividade, quando o serviço e o dispositivo que a registrou a alteraram pela última vez, quando a nuvem a criou, sua expiração agendada e a criação e a expiração de um upload pendente, cada um rotulado com o que significa. Uma atividade sincronizada pode vir de outro dispositivo da conta, então ela não mostra por si só que algo foi executado neste computador; as expirações são prazos agendados. |
| [Capability Access Manager](../artifacts/capability-access.md#timeline-behavior) | O início e o fim de cada uso (`Capability use started (webcam)`, `Capability use stopped (webcam)`), com o caminho do programa ou o nome da família de pacotes como caminho. As linhas de solicitação, de identidade e de configuração permanecem na entrada analisada. Um uso não mostra o que o programa gravou. |
| [Dados de diagnóstico](../artifacts/event-transcript.md#timeline-behavior) | O horário de cada evento, rotulado como `Diagnostic data event (<event name>)`, com o binário que o registrou como caminho; a carga útil permanece na entrada analisada. O horário vem do relógio do cliente de telemetria, que pode diferir do relógio do sistema. |
| Logs de uso do CLR do .NET | Nenhum evento: os logs não têm horários. Use os registros do `$MFT` e do Diário USN de cada arquivo de log. Seus registros permanecem na entrada analisada. |
| Histórico do PowerShell | Nenhum evento: as linhas do histórico não têm horários, e `FileLastWriteTime` é o horário do arquivo, não o de um comando. Seus registros permanecem na entrada analisada. |
| Lixeira | Quando cada item foi movido para a Lixeira, com o usuário da lixeira, o caminho original e se o conteúdo excluído foi coletado. Não é quando a Lixeira foi esvaziada, nem os horários de arquivo do próprio item. |
| Logs de ferramentas de acesso remoto | O horário de cada evento, rotulado com a ferramenta e o evento (`AnyDesk session request`, `TeamViewer connection`), e o fim de uma conexão. Um horário local sem deslocamento exige `--assume-offset`; o `SPLog.txt` do Splashtop não grava o ano e o `user.config` do ScreenConnect não grava nenhum horário, então os registros deles ficam sem horário. |
| Índice do Windows Search | Os horários de criação, modificação e acesso que o indexador copiou de cada item, o horário em que ele indexou o item, o horário de visita de um item do histórico do Internet Explorer e o início e o fim de uma atividade; o horário de modificação do coletor apenas para um item para o qual o repositório de propriedades não contém horário de modificação. O mesmo vale para o índice ESE e para o índice SQLite. Um horário de indexação é quando o indexador leu o item, não quando um usuário o abriu. |
| [Caches de miniaturas](../artifacts/thumbcache.md#timeline-behavior) | Apenas o índice do Windows Vista tem horários: a última modificação do arquivo de origem, uma vez para cada cache que guarda a miniatura. Não é quando a miniatura foi criada ou exibida. Os caches do Windows 7 e posteriores não geram eventos. |
| Histórico de detecções do Defender | Horários da detecção inicial, da última mudança de status e da remediação, no registro de cada recurso. O horário de início do rastreamento é um inteiro lido como FILETIME, usado apenas com `--include-interpreted-times`. |
| Quarentena do Defender | Carimbo de data/hora da entrada e horários armazenados de criação/acesso/gravação do recurso. Os horários de extração não são evidência de atividade no endpoint. |
| BAM, UserAssist, FeatureUsage | Campos de atividade registrados, quando existem, com o contexto da última gravação da chave mantido à parte. Um contador sem horário não gera evento. |
| RecentDocs, MRU, Open/Save MRU, ShellBags, Office | Horários registrados de uso/confiança/itens de shell e o contexto da chave. O horário da chave de uma lista não é o horário de último uso de cada item da lista. |
| SAM e segredos LSA | Metadados registrados de logon/senha/expiração das contas ou de definição dos segredos, e os horários das chaves relacionadas. Eles não substituem os logs de eventos de autenticação. |
| [DPAPI](../artifacts/dpapi.md#timeline-behavior) | A última gravação de uma credencial do Gerenciador de Credenciais (só depois de aberta: o horário dela é criptografado), a última gravação de uma credencial do cofre e a expiração da chave mestra preferida, com o destino ou o arquivo como caminho. Nenhum evento contém um segredo, nem mesmo a partir de uma saída gerada com `--reveal`. Chaves mestras e entradas do CREDHIST não têm horários próprios. |
| [Repositório WMI](../artifacts/wmi-repository.md#timeline-behavior) | Não entram na linha do tempo. As horas de cabeçalho do repositório indicam quando o serviço WMI abriu o repositório, não quando um objeto foi criado ou alterado. As linhas contam como registros sem horário. |
| Serviços, TaskCache, persistência no Registro, BCD | Metadados de chave/configuração e horários de tarefas registrados explicitamente. Gravações em chaves de serviço, por si sós, não provam a execução do serviço. |
| Redes e USB | Campos de perfil/concessão de rede e de instalação/chegada/remoção de dispositivos, com o contexto da chave do Registro. Nos dados nativos de USB, os horários de MountPoints2 dos usuários mantêm como origem o hive do usuário correspondente. |
| Informações do sistema, programas instalados, AppCompat, histórico de aplicativos | Campos explícitos de instalação, desligamento, inventário/atividade e metadados de chave. Nos dados nativos das Informações do sistema, os arrays de perfis/versões mantêm seus horários aninhados. |
| Política de auditoria, configurações de segurança, MuiCache, Registro genérico | Horários de última gravação das chaves, quando fornecidos; valores/contadores sem horário continuam disponíveis na entrada nativa. |
| Persistence Hunter | Última gravação da chave que sustenta a constatação e horário da alteração correlacionada. Uma constatação não é, por si só, uma instalação com data e hora nem um veredicto de comprometimento. |
| Logs do Firewall do Windows | O horário de cada linha, rotulado com o que o firewall fez (`Windows Firewall allowed inbound connection`, `Windows Firewall dropped inbound packet`) ou, no caso de uma linha `INFO-EVENTS-LOST`, `Windows Firewall could not log every event`, com o protocolo, os endereços e as portas como caminho. Os horários são locais e não têm deslocamento, então exigem `--assume-offset`. Uma conexão permitida não mostra que a sessão funcionou. |
| IIS | Horário registrado de cada solicitação que correspondeu a uma regra Sigma, com o título da regra como tipo de carimbo de data/hora. Use `--include-iis-requests` para adicionar todas as linhas de `IIS-Requests` junto com os alertas. Uma correspondência pode ser uma sondagem ou uma tentativa sem sucesso; verifique o status HTTP. |
| Logs de acesso do Apache, Nginx e Tomcat | O mesmo para `WebAccessLogs-SigmaAlerts`: cada correspondência no horário da solicitação, convertido para UTC a partir do deslocamento registrado. Use `--include-web-requests` para adicionar todas as linhas de `WebAccessLogs-Requests`; as linhas que não são linhas de log de acesso não têm horário e ficam de fora. |
| Hayabusa | Carimbo de data/hora do evento/alerta com regra, nível, canal, ID do evento e o contexto de detalhes disponível. Várias regras e linhas de correlação distintas permanecem separadas. |

A exportação padrão mantém todas as projeções de carimbos de data/hora, incluindo metadados repetidos; apenas
os horários FN de um nome curto 8.3 que repetem os do nome longo são gravados uma única vez, conforme descrito
acima. Ela não faz ordenação global nem consolidação de duplicatas. Com `--sort`, as projeções duplicadas são
consolidadas; isso pode gerar menos linhas do que uma exportação não ordenada das mesmas entradas. Carimbos de
data/hora iguais com significados ou fontes de evidência diferentes são mantidos nos dois modos. A identidade
usada para reconhecer duplicatas inclui o computador, a origem, o artefato, o registro, o significado do
horário e o estado de recuperação. As linhas consolidadas registram `DuplicateCount` e uma quantidade limitada
de caminhos/campos de origem alternativos. Fontes distintas nunca são mescladas só porque seus caminhos e
carimbos de data/hora parecem iguais. Quando a origem bruta não pode ser resolvida, a identidade do registro
de entrada é mantida para não fundir capturas diferentes.

`--merge-times` grava uma única linha para os eventos de um registro no mesmo horário quando só o significado
e o campo de origem diferem. `TimestampType` e `SourceField` passam então a listar cada valor mesclado na
ordem de projeção, separados por ` | `, por exemplo
`MFT SI Data modified | MFT SI Metadata changed | MFT SI Created`. Um filtro por um único significado precisa
procurá-lo dentro da lista. Eventos com caminho, origem ou `Details` diferentes ficam em linhas próprias.

### Precisão, horários locais e suposições { #precision-local-times-and-assumptions }

Campos sabidamente em UTC e carimbos de data/hora com deslocamento explícito são normalizados para UTC. Os
valores originais e a precisão registrada são mantidos, incluindo FILETIMEs de 100 ns. O analisador de origem
ou um visualizador posterior pode já ter arredondado um horário; este comando não consegue restaurar a
precisão perdida.

Alguns campos de itens de shell/FAT representam horário local, mesmo quando o analisador que os produziu os
serializa com `Z`. A linha do tempo preserva o valor analisado e a origem do campo; ela não consegue recuperar
o fuso horário do endpoint, que não foi registrado, nem validar uma conversão feita nessa etapa anterior.
Verifique o artefato bruto e as configurações do endpoint antes de usar esse horário em uma correlação
precisa entre hosts.

Um carimbo de data/hora sem fuso horário, de um campo para o qual o artefato não define um fuso horário, é contado como não resolvido, em vez de ser tratado silenciosamente como UTC. Se a evidência justificar, informe um deslocamento fixo com sinal:

```bash
juntei super-timeline -f Amcache.jsonl --input-artifact amcache \
  --assume-offset "+09:00" -o Timeline.csv
```

Valores só com data também exigem essa opção. A meia-noite usada como âncora é rotulada como suposição com
**precisão de dia**; não é um evento observado à meia-noite. Nomes de fusos horários e regras de horário de
verão não são aceitos. Valores ausentes, zerados, inválidos ou fora do intervalo não geram eventos sintéticos
na data do epoch. Uma data válida de 1970 registrada explicitamente é mantida.

Quatro categorias opcionais ficam de fora por padrão:

- `--include-collection-times`: metadados dos arquivos de origem LNK/Jump Lists no sistema de arquivos de
  coleta/análise. Esses eventos recebem o rótulo `collection_filesystem`, separados da atividade do endpoint.
- `--include-interpreted-times`: valores QWORD genéricos do Registro que o leitor do Registro exibe como
  FILETIME. Eles recebem o rótulo `interpreted_value` porque muitos desses valores são, na verdade, contadores.
- `--include-iis-requests`: todas as solicitações do IIS, inclusive as que geraram alertas. Elas recebem o rótulo `IIS HTTP request`. Um servidor web movimentado pode registrar milhões delas.
- `--include-web-requests`: todas as solicitações do Apache, do Nginx e do Tomcat, inclusive as que geraram
  alertas. Elas recebem o rótulo `Apache HTTP request`, `Nginx HTTP request` ou `Tomcat HTTP request`
  (`Web server HTTP request` quando o servidor não é conhecido).

## Saída e registros ignorados { #output-and-skipped-records }

O comando grava **apenas a linha do tempo** selecionada com `-o`, no formato escolhido com `-t` (`csv` por padrão, ou `jsonl`). Ele não cria arquivos complementares de registros sem horário, de diagnóstico ou de resumo, nem spools de diagnóstico por registro. Os arquivos complementares existentes de execuções anteriores permanecem intactos.

Por padrão, a saída é compacta e comprimida com gzip. `-o SuperTimeline.csv` cria `SuperTimeline.csv.gz`. Para gravar sem compressão, use `--no-compression` com um nome sem o sufixo `.gz`. `--full` preserva as mensagens, os detalhes e as linhas individuais dos nomes curtos da MFT. As opções são independentes.

Um nome curto da MFT só é agrupado se a associação for única nos dois sentidos e os horários FN coincidirem antes do filtro de datas. Nomes ambíguos mantêm linhas separadas.

Um nome agrupado usa o arquivo analisado, o registro de entrada, a localização e o campo de origem da linha do nome longo. Quando uma referência é diferente, consulte `ShortNameInputRecord`, `ShortNameLocation` ou `ShortNameSourceField` em `Details` para localizar o nome curto. O Timesketch mantém sua mensagem obrigatória nos dois modos.

O resumo do terminal informa o número de eventos da linha do tempo e registros sem horário. As contagens de carimbos de data/hora inválidos e de fusos horários não resolvidos, quando diferentes de zero, são mostradas separadamente. Com `--sort`, também informa o número de duplicatas consolidadas. Ele informa ainda quantos horários de nomes curtos foram mantidos no nome longo e, com `--merge-times`, quantos eventos foram mesclados na linha de outro evento. Mantenha os resultados originais analisados para os registros que não produzem um evento de linha do tempo e para o contexto completo do artefato.

As datas válidas que aguardam uma suposição justificada de fuso horário contam como fusos horários não resolvidos, e não como carimbos de data/hora inválidos. Nenhum carimbo de data/hora é inventado, e registros sem um horário mapeado utilizável não são inseridos na linha do tempo como eventos sintéticos na data do epoch.

Registros com horários válidos fora do intervalo solicitado são contados como filtrados e não como sem horário. Uma exportação bem-sucedida significa que as entradas analisadas selecionadas foram processadas com êxito; isso não significa que todos os artefatos foram coletados, que todos os campos têm um carimbo de data/hora ou que todos os ataques são detectáveis.

As exportações CSV podem achatar metadados aninhados: perfis das Informações do sistema, pontos de montagem de
usuários do USB, itens de shell e outros contextos estruturados podem ser mais completos no JSON/JSONL nativo.
Use a entrada nativa quando esses campos forem importantes. A linha do tempo não consegue reconstruir dados
que uma exportação CSV omitiu. IDs de artefato não suportados e arquivos de entrada malformados causam um
erro, em vez de um sucesso com resultados parciais.

## Desempenho e segurança da saída { #performance-and-output-safety }

As entradas são lidas em streaming e processadas em paralelo. Por padrão, cada worker grava um fragmento de
eventos já formatados; os fragmentos são concatenados na ordem dos arquivos de entrada, sem ordenar nem reler
suas estruturas de eventos. O CSV tem um único cabeçalho mesmo quando vários arquivos são processados. A ordem
da saída é determinística, seja qual for o número de workers; ela não implica cronologia.

`Input files` mostra o tamanho combinado das entradas analisadas selecionadas e das linhas do tempo do Hayabusa. `Results saved` mostra o tamanho do arquivo de linha do tempo salvo. Ambos usam as mesmas unidades legíveis `KiB`/`MiB`/`GiB` que o `auto-parse`.

Com `--sort`, os buffers são descarregados em um diretório temporário privado e, em seguida, passagens de
mesclagem limitadas produzem a saída cronológica. A ordenação usa segundos inteiros completos e nanossegundos,
incluindo datas anteriores a 1970. A ordem entre horários iguais é determinística, independentemente do número
de workers e do orçamento de ordenação. Uma barra de progresso avança a cada evento processado durante as
mesclagens intermediárias e finais, incluindo passagens repetidas. Ela aparece em um terminal e fica oculta
quando a saída é redirecionada.

`--memory-limit` só se aplica com `--sort`: é o **orçamento total dos buffers de ordenação**, e não um limite
de RSS do processo. Registros de entrada, a sobrecarga de objetos/cadeias de caracteres JSON, buffers CSV e
registros de mesclagem exigem memória adicional. Com orçamentos pequenos, o número de workers é reduzido. `--max-record-size` limita o tamanho de um registro de entrada analisado (padrão: 16 MiB);
um array/relatório JSON formatado (pretty) conta como um único documento de entrada de nível superior.
Documentos maiores podem exigir um limite mais alto ou, de preferência, JSONL. A leitura antecipada do
analisador CSV também conta para esse limite.

O espaço temporário em disco precisa comportar os fragmentos de eventos formatados (padrão) ou os registros de
ordenação expandidos e as passagens de mesclagem (`--sort`), além dos resultados finais. Os dois modos mantêm
a preparação temporária da saída e a proteção que impede publicar resultados de entradas que falharam. Um
registro pode gerar muitos eventos, então a linha do tempo pode ficar muito maior do que a entrada. Filtre o
intervalo de tempo/os artefatos quando fizer sentido e escolha um volume temporário com espaço livre
suficiente.

Ctrl+C cancela de forma cooperativa, remove os diretórios privados de ordenação/preparação e sai com o código `130`. No Linux e no macOS, o mesmo vale para SIGTERM e SIGHUP. O cancelamento é verificado durante a leitura, a normalização, a mesclagem e a gravação da linha do tempo, antes do início da publicação. Um encerramento que não pode ser interceptado ou uma queda de energia ainda podem deixar arquivos temporários.

Saídas existentes exigem `-C`. A linha do tempo não pode sobrescrever entradas, manifestos, evidências locais referenciadas nem os diretórios de evidências protegidos delas. Erros de entrada ou falhas de ordenação deixam a linha do tempo existente intacta. A linha do tempo concluída é preparada ao lado do destino e o substitui de forma atômica. Use um novo nome de arquivo de saída a cada execução quando for importante manter uma exportação completa anterior.

## Analisadores mais recentes com várias tabelas { #newer-multi-table-parsers }

O JSON/JSONL nativo traz o nome de cada tabela. Para um CSV avulso, os adaptadores de navegadores, WebCache e Outlook identificam a tabela pelo esquema de colunas, de modo que renomear o CSV ou usar os sufixos de origem da análise automática não muda a interpretação dos carimbos de data/hora. O UAL mantém seus campos de carimbo de data/hora conhecidos e explícitos; contadores de acesso e textos não relacionados que pareçam datas não são interpretados como datas por suposição.

As linhas de propriedades do Outlook só são projetadas quando o tipo declarado é um tipo de horário, simples ou multivalorado. Uma cadeia de caracteres que contém uma data continua sendo uma cadeia de caracteres. As mensagens incorporadas mantêm seus IDs de item e as referências ao item pai, e os horários de extração dos anexos não substituem os carimbos de data/hora armazenados dos anexos. As linhas de arquivos, destinatários, contatos ou propriedades sem horário permanecem na saída nativa, e o resumo do terminal as conta como registros sem horário.

Os mesmos esquemas de saída CSV e JSONL valem para esses analisadores; adicionar um novo artefato não acrescenta centenas de colunas ao CSV. O contexto específico de cada artefato fica em `Details`.

## Mais detalhes { #further-details }

- [Importação de CSV/JSONL no Timesketch](https://timesketch.org/guides/user/import-from-json-csv/)
- [Expansão de carimbos de data/hora e CSV legado do Plaso](https://plaso.readthedocs.io/en/latest/sources/user/Output-format-l2tcsv.html)
- [Saída e formatação do Plaso](https://plaso.readthedocs.io/en/latest/sources/user/Output-and-formatting.html)
- [Evidências e interpretação](../overview/evidence-model.md)
- [Formatos de saída](../getting-started/output-formats.md)
