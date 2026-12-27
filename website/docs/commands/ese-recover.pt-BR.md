# Reprodução de logs do ESE { #ese-log-replay }

O SRUM (`SRUDB.dat`), o WebCache do Internet Explorer e do Edge legado (`WebCacheV01.dat`), o índice do Windows
Search (`Windows.edb`) e o Registro de acesso do usuário (`Current.mdb` e os outros arquivos `.mdb`) são bancos de
dados do Extensible Storage Engine (ESE). O ESE grava cada alteração primeiro em seus logs de transação e só depois
no arquivo do banco de dados. Por isso, um banco de dados copiado enquanto o Windows o mantinha aberto costuma estar
*sujo* (dirty): seu cabeçalho indica Dirty Shutdown, e as alterações mais recentes de transações confirmadas ainda
ficam apenas nos logs.

O Juntei lê esses logs e os reproduz em memória, como faz a recuperação suave (soft recovery) do próprio Windows
(`esentutl /r`), sem alterar o banco de dados nem os logs.

## Arquivos de um fluxo de logs { #files-of-a-log-stream }

Os logs ficam ao lado do banco de dados e compartilham um nome base de três caracteres:

| Arquivo | Conteúdo |
|---|---|
| `<base>.log` | A geração de log atual |
| `<base>XXXXX.log`, `<base>XXXXXXXX.log` | Gerações concluídas, numeradas em hexadecimal |
| `<base>.chk` | O checkpoint: onde a reprodução começa |
| `<base>res00001.jrs`, `<base>tmp.log` | Logs de reserva, desnecessários para a reprodução |

