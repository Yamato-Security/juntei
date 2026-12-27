# Capability Access Manager (CapabilityAccessManager.db) { #capability-access-manager-capabilityaccessmanagerdb }

## O que os bancos de dados registram { #what-the-databases-record }

As configurações de privacidade do Windows decidem quais aplicativos podem usar a câmera, o microfone, a localização
e outras funcionalidades sensíveis. O serviço Capability Access Manager (`camsvc`) as aplica e, nas versões recentes
do Windows 11, registra cada uso em um banco de dados SQLite:

- **`CapabilityAccessManager.db`** guarda uma linha por uso de uma funcionalidade: por um aplicativo empacotado
  (`PackagedUsageHistory`, com o nome da família de pacotes) ou por um programa da área de trabalho
  (`NonPackagedUsageHistory`, com o caminho, a descrição do arquivo e o SHA-1 do arquivo), com o SID do usuário e
  os horários de início e fim. Ele também guarda os programas que pediram uma funcionalidade enquanto ela estava
  desativada para todos (`NonPackagedGlobalPromptHistory`, `PackagedGlobalPromptHistory`) e os IDs de arquivo e de
  programa vistos para cada caminho de programa (`NonPackagedIdentityRelationship`). Todos os outros valores ficam
  em uma tabela de consulta (`Capabilities`, `BinaryFullPaths`, `Users`, `AppNames` e outras), e as linhas guardam
  os IDs.
- **`CapabilityConsentStorage.db`** guarda as configurações de privacidade: a opção geral do computador
  (`SystemGlobal`), a opção de cada usuário (`UserGlobal`), a opção de cada usuário para os aplicativos da área de
  trabalho (`ClassicGlobal`) e a configuração de cada usuário para cada aplicativo empacotado (`App`).

Em uma VM de laboratório (Windows 11 build 26300), o Windows gravou uma linha de uso apenas quando o uso terminou,
uma linha por uso: um programa que usou a localização duas vezes gerou duas linhas. Um uso ainda em andamento
quando o banco de dados foi copiado não está nele.

<span class="evidence-strength">Melhor conclusão:</span> o programa neste caminho, ou o aplicativo empacotado, usou a
funcionalidade entre os horários de início e fim, sob o SID do usuário. A linha não diz o que o programa fez com a
câmera, o microfone ou a localização, nem quem estava ao teclado.

### As chaves ConsentStore do Registro { #the-registrys-consentstore-keys }

