# Logs de acesso web { #web-access-logs }

## O que os logs registram { #what-the-logs-record }

O Apache httpd, o Nginx e o Apache Tomcat gravam uma linha por solicitação em seus logs de acesso. No
Windows, eles são instalados com o XAMPP ou o WampServer, a partir das builds do Apache Lounge e do
nginx.org ou como parte de aplicativos Java que incluem o Tomcat. A maioria das instalações mantém os
formatos padrão, que são todos variantes do Common Log Format:

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common** (`common` no Apache e no Tomcat): o endereço do cliente, o ident (quase sempre `-`),
  o usuário da autenticação HTTP, o horário com o deslocamento UTC do servidor, a linha de solicitação,
  o status e o tamanho do corpo da resposta.
- **Combined** (`combined` nos três servidores): o mesmo, seguido dos cabeçalhos `Referer` e
  `User-Agent` entre aspas.
- **Host virtual**: o `vhost_common` do Apache e o `vhost_combined` do Debian colocam na frente o nome
  do site, ou `name:port`.
- **Campos extras**: tudo o que um formato personalizado acrescenta depois desses campos. Exemplos são
  o tempo de processamento, as contagens de bytes do mod_logio e o endereço encaminhado
  (`"$http_x_forwarded_for"`) que o formato `main` do `nginx.conf` do Nginx para Windows adiciona.

<span class="evidence-strength">Melhor conclusão:</span> um cliente no endereço registrado enviou a
linha de solicitação registrada ao servidor no horário registrado, e o servidor respondeu com o status
e o tamanho registrados. O log não mostra o corpo da solicitação nem o que o aplicativo fez com ela.

## Localização e coleta { #location-and-collection }

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

Os administradores muitas vezes movem os logs para outra unidade ou dão a eles o nome do site; por
isso, o Juntei reconhece os logs de acesso pelo conteúdo. A entrada por diretório e o `auto-parse`
leem os primeiros 16 KiB de cada arquivo cujo nome pareça o de um log: um arquivo `.log` e suas cópias
rotacionadas (`access.log.1`, `access.log.2.gz`), ou um arquivo com `access` no nome que não tenha
extensão, que tenha a extensão `.txt` ou que tenha um número ou uma data de rotação (`access_log`,
`ssl_access_log-20261226`, `localhost_access_log.2026-12-26.txt`). O arquivo é lido quando pelo menos
uma de suas primeiras 16 linhas é uma linha de log de acesso e no mínimo metade delas também é; assim,
logs de erros, logs do IIS e outros arquivos `.log` ficam de fora. Cópias compactadas com gzip são lidas
da mesma forma. Use `-f` para um log com qualquer outro nome.

O servidor é obtido do nome do arquivo (`nginx_access.log`, `tomcat_access.log`, o
`<prefix>_access_log.<date>.txt` do Tomcat) ou da pasta mais próxima, entre as quatro acima dele, que
indique um servidor (`xampp\apache`, `Apache24`, `nginx-1.30.6`, `Tomcat 10.1`,
`apache-tomcat-10.1.63`, `wamp64`, `/var/log/nginx`, `/var/log/httpd`). Um log com outro nome em outra
pasta também é lido, com `Server` vazio.

Colete a pasta `logs` inteira, inclusive as cópias rotacionadas e compactadas. O staging de imagens de
disco copia das pastas dos servidores os arquivos com `access` no nome, além de qualquer outro arquivo
com um dos nomes acima cujo início seja um log de acesso.

O Juntei também verifica logs rotacionados com data, como `access.log-20261226.gz`. Se a primeira requisição ocupar toda a amostra, ele verifica o início e valida o registro completo durante a análise.

## Cuidados para o analista { #analyst-cautions }

- **O endereço do cliente é o da conexão.** Atrás de um proxy reverso ou de um balanceador de carga,
  ele é o do proxy, a menos que o servidor tenha sido configurado para registrar o endereço encaminhado
  (mod_remoteip, o módulo realip do Nginx ou a `RemoteIpValve` do Tomcat). Um endereço encaminhado vem
  de um cabeçalho que qualquer cliente pode enviar.