| Banco de dados | Pasta | Nome base |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `qmgr.db` | `C:\ProgramData\Microsoft\Network\Downloader\` | `edb` |
| `<CA name>.edb` | `C:\Windows\System32\CertLog\` | `edb` |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

Colete cada banco de dados com a pasta inteira, para que os arquivos de log venham junto. Se a pasta também tiver os logs de outro banco de dados, o Juntei reconhece os arquivos de log deste banco por uma assinatura dentro deles, qualquer que seja o nome, e ignora os demais.

Para ler um arquivo de banco de dados sem os logs, use `auto-parse --no-log-replay`. As tabelas e a linha do tempo JSONL mostram então apenas o que o próprio arquivo contém. No `ese-recover`, `-l` define a única pasta onde procurar logs. A cópia recuperada nunca substitui o banco de dados original nem seus logs, mesmo com `-C`.

### Logs de um controlador de domínio em outra pasta { #domain-controller-logs-in-another-folder }

Um controlador de domínio guarda o banco de dados do Active Directory em `ntds.dit`, normalmente em `C:\Windows\NTDS` junto com os arquivos de log. Um administrador pode mover os arquivos de log e o checkpoint para outra pasta, muitas vezes em outra unidade, como `D:\NTDS\Logs`. Nesse caso, o Juntei precisa encontrá-los antes de reproduzi-los.

O hive de registro `SYSTEM` do controlador de domínio indica onde esses arquivos estão em três valores sob `Services\NTDS\Parameters`:

| Valor do registro | Local de |
|---|---|
| `DSA Database file` | `ntds.dit` |
| `Database log files path` | Os arquivos de log (`edb.log`, `edb00001.log` etc.) |
| `DSA Working Directory` | O checkpoint (`edb.chk`) |

Se a coleta tiver esse hive e o `ntds.dit` tiver sido coletado do local que o hive indica, o Juntei procura os logs e o checkpoint nas pastas que o hive indica. Essas pastas podem estar em outra unidade da mesma coleta. O Juntei reconhece as unidades pelo nome da pasta: uma letra de unidade, como `C` ou `D`, ou um número, como `Volume2` ou `Volume-2`. Ele só usa uma pasta se os arquivos de log nela pertencerem a este banco de dados.

Sem o hive, o Juntei também procura na pasta `Windows\Logs` ao lado de `Windows\NTDS`, onde alguns controladores de domínio guardam os logs.

## Nos parsers { #in-the-parsers }

`parse-ese bits`, `parse-ese certlog`, `parse-ese ntds`, `parse-ese srum`, `parse-ese ual`, `parse-ese webcache` e `parse-ese windows-search` reproduzem os logs por padrão
quando um banco de dados está sujo e seus logs e seu checkpoint estão ao lado dele. O console informa o que foi
reproduzido:

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

O resumo dos resultados conta os bancos de dados recuperados dessa forma
(`Recovered with transaction logs (in memory)`) e os que continuam sujos. No
[`auto-parse`](auto-parse.md), o registro de cada tarefa no `manifest.json` lista os bancos de dados sujos em
`EseLogReplay`: os arquivos usados, as gerações, as contagens de registros de log e de transações, ou o motivo pelo
qual a reprodução foi recusada. Com `--vhdx` ou `--e01`, os arquivos do fluxo de logs ao lado de um banco de dados
copiado são copiados junto com ele.

`--no-log-replay` lê um banco de dados sujo como ele está, como faziam as versões anteriores do Juntei. Use-o para
ver o que o arquivo contém por si só, por exemplo para compará-lo com o resultado reproduzido.

## Quando a reprodução é recusada { #when-replay-is-refused }

O Juntei prefere recusar a adivinhar. Nesse caso, ele lê o banco de dados como ele está, exibe o motivo, relata-o
como um problema e conta o banco de dados como sujo. Ele recusa quando:

- uma geração de log está ausente, está danificada ou vem de outro fluxo de logs (cada geração deve seguir a
  anterior, com horários de criação e somas de verificação correspondentes);
- o banco de dados precisa de uma geração de log mais recente que o log mais recente encontrado;
- um registro de log é de um tipo que o Juntei não reproduz: redução do banco de dados, movimentação de páginas,
  limpeza (scrubbing) ou o formato de log do Windows 7;
- uma página não está como os logs esperam;
- a reprodução manteria mais de 1 GiB de páginas alteradas, leria mais de 50 milhões de registros de log ou leria
  mais de 4 GiB de logs.

Um banco de dados sujo sem um fluxo de logs próprio ao lado dele é lido como está e contado como sujo, como antes.

## `ese-recover` { #ese-recover }

`juntei ese-recover` grava uma cópia recuperada de um banco de dados sujo: com seus logs reproduzidos e seu cabeçalho
marcado como Clean Shutdown, para ferramentas que leem apenas bancos de dados consistentes. O banco de dados e os
logs são apenas lidos, e a cópia nunca é um deles, nem mesmo com `-C`.

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

O console lista os arquivos reproduzidos, as gerações e seus horários, as contagens e o SHA-256 do banco de dados e
da cópia. Um banco de dados que já foi fechado corretamente é copiado sem alterações. Quando nenhum log do banco de
dados é encontrado ou a reprodução é recusada, o `ese-recover` termina com o status 1 e não grava nada.

## Comparação com `esentutl /r` { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| Arquivos de evidência | Apenas lidos: a reprodução é feita em memória ou gravada em um novo arquivo pelo `ese-recover` | Altera o banco de dados e os logs no próprio local, então execute-o em uma cópia |
| Plataforma | Linux, macOS e Windows | Apenas Windows |
| Versões do banco de dados | Logs a partir do Windows 8 e do Windows Server 2012 | As que a sua própria versão do ESE suporta: um Windows mais antigo pode recusar um banco de dados mais recente |
| Logs ausentes ou danificados | Recusado com o motivo; o banco de dados é lido como está | Para com um erro |
| Transações deixadas abertas | Revertidas | Revertidas |
| Logs do Windows 7 | Recusados | Reproduzidos por uma versão do Windows que os suporte |

## Validação { #validation }

A reprodução é uma adaptação do código de recuperação do Extensible Storage Engine da Microsoft (licença MIT), no
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). Cada tabela, índice e valor longo que ela
produz é igual ao da própria recuperação do Windows em 19 cenários gerados com o ESE do Windows 11 (inserções,
divisões de páginas, atualizações, exclusões e mesclagens, valores longos, índices secundários, atualizações do tipo
escrow, transações deixadas abertas, páginas de 4, 8 e 32 KB e formatos de banco de dados mais antigos) e em um
`SRUDB.dat` sujo do Windows 11 vindo de um sistema real. Os logs do Windows 7 são recusados porque não havia amostras
disponíveis para testá-los.
