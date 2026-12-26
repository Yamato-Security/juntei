# Logs do Firewall do Windows { #windows-firewall-logs }

## O que o log registra { #what-the-log-records }

Quando o registro em log está ativado, o Firewall do Windows grava um log de texto: uma linha para cada conexão que
ele permitiu ou pacote que descartou. Cada linha traz o protocolo, os endereços e as portas de origem e de destino, a
direção, o tamanho do pacote e detalhes de TCP ou ICMP. As versões recentes do Windows 11 acrescentam o ID do processo
dono do socket. O log é independente dos logs de eventos Security e Sysmon, então pode mostrar atividade de rede em um
computador em que esses logs estavam desativados, foram limpos ou nunca foram coletados.

O log começa com um cabeçalho no estilo W3C, e a linha `#Fields` nomeia os campos de todas as linhas que vêm depois
dela:

```text
#Version: 1.5
#Software: Microsoft Windows Firewall
#Time Format: Local
#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid

2026-12-26 22:59:39 ALLOW TCP 192.0.2.8 192.0.2.10 50438 5985 0 - 0 0 0 - - - RECEIVE 4
2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -
```

Do Windows Vista ao Windows 10, o Windows grava a mesma lista sem `pid`. O Juntei lê cada linha pela linha `#Fields`
acima dela, então lê os dois layouts, uma lista de campos em outra ordem e campos que o Windows não grava.

- **`ALLOW`**: o firewall permitiu uma conexão. O Windows a registra uma única vez, quando a conexão é estabelecida, e
  não a cada pacote. `SEND` é de saída, `RECEIVE` é de entrada.
- **`DROP`**: o firewall descartou um pacote, como uma tentativa de conexão de entrada que uma regra bloqueou.
- **`INFO-EVENTS-LOST`**: o Windows não conseguiu gravar todas as linhas. `Info` é quantas linhas foram perdidas.

<span class="evidence-strength">Melhor conclusão:</span> o firewall do computador permitiu uma conexão entre esses
endereços e portas, ou descartou um pacote, no horário registrado. O log não diz se a conexão funcionou depois, qual
usuário estava por trás dela nem o que foi enviado.

## Localização e coleta { #location-and-collection }

```text
C:\Windows\System32\LogFiles\Firewall\pfirewall.log
C:\Windows\System32\LogFiles\Firewall\pfirewall.log.old
```

O registro em log vem desativado por padrão. Ele é configurado para cada perfil (Domínio, Particular e Público),
separadamente para conexões permitidas e pacotes descartados, e só um perfil com o firewall ativado grava linhas. Um
administrador ou uma Política de Grupo pode definir outro caminho e outro nome de arquivo, e cada perfil pode ter o
próprio log. Quando o log atinge o tamanho máximo (4.096 KB por padrão, no máximo 32.767 KB), o Windows o renomeia
para `pfirewall.log.old`, substituindo o arquivo `.old` anterior, e começa um novo log. Um computador movimentado pode
encher os dois arquivos em poucas horas.

As configurações ficam no hive `SYSTEM`, em
`ControlSet00n\Services\SharedAccess\Parameters\FirewallPolicy\<profile>\Logging`
(`LogFilePath`, `LogFileSize`, `LogDroppedPackets` e `LogSuccessfulConnections`; os perfis são
`DomainProfile`, `StandardProfile` para o Particular e `PublicProfile`), e a Política de Grupo as grava
em `SOFTWARE\Policies\Microsoft\WindowsFirewall\<profile>\Logging`. Confira essas configurações para saber se um log
ausente, ou a falta de conexões permitidas, significa que o registro estava desativado. Em um computador em execução,
o `Get-NetFirewallProfile` as mostra.

Colete a pasta `Firewall` e qualquer log em um caminho indicado pelas configurações. A entrada por diretório e o
`auto-parse` leem todos os `pfirewall.log` e `pfirewall.log.old`, e qualquer outro arquivo `.log` ou `.old` que comece
com o cabeçalho do firewall (`#Software: Microsoft Windows Firewall`), como um `domainfw.log` em um caminho definido
por uma política.

## Cuidados para o analista { #analyst-cautions }

- **Os horários são locais.** O Windows grava o horário local do computador sem deslocamento, e o cabeçalho diz
  `#Time Format: Local`. `TimeZone` é `Local`, ou `UTC` quando o cabeçalho diz isso, ou `Unknown` quando o cabeçalho
  não informa ou o log não tem cabeçalho. O Juntei mantém o horário como foi gravado. Descubra o fuso horário do
  computador com `parse-registry system-info` e passe o deslocamento dele ao `super-timeline` com `--assume-offset`.
  Se o log atravessa uma entrada ou saída do horário de verão, um único deslocamento fica errado para parte dele.