- **Os horários são das solicitações, não da gravação.** O Apache e o Tomcat registram o horário em que
  a solicitação chegou; o Nginx, o horário em que ela terminou. Cada linha é gravada quando a
  solicitação termina; por isso, uma solicitação lenta pode aparecer depois de solicitações posteriores,
  com um horário anterior ao delas. Ordene por `Timestamp`, e não pela linha, ao montar uma sequência.
- **O nome de usuário é o que o cliente enviou.** `User` é o usuário da autenticação HTTP. Com o status
  `401`, é o nome que o cliente tentou, e não uma conta verificada.
- **O log não tem os corpos das solicitações.** Um POST para um web shell mostra apenas o caminho e a
  consulta. Procure os próprios arquivos e a criação de processos pela conta do servidor.
- **O status e o tamanho descrevem a resposta.** Um `404` ou `400` significa que o ataque não chegou a
  uma página, e não que nada aconteceu. `BytesSent` é o tamanho do corpo em `common` e `combined`
  (`-` quando não há corpo) e o tamanho com os cabeçalhos quando o formato registra `%O`.
- **Os escapes são decodificados.** Os servidores gravam aspas, barras invertidas e bytes que não são
  ASCII imprimível como escapes: o Apache, `\"`, `\\` e `\xhh`; o Nginx, `\xHH` (`\x22` para aspas); o
  Tomcat, `\"`, `\\` e `\uXXXX`. O Juntei os decodifica: bytes escapados que formam UTF-8 viram
  caracteres, e caracteres de controle e bytes que não são UTF-8 são gravados como `\xhh`. Por isso,
  `\x41` em um valor pode ser texto que o cliente enviou ou um byte decodificado. `Raw` mantém a linha
  como foi registrada.
- **Linhas de solicitação binárias não são HTTP.** Uma linha de solicitação como `\x16\x03\x01...` é um
  handshake TLS enviado a uma porta HTTP sem TLS: um scanner ou um cliente mal configurado.
