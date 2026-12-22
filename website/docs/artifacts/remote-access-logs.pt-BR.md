# Logs de ferramentas de acesso remoto { #remote-access-tool-logs }

## O que os logs registram { #what-the-logs-record }

As ferramentas de acesso remoto gravam seus próprios logs no computador em que são executadas. Atacantes
instalam essas ferramentas para ter acesso interativo e transferir arquivos porque elas são assinadas e muitas
vezes permitidas. Os logs registram o ID, o nome e o endereço do outro lado, como uma conexão foi aprovada,
quando ela começou e terminou, quais arquivos foram enviados e quais comandos foram executados. O
`parse-file remote-access` lê:

- **AnyDesk:**
  - `connection_trace.txt`: uma linha por solicitação de conexão, com a direção, como ela terminou
    (`User` para uma solicitação que o usuário local aceitou, `Passwd` para uma senha, `Token` para um
    login salvo e `REJECTED`) e o ID do AnyDesk do outro lado;
  - `file_transfer_trace.txt`: o início e o fim de cada transferência de arquivo, com o nome do arquivo;
  - os logs de rastreamento (`ad.trace`, `ad_svc.trace` e os logs de builds personalizadas): solicitações
    de sessão, o ID, o endereço, o sistema operacional e a versão do outro lado, resultados de autenticação,
    o fim de cada sessão, as pastas de onde os arquivos foram enviados e as linhas de comando com que o
    AnyDesk foi iniciado.
- **TeamViewer:**
  - `Connections_incoming.txt`: cada conexão de entrada já encerrada, com o ID e o nome do outro lado,
    o início e o fim, o usuário local e o tipo de conexão;
  - `Connections.txt`: cada conexão de saída, com os mesmos campos, exceto o nome;
  - `TeamViewer<version>_Logfile.log`: solicitações de sessão de entrada e de saída, os participantes
    de cada sessão, o endereço do outro lado, transferências de arquivos e o fim de cada sessão.
- **Splashtop Streamer:**
  - `SPLog.txt`: os clientes que se conectam, com nomes e endereços, sessões, transferências de arquivos
    e desconexões;
  - `FTCLog.txt`: uma linha por transferência de arquivo, com o arquivo, o tamanho, a direção, o resultado
    e o nome e o endereço do outro lado.
- **RustDesk:** os logs da pasta `log`: o endereço de onde veio cada conexão, como ela foi
  autenticada e por que foi encerrada.
- **Atera:** o `log.txt` de cada pacote do agente. O terminal do console
  (`AgentPackageRunCommandInteractive`) grava cada comando que o técnico executou, a pasta em que ele
  foi executado e a saída dele.
- **ScreenConnect:** o `user.config` do cliente: os hosts de relay aos quais o cliente se conectou, com
  o endereço para o qual cada um foi resolvido (`HostToAddressMap`), e a pasta de onde os arquivos foram
  enviados pela última vez (`SendFilesDirectory`). Ele não contém nenhum horário.

<span class="evidence-strength">Melhor conclusão:</span> a ferramenta registrou uma conexão com o
ID ou o endereço listado no horário registrado, e as transferências que ela anotou. Um registro de conexão
não mostra quem estava do outro lado nem o que essa pessoa fez durante a sessão. Corrobore com logons,
criação de processos e evidências do sistema de arquivos.

## Localização e coleta { #location-and-collection }

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

Um AnyDesk instalado grava seus arquivos de serviço em `ProgramData`; uma cópia portátil grava no
`AppData` do usuário. Builds personalizadas do AnyDesk usam subpastas `ad_<name>`. O TeamViewer grava
`TeamViewer<version>_Logfile.log` ao lado do programa e também no `AppData` do usuário quando é
executado sem instalação. A entrada por diretório e o `auto-parse` encontram esses logs pelo nome:
`Connections.txt` somente em uma pasta `TeamViewer` e os logs do RustDesk somente em uma pasta `RustDesk`,
porque outros programas usam os mesmos nomes. O `log.txt` do Atera só é lido em uma pasta
`AgentPackage<name>`, e o `user.config` só em uma pasta `ScreenConnect Client`. Use `-f` para um único
arquivo; o nome e as pastas dele continuam determinando como ele é lido.

As ferramentas fazem rotação dos logs (`ad.trace.old`, `TeamViewer15_Logfile_OLD.log`) e mantêm apenas os
mais recentes. Colete as pastas inteiras, com as cópias rotacionadas. O Kumade coleta por padrão os logs do
AnyDesk, do TeamViewer, do Splashtop e do RustDesk. Seu grupo opcional `--remote-logs` adiciona os logs de
pacotes do Atera, e `--remote-profiles` adiciona o `user.config` do ScreenConnect, também dos perfis de usuário e
do sistema.