As mesmas configurações estão no Registro, em
`Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>`: no `HKLM` para o
computador todo e, no `NTUSER.DAT` de cada usuário, para a opção do usuário, com sua subchave `NonPackaged` para os
aplicativos da área de trabalho e uma subchave por família de pacotes. O `Value` delas é `Allow`, `Deny` ou
`Prompt`, os 1, 2 e 3 do banco de dados. Antes do banco de dados, o Windows guardava ali apenas o último uso de cada
aplicativo, como FILETIMEs nos valores `LastUsedTimeStart` e `LastUsedTimeStop` de uma subchave por família de
pacotes ou por caminho de programa da área de trabalho (`#` no lugar de `\`).

O `parse-sqlite capability-access` não lê as chaves `ConsentStore`. Leia-as com o
[`parse-registry read`](registry.md):

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```

## Localização e coleta { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```

Um único par de bancos de dados guarda todos os usuários do computador. Eles estão no modo de log de escrita
antecipada (WAL) do SQLite, e o serviço os mantém abertos. Na VM de laboratório, todas as linhas do teste estavam
apenas no `CapabilityAccessManager.db-wal`: sem ele, o arquivo do banco de dados tinha tabelas vazias. Colete sempre
os arquivos `-wal`; os arquivos `-shm` são apenas um índice do log e não são necessários. O serviço mantém os
arquivos abertos, então copie-os de uma cópia de sombra de volume ou com um coletor que leia arquivos bloqueados. A
entrada por diretório e o `auto-parse` leem os dois bancos de dados em qualquer profundidade, com os arquivos ao lado
deles; use `-f` para um único banco de dados.

## Cuidados para o analista { #analyst-cautions }

- Os horários são FILETIMEs em UTC. `StartTime` é quando o uso começou e `StopTime`, quando terminou;
  `DurationSeconds` é a diferença. Um fim anterior ao início é mantido e nomeado em `Problems`.
- Uma linha é gravada quando o uso termina. Um programa que ainda estava gravando quando o computador foi coletado
  não tem linha para esse uso, e um programa que terminou de forma abrupta também pode não ter nenhuma.
- `AccessBlocked` 1 marca um uso que as configurações bloquearam: nos testes, essa linha tem apenas um horário de
  fim, e nenhuma duração.
- Um uso como SYSTEM, como o de um serviço, tem `UserSid` 0 no banco de dados da VM de laboratório, então seu
  registro não tem SID de usuário; o nome de um serviço fica em `ServiceName` quando o Windows grava um. SIDs
  conhecidos são nomeados em `User`; o SID de uma conta local ou de domínio não é resolvido para um nome, porque o
  banco de dados não guarda nenhum.
- `AppName` é a descrição do arquivo do programa, como o Windows a leu do arquivo; em um arquivo renomeado ou
  forjado, ela pode ter sido alterada. `SHA1` (de `FileID`) identifica o arquivo que foi executado.
- Uma linha de solicitação global significa que o programa pediu acesso enquanto a funcionalidade estava desativada
  para todos. Na VM de laboratório, um pedido feito com a localização desativada para o computador todo gravou uma
  linha sem `ShownTime`: nenhuma solicitação foi exibida.
- Negar o acesso aos aplicativos da área de trabalho não impediu um programa de pedir: na VM de laboratório, o
  pedido gravou apenas as strings do programa nas tabelas de consulta, sem linha de uso nem de solicitação.
- `Label`, `Context`, `AccessGUID` e `ProgramID` são mantidos como armazenados. Seu significado não é documentado;
  eles eram 0 nos usos da VM de laboratório. `ProgramID` tem a forma dos IDs de programa do Amcache.
- As tabelas cujo nome termina em `WithConsentID` e `ShowGlobalPrompts` estavam vazias na VM de laboratório: seus
  valores são mantidos como números, sem escopo nem nome de configuração.
- O arquivo `-wal` mantém versões mais antigas das páginas. Linhas excluídas que sobrevivem ali ou no espaço livre
  são recuperadas com `Status` `Deleted`, uma confiança e o local onde foram encontradas. Versões anteriores de
  linhas que ainda estão nas tabelas, como uma configuração antes de ser alterada, não são gravadas. Registros
  recuperados por carving cujos valores a tabela não comporta (reconstruídos a partir da estrutura da tabela) ficam
  de fora e são contados nos problemas do banco de dados.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para stdout.
Sem nenhuma das duas opções, apenas um resumo é exibido. Adicione `-C` para sobrescrever uma saída existente. A
saída nunca é gravada sobre os bancos de dados nem sobre seus arquivos `-wal` ou `-shm`, mesmo com `-C`.

O Juntei lê os bancos de dados sem o SQLite e sem alterá-los, aplicando os frames confirmados de cada arquivo `-wal`
como o SQLite faria. Ele grava um registro por linha de uso, de solicitação e de identidade e por configuração, com
cada ID substituído pelo valor da sua tabela de consulta, e depois as linhas excluídas recuperadas. As tabelas e
colunas são encontradas pelo nome, então o esquema mais antigo (sem as colunas `Context` e `BinaryName` e as tabelas
`PackagedGlobalPromptHistory` e `BinaryNames`) também é lido; colunas que ele não interpreta mantêm seus valores em
`OtherColumns`.

O resumo conta os bancos de dados (e em quantos um arquivo `-wal` foi aplicado), os usos, os usos por
funcionalidade, os aplicativos e programas, os SIDs de usuário, os usos bloqueados, o intervalo dos horários de uso,
as linhas de solicitação e de identidade, as configurações, as linhas excluídas recuperadas, as linhas de frames de
log sem commit ou inválidos e os problemas. Um banco de dados cujo arquivo `-wal` está ausente, ilegível ou
danificado é relatado e lido até onde for possível. Um arquivo com um desses nomes que não seja um desses bancos de
dados é relatado e ignorado; os demais continuam sendo lidos.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `SourceFile` | O banco de dados lido, relativo ao diretório de entrada, ou o seu nome com `-f`. |
| `RecordType` | `Usage` (um uso de uma funcionalidade), `GlobalPrompt` (um pedido enquanto a funcionalidade estava desativada para todos), `Identity` (os IDs de arquivo e de programa de um caminho de programa) ou `Consent` (uma configuração de privacidade). |
| `Table` | A tabela em que a linha está. |
| `Status` | `Live` indica linhas atuais e `Deleted` indica linhas excluídas recuperadas. `Uncommitted` marca as linhas de uma transação sem commit e `InvalidWAL`, as linhas de um quadro de log inválido. As duas permanecem na exportação e ficam fora da contagem de exclusões e do `super-timeline`. |
| `StartTime`, `StopTime` | Quando o uso começou e terminou (UTC), de `LastUsedTimeStart` e `LastUsedTimeStop`. Vazio quando 0. |
| `DurationSeconds` | `StopTime` menos `StartTime`, em segundos, quando os dois estão definidos e o fim não é anterior ao início. |
| `ShownTime` | O `ShownTime` de uma linha de solicitação (UTC): quando a solicitação foi exibida. Vazio quando 0 (nenhuma solicitação foi exibida). |
| `LastObservedTime` | O `LastObservedTime` de uma linha de identidade (UTC). |
| `Capability` | A funcionalidade, como o Windows a nomeia: `webcam`, `microphone`, `location`, `humanPresence`, `systemAIModels` e outras. |
| `AppType` | `Packaged` (um aplicativo empacotado) ou `NonPackaged` (um programa da área de trabalho). |
| `PackageFamilyName` | O nome da família de pacotes de um aplicativo empacotado. |
| `BinaryPath`, `BinaryName` | O caminho completo de um programa da área de trabalho; o nome do arquivo do programa em uma linha de solicitação. |
| `AppName` | O nome do aplicativo: a descrição do arquivo de um programa da área de trabalho, o nome de exibição de um aplicativo empacotado. |
| `ServiceName` | O serviço que usou a funcionalidade, quando o Windows gravou um. |
| `UserSID`, `User`, `UserSource` | O SID do usuário como armazenado. `User` nomeia apenas SIDs conhecidos (`UserSource` `WellKnownSID`); vazio para qualquer outro SID. |
| `AccessBlocked` | 1 quando as configurações bloquearam o uso, 0 quando não. |
| `Scope`, `Setting`, `SettingValue` | O escopo de uma configuração (`System`, `User`, `DesktopApps` para todos os aplicativos da área de trabalho do usuário, `App` para um aplicativo empacotado), seu nome (`Allow`, `Deny`, `Prompt`) e seu número. Outros números não têm nome. |
| `ConsentID` | O ID de consentimento de uma linha das tabelas `WithConsentID`. |
| `FileID`, `SHA1` | O ID do arquivo do programa (`0000` seguido do SHA-1 do arquivo) e esse SHA-1. |
| `ProgramID`, `AccessGUID`, `Label`, `Context` | Como armazenados; vazios quando 0 nas colunas de ID. |
| `RowID` | O ID da linha na sua tabela. As tabelas de configurações não têm ID de linha. |
| `OtherColumns` | Colunas da linha que não são interpretadas, com seus valores. |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Para uma linha recuperada: o grau de certeza da correspondência com sua tabela, onde seu registro foi encontrado (página, deslocamento, espaço livre ou um frame mais antigo do `-wal`) e as colunas cujos valores se perderam. |
| `Problems` | IDs que não estão na sua tabela de consulta, horários que não são horários, um fim anterior ao início e danos. Não suprima. |

Um horário que não é um FILETIME posterior a 1980 fica fora do seu campo e é nomeado em `Problems`. JSON e JSONL
têm os mesmos campos na mesma ordem com valores tipados: números continuam sendo números e valores ausentes são
`null`. `OtherColumns` é um objeto e `LostColumns` é uma lista.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `ProcessExecution/CapabilityAccess.csv` (ou `.json`/`.jsonl`) e os adiciona
à linha do tempo combinada `-j`. O `super-timeline` gera um evento por horário de um uso:

| Campo | Evento |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

Os dois são `recorded_activity`. O caminho do evento é o caminho do programa ou, na falta dele, o nome da família de
pacotes; seu usuário é o nome conhecido ou, na falta dele, o SID. Os registros de solicitação, de identidade e de
configuração permanecem apenas na saída analisada.

## Estratégia de investigação { #investigation-strategy }

1. Filtre `RecordType` por `Usage` e ordene por `StartTime`: quais programas usaram a câmera, o microfone ou a
   localização durante o incidente, por quanto tempo e sob qual SID.
2. Procure programas da área de trabalho em pastas incomuns (`Users\<name>\AppData`, `ProgramData`, `Temp`) e
   ferramentas de acesso remoto usando o microfone ou a câmera. Compare o `SHA1` com o Amcache e com arquivos
   conhecidos.
3. Leia os registros `Consent` para ver as configurações no momento da coleta, e os registros `GlobalPrompt` para
   ver os programas que pediram acesso enquanto ele estava desativado.
4. Examine as linhas com `Status` `Deleted`: usos mais antigos que o Windows removeu das tabelas.
5. Corrobore com [Prefetch](prefetch.md), [BAM](bam.md), [Amcache](amcache.md), [SRUM](srum.md) e eventos de
   criação de processos.

## Versões testadas { #tested-versions }

- Os bancos de dados de uma VM de laboratório com Windows 11 build 26300 (versões de esquema 1538 e 257): usos da
  localização pelo PowerShell e por um programa de teste, como usuário e como SYSTEM, um pedido enquanto a
  localização estava desativada e 14 configurações conferidas com as chaves `ConsentStore` do Registro. As linhas
  são reconstruídas nas definições de tabela da VM, todas nos arquivos `-wal`, como na VM.
- Bancos de dados sintéticos: todas as tabelas, aplicativos empacotados, referências que não apontam para nada, um
  uso bloqueado, o uso de um serviço, linhas excluídas e sem commit, o esquema mais antigo (1537), e arquivos
  danificados, ausentes e de outro tipo.
- O banco de dados de teste do dissect.target (usos pelo Edge e pelo Gravador de Som), usado localmente: os valores
  coincidem com os do seu teste.

Os resultados foram comparados com uma leitura independente pelo módulo `sqlite3` do Python. Consulte
[Validação dos analisadores](../resources/validation.md#capability-access-manager).

## Mais detalhes { #further-details }

- [Microsoft — Policy CSP: Privacy (as configurações de acesso dos aplicativos por funcionalidade)](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — log de escrita antecipada](https://www.sqlite.org/wal.html)
- [dissect.target — plugin do Capability Access Manager](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