- **O nome do servidor vem dos nomes de arquivos e pastas.** Ele decide quais regras Sigma específicas
  de um servidor se aplicam. Confira `Server` nos logs que foram renomeados ou movidos.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find access logs
  -f, --file <FILE>      Parse one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Save the result tables
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver rules
      --sigma-rules <PATH>  Also load webserver rules
      --rule-notices        Print the bundled rules' credits and licenses
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
juntei parse-file web-access-logs -d C/nginx/logs -o web-logs --sigma-rules local-rules
```

O Juntei grava `WebAccessLogs-Requests` e, com `--sigma` ou `--sigma-rules`, `WebAccessLogs-SigmaAlerts` no
diretório de saída, em CSV por padrão ou em JSON ou JSONL com `-t`. Adicione `-C` para substituir
tabelas existentes. A saída nunca é gravada sobre um arquivo de entrada, mesmo com `-C`. O resumo conta
os logs por servidor, as solicitações, as linhas que não são linhas de log de acesso e, com uma
varredura, as regras e suas correspondências.

Cada linha vira um registro, arquivo por arquivo na ordem dos caminhos e linha por linha. As primeiras
64 linhas de um arquivo decidem se as linhas dele começam com um host virtual quando uma linha sozinha
não permite saber, por exemplo quando tanto o site quanto o cliente são nomes de host. Uma linha que não
é uma linha de log de acesso mantém seu registro, com o horário vazio, `Raw` e o motivo em `Problems`.
Linhas lidas com algum problema, como uma solicitação com aspas que o servidor não escapou ou um agente
de usuário sem as aspas de fechamento, mantêm o que foi lido e informam o que estava errado. Linhas com
mais de 1 MiB são relatadas, e não lidas. Um arquivo gzip danificado mantém as linhas anteriores ao
dano, e a execução termina com um erro.

## Regras Sigma { #sigma-rules }

O `--sigma` verifica cada solicitação com as [regras de servidor web](https://github.com/Yamato-Security/iis-sigma-rules)
incluídas que não são exclusivas do IIS: regras sem `service`, ou cujo serviço é `apache`, `nginx` ou
`tomcat`, no caso de um log desse servidor. Das regras incluídas, 21 se aplicam (20 detecções e uma
correlação): as regras genéricas de servidor web do SigmaHQ (injeção de SQL, scripts entre sites,
injeção de templates, travessia de diretórios, cargas úteis Java e JNDI, strings de web shells e do
ReGeorg, caminhos do Windows, enumeração de código-fonte e de nomes curtos, agentes de usuário de
ferramentas de reconhecimento e o endpoint do F5 iControl) e as regras de caminhos NemesIIS e IIS2Bleed
da comunidade. As regras do serviço IIS, como as regras da Yamato Security de travessia de diretórios,
navegação forçada e adivinhação de senhas no IIS, ficam de fora. Três regras leem `sc-win32-status`,
que os logs de acesso não têm; por isso, elas nunca correspondem aqui, e a correlação IIS2Bleed baseada
em uma delas nunca dispara.

Cada solicitação é comparada usando os nomes de campos do IIS W3C que as regras usam: `c-ip`,
`cs-username`, `cs-method`, `cs-uri-stem`, `cs-uri-query`, `cs-version`, `sc-status` e `sc-bytes`. As
linhas com host virtual acrescentam `s-sitename` e `s-port`; as linhas combined acrescentam
`cs(Referer)` e `cs(User-Agent)`. Um `-` registrado é um valor nulo; um campo que o formato não tem
fica ausente. As visões do URI decodificado do `parse-file iis` são adicionadas, para que as regras
vejam os mesmos valores para a mesma solicitação em qualquer um dos dois logs. O `--sigma-rules`
adiciona suas próprias regras e correlações; as regras de outro servidor não são aplicadas, e regras
exclusivas do IIS geram um erro. As correlações agrupam as solicitações por computador, servidor, host
virtual e porta, ou pela pasta do log quando não há host virtual.

O `--rule-notices` exibe os créditos e os textos de licença das regras incluídas, como no
`parse-file iis`.

Em `auto-parse`, os dois analisadores compartilham o caminho das regras personalizadas. Se elas se aplicarem apenas ao outro tipo de servidor, este analisador ainda usa as regras incluídas.

## Campos de saída { #output-fields }

`WebAccessLogs-Requests`:

| Campo | Interpretação |
|---|---|
| `Comp` | O nome do computador informado com `--computer` (definido pelo `auto-parse`). |
| `Timestamp` | O horário registrado, convertido para UTC (RFC 3339). Vazio para uma linha que não é uma linha de log de acesso. |
| `TimeZoneOffset` | O deslocamento UTC do servidor como foi registrado, como `+09:00`. |
| `SourceFile`, `SourceLine` | O log, relativo ao diretório de entrada, e o número da linha nele (após a descompactação). |
| `Server` | `Apache`, `Nginx` ou `Tomcat`, de acordo com o nome do arquivo ou da pasta. Vazio quando os nomes não o indicam. |
| `Site` | O host virtual, sem a porta. |
| `ClientIP` | O endereço ou o nome de host do cliente como foi registrado. |
| `Method`, `URIStem`, `URIQuery` | O método da linha de solicitação, o caminho e a consulta (depois do primeiro `?`), com a codificação de URL como foi registrada. Vazios quando não foi possível dividir a linha de solicitação. |
| `Status` | O status HTTP. |
| `ServerPort` | A porta de `name:port` no início da linha. |
| `BytesSent` | O tamanho registrado. Vazio para `-`. |
| `User`, `Ident` | O usuário da autenticação HTTP e o campo ident. |
| `UserAgent`, `Referer` | Os cabeçalhos de uma linha combined. |
| `HTTPVersion` | O protocolo, como `HTTP/1.1`. Vazio para uma solicitação HTTP/0.9. |
| `RequestLine` | A linha de solicitação inteira, decodificada. |
| `LogFormat` | `common`, `combined`, `vhost_common` ou `vhost_combined`. |
| `ExtraFields` | Os campos que vêm depois dos campos common ou combined, decodificados e sem as aspas. |
| `Problems` | Por que uma linha não é uma linha de log de acesso, ou o que estava errado em uma linha que foi lida. Não suprima. |
| `Raw` | A linha como foi registrada. |

`WebAccessLogs-SigmaAlerts` tem um registro por correspondência de regra: `Comp`, `Timestamp`,
`TimeZoneOffset`, `SourceFile`, `SourceLine`, `Server`, `Site`, `ClientIP`, `Method`, `URIStem`,
`URIQuery` e `Status` da solicitação, seguidos de `RuleTitle`, `RuleID`, `Level`, `RuleAuthor` e
`RuleSource`.

JSON e JSONL mantêm os mesmos campos: `SourceLine` é um número, `ExtraFields` e `Problems` são listas e
valores vazios são `null`. Em CSV, os itens de `Problems` são unidos com `; ` e `ExtraFields` é gravado
como uma lista JSON, porque os campos podem conter qualquer texto.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva as tabelas como `NetworkActivity/WebAccessLogs-Requests.csv` e
`NetworkActivity/WebAccessLogs-SigmaAlerts.csv` (ou `.json`/`.jsonl`) e as adiciona à linha do tempo
combinada `-j`. Suas opções `--sigma` e `--sigma-rules` verificam esses logs além dos logs do IIS. O
`super-timeline` adiciona cada correspondência Sigma no horário da solicitação, com o título da regra
como tipo de carimbo de data/hora. Um servidor movimentado registra milhões de solicitações; por isso,
as próprias solicitações só são adicionadas com `--include-web-requests`, como `Apache HTTP request`,
`Nginx HTTP request` ou `Tomcat HTTP request`.

## Estratégia de investigação { #investigation-strategy }

1. Execute com `--sigma` e comece pelos alertas: agrupe-os por `ClientIP` e por regra e depois leia
   todas as solicitações desses endereços em torno do primeiro alerta.
2. Procure solicitações bem-sucedidas (`200`) a arquivos de script em pastas de upload e a páginas
   desconhecidas, e um mesmo caminho solicitado repetidas vezes, cada vez com uma consulta diferente:
   sinais de um web shell em uso.
3. Filtre `Problems` e as linhas de solicitação que não são HTTP: scanners e exploits muitas vezes
   enviam linhas que o servidor não conseguiu ler.
4. Compare os horários com a criação de arquivos na raiz web (`$MFT` e Diário USN) e com os processos
   iniciados pela conta do servidor.

## Versões testadas { #tested-versions }

Os testes usam logs do Apache httpd 2.4.71, do Nginx 1.30.6 e do Apache Tomcat 10.1.63 gravados para
estes testes em todos os formatos padrão, no `vhost_common` do Apache, no `vhost_combined` do Debian e com
campos extras, além do log de teste público do Apache do plaso, de um log público do Nginx do DFIR Artifact
Museum e de logs sintéticos com variantes raras, linhas danificadas, cópias rotacionadas e compactadas e
arquivos que não são logs de acesso. Uma leitura independente em Python e os valores esperados pelo
plaso concordam com o Juntei, e as mesmas solicitações gravadas como um log IIS W3C geram os mesmos
alertas no `parse-file iis --sigma`. Consulte [Validação dos analisadores](../resources/validation.md).

## Mais detalhes { #further-details }

- [Logs W3C do IIS e HTTPERR](../commands/execution.md#parse-file-iis): as mesmas colunas de
  solicitação e as mesmas regras para o IIS
- [Super linha do tempo](../commands/super-timeline.md): como adicionar as solicitações com
  `--include-web-requests`
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) e
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