O cliente do ScreenConnect grava suas conexões, seus comandos e suas transferências de arquivos no log de
eventos Application, e não em arquivos; leia-os com o Hayabusa. Um servidor ScreenConnect auto-hospedado
mantém suas sessões em `App_Data\Session.db`, que este comando ainda não lê.

## Cuidados para o analista { #analyst-cautions }

- **Os relógios variam entre ferramentas e logs.** `TimeZone` indica como cada `Time` foi obtido:
  - `UTC`: a ferramenta grava em UTC. Os logs de rastreamento do AnyDesk fazem isso e, no Windows, as duas
    listas do AnyDesk também. As duas listas de conexões do TeamViewer também gravam em UTC.
  - Um deslocamento como `+09:00`: o próprio log o grava. O RustDesk o grava em todas as linhas. O TeamViewer
    grava o deslocamento do computador nas linhas `Start:` do seu log: cada linha usa o deslocamento da
    linha `Start:` anterior a ela, ou o da primeira, no caso das linhas que vêm antes de todas. Uma mudança
    de relógio durante uma execução (horário de verão) desloca os horários em uma hora até a próxima linha
    `Start:`.
  - `Local`: o horário local do computador, sem deslocamento gravado (o `FTCLog.txt` do Splashtop, os
    logs do Atera, as listas do AnyDesk no Linux e no macOS, um log do TeamViewer sem linha `Start:`).
    Nesse caso, `Time` também fica sem deslocamento: o `super-timeline` só o usa com `--assume-offset`.
  - `Local (no year)`: o `SPLog.txt` do Splashtop grava o mês e o dia sem o ano, então
    `Time` fica vazio. `TimeWritten` mantém o horário como foi gravado.

  O Juntei nunca tira um horário dos horários do próprio arquivo.
- **O Atera grava as datas no formato regional do computador**, como `2022/12/27` em um computador
  japonês e `01/09/2022` em um francês. O Juntei deduz a ordem do dia e do mês a partir do arquivo
  inteiro: um dia maior que 12 a revela. Quando nenhuma data a revela, `Time` fica vazio e `Problems`
  explica o motivo; leia `TimeWritten` de acordo com as configurações regionais do computador.
- **As listas do AnyDesk têm precisão de minuto e omitem as tentativas que falharam.** No Windows,
  tentativas de senha que não foram aceitas não têm linha própria. Leia os logs de rastreamento para ver as
  tentativas (`AuthenticationFailed`) e o segundo exato em que cada sessão começou e terminou.
- **De quem é o endereço?** A linha `Logged in from` do AnyDesk (`RemoteAddress` com `relay` em
  `Detail`) dá o endereço de onde o outro lado se conectou pelo relay do AnyDesk. Quando os dois
  computadores compartilham um endereço público, ele é o mesmo dos dois lados. `External address`
  (`LocalAddress`) é o próprio endereço público deste computador. `[address] Incoming connection` é o
  endereço do outro lado em uma conexão direta, muitas vezes um endereço privado.
- **A direção é a do lado que gravou o log.** No `file_transfer_trace.txt`, um arquivo enviado para
  este computador é `download`, e um arquivo enviado a partir dele é `upload`. O `Send file` do TeamViewer
  envia a partir deste computador; `Write file` grava aqui um arquivo recebido.
- **O ID do outro lado não é uma pessoa.** Ele identifica uma instalação. Um atacante pode instalar
  a ferramenta em qualquer computador, e algumas versões permitem que o usuário defina um apelido.
- **Os participantes do TeamViewer incluem este computador.** Um `Participant` cujo ID é aquele com que o
  TeamViewer fez login traz esse ID em `LocalID`, e não em `RemoteID`.
- **As conexões do Splashtop a partir de `127.0.0.1`** são dos próprios processos dele e ficam fora dos
  eventos. Todas as linhas continuam disponíveis com `--all-lines`.
- **Nem toda mensagem é um evento.** O Juntei relata as mensagens listadas em `EventType`. As
  ferramentas mudam as mensagens de uma versão para outra: adicione `--all-lines` para manter todas as
  linhas e pesquise em `Message`.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para
stdout. Sem nenhuma das duas opções, apenas um resumo é exibido: os logs e os eventos contados, e os IDs
remotos, os endereços remotos e os arquivos que aparecem com mais frequência. Adicione `-C` para sobrescrever
uma saída existente. A saída nunca é gravada sobre um dos arquivos de entrada, mesmo com `-C`.

