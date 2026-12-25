# Arquivos de tarefas agendadas { #scheduled-task-files }

## O que os arquivos registram { #what-the-files-record }

O Agendador de Tarefas 2.0 (Windows Vista e posteriores) mantém cada tarefa registrada como um arquivo XML em
`C:\Windows\System32\Tasks`. O arquivo tem o nome da tarefa, sem extensão, em pastas que reproduzem as da própria
tarefa: `\Microsoft\Windows\Defrag\ScheduledDefrag` fica em `Tasks\Microsoft\Windows\Defrag\ScheduledDefrag`. Os
arquivos são UTF-16LE com marca de ordem de bytes. `schtasks /query /xml` e o console do Agendador de Tarefas exportam
o mesmo XML.

Cada arquivo segue o esquema do Agendador de Tarefas da Microsoft:

- **`RegistrationInfo`**: o URI da tarefa (o nome dela), o autor, a descrição, a data de registro, a origem, a versão,
  a documentação e o descritor de segurança.
- **`Triggers`**: quando a tarefa é iniciada: em um horário, em um agendamento diário, semanal ou mensal, na
  inicialização, no logon, quando o computador fica ocioso, em um evento de um log de eventos, quando ela é registrada,
  em uma mudança de sessão (conexão, desconexão, bloqueio ou desbloqueio) e, em tarefas internas do Windows 8 e
  posteriores, em uma mudança de estado WNF. Cada gatilho tem limites opcionais de início e de fim (quando ele passa a
  valer e quando expira), repetição, atrasos e um tempo máximo de execução.
- **`Principals`**: a conta com que a tarefa é executada (um usuário ou um grupo), o tipo de logon e o nível de
  execução.
- **`Settings`**: se a tarefa está habilitada e oculta, o tempo máximo de execução, as configurações de ociosidade,
  rede, energia e reinicialização, entre outras.
- **`Actions`**: o que ela executa: programas com argumentos e um diretório de trabalho, manipuladores COM (um ID de
  classe e dados) e, em sistemas antigos, e-mails e caixas de mensagem.

O Windows Vista e posteriores também gravam um arquivo binário `.job` em `C:\Windows\Tasks`, além do XML da
tarefa, para cada tarefa registrada pela interface mais antiga do Agendador de Tarefas 1.0: pelo `at.exe` ou por um
programa que usa a interface antiga, como um instalador antigo ou alguns atualizadores. O arquivo tem o nome da
tarefa: `At1.job` é a tarefa `\At1`. A especificação do formato inclui as versões de produto do Windows Vista, 7,
8, 8.1 e 10 entre as que gravam esse arquivo. A seção 2.4 do
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
da Microsoft descreve o formato:

- **Uma seção de tamanho fixo** (68 bytes): a versão do Windows que gravou o arquivo (a versão do produto), a versão
  do formato de arquivo, o UUID do job, os deslocamentos das cadeias de caracteres e dos gatilhos, as configurações de
  nova tentativa e de ociosidade, a prioridade, o tempo máximo de execução e o código de saída, o status e o horário
  da **execução mais recente**.
- **Uma seção de tamanho variável**: quantas instâncias estão em execução, o programa (o nome do aplicativo), os
  parâmetros e o diretório de trabalho dele, o autor, um comentário, dados que o programa criador armazenou, dados
  reservados (o último erro de inicialização), os gatilhos e uma assinatura do job opcional. Os gatilhos iniciam a
  tarefa uma vez, diariamente, semanalmente, mensalmente em datas ou em dias da semana, quando o computador fica
  ocioso, na inicialização ou no logon, a partir de uma data e de um horário de início, com data de término, duração
  e intervalo de repetição opcionais.

<span class="evidence-strength">Melhor conclusão:</span> uma tarefa com esta definição foi registrada no computador:
estas ações são executadas com esta conta quando estes gatilhos disparam. O XML da tarefa não mostra se nem quando a
tarefa foi executada. Um arquivo `.job` com horário da última execução mostra que o serviço Agendador de Tarefas
iniciou a tarefa pela última vez nesse horário local, com esse status e esse código de saída; as execuções anteriores
não são mantidas.

