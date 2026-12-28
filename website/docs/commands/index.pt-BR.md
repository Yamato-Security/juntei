# Lista de comandos { #command-list }

Os analisadores individuais são agrupados pelo tipo de fonte. Execute `juntei --help`,
`juntei <SOURCE> --help` ou `juntei <SOURCE> <ARTIFACT> --help` para explorá-los:

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

Para uma coleta de evidências do Windows com vários computadores, use
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md). Ele invoca os mesmos comandos agrupados
e organiza os resultados e os logs por computador e por categoria investigativa.

Para montar uma linha do tempo que abranja os artefatos analisados, use
[`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md).
O comando expande os carimbos de data/hora e rotula o significado de cada um. Por padrão, a saída não é
ordenada; adicione `--sort` para obter ordem cronológica e consolidação de duplicatas. O `auto-parse -j`
continua mantendo os registros nativos.

## [Imagens de disco](mount.md) { #disk-images }

| Comando | Entrada | Guia detalhado |
|---|---|---|
| `mount` | Imagem de disco VHDX / E01 / Ex01 | [Montar imagens de disco](mount.md) |

## [Comandos ESE](user-activity.md) { #ese-commands }

| Comando | Artefato de entrada | Guia detalhado |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db` (Windows 10 e posteriores) | [Trabalhos do BITS](../artifacts/bits.md) |
| `parse-ese certlog` | ESE `<CA name>.edb` em `Windows\System32\CertLog` | [Banco de dados da autoridade de certificação do AD CS](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit` (o banco de dados do Active Directory de um controlador de domínio) | [Contas do Active Directory](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | [Registro de acesso do usuário (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer e Edge legado](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb` (Windows 7 ao Windows 11 21H2) | [Índice do Windows Search](../artifacts/windows-search.md) |

Os comandos `parse-ese` reproduzem em memória os logs de transação ao lado de um banco de dados sujo.
`juntei ese-recover -f <FILE> -o <FILE>` grava uma cópia recuperada de um banco de dados sujo para outras
ferramentas. Consulte [Reprodução de logs do ESE](ese-recover.md).

## [Comandos de arquivos](execution.md) { #file-commands }

| Comando | Artefato de entrada | Guia detalhado |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [Logs de uso do CLR do .NET](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` e `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [Histórico de detecções do Defender](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`, `MPDetection-*.log` | [Logs de proteção do Defender](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | Árvore ou entrada de quarentena do Defender | [Quarentena do Defender](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`, `pfirewall.log.old` e logs em outros caminhos | [Logs do Firewall do Windows](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [Arquivos de Política de Grupo](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [Logs W3C do IIS e HTTPERR](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`, `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [Atalhos LNK](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | Arquivos `TabState` e `WindowState` do Bloco de Notas | [Abas do Bloco de Notas](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`, `*.ost`, `*.msg`, `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [Histórico do PowerShell](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [Transcrições do PowerShell](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt` | [Logs do Assistente de Compatibilidade de Programas](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`, `bcache*.bmc` | [Cache de bitmaps do RDP](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [Lixeira](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`, `file_transfer_trace.txt`, `*.trace`, `Connections_incoming.txt`, `Connections.txt`, `TeamViewer*_Logfile.log`, `SPLog.txt`, `FTCLog.txt`, logs do RustDesk, o `log.txt` do Atera, o `user.config` do ScreenConnect | [Logs de ferramentas de acesso remoto](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`, `Windows\Tasks\*.job`, XML de tarefas exportado | [Arquivos de tarefas agendadas](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `fish_history`, `.python_history`, `.node_repl_history` | [Histórico de shells Unix e REPLs](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`, `thumbcache_idx.db` | [Cache de miniaturas](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`, `access_log`, `localhost_access_log.*.txt` e cópias rotacionadas ou compactadas com gzip | [Logs de acesso web](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [Repositório WMI](../artifacts/wmi-repository.md) |

## [Comandos NTFS](filesystem.md) { #ntfs-commands }

| Comando | Artefato de entrada | Guia detalhado |
|---|---|---|
| `parse-ntfs boot` | `$Boot`, ou uma imagem de volume NTFS | [Setor de inicialização ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30` (`$INDEX_ALLOCATION`), ou uma imagem de disco | [Índices de diretórios ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | `$LogFile` do NTFS | [Log de transações NTFS](../artifacts/logfile.md) |
| `parse-ntfs mft` | `$MFT` do NTFS | [Tabela Mestre de Arquivos](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS` (`$Secure_$SDS`) | [Descritores de segurança ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [Diário USN](../artifacts/usn-journal.md) |

## [Comandos do Registro](security-registry.md) { #registry-commands }

| Comando | Artefato de entrada | Guia detalhado |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`, `SYSTEM` | [Redes](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [Segredos LSA](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD` (e `BCD-Template`) | [Dados de configuração de inicialização (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`, `NTUSER.DAT` | [Compatibilidade de aplicativos](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [Política de auditoria](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage, RecentApps e itens fixados na barra de tarefas](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [Estado das políticas no Registro](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [Histórico de aplicativos](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [Listas MRU](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM` (com `SAM`, `SOFTWARE` para nomes de usuário) | [BAM / DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`, `NTUSER.DAT` | [Programas instalados](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [Caixas de diálogo Abrir e Salvar como](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat` | [Inicializações automáticas do Registro](../artifacts/persistence.md) |
| `parse-registry read` | Qualquer hive primário do Registro | [Hives do Registro](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT` (com `SOFTWARE` para os SIDs de usuário) | [Acesso remoto (lado do usuário)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [Contas locais SAM](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT` | [Configurações de segurança](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [Serviços do Windows](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` ou um valor AppCompatCache exportado | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | `SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` de um sistema | [Informações do sistema](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [Cache do Agendador de Tarefas](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM`, com `SOFTWARE` e `NTUSER.DAT` | [Dispositivos USB](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`, `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [Comandos SQLite](sqlite.md) { #sqlite-commands }

| Comando | Artefato de entrada | Guia detalhado |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db` (com seu arquivo `-wal`) | [Linha do tempo do Windows](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db` (com seu arquivo `-wal`) | [Notificações do Windows](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite` | [Navegadores web](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`, `CapabilityConsentStorage.db` (com seus arquivos `-wal`) | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db` (com seu arquivo `-wal`) | [Dados de diagnóstico](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`, `Windows-gather.db` (Windows 11 22H2 e posteriores) | [Índice do Windows Search](../artifacts/windows-search.md) |

## Tipos de fonte e mudanças de formato { #source-types-and-format-changes }

Os grupos descrevem os formatos que o Juntei suporta atualmente. `parse-registry amcache` lê o
`Amcache.hve`; isso não implica suporte aos bancos de dados de inventário Amcache em SQLite. Os crates de analisadores
de artefatos permanecem separados para que o suporte a outro formato de armazenamento possa ser adicionado de forma independente.

Os antigos nomes planos de analisadores foram substituídos pelos caminhos de fonte e artefato acima. Mantenha as
opções existentes do analisador após o nome do artefato. `auto-parse` e os subcomandos de Registro existentes
mantêm seus nomes.

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

`juntei persistence-hunter` faz buscas em vários formatos de fonte, por isso é um comando de análise de
nível superior. Ele complementa o inventário completo de configurações de `parse-registry persistence` com
131 verificações, classificação por lista de permissão/bloqueio, metadados da carga útil, cobertura e correlação de carimbos de data/hora.

## [Análise de Política de Grupo](gpo-analysis.md) { #group-policy-analysis }

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>` reconstrói a Política de Grupo offline a partir do banco de dados de um controlador de domínio, com o SYSVOL e os computadores coletados quando estão disponíveis: os GPOs e suas alterações, vínculos, permissões e filtros WMI, a quem cada GPO se aplica, as configurações em sua pasta do SYSVOL e o que cada computador diz ter aplicado.

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

`juntei parse-dpapi -d <DIR>` lê em conjunto, em um único comando, as chaves mestras do DPAPI, o CREDHIST, os arquivos do Gerenciador de Credenciais, os cofres, os perfis de Wi-Fi e as chaves dos arquivos `Local State` dos navegadores Chromium, porque cada item protegido precisa da sua chave mestra. Sem material de chaves, ele informa o que está armazenado em texto claro e o que o `DPAPI_SYSTEM` coletado abre; `--password`, `--ntlm-hash`, `--pvk`, `--master-key` e `--dpapi-system` abrem o restante. Os segredos só são gravados com `--reveal`.

## [Carving de logs de eventos](carve-evtx.md) { #event-log-carving }

`juntei carve-evtx -f <FILE> -o <RESULTS>` recupera chunks de logs de eventos que restam depois que um log foi limpo ou excluído, a partir de uma imagem de disco, do espaço livre, de um arquivo de paginação ou de uma imagem de memória, e grava um log `.evtx` por canal para o Hayabusa. Em imagens de disco NTFS, omite os chunks dos logs ativos e reconstrói os logs excluídos a partir do `$MFT`.

## [Varredura YARA](yara-scan.md) { #yara-scan }

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>` verifica os arquivos coletados, incluindo cargas de quarentena recuperadas e dados residentes do `$MFT`, com regras YARA. Por padrão, baixa o pacote YARA Forge Core; `--ruleset extended` ou `--ruleset full` selecionam um pacote mais amplo, e `--rules <FILE_OR_DIRECTORY>` verifica offline com regras locais. A verificação é opcional e separada do `auto-parse`.

## Uso no nível superior { #top-level-usage }

```text
Usage: juntei <COMMAND>

Commands:
  auto-parse          Discover and parse Windows evidence
  carve-evtx          Carve event-log chunks from disk images and memory
  ese-recover         Write a recovered copy of a dirty ESE database (its transaction logs replayed)
  gpo-analysis        Reconstruct Group Policy from ntds.dit, SYSVOL and collected computers
  help                Print this message or the help of the given subcommand(s)
  mount               Mount a VHDX or E01 disk image read-only (FUSE)
  parse-dpapi         Parse and decrypt DPAPI master keys, credentials, vaults, Wi-Fi profiles and browser keys
  parse-ese           Parse ESE databases
  parse-file          Parse file artifacts
  parse-ntfs          Parse NTFS artifacts
  parse-registry      Parse registry hives
  parse-sqlite        Parse SQLite databases
  persistence-hunter  Hunt offline Windows persistence
  super-timeline      Build a forensic timeline (optionally sorted)
  yara-scan           Scan collected files with local or YARA Forge rules

Options:
  -h, --help     Print help
  -V, --version  Print version
```

As páginas de fontes reproduzem o uso dos comandos e dão exemplos curtos. Os guias de artefatos explicam
as evidências, os campos de saída, as limitações e a estratégia de investigação.
