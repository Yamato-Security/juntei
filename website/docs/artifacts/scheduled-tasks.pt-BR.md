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

<span class="evidence-strength">Melhor conclusão:</span> uma tarefa com esta definição foi registrada no computador:
estas ações são executadas com esta conta quando estes gatilhos disparam. O arquivo não mostra se nem quando a tarefa
foi executada.

## Local e coleta { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
```

Colete a árvore `Tasks` inteira junto com o hive `SOFTWARE` (a chave `TaskCache` dele guarda o lado do Registro de
cada tarefa e os horários da última execução) e o log de eventos `Microsoft-Windows-TaskScheduler/Operational`. A
entrada por diretório e o `auto-parse` leem todos os arquivos abaixo de cada pasta `Windows\System32\Tasks`. Quando a
própria pasta passada em `-d` se chama `Tasks` (uma pasta `Tasks` copiada), todos os arquivos dela são lidos e os nomes
das tarefas começam a partir dela. `-f` lê um arquivo de tarefa ou um arquivo XML exportado de qualquer lugar; fora de
uma pasta `Tasks`, a tarefa recebe o nome do seu URI.

Os arquivos `.job` do Agendador de Tarefas 1.0, em `C:\Windows\Tasks`, ainda não são lidos.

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

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para stdout. Sem
nenhuma das duas opções, apenas um resumo é exibido: as tarefas (com quantas estão desabilitadas e ocultas), as ações e
os gatilhos por tipo, as contas com que as tarefas são executadas, as tarefas cujo URI não é o caminho delas e o que
cada tarefa fora de `\Microsoft\` executa. Adicione `-C` para sobrescrever uma saída existente. A saída nunca é
gravada sobre um dos arquivos de entrada, mesmo com `-C`.

O Juntei grava **um registro por ação**, tarefa por tarefa, na ordem dos caminhos. Uma tarefa com três ações gera três
registros, e uma tarefa sem ações ainda gera um. Cada registro contém a tarefa inteira; assim, um filtro por comando,
conta ou configuração encontra a tarefa sem precisar de junção, e as linhas se alinham com as do TaskCache. Os gatilhos
ficam em `Triggers` como frases, por exemplo `Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` ou
`At logon of any user, delay 30 seconds`, e completos em `TriggerDetails`.

A leitura tem limites: arquivos com mais de 8 MiB não são lidos, e um arquivo é lido até 65.536 elementos, 128 níveis
de profundidade, 256 gatilhos, 256 ações e 256 entidades de segurança e 256 elementos desconhecidos de até 16.384 caracteres
cada. Uma declaração de tipo de documento não é usada, e entidades XML nunca são expandidas.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` como foi gravado. Vazio quando a tarefa não tem essa data. Não é um horário do sistema de arquivos nem prova de quando a tarefa foi criada. |
| `RegistrationTimeZone` | A base da data: `Local` (sem deslocamento; o horário local do computador), `UTC` ou o deslocamento (`+09:00`). Vazio quando o valor não é uma data. |
| `TaskName` | O caminho da tarefa abaixo da pasta `Tasks` (`\Microsoft\Windows\Defrag\ScheduledDefrag`). Fora de uma pasta `Tasks`, o URI dela (o nome do arquivo, quando não há URI). |
| `Enabled`, `Hidden` | `Settings/Enabled` e `Settings/Hidden` da tarefa, com os padrões do esquema (habilitada, não oculta) quando o arquivo não os informa. Vazio quando o valor não é true nem false. |
| `ActionIndex` | A posição da ação na tarefa, a partir de 0. Vazio para uma tarefa sem ações. |
| `ActionCount` | Quantas ações a tarefa tem. |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail` ou `ShowMessage` (outro nome só aparece em um arquivo danificado ou inventado, e `Problems` o informa). |
| `Command`, `Args`, `WorkingDirectory` | O comando, os argumentos e o diretório de trabalho de uma ação de programa, como foram gravados: as variáveis de ambiente não são expandidas. |
| `COM-ClassID` | O ID de classe de um manipulador COM. |
| `ActionData` | Os dados de um manipulador COM (o XML deles como foi gravado, quando contêm elementos), o `From -> To: Subject` de um e-mail ou o `Title: Body` de uma mensagem. |
| `User` | A conta com que as ações são executadas, com os SIDs conhecidos substituídos pelo nome. |
| `UserSource` | `Principal UserId` ou `Principal GroupId`. |
| `LogonType`, `RunLevel` | O tipo de logon da entidade de segurança (`InteractiveToken`, `Password`, `S4U`, …) e o nível de execução (`LeastPrivilege` ou `HighestAvailable`). |
| `Triggers` | Todos os gatilhos por extenso, na ordem do arquivo. Os limites sem deslocamento são marcados com `(local time)`. |
| `Author`, `Description`, `URI` | Os detalhes de registro como foram gravados. |
| `PathMatchesURI` | Se o URI é o caminho da tarefa (ignorando uma barra invertida inicial e a diferença entre maiúsculas e minúsculas). Vazio com `-f` fora de uma pasta `Tasks` ou quando não há URI. |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version` e `Documentation`. |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`, uma cadeia SDDL como foi gravada. |
| `Context` | O ID da entidade de segurança que o `Context` das ações nomeia. |
| `UserID`, `GroupID` | `UserId` e `GroupId` dessa entidade de segurança, como foram gravados. |
| `Settings` | Todas as configurações como foram gravadas (`"true"`, `"PT72H"`), com as configurações aninhadas (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) como objetos. |
| `TriggerDetails` | Um objeto por gatilho: `Type`, `ID` e todos os valores como foram gravados, `StartBoundaryTimeZone` e `EndBoundaryTimeZone`, agendamentos, repetição e, em um gatilho de evento, `Subscription` e `ValueQueries`. Um `UserID` vem acompanhado do nome em `User`. |
| `PrincipalDetails` | Um objeto por entidade de segurança, com todos os valores e o nome em `User` ou `Group`. |
| `ActionDetails` | Todos os valores da ação do registro (incluindo `HeaderFields` e `Attachments` de um e-mail). |
| `TaskData` | O elemento `Data` da própria tarefa. |
| `UnknownXML` | Elementos e atributos que o esquema não tem, ou de outro namespace, como foram gravados, com a posição deles (`Task/Settings: <Shiny>true</Shiny>`). |
| `Format`, `FormatVersion` | `XML` e o atributo `version` de `<Task>`: a versão do esquema para a qual a tarefa foi salva. |
| `SourceFile` | O arquivo da tarefa, relativo ao diretório de entrada (o nome dele com `-f`). |
| `Problems` | Erros de XML e onde a leitura parou, valores que não são datas nem booleanos, comandos ou IDs de classe ausentes, um `Context` que não nomeia nenhuma entidade de segurança, mais de uma entidade de segurança e texto que não é UTF-16 nem UTF-8 válido. Não suprima. |

No CSV, as listas de texto são unidas com `; ` e os detalhes são JSON compacto. JSON e JSONL mantêm os mesmos campos:
`Enabled`, `Hidden` e `PathMatchesURI` são booleanos, `ActionIndex` e `ActionCount` são números, `Triggers`,
`UnknownXML` e `Problems` são listas, os detalhes são objetos e listas, e valores vazios são `null`.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `Persistence/ScheduledTasks.csv` (ou `.json`/`.jsonl`) e os adiciona à linha do
tempo combinada `-j`. O `super-timeline` gera um evento por ação no `RegistrationDate` da tarefa,
`Scheduled task registration date (as written in the task)`, com o nome da tarefa como caminho, a conta como usuário e
o comando ou o ID de classe nos detalhes. Uma data sem deslocamento é horário local e precisa de `--assume-offset`. Uma
tarefa sem data de registro fica apenas nos resultados da análise. Os limites dos gatilhos nunca viram eventos: são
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

## Versões testadas { #tested-versions }

Arquivos de tarefas do Windows 10 e do Windows Server 2022 do DFIR Artifact Museum (todos os 204, dos quais 15 estão
nos testes do Juntei) e arquivos sintéticos que cobrem todos os tipos de gatilho e de ação, todas as configurações,
UTF-16 nas duas ordens de bytes, UTF-8, preenchimento, elementos desconhecidos e arquivos danificados. Uma leitura
independente com o ElementTree do Python encontra os mesmos valores em todos os 204 arquivos públicos.

## Mais detalhes { #further-details }

- [Cache do Agendador de Tarefas](taskcache.md): o lado do Registro de cada tarefa, com os horários da última execução
- [Persistence Hunter](../commands/persistence-hunter.md): pontua as ações de tarefas junto com outras formas de
  persistência
- [Microsoft: esquema do Agendador de Tarefas](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
