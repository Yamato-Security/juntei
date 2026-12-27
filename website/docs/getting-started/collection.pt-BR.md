# Coleta de evidências { #collecting-evidence }

Juntei analisa arquivos já coletados do Windows. Use uma ferramenta de aquisição confiável e preserve os metadados originais quando possível.

[auto-parse --vhdx](../commands/auto-parse.md#vhdx-disk-images): Linux / macOS / Windows.

[auto-parse --e01](../commands/auto-parse.md#e01-and-ex01-disk-images): Linux / macOS / Windows.

## Localizações comuns { #common-locations }

| Artefato | Localização típica |
|---|---|
| Amcache | `C:\Windows\AppCompat\Programs\Amcache.hve` |
| `$MFT` | Arquivo de metadados do volume NTFS `C:\$MFT` |
| `$LogFile` | Arquivo de metadados do volume NTFS `C:\$LogFile` |
| Prefetch | `C:\Windows\Prefetch\*.pf` |
| Diário USN | Fluxo de metadados do NTFS `C:\$Extend\$UsnJrnl:$J` |
| SRUM | `C:\Windows\System32\sru\SRUDB.dat` |
| Registro de acesso do usuário (Windows Server) | `C:\Windows\System32\LogFiles\Sum\` |
| Internet Explorer e Edge legado (WebCache) | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` |
| Índice do Windows Search | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb` (do Windows 7 ao 11 21H2; `Windows.db` e `Windows-gather.db` a partir do 22H2) |
| Linha do tempo do Windows | `%LOCALAPPDATA%\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db` com seus arquivos `-wal` e `-shm` |
| Notificações do Windows | `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db` com seus arquivos `-wal` e `-shm` |
| Outlook | `%LOCALAPPDATA%\Microsoft\Outlook\*.ost`, `%USERPROFILE%\Documents\Outlook Files\*.pst` (`%LOCALAPPDATA%\Microsoft\Outlook\*.pst` antes do Outlook 2010), `%APPDATA%\Microsoft\Templates\*.oft`, e os arquivos `.msg` onde quer que tenham sido salvos |
| Navegadores web | `%LOCALAPPDATA%\Google\Chrome\User Data\`, `%LOCALAPPDATA%\Microsoft\Edge\User Data\`, `%APPDATA%\Mozilla\Firefox\Profiles\` e as pastas de perfil dos outros navegadores |
| LNK / Recent | `%APPDATA%\Microsoft\Windows\Recent\*.lnk` e outros locais do usuário/do sistema |
| Jump Lists | `%APPDATA%\Microsoft\Windows\Recent\AutomaticDestinations` e `CustomDestinations` |
| Cache de bitmaps do RDP | `%LOCALAPPDATA%\Microsoft\Terminal Server Client\Cache\` |
| Lixeira | `$Recycle.Bin\<SID>\$I*` e `$R*` em cada volume |
| ShimCache | Hive `SYSTEM`: `...\Session Manager\AppCompatCache\AppCompatCache` |
| Quarentena do Defender | `C:\ProgramData\Microsoft\Windows Defender\Quarantine` |
| Banco de dados do Active Directory (controladores de domínio) | `C:\Windows\NTDS\ntds.dit` com `edb*.log` e `edb.chk` |
| SYSVOL (controladores de domínio) | `C:\Windows\SYSVOL\domain\Policies\` (`SYSVOL_DFSR` em domínios migrados) |
| Cache da Política de Grupo e política local | `C:\Windows\System32\GroupPolicy\` |
| Registro da máquina | `C:\Windows\System32\config\SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` |
| Registro do usuário | `%USERPROFILE%\NTUSER.DAT`, `%LOCALAPPDATA%\Microsoft\Windows\UsrClass.dat` |

## Arquivos que devem ser coletados juntos { #files-that-must-travel-together }

Por padrão, o Juntei tenta reproduzir na memória os logs de transações dos bancos de dados ESE abaixo. Colete com cada banco a sequência completa dos logs correspondentes e o ponto de verificação. Se a reprodução não for possível, o Juntei informa o motivo e lê o banco original. Verifique o estado da reprodução antes de presumir que as alterações mais recentes estão presentes.

- Colete os hives do Registro com os arquivos `.LOG`, `.LOG1` e `.LOG2` adjacentes. O Juntei pode reproduzir os logs
  nos comandos de Registro e no ShimCache quando o hive está sujo (dirty).
- Colete o `SRUDB.dat` do SRUM com os logs de transação `SRU*.log` e o `SRU.chk` ao lado dele. Quando o banco de
  dados está sujo, o Juntei reproduz os logs em memória; sem eles, os registros existentes apenas nos logs ficam
  indisponíveis.
- Colete o `$MFT` junto com o `$Extend/$J` sempre que possível. O registro USN armazena referências de arquivo do pai,
  não um caminho completo; o MFT melhora a resolução dos caminhos.
- Colete o `$LogFile` com o `$MFT` do mesmo volume, no momento mais próximo possível. O `$LogFile` se sobrescreve
  rapidamente; uma coleta posterior pode perder totalmente os registros de redo/undo anteriores.
- Colete o SRUM com o hive `SOFTWARE` correspondente para resolver os nomes de contas e de perfis Wi-Fi.
- Colete o diretório `Sum` inteiro do Registro de acesso do usuário: o `SystemIdentity.mdb` fornece os nomes das
  funções e lista os bancos de dados anuais `{GUID}.mdb`. Assim como no SRUM, o Juntei reproduz os logs de
  transação `Svc*.log` e o `Svc.chk` que estão ao lado de um banco de dados sujo.
- Colete os bancos de dados dos navegadores com os arquivos `-wal` ao lado deles (`places.sqlite-wal`,
  `cookies.sqlite-wal`): as alterações mais recentes, e as versões mais antigas das páginas das quais as entradas
  excluídas são recuperadas, só ficam ali até o navegador fazer um checkpoint.
- Colete o `ActivitiesCache.db` com o arquivo `ActivitiesCache.db-wal` ao lado dele. O serviço mantém as
  atividades mais recentes no arquivo `-wal`, e no Windows 11 todas as tabelas podem estar lá enquanto o arquivo
  do banco de dados é uma página vazia.
- Colete o `wpndatabase.db` com o arquivo `wpndatabase.db-wal` ao lado dele: as notificações mais recentes e as
  versões mais antigas das páginas das quais as excluídas são recuperadas ficam no arquivo `-wal` até que o SQLite
  copie o log para o banco de dados, por padrão quando ele chega a cerca de 1.000 páginas.
- Colete a pasta `WebCache` inteira: o Windows mantém o `WebCacheV01.dat` aberto enquanto o usuário está conectado,
  e suas alterações mais recentes ficam apenas nos logs de transação `V01*.log`, que o Juntei reproduz em memória.
- Colete a pasta `Applications\Windows` inteira do Windows Search a partir de uma imagem, de uma cópia de sombra de
  volume ou após parar o serviço `WSearch`: o `Windows.edb` fica aberto enquanto o serviço está em execução, e suas
  alterações mais recentes ficam apenas nos logs de transação `MSS*.log`, que o Juntei reproduz em memória. No Windows 11
  22H2 e posteriores, as alterações mais recentes do `Windows.db` e do `Windows-gather.db` ficam em seus arquivos
  `-wal`, que o Juntei lê: colete-os também.
- Colete os arquivos OST e PST do Outlook com o Outlook fechado, ou a partir de uma imagem de disco ou de uma cópia de
  sombra de volume: o Outlook os mantém abertos enquanto está em execução. Procure PSTs também fora das pastas padrão: os
  usuários movem os PSTs de arquivamento para outras pastas, unidades e compartilhamentos de rede.
- Colete a árvore `Quarantine` inteira do Defender para que Entries, ResourceData e Resources possam ser associados.
- Colete a pasta NTDS inteira de um controlador de domínio (`ntds.dit`, todos os `edb*.log` e o `edb.chk`) em
  um mesmo momento, com o SYSVOL do mesmo controlador de domínio. As alterações mais recentes do banco de dados
  podem estar apenas nos logs, que o Juntei reproduz em memória: consulte
  [Um banco de dados sujo](../commands/gpo-analysis.md#a-dirty-database).

## Cuidados com sistemas ativos { #live-system-cautions }

Arquivos abertos podem mudar durante a cópia. Hives do Registro e bancos de dados ESE podem estar internamente sujos.
O ShimCache pode não gravar em disco suas entradas mais recentes em memória até o desligamento. Uma ferramenta de coleta forense
que use snapshots de volume ou acesso bruto é preferível a uma cópia de arquivos comum.

## Segurança { #safety }

As evidências podem conter malware, amostras de exploits, arquivos LNK maliciosos e texto com fórmulas de planilha.
Faça a análise em um sistema isolado, não execute os fluxos recuperados e use `--extract` somente quando você
pretender manipular conteúdo perigoso. Preserve a origem intacta separadamente.