- **Só é registrado o que foi configurado.** Sem o registro de pacotes descartados não há linhas `DROP`, e sem o
  registro de conexões permitidas não há linhas `ALLOW`. Um perfil com o firewall desativado não registra nada. Em
  testes no Windows 11, tentativas de conexão a uma porta em que nenhum programa escutava não deixaram nenhuma linha,
  enquanto tentativas a uma porta em escuta que uma regra bloqueava foram registradas como `DROP`. Uma varredura de
  portas pode deixar muito menos linhas do que os pacotes que enviou.
- **Uma linha `ALLOW` não é uma sessão bem-sucedida.** O firewall permitiu que a conexão fosse estabelecida. O serviço
  ainda podia recusá-la, e o log não tem a duração da sessão nem os bytes enviados. `Size` é o tamanho de um pacote
  descartado; o Windows grava 0 nas conexões permitidas.
- **A direção é a do computador.** Em `SEND`, a origem é o próprio computador; em `RECEIVE`, é o destino. Um
  computador com vários endereços pode aparecer sob cada um deles.
- **O ID do processo identifica um processo, não um programa nem um usuário.** `ProcessID` só existe em logs que têm o
  campo `pid`. IDs de processo são reutilizados, então compare-os com eventos de criação de processos do mesmo horário
  (Security 4688 ou Sysmon 1). O ID de processo 4 é o processo System: o servidor SMB do kernel, o HTTP.sys (que atende
  o WinRM e o IIS) e o ICMP são registrados com ele.
- **As linhas podem estar fora de ordem e se perder.** O Windows grava o log em lotes. Uma linha `INFO-EVENTS-LOST`
  traz o horário em que o Windows a gravou, que pode ser posterior ao das linhas seguintes, e as linhas perdidas não
  existem mais.
- **O log pode ser alterado.** Ele é um arquivo de texto: qualquer pessoa com direitos de administrador pode desativar
  o registro, alterá-lo ou excluí-lo. Uma lacuna não comprova adulteração, mas confira as configurações e procure os
  arquivos no `$MFT` e no Diário USN.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file firewall <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows Firewall logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -d evidence/ -t jsonl | jq 'select(.Action == "DROP")'
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para stdout. Sem
nenhuma das duas opções, apenas um resumo é exibido: os logs e as versões dos cabeçalhos deles, os registros por ação
e direção, o primeiro e o último horário como foram gravados, as linhas que o Windows não conseguiu registrar, as
origens dos pacotes descartados e as conexões de entrada permitidas por protocolo e porta local. Adicione `-C` para
sobrescrever uma saída existente. A saída nunca é gravada sobre um dos arquivos de entrada, mesmo com `-C`.

O Juntei grava um registro por linha, log por log na ordem dos caminhos, e lê cada log uma linha por vez. Com `-f`,
um arquivo com qualquer nome é lido se começar com o cabeçalho do firewall. Um log sem cabeçalho, por exemplo porque o
início do arquivo foi cortado, só é lido com os nomes do Windows (`pfirewall.log` e `pfirewall.log.old`), na ordem de
campos do Windows, e `Problems` informa isso. Danos não interrompem a execução: uma linha cortada, com valores depois
do último campo, com um valor que não é o que o campo deveria conter, com bytes NUL ou com mais de 8.192 bytes mantém
o que pôde ser lido, e `Problems` informa o que estava errado.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `Time` | Os campos `date` e `time` da linha como foram gravados (`YYYY-MM-DD HH:MM:SS`), ou com um `Z` quando o cabeçalho diz que o log está em UTC. Vazio quando a linha não tem data ou hora válida. |
| `TimeZone` | `Local`, `UTC` ou `Unknown`, conforme a linha `#Time Format` do log. Veja os cuidados acima. |
| `Action` | `ALLOW`, `DROP` ou `INFO-EVENTS-LOST`. Qualquer outra ação é mantida como foi gravada. |
| `Protocol` | `TCP`, `UDP`, `ICMP` (inclusive ICMPv6) ou um número de protocolo, como `2` para IGMP. |
| `SourceIP`, `SourcePort` | De onde veio a conexão ou o pacote. |
| `DestinationIP`, `DestinationPort` | Para onde foi. |
| `Direction` | O campo `path`: `SEND` (saída), `RECEIVE` (entrada), `FORWARD` ou `UNKNOWN`. |
| `ProcessID` | O processo dono do socket (`pid`, somente nas versões recentes do Windows 11). |
| `Size` | O tamanho do pacote em bytes. 0 nas conexões permitidas. |
| `TcpFlags` | As flags de um pacote TCP descartado: `A` (ACK), `F` (FIN), `P` (PSH), `R` (RST), `S` (SYN) e `U` (URG). |
| `TcpSyn`, `TcpAck` | Os números de sequência e de confirmação do TCP. |
| `TcpWin` | O tamanho da janela TCP. |
| `IcmpType`, `IcmpCode` | O tipo e o código de um pacote ICMP. |
| `Info` | Em `INFO-EVENTS-LOST`, quantas linhas foram perdidas. |
| `Details` | Campos que o Windows não grava e valores depois do último campo (`Extra1`, `Extra2` e assim por diante), como pares `name: value`. |
| `SourceFile` | O log, relativo ao diretório de entrada. |
| `Line` | O número da linha no log. |
| `LinePart` | Posição a partir de 1 quando bytes NUL dividem a linha em várias partes. Em branco se a linha estiver intacta. |
| `Problems` | Uma linha cortada ou danificada, um valor que não é o que o campo deveria conter, um log sem cabeçalho ou um cabeçalho sem formato de horário. Não suprima. |