## Local e coleta { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
C:\Windows\Tasks\<task name>.job
```

Colete a árvore `System32\Tasks` inteira e os arquivos `.job` de `Windows\Tasks` junto com o hive `SOFTWARE` (a chave
`TaskCache` dele guarda o lado do Registro de cada tarefa e os horários da última execução) e o log de eventos
`Microsoft-Windows-TaskScheduler/Operational`. A entrada por diretório e o `auto-parse` leem todos os arquivos abaixo
de cada pasta `Windows\System32\Tasks` e os arquivos `.job` que ficam diretamente em cada pasta `Windows\Tasks`.
`SA.DAT` (o arquivo de estado do serviço) e `desktop.ini`, em `Windows\Tasks`, não são arquivos de tarefa. Quando a
própria pasta passada em `-d` se chama `Tasks` (uma pasta `Tasks` copiada), todos os arquivos dela são lidos e os
nomes das tarefas começam a partir dela; os arquivos `.job` que ficam diretamente nela são lidos como arquivos `.job`.
`-f` lê um arquivo de tarefa, um arquivo `.job` ou um arquivo XML exportado de qualquer lugar; fora de uma pasta
`Tasks`, uma tarefa recebe o nome do seu URI, e um arquivo `.job`, o nome do arquivo sem `.job` (`\At1`). Cada arquivo
é lido pelo conteúdo: um XML de tarefa salvo com nome `.job` é lido como XML, e um arquivo `.job` com outro nome, como
arquivo `.job`.

## Cuidados para o analista { #analyst-cautions }

- **A data de registro é o que o programa que registrou a tarefa gravou.** `RegistrationInfo/Date` vem do XML, não do
  sistema de arquivos. O console e o `schtasks /create` normalmente gravam o horário do registro, mas um instalador ou
  a ferramenta de um atacante pode omiti-la ou gravar qualquer valor, e as tarefas internas costumam trazer datas
  antigas (de 2005 a 2010), da época em que a Microsoft as escreveu.
- **A maioria dos horários não tem deslocamento.** A data de registro e os limites dos gatilhos são gravados como datas
  XML. Sem deslocamento, eles são o horário local do computador; `Z` significa UTC, e alguns têm um deslocamento como
  `-08:00`. O Juntei mantém cada valor como foi gravado e informa a base dele em `RegistrationTimeZone` e, para cada
  limite, em `StartBoundaryTimeZone` ou `EndBoundaryTimeZone` (`Local`, `UTC` ou o deslocamento).
- **Um gatilho é um agendamento, não uma execução.** O limite de início é quando um gatilho passa a valer, e pode ficar
  muito antes ou muito depois do registro da tarefa. Ele não mostra que a tarefa foi executada. O horário e o resultado
  da última execução estão no [TaskCache](taskcache.md); o log do Agendador de Tarefas registra cada execução (eventos
  100, 102, 200 e 201).
- **O arquivo e o Registro podem divergir.** O Agendador de Tarefas mantém uma cópia de cada tarefa no `TaskCache`.
  Depois de adulteração, de um registro incompleto ou de danos, uma tarefa pode estar em um e não no outro, ou ter
  ações diferentes em cada um. Compare os dois: as linhas de ação deste comando e as do `parse-registry taskcache`
  compartilham `TaskName` e o `ActionIndex` numerado a partir de zero.
- **Aqui, `Hidden` é a configuração da tarefa.** `Settings/Hidden` oculta uma tarefa no console, a menos que a opção
  "Show Hidden Tasks" (Mostrar tarefas ocultas) esteja marcada. Muitas tarefas internas a usam. O `Hidden` do TaskCache
  é outra coisa: uma tarefa cujas entradas no Registro foram alteradas para escondê-la.
- **Nomes, autores e descrições são texto livre.** As tarefas internas usam cadeias de recurso como
  `$(@%SystemRoot%\system32\defragsvc.dll,-801)`. Quem registra uma tarefa pode escrever qualquer autor; por isso, uma
  tarefa pode se passar por uma tarefa da Microsoft e ficar na pasta `\Microsoft\`.
- **Um URI que não é o caminho do arquivo** significa que o arquivo foi renomeado ou copiado para lá com outro nome.
  `PathMatchesURI` é `false`, e o resumo lista essas tarefas. Algumas tarefas internas têm um URI sem a barra
  invertida inicial, o que não é contado como diferença.
- **A conta é a da entidade de segurança.** As ações são executadas com a entidade de segurança que o `Context` delas
  nomeia, ou com a única entidade de segurança quando não há `Context`. `User` é o usuário dessa entidade de segurança,
  ou o grupo dela quando ela não tem usuário (`UserSource` indica qual dos dois). O Juntei dá nome a SIDs conhecidos
  como `S-1-5-18` (`NT AUTHORITY\SYSTEM`) e `S-1-5-4` (`INTERACTIVE`); os outros SIDs ficam como foram gravados.
  `LogonType` `Password` significa que uma senha foi armazenada quando a tarefa foi registrada, e `RunLevel`
  `HighestAvailable` executa a tarefa com os direitos mais altos da conta (elevada, no caso de um administrador).
- **Uma ação de manipulador COM executa uma DLL.** Procure o ID de classe dela no hive `SOFTWARE`
  (`Classes\CLSID\{…}\InprocServer32`) para descobrir qual.
- **Ações de e-mail e de mensagem são antigas.** O Windows 8 e posteriores não oferecem mais suporte a elas; uma ação
  desse tipo em uma tarefa registrada recentemente é incomum.
- **O que foi lido antes de um dano é mantido.** Um arquivo truncado ou com XML corrompido gera um registro com os
  valores lidos antes do dano, e `Problems` informa onde a leitura parou. Elementos e atributos que o esquema não tem
  são mantidos como foram gravados em `UnknownXML`. Arquivos que não são XML de tarefa (um arquivo vazio, outro tipo de
  XML) são apontados na saída como não lidos e contados no resumo.

Para arquivos `.job`:

- **Um arquivo `.job` mantém só a execução mais recente.** Cada execução sobrescreve `LastRunTime`, `ExitCode` e
  `Status`. As execuções anteriores ficam no log de eventos do Agendador de Tarefas. Uma tarefa que nunca foi
  executada não tem horário da última execução e tem o status `SCHED_S_TASK_HAS_NOT_RUN`.
- **O horário da última execução é horário local.** É um SYSTEMTIME sem fuso horário: o horário local do computador
  quando o serviço o gravou. `LastRunTimeZone` é `Local`. Verifique o fuso horário do computador (hive `SYSTEM`)
  nessa data antes de convertê-lo e passe `--assume-offset` ao `super-timeline`. O Juntei confere o dia da semana
  armazenado com a data e informa quando eles não batem.
- **O código de saída é o da última execução.** `ExitCode` é o código de saída do programa quando a última execução
  terminou (`SCHED_S_TASK_READY`); enquanto ela está em andamento, ou quando a tarefa nunca foi executada, ele não diz
  nada. Um erro que impediu o programa de iniciar é repassado pelo código de saída.
  `Status` é o estado da tarefa: pronta, em execução, desabilitada, ainda não executada, encerrada (a execução foi
  interrompida) ou outro valor `SCHED_S_*` ou `SCHED_E_*`. `JobDetails.StartError` guarda o último erro de
  inicialização. Os valores que têm nome aparecem com ele, por exemplo `SCHED_S_TASK_RUNNING (0x00041301)`.
- **Um arquivo `.job` não tem a conta de execução.** A conta é armazenada pelo serviço, não no arquivo; por isso,
  `User` fica vazio. `Author` é texto livre gravado pelo programa que criou a tarefa (muitas vezes, o usuário que a
  criou). O XML da tarefa de mesmo nome tem a conta.
- **A mesma tarefa pode aparecer duas vezes.** Uma tarefa registrada pela interface 1.0 tem um arquivo `.job` e
  também um XML de tarefa. Os dois registros têm o mesmo `TaskName` (`\At1`); `Format` os diferencia. O XML tem a
  conta e os detalhes de registro; o arquivo `.job`, a última execução. Um arquivo `.job` sem XML de tarefa, ou o
  contrário, pode significar que um deles foi removido ou copiado para lá.
- **A assinatura não é verificada.** O Windows pode assinar um arquivo `.job` com um hash do SID do proprietário, do
  UUID e do programa. A assinatura é mantida em `JobDetails.Signature`, mas não pode ser verificada sem a chave do
  computador.
- **Bits de flag não definidos são normais.** Arquivos gravados pelo Windows podem ativar bits de flag da tarefa que a
  especificação não nomeia; o arquivo de teste do Windows 7 do plaso ativa `0x20800000`. Eles são mantidos em
  `Settings.UndefinedFlags` e, sozinhos, não são sinal de adulteração.
- **Deslocamentos e comprimentos são verificados.** Cada deslocamento, comprimento de cadeia e contagem de gatilhos é
  comparado com o arquivo. Um arquivo danificado mantém o que pôde ser lido: uma cadeia que passa do fim do arquivo
  mantém a parte legível, os gatilhos são encontrados pelo deslocamento quando os dados anteriores a eles não podem
  ser lidos, e no máximo 256 gatilhos são decodificados. Versões de produto ou de arquivo, tipos de gatilho e
  prioridades desconhecidos são informados em `Problems`, e o arquivo é lido mesmo assim.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders and Windows\Tasks\*.job files (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
juntei parse-file scheduled-tasks -f At1.job -t json
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para stdout. Sem
nenhuma das duas opções, apenas um resumo é exibido: as tarefas (com quantas estão desabilitadas e ocultas), os
formatos (quando há arquivos `.job`, com quantos têm horário da última execução), as ações e os gatilhos por tipo, as
contas com que as tarefas são executadas, as tarefas cujo URI não é o caminho delas e o que cada tarefa fora de
`\Microsoft\` executa (com a última execução de um arquivo `.job`). Adicione `-C` para sobrescrever uma saída
existente. A saída nunca é gravada sobre um dos arquivos de entrada, mesmo com `-C`.

O Juntei grava **um registro por ação**, tarefa por tarefa, na ordem dos caminhos. Uma tarefa com três ações gera três
registros, e uma tarefa sem ações ainda gera um. Cada registro contém a tarefa inteira; assim, um filtro por comando,
conta ou configuração encontra a tarefa sem precisar de junção, e as linhas se alinham com as do TaskCache. Os gatilhos
ficam em `Triggers` como frases, por exemplo `Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` ou
`At logon of any user, delay 30 seconds`, e completos em `TriggerDetails`. Um arquivo `.job` contém um só programa e,
por isso, gera um registro: o nome do aplicativo vai para `Command`, os parâmetros para `Args` e o comentário para
`Description`, e os gatilhos são descritos com as mesmas palavras dos gatilhos do XML de tarefa
(`Every 3 days from 2024-03-05T09:00:00 (local time)`).

A leitura tem limites: arquivos com mais de 8 MiB não são lidos, e um arquivo é lido até 65.536 elementos, 128 níveis
de profundidade, 256 gatilhos, 256 ações e 256 entidades de segurança e 256 elementos desconhecidos de até 16.384 caracteres
cada. Uma declaração de tipo de documento não é usada, e entidades XML nunca são expandidas. Um arquivo `.job` é lido
até 256 gatilhos e 4.096 bytes de dados depois deles.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` como foi gravado. Vazio quando a tarefa não tem essa data. Não é um horário do sistema de arquivos nem prova de quando a tarefa foi criada. |
| `RegistrationTimeZone` | A base da data: `Local` (sem deslocamento; o horário local do computador), `UTC` ou o deslocamento (`+09:00`). Vazio quando o valor não é uma data. |
| `LastRunTime` | A execução mais recente de um arquivo `.job` como foi gravada (`2024-03-05T09:14:22.123`), no horário local do computador. Vazio quando a tarefa não foi executada, para XML de tarefa e quando o valor não é uma data e hora (os valores brutos ficam em `JobDetails.LastRunSystemTime`). |
| `LastRunTimeZone` | `Local` quando há um horário da última execução. |
| `TaskName` | O caminho da tarefa abaixo da pasta `Tasks` (`\Microsoft\Windows\Defrag\ScheduledDefrag`) ou o nome de um arquivo `.job` sem `.job` (`\At1`). Fora de uma pasta `Tasks`, o URI do XML da tarefa (o nome do arquivo, quando não há URI). |
| `Enabled`, `Hidden` | `Settings/Enabled` e `Settings/Hidden` da tarefa, com os padrões do esquema (habilitada, não oculta) quando o arquivo não os informa; para um arquivo `.job`, as flags `TASK_FLAG_DISABLED` e `TASK_FLAG_HIDDEN` dele. Vazio quando o valor não é true nem false. |
| `ActionIndex` | A posição da ação na tarefa, a partir de 0. Vazio para uma tarefa sem ações. |
| `ActionCount` | Quantas ações a tarefa tem. |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail` ou `ShowMessage` (outro nome só aparece em um arquivo danificado ou inventado, e `Problems` o informa). |
| `Command`, `Args`, `WorkingDirectory` | O comando, os argumentos e o diretório de trabalho de uma ação de programa (o nome do aplicativo, os parâmetros e o diretório de trabalho de um arquivo `.job`), como foram gravados: as variáveis de ambiente não são expandidas. |
| `COM-ClassID` | O ID de classe de um manipulador COM. |
| `ActionData` | Os dados de um manipulador COM (o XML deles como foi gravado, quando contêm elementos), o `From -> To: Subject` de um e-mail ou o `Title: Body` de uma mensagem. |
| `User` | A conta com que as ações são executadas, com os SIDs conhecidos substituídos pelo nome. Vazio para um arquivo `.job`, que não a registra. |
| `UserSource` | `Principal UserId` ou `Principal GroupId`. |
| `LogonType`, `RunLevel` | O tipo de logon da entidade de segurança (`InteractiveToken`, `Password`, `S4U`, …) e o nível de execução (`LeastPrivilege` ou `HighestAvailable`). |
| `Triggers` | Todos os gatilhos por extenso, na ordem do arquivo. Os limites sem deslocamento são marcados com `(local time)`, assim como todas as datas de um arquivo `.job`. |
| `ExitCode` | O código de saída da última execução de um arquivo `.job`, em hexadecimal, com o nome quando é um valor `SCHED_*`. |
| `Status` | O status de um arquivo `.job`: `SCHED_S_TASK_READY (0x00041300)`, `SCHED_S_TASK_RUNNING`, `SCHED_S_TASK_HAS_NOT_RUN`, `SCHED_S_TASK_DISABLED`, `SCHED_S_TASK_TERMINATED` ou outro valor. |
| `Author`, `Description`, `URI` | Os detalhes de registro como foram gravados (o autor e o comentário de um arquivo `.job`, que não tem URI). |
| `PathMatchesURI` | Se o URI é o caminho da tarefa (ignorando uma barra invertida inicial e a diferença entre maiúsculas e minúsculas). Vazio com `-f` fora de uma pasta `Tasks` ou quando não há URI. |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version` e `Documentation`. |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`, uma cadeia SDDL como foi gravada. |
| `Context` | O ID da entidade de segurança que o `Context` das ações nomeia. |
| `UserID`, `GroupID` | `UserId` e `GroupId` dessa entidade de segurança, como foram gravados. |
| `Settings` | Todas as configurações como foram gravadas (`"true"`, `"PT72H"`), com as configurações aninhadas (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) como objetos. Para um arquivo `.job`: `ErrorRetryCount`, `ErrorRetryIntervalMinutes`, `IdleDeadlineMinutes`, `IdleWaitMinutes`, `Priority` (a classe de prioridade), `MaximumRunTimeMilliseconds` e `Flags`, com `FlagNames` e `UndefinedFlags`. |
| `TriggerDetails` | Um objeto por gatilho: `Type`, `ID` e todos os valores como foram gravados, `StartBoundaryTimeZone` e `EndBoundaryTimeZone`, agendamentos, repetição e, em um gatilho de evento, `Subscription` e `ValueQueries`. Um `UserID` vem acompanhado do nome em `User`. Para um arquivo `.job`: `Type` (`ONCE`, `DAILY`, `WEEKLY`, `MONTHLYDATE`, `MONTHLYDOW`, `EVENT_ON_IDLE`, `EVENT_AT_SYSTEMSTART`, `EVENT_AT_LOGON`), `BeginDate`, `StartTime`, `EndDate`, `DurationMinutes`, `IntervalMinutes`, `Flags` com `FlagNames`, os `DaysInterval`, `WeeksInterval`, `DaysOfWeek`, `DaysOfMonth`, `WhichWeek` e `Months` de cada tipo, os valores brutos de `TriggerSpecific` e `TriggerSize`. |
| `PrincipalDetails` | Um objeto por entidade de segurança, com todos os valores e o nome em `User` ou `Group`. |
| `ActionDetails` | Todos os valores da ação do registro (incluindo `HeaderFields` e `Attachments` de um e-mail). |
| `TaskData` | O elemento `Data` da própria tarefa ou os dados de usuário de um arquivo `.job` em hexadecimal. |
| `JobDetails` | O restante de um arquivo `.job`: `ProductVersion` e `ProductName` (a versão do Windows que o gravou), `FileVersion`, `UUID`, `ApplicationNameOffset`, `TriggerOffset`, `LastRunSystemTime` (os campos brutos), `RunningInstanceCount`, `UserDataSize`, `ReservedDataSize` com `StartError` e `TaskFlags`, `TriggerCount`, `Signature` e os dados depois dos gatilhos. Vazio para XML de tarefa. |
| `UnknownXML` | Elementos e atributos que o esquema não tem, ou de outro namespace, como foram gravados, com a posição deles (`Task/Settings: <Shiny>true</Shiny>`). |
| `Format`, `FormatVersion` | `XML` e o atributo `version` de `<Task>` (a versão do esquema para a qual a tarefa foi salva), ou `JOB` e a versão do formato do arquivo `.job` (`1`). |
| `SourceFile` | O arquivo da tarefa, relativo ao diretório de entrada (o nome dele com `-f`). |
| `Problems` | Erros de XML e onde a leitura parou, valores que não são datas nem booleanos, comandos ou IDs de classe ausentes, um `Context` que não nomeia nenhuma entidade de segurança, mais de uma entidade de segurança e texto que não é UTF-16 nem UTF-8 válido. Para um arquivo `.job`: deslocamentos, comprimentos e contagens que não cabem no arquivo, versões, prioridades e tipos de gatilho desconhecidos, datas e horas inválidas e dados depois dos gatilhos que não são uma assinatura. Não suprima. |

No CSV, as listas de texto são unidas com `; ` e os detalhes são JSON compacto. JSON e JSONL mantêm os mesmos campos:
`Enabled`, `Hidden` e `PathMatchesURI` são booleanos, `ActionIndex` e `ActionCount` são números, `Triggers`,
`UnknownXML` e `Problems` são listas, os detalhes (incluindo `JobDetails`) são objetos e listas, e valores vazios são
`null`.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `Persistence/ScheduledTasks.csv` (ou `.json`/`.jsonl`) e os adiciona à linha do
tempo combinada `-j`. O `super-timeline` gera um evento por ação no `RegistrationDate` da tarefa,
`Scheduled task registration date (as written in the task)`, com o nome da tarefa como caminho, a conta como usuário e
o comando ou o ID de classe nos detalhes. Uma data sem deslocamento é horário local e precisa de `--assume-offset`. A
tarefa de um arquivo `.job` vira um evento no `LastRunTime` dela, `Scheduled task last recorded run (.job file)`, com
o comando, o código de saída e o status nos detalhes: uma execução que o serviço Agendador de Tarefas registrou, e só
a mais recente. Esse horário é sempre local, por isso precisa de `--assume-offset`. Uma tarefa sem nenhum dos dois
horários fica apenas nos resultados da análise. Os limites e as datas dos gatilhos nunca viram eventos: são
agendamentos, não coisas que aconteceram.

## Estratégia de investigação { #investigation-strategy }

1. Leia a lista do resumo com os comandos que as tarefas fora de `\Microsoft\` executam e depois procure tarefas
   dentro de `\Microsoft\` cujo comando não seja um programa do Windows.
2. Filtre tarefas ocultas, `LogonType` `Password` ou `S4U`, `RunLevel` `HighestAvailable` e comandos em pastas
   graváveis pelo usuário (`AppData`, `ProgramData`, `Users\Public`, `Temp`) ou que executem hosts de script
   (`powershell -enc`, `cmd /c`, `mshta`, `rundll32`, `regsvr32`, `wscript`).
3. Verifique intervalos de repetição curtos e gatilhos de logon, de inicialização e de evento, que mantêm um programa
   em execução.
4. Compare com o `parse-registry taskcache` por `TaskName` e `ActionIndex` e verifique o horário e o resultado da última
   execução que ele mostra.
5. Correlacione o nome da tarefa com os eventos 4698 a 4702 do Security e com os eventos 106 (registrada), 140
   (atualizada), 141 (excluída) e 200 e 201 (ação iniciada e concluída) do Agendador de Tarefas, além do Prefetch e dos
   eventos de criação de processos do comando.
6. Um arquivo `.job` indica uma tarefa registrada pela interface antiga (um job do `at` ou um instalador antigo);
   compare-o com o XML da tarefa de mesmo `TaskName`.

## Versões testadas { #tested-versions }

Arquivos de tarefas do Windows 10 e do Windows Server 2022 do DFIR Artifact Museum (todos os 204, dos quais 15 estão
nos testes do Juntei) e arquivos sintéticos que cobrem todos os tipos de gatilho e de ação, todas as configurações,
UTF-16 nas duas ordens de bytes, UTF-8, preenchimento, elementos desconhecidos e arquivos danificados. Uma leitura
independente com o ElementTree do Python encontra os mesmos valores em todos os 204 arquivos públicos.

Arquivos `.job`: o arquivo do Windows 7 nos dados de teste do plaso (`wintask.job`) e arquivos sintéticos escritos a
partir da especificação com as versões de produto do Windows Vista, 7, 8, 8.1 e 10, cobrindo todos os
campos, todos os tipos de gatilho, os códigos de status, a assinatura do job e arquivos danificados. Uma leitura
independente com o módulo `struct` do Python encontra os mesmos valores em todos eles, e o `wintask.job` dá os valores
que os testes do plaso esperam. Nenhum outro arquivo `.job` público com licença compatível foi encontrado; por isso,
arquivos gravados pelo Windows Vista, 8, 8.1 e 10 não foram testados.

## Mais detalhes { #further-details }

- [Cache do Agendador de Tarefas](taskcache.md): o lado do Registro de cada tarefa, com os horários da última execução
- [Persistence Hunter](../commands/persistence-hunter.md): pontua as ações de tarefas junto com outras formas de
  persistência
- [Microsoft: esquema do Agendador de Tarefas](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: MS-TSCH, seção 2.4, formato de arquivo .JOB](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
- [Microsoft: constantes de erro e de sucesso do Agendador de Tarefas](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-error-and-success-constants)
- [plaso: analisador de arquivos .job do Agendador de Tarefas do Windows](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winjob.py)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