O Juntei grava um registro por evento, na ordem dos arquivos e das linhas. Com `--all-lines`, cada uma das
demais linhas também vira um registro, com `Line` como `EventType`. Uma linha sem horário próprio, como o
bloco que o TeamViewer grava após cada linha `Start:` ou o restante de uma mensagem que ocupa várias linhas,
é acrescentada à `Message` da linha anterior.

Danos não interrompem a execução. Um arquivo sem nenhuma linha no formato do seu log, como um log vazio, é
relatado e ignorado. Uma linha cuja data não existe mantém seu registro sem `Time`, e `Problems` informa o
motivo. Um arquivo que não é UTF-8 nem UTF-16 válido é lido com os bytes inválidos substituídos, e
`Problems` registra isso.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `Time` | O horário do evento: UTC (RFC 3339, terminando em `Z`) quando a ferramenta grava UTC ou um deslocamento, um horário local sem deslocamento quando ela não grava nenhum dos dois, ou vazio quando não há data completa (o `SPLog.txt` do Splashtop), não há nenhum horário (o `user.config` do ScreenConnect) ou não há como distinguir o dia do mês (Atera). A precisão é a que foi gravada. |
| `EndTime` | O fim da conexão, nas listas de conexões do TeamViewer (UTC). |
| `TimeWritten` | A data e a hora exatamente como o log as grava. |
| `TimeZone` | Como `Time` foi obtido: `UTC`, um deslocamento gravado como `+09:00`, `Local` ou `Local (no year)`. Se o deslocamento for inválido, `Time` fica vazio. Consulte `Problems`. |
| `Tool` | `AnyDesk`, `TeamViewer`, `Splashtop`, `RustDesk`, `Atera` ou `ScreenConnect`. |
| `EventType` | `Connection`, `ConnectionRequest`, `ConnectionAccepted`, `SessionRequest`, `SessionStart`, `SessionEnd`, `Participant`, `ParticipantRemoved`, `RemoteID`, `RemoteAddress`, `RemoteInfo`, `LocalID`, `LocalAddress`, `Authentication`, `AuthenticationFailed`, `FileTransfer`, `CommandLine`, `Command`, `CommandOutput`, `WorkingDirectory`, `Setting`, ou `Line` com `--all-lines`. |
| `Direction` | `Incoming` ou `Outgoing`, do ponto de vista do lado que gravou o log, quando o log informa. |
| `RemoteID` | O ID do AnyDesk ou TeamViewer do computador remoto. Para `RemoteAddress` do AnyDesk, o Juntei usa uma única vez o ID imediatamente anterior do mesmo processo e thread. Se houver registro da fibra, ela também deve coincidir. |
| `RemoteName` | O nome do outro lado, como ele o informou: um nome de computador, um nome de conta do TeamViewer ou um nome de exibição do Splashtop. No ScreenConnect, o host de relay. |
| `RemoteAddress` | O endereço e a porta do outro lado, como foram gravados. |
| `LocalID` | O ID do AnyDesk ou do TeamViewer deste computador, tirado das linhas anteriores do mesmo log. |
| `LocalAddress` | O endereço público deste computador, como o AnyDesk o viu (`External address`). |
| `LocalUser` | O usuário do Windows que o TeamViewer registrou para uma conexão. |
| `ProfileUser` | O perfil em que o log está: a pasta acima de `AppData`, como `LocalService` para o serviço do RustDesk. Vazio para logs fora de um perfil. |
| `Authentication` | Como uma conexão foi aprovada, como foi gravado: `User`, `Passwd`, `Token` ou `REJECTED` do AnyDesk, `Authenticated by local user`, `Passphrase not accepted`, `ok` do Splashtop. |
| `ConnectionType` | O tipo de conexão do TeamViewer, como `RemoteControl` ou `FileTransfer`. |
| `ConnectionID` | O GUID da conexão no TeamViewer, o ID da sessão no Splashtop ou o número da conexão no RustDesk (`#7`). |
| `File` | O arquivo ou a pasta de uma transferência, a pasta de trabalho do Atera ou o `SendFilesDirectory` do ScreenConnect, como foi gravado. |
| `FileAction` | O que aconteceu com ele, como `download start`, `upload finish`, `prepare`, `send`, `write` ou `upload completed`. |
| `Detail` | O restante do evento: o relay, uma impressão digital, o sistema operacional ou a versão, o motivo do encerramento de uma sessão, o método e o tamanho da transferência, a linha de comando, um comando do Atera ou a saída dele, uma configuração do ScreenConnect. |
| `Message` | A entrada original com as linhas de continuação. Quando há vários retransmissores do ScreenConnect, `Setting` mantém a entrada XML completa e cada `RemoteAddress` mantém o respectivo mapeamento de host e endereço. |
| `Log` | Qual dos logs da ferramenta: `connection_trace`, `file_transfer_trace`, `trace`, `Connections_incoming`, `Connections`, `Logfile`, `SPLog`, `FTCLog`, `log`, `package log` ou `user.config`. |
| `SourceFile` | O arquivo lido, relativo ao diretório de entrada, ou o nome dele com `-f`. |
| `Line` | O número da linha no arquivo; no `user.config`, a linha em que a configuração começa. |
| `Problems` | Uma data que não existe, texto inválido ou um caminho que não é Unicode. Não suprima. |