Cada `-` no log é um valor vazio. JSON e JSONL mantêm os mesmos campos: `Line` é um número, `Details` é um objeto,
`Problems` é uma lista e valores vazios são `null`. O log não identifica nenhum computador nem usuário: o computador é
aquele cujo disco continha o log.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `NetworkActivity/FirewallLogs.csv` (ou `.json`/`.jsonl`) e os adiciona à linha
do tempo combinada `-j`. Com `-Z`, os horários em UTC são mostrados nesse deslocamento; os horários locais e
desconhecidos ficam como estão. O `super-timeline` gera um evento a partir do `Time` de cada linha:
`Windows Firewall allowed outbound connection`, `Windows Firewall allowed inbound connection`,
`Windows Firewall dropped inbound packet`, `Windows Firewall dropped outbound packet` ou
`Windows Firewall could not log every event`, com `TCP 192.0.2.8:50438 -> 192.0.2.10:5985` como caminho (um endereço
IPv6 fica entre colchetes). Um horário local só vira evento com `--assume-offset`.

Todas as linhas são incluídas. O Windows mantém no máximo dois arquivos de até 32 MB cada, com algumas centenas de
milhares de linhas em cada um, e varreduras bloqueadas e conexões inesperadas são justamente o que um investigador
procura em uma linha do tempo.

## Estratégia de investigação { #investigation-strategy }

1. Leia o resumo: as origens dos pacotes descartados e as conexões de entrada permitidas por porta local mostram de
   imediato varreduras e serviços expostos.
2. Procure conexões de entrada em portas de acesso remoto (RDP 3389, SMB 445, WinRM 5985 e 5986, SSH 22) vindas de
   endereços inesperados e conexões de saída para endereços desconhecidos, principalmente de um ID de processo que
   corresponda a um processo suspeito.
3. Confira as configurações de registro em log e as linhas `INFO-EVENTS-LOST` antes de concluir que uma conexão não
   aconteceu.
4. Converta os horários com o deslocamento do computador e compare-os com os eventos de logon (Security 4624 com tipo
   de logon 3 ou 10), os eventos de criação de processos, o uso de rede do [SRUM](srum.md) e os logs do computador
   remoto. Onde a auditoria Filtering Platform Connection estava ativada, os eventos 5156 (permitida) e 5157
   (bloqueada) do Security registram as mesmas decisões com o caminho do programa.

## Versões testadas { #tested-versions }

Os testes usam logs que o Windows 11 versão 26H2 (build 26300) gravou em uma VM de laboratório, com tráfego TCP, UDP e
ICMP permitido e descartado sobre IPv4 e IPv6, uma rotação para `pfirewall.log.old`, o preenchimento NUL que o Windows
gravou depois do cabeçalho e uma linha `INFO-EVENTS-LOST` real. Os endereços foram substituídos por endereços de
documentação. O log de teste público do plaso e logs sintéticos cobrem o layout de 17 campos do Windows Vista ao
Windows 10, e logs sintéticos também cobrem logs em outro caminho, cabeçalhos repetidos, outras ordens de campos e
formatos de horário, cabeçalhos ausentes e linhas danificadas. O Juntei dá os valores que o próprio teste do plaso
espera, e um leitor separado em Python dá o mesmo valor em todos os campos de todas as linhas. Consulte
[Validação dos analisadores](../resources/validation.md#windows-firewall-logs).

## Mais detalhes { #further-details }

- [Configurações de segurança](security-settings.md): se os perfis do firewall estão ativados
- [Informações do sistema](system-info.md): o fuso horário do computador, para `--assume-offset`
- [SRUM](srum.md): uso de rede por aplicativo
- [Microsoft: configurar o log do Firewall do Windows](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log)
- [Microsoft: Set-NetFirewallProfile](https://learn.microsoft.com/en-us/powershell/module/netsecurity/set-netfirewallprofile)
- [Analisador do Firewall do Windows do plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/winfirewall.py)