JSON e JSONL mantêm os mesmos campos: `Line` é um número, `Problems` é uma lista e valores vazios são
`null`.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `LateralMovement/RemoteAccessLogs.csv` (ou `.json`/`.jsonl`)
e os adiciona à linha do tempo combinada `-j`. Com `-Z`, os horários em UTC são exibidos nesse
deslocamento; `TimeWritten` e os horários locais ficam como estão. O `super-timeline` gera um evento a
partir do `Time` de cada registro, rotulado com a ferramenta e o evento, como `AnyDesk session request`, e
um segundo evento a partir do `EndTime` de uma conexão. Um horário local sem deslocamento só vira evento
com `--assume-offset`, e um registro sem data completa é contado como sem horário.

## Estratégia de investigação { #investigation-strategy }

1. Liste os registros `Connection`: os IDs do outro lado, como cada solicitação foi aprovada
   (`Authentication`) e quando. Uma conexão `Passwd` ou `Token` não precisou de ninguém diante do teclado.
2. Procure esses IDs nos logs de rastreamento e no log do TeamViewer para obter os endereços de onde se
   conectaram (`RemoteAddress`) e o início e o fim exatos da sessão.
3. Liste os registros `FileTransfer` em busca das ferramentas trazidas ou dos dados levados, e pivote os
   nomes dos arquivos para o `$MFT`, o Diário USN e o Defender.
4. Procure nos registros `CommandLine` por `--install`, `--set-password` ou `--start-with-win`: sinais de
   uma instalação para acesso não assistido. Leia os registros `Command` e `CommandOutput` do Atera para
   ver o que foi executado e o que retornou.
5. Use os hosts de relay e os endereços do ScreenConnect como indicadores: a mesma instância em outros
   computadores aponta para o mesmo operador.
6. Corrobore com eventos de criação de serviço e de logon, com Prefetch e Amcache para a primeira execução
   da ferramenta, e com logs de firewall ou de proxy para os endereços.

## Versões testadas { #tested-versions }

Os testes usam arquivos públicos com resultados que outras ferramentas leram de forma independente:

- AnyDesk 9.8.3 no Windows 11 e AnyDesk 8.1.0 no Ubuntu, dos dados de laboratório do DLEAPP, conferidos
  com os resultados esperados do DLEAPP.
- TeamViewer 15.50.5 no Windows 10, dos arquivos de teste do plaso, conferido com os analisadores de
  TeamViewer do plaso. A sessão do log, em UTC, corresponde ao início e ao fim da conexão de entrada.
- Trechos de logs do AnyDesk 7.0 e do Splashtop 3.52 do DFIRArtifactMuseum, vindos do laboratório da
  Synacktiv.
- Um log do RustDesk escrito para os testes no formato do RustDesk.
- Logs de comandos do Atera escritos para os testes a partir das linhas publicadas pela Synacktiv (um
  computador francês) e pelo JPCERT/CC e pela Trend Micro (um computador japonês), lidos com o dia
  primeiro e com o ano primeiro.
- Um `user.config` do ScreenConnect escrito para os testes; não foi encontrado nenhum arquivo público
  para comparar.
- Arquivos vazios, arquivos com outro conteúdo, texto que não é UTF-8 nem UTF-16 válido e datas que
  não existem.

O layout mais recente do log do Splashtop e o TeamViewer 10 foram verificados com linhas de relatos
públicos. O banco de dados do servidor do ScreenConnect (`Session.db`) ainda não é lido: nenhuma
amostra pública mostra como ele armazena os horários.

## Mais detalhes { #further-details }

- [Acesso remoto (lado do usuário)](remote-access.md): as conexões que um usuário fez a partir deste computador
- [Synacktiv: Legitimate RATs, uma análise forense abrangente dos suspeitos de sempre](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk: O que são arquivos de rastreamento?](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer: Encontre seus arquivos de log](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [Artefatos do AnyDesk no DLEAPP](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [Analisadores de TeamViewer do plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC e Trend Micro: análise de ferramentas legítimas abusadas em ransomware operado por humanos (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
