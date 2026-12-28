# Agradecimentos { #acknowledgements }

O Juntei existe porque as comunidades de DFIR e de código aberto publicaram analisadores, pesquisas
sobre formatos, saídas de referência, especificações e evidências de teste. Os projetos abaixo
orientaram a implementação, a validação, a nomenclatura de campos ou a saída esperada pelo analista.
Constar desta lista não significa que o código do projeto esteja incorporado ao Juntei; consulte
cada projeto para conhecer sua licença.

## Bases de analisadores mantidas pela Yamato Security { #parser-foundations-maintained-by-yamato-security }

| Área do Juntei | Analisador mantido | Upstream/base |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `mft`) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| Diário USN | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `usn`) | [Sootmark usn](https://github.com/Sootmark/usn) |
| `$LogFile` do NTFS | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `logfile`) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| Índices de diretórios (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crate `mft`, módulo `i30`) | Pesquisa sobre slack de índice creditada abaixo |
| `$Boot`, `$Secure:$SDS` do NTFS | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (crates `boot` e `secure`) | MS-DTYP da Microsoft e a pesquisa sobre NTFS creditada abaixo |
| SRUM, UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) e [ese](https://github.com/Sootmark/ese) |
| Navegadores web / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser), [sqlite](https://github.com/Sootmark/sqlite) e [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | Trabalho do Sootmark shell sobre arquivos compostos e Jump Lists |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| Imagens de disco VHDX (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) e [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic), expostos via [fuser](https://github.com/cberner/fuser) | MS-VHDX da Microsoft |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| Registro | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | Pesquisa sobre o formato do Registro e recuperação creditada abaixo |

## Ferramentas de referência e validação independente { #reference-tools-and-independent-validation }

- [Repositório WMI](artifacts/wmi-repository.md) — As descrições do formato e os resultados independentes orientaram a implementação e os testes do decodificador offline. [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- O [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper), da Hexastrike,
  forneceu o catálogo de verificações de persistência, a lista de permissões padrão, o snapshot do
  LOLBAS e o comportamento de referência para o comando nativo em Rust `persistence-hunter`. Sua
  licença MIT e seu aviso de copyright são mantidos em `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt`.
  O [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) original inspirou o projeto
  em Python; consulte os [agradecimentos do Persistence Hunter](persistence-hunter/acknowledgements.md)
  para conhecer a linhagem completa.

- [**Boreal**](https://github.com/vthib/boreal), de Vincent Thiberville, é o mecanismo Rust compatível com YARA compilado no comando `yara-scan` (MIT ou Apache-2.0; o aviso está em `THIRD_PARTY_NOTICES/crates.txt`).
- [**YARA Forge**](https://github.com/YARAHQ/yara-forge), mantido por Florian Roth na YARAHQ, seleciona os pacotes de regras Core, Extended e Full que o `yara-scan` baixa sob demanda. As regras continuam sendo obra de seus autores sob as próprias licenças; o Juntei salva a fonte baixada junto com cada conjunto de resultados.
- [**Sigma**](https://github.com/SigmaHQ/sigma), criado por Florian Roth e Thomas Patzke e mantido pela comunidade SigmaHQ, é o formato de regras de `parse-file iis --sigma` e `auto-parse --sigma`. As [regras de IIS](https://github.com/Yamato-Security/iis-sigma-rules) incluídas, compartilhadas com o Kumade, trazem regras de servidor web do SigmaHQ e trabalhos adaptados de BLuef0x27, OffSeq, Lars Ostmann e Axon Consulting Services. As [fontes das regras de IIS](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md) dão o crédito de cada uma. O [fork](https://github.com/Yamato-Security/sigma-rust) do [**sigma-rust**](https://github.com/jopohl/sigma-rust), de Johannes Pohl, mantido pela Yamato Security as avalia, incluindo as regras de correlação.
- O [**evtx**](https://github.com/omerbenamram/evtx), de Omer Ben-Amram, lê os logs de eventos de onde vêm os horários de alteração do `persistence-hunter` e os registros nos chunks que o `carve-evtx` recupera.

- A **especificação regf** e o **yarp** de Maxim Suhanov orientaram as estruturas do Registro, a
  reprodução de logs de transação e a recuperação de registros excluídos; o **dfir_ntfs**, também
  dele, foi a referência para registros INDX e para a recuperação (carving) em slack de índice.
- O **INDXRipper** de Harel Segev é mais uma referência para a recuperação de nomes de arquivo a
  partir do slack de índice.
- O **dfir_ntfs**, o **LogFileParser** de Joakim Schicht e o **ntfs-linker** da Stroz Friedberg
  orientaram a validação e a interpretação do `$LogFile`; o **go-ntfs** da Velocidex forneceu
  evidências de teste públicas de NTFS.
- Os projetos libyal de Joachim Metz — **libregf**, **libfsntfs**, **libscca**, **libfwsi**, **libesedb** e
  **libpff** — oferecem pesquisa detalhada sobre formatos e referências de análise independentes.
- O **dissect.esedb**, o **dissect.ntfs** e o **dissect.target** da Fox-IT forneceram interpretações
  independentes de SRUM, UAL, `$Secure:$SDS`, SAM e Defender usadas durante a validação.
- O **SIDR** da Stroz Friedberg e o `esedbexport` da libyal foram as leituras independentes do índice do
  Windows Search, com as notas **esedb-kb** da libyal sobre suas tabelas e o código-fonte do **Extensible Storage
  Engine** publicado pela Microsoft para o formato dos registros. O módulo **sqlite3** do Python e o plugin
  `search` do **dissect.target** da Fox-IT foram as leituras independentes da sua forma SQLite.
- O `fsstat` do **The Sleuth Kit** foi a referência para os setores de inicialização NTFS de volumes
  criados com `mkntfs`.
- Algumas das ferramentas de Eric Zimmerman estabeleceram nomes de campos e expectativas dos
  examinadores usados nas comparações.
- O **regipy**, o **python-registry**, o **Notatin** e o **artemis** forneceram implementações do
  Registro, testes ou interpretações de amostras.
- O **LnkParse3**, o **lnk_parser** e o **jumplist_parser** de AbdulRhmanAlfaifi, e o JLECmd forneceram
  comportamento independente de LNK/Jump Lists e casos de teste públicos.
- O **prefetch-forensic** da Security Ronin e o projeto **forensicnomicon** orientaram as observações
  de alto valor do Juntei sobre Prefetch/Amcache/ShimCache.
- O **defender-dump** e o dissect.target oferecem implementações separadas para entender as
  estruturas de quarentena do Defender e o comportamento de extração segura.
- O **wddh-parser**, da Orange Cyberdefense, descreveu o formato do histórico de detecções do Defender, e suas amostras
  vêm com os valores que o WMI informou para elas. O analisador `windefender_history` do Plaso e o artefato
  `Windows.Applications.DefenderHistory` do Velociraptor serviram de referências independentes.
- O **mplog_parser**, da Intrinsec, foi a referência para os logs de proteção do Defender, junto com as
  descrições das entradas feitas pela **CrowdStrike** e pelo **artefacts.help**; o DFIR Artifact Museum
  forneceu logs públicos.
- O **Plaso**, o **Chainsaw** e o **Velociraptor** forneceram comparações de analisadores, evidências
  de teste ou comportamento de referência orientado à coleta para vários artefatos.
- O **Hindsight**, da Obsidian Forensics, e as definições do **SQLiteHunter**, da Velocidex, serviram de
  referência para histórico, downloads, cookies e histórico de formulários de navegadores.
- O analisador `windows_timeline` do **Plaso**, a definição do **SQLiteHunter**, da Velocidex, para o
  ActivitiesCache e o plugin activitiescache do **dissect.target** serviram de referência para o banco de dados
  da Linha do tempo do Windows, com o Plaso e o dissect.database como leituras independentes; o DFIR Artifact
  Museum forneceu seus bancos de dados de teste públicos.
- O plugin `cam` do **dissect.target** e seu banco de dados de teste serviram de referência para os bancos de
  dados do Capability Access Manager.
- O analisador EventTranscript do **Plaso** e seu banco de dados de teste serviram de referência para os dados de
  diagnóstico (`EventTranscript.db`); o banco de dados de teste do Plaso está nos testes do Juntei.
- O analisador `windows_push_notification` do **Plaso** e a definição do serviço de notificações do
  **SQLiteHunter**, da Velocidex, com o artefato `Windows.Forensics.NotificationsDatabase` de Zane Gittins
  para o **Velociraptor**, serviram de referência para o banco de dados de notificações do Windows, com a
  documentação da Microsoft dos esquemas de toasts, blocos e selos; o banco de dados de teste do Plaso
  está nos testes do Juntei.
- O **dissect.database** da Fox-IT foi a leitura independente das contas do Active Directory no
  `ntds.dit`, com o leitor ESE do **impacket**, da Fortra, como segunda leitura da `link_table`. Os
  testes do dissect.database forneceram os bancos de dados do controlador de domínio do laboratório GOAD
  e do AD LDS.
- O **impacket** da Fortra (o seu módulo `dpapi` e o `secretsdump`) foi a leitura independente das chaves mestras do
  DPAPI, do CREDHIST, das credenciais, dos cofres, das chaves de Wi-Fi e do `DPAPI_SYSTEM`, com a documentação da
  Microsoft sobre o DPAPI e as estruturas do Gerenciador de Credenciais como referência para os formatos. A pesquisa
  publicada sobre a criptografia vinculada ao aplicativo do Chromium foi a referência para os seus flags de chave.
- A ferramenta `certlog` do **dissect.database**, da Fox-IT, e o banco de dados público de AC de William
  Billaud incluído nos testes do projeto, a
  [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/) da Microsoft e os leitores
  do banco de dados da AC do **Velociraptor** e do **artemis** serviram de referência para os bancos de dados de
  autoridades de certificação do AD CS; o dissect.database com o pacote **cryptography** do Python foi a leitura
  independente. A pesquisa *Certified Pre-Owned* da SpecterOps descreveu o abuso de modelos de certificado que
  as observações de identidade procuram.
- A pesquisa de **bohops** sobre a adulteração dos logs de uso do CLR do .NET serviu de referência para saber quando o
  runtime grava logs de uso e para a configuração `NGenAssemblyUsageLog`.
- O **CryptnetURLCacheParser** de AbdulRhman Alfaifi e a documentação da Microsoft sobre as estruturas do cache
  de URLs em `wincrypt.h` serviram de referência para o CryptnetUrlCache.
- O artigo de Andrew Rathbun no AboutDFIR e o **PCAParser** dele, a pesquisa da **Sygnia** e os analisadores de
  PCA do **Plaso** serviram de referência para os logs do Assistente de Compatibilidade de Programas; o DFIR
  Artifact Museum forneceu arquivos públicos.
- O analisador de transcrições do PowerShell do **Plaso** e as transcrições de teste dele em inglês e em alemão
  serviram de referência para as transcrições do PowerShell, junto com o código-fonte do PowerShell que as grava.
- Os analisadores de histórico de bash, zsh e fish do **Plaso** e os arquivos de teste deles serviram de referência
  para os históricos de shell, junto com o código-fonte do bash, zsh, fish, ksh93, CPython, libedit e Node.js, que
  os gravam e leem.
- O analisador do Firewall do Windows do **Plaso** e o log de teste dele serviram de referência para os logs do
  Firewall do Windows, junto com a documentação da Microsoft sobre os campos do log; o log de teste do plaso está nos
  testes do Juntei.
- A **Notepad-State-Library** (MIT) de ogmini e os posts do blog dele foram a referência para os arquivos de abas e
  janelas do Bloco de Notas do Windows 11, junto com o artigo *Exploring Windows Artifacts: Notepad Files* de
  AbdulRhman Alfaifi, o **notepad_parser** dele (MIT ou Apache-2.0) e o artefato `Windows.Forensics.NotepadParser`
  do **Velociraptor**. Arquivos de teste públicos da Notepad-State-Library e do notepad_parser estão
  nos testes do Juntei, e o notepad_parser foi uma leitura independente.
- O esquema do Agendador de Tarefas da Microsoft serviu de referência para os arquivos de tarefas agendadas; o DFIR
  Artifact Museum forneceu arquivos de tarefas públicos do Windows 10 e do Windows Server 2022. O formato de arquivo
  .JOB do [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
  da Microsoft serviu de referência para os arquivos `.job` do Agendador de Tarefas 1.0, com o analisador `winjob` do
  **Plaso** como segunda referência; o arquivo de teste `wintask.job` do Plaso está nos testes do Juntei.
- A documentação e o código-fonte do **Apache httpd**, do **Nginx** e do **Apache Tomcat** serviram de
  referência para os logs de acesso de servidores web, com o analisador de logs de acesso do Apache do **Plaso**
  como leitura independente; o arquivo de teste `apache_access.log` do Plaso e um log do Nginx do DFIR Artifact
  Museum estão nos testes do Juntei.
- O **rifiuti2**, de Abel Cheung, serviu de referência para os arquivos `$I` da Lixeira, junto com a
  documentação **dtformats** da libyal sobre o formato.
- O **DLEAPP**, de Alexis Brignoni, forneceu logs de laboratório do AnyDesk com os resultados esperados e com as
  codificações e os relógios medidos. Os analisadores de TeamViewer e os arquivos de teste do **Plaso**, o artigo
  *Legitimate RATs* da Synacktiv, com os trechos dos logs do seu laboratório no DFIR Artifact Museum, e os plugins
  de acesso remoto do **dissect.target** da Fox-IT serviram de referência para os logs do AnyDesk, TeamViewer,
  Splashtop e RustDesk. A análise do JPCERT/CC e da Trend Micro apresentada no JSAC 2023 sobre ferramentas
  legítimas abusadas em ataques de ransomware mostrou o log de comandos do Atera em um computador japonês.
- O **BitsParser** da Mandiant (Apache-2.0) e o **bits_parser** da ANSSI (MIT) serviram de referência para os
  registros de trabalhos e de arquivos das filas do BITS. O BitsParser também serviu como leitura independente do
  `qmgr.db`, e o **dissect.esedb** da Fox-IT leu as linhas para uma segunda decodificação, escrita para a comparação.
- O **bmc-tools** da ANSSI e seu boletim do CERT-FR sobre o formato, o **RdpCacheStitcher** do BSI, o artefato
  RDPCache do **Velociraptor** e o plugin de cache RDP do **dissect.target** serviram de referência para os caches
  de bitmaps do RDP, junto com o cache persistente de bitmaps e o decodificador de RLE intercalado do **FreeRDP**.
- A documentação do formato do cache de miniaturas do Windows Explorer na **libwtcdb**, de Joachim Metz, o
  **Thumbcache Viewer**, de Eric Kutcher, e o **dissect.thumbcache** da Fox-IT serviram de referência para os caches
  de miniaturas, e o dissect.thumbcache serviu como leitura independente. A pesquisa de Yogesh Khatri, publicada no
  seu artefato ThumbCache do **Velociraptor**, descreveu os identificadores de arquivos fora dos discos do próprio
  computador. O DFIR Artifact Museum forneceu caches públicos do Windows 10 e 11, e os Greendale specimens da
  dfirlabs forneceram caches do Windows 7 com o seu índice do Windows Search.

## Especificações e pesquisas { #specifications-and-research }

Agradecemos à Microsoft por publicar as Open Specifications para Shell Links, Compound Binary Files,
protocolos NTFS/SAM, estruturas de Registro/serviços/tarefas, o Remote Desktop Protocol e a documentação de
APIs. Agradecemos também aos autores das pesquisas forenses sobre AppCompatCache, Amcache, SRUM, Prefetch,
Registro e NTFS que tornaram esses artefatos compreensíveis para os profissionais da área.

A análise de Política de Grupo segue as especificações
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/),
[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/),
[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/),
[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/) e
[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/) da Microsoft.

## Evidências de teste { #test-evidence }

As evidências públicas do
[DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum) de Andrew Rathbun, do NIST CFReDS, do Plaso,
do rifiuti2, do Regipy, do Artemis, do wddh-parser da Orange Cyberdefense, de repositórios de teste de analisadores e de outras coleções devidamente
licenciadas tornam possíveis os testes de regressão com dados reais do Windows. O Juntei mantém notas
de atribuição/licença ao lado dos arquivos de teste incluídos. O banco de dados do controlador de domínio vem de
[The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/), de James Smith,
que o DFIR Artifact Museum redistribui com a permissão dele.

## Colaboradores { #contributors }

Agradecemos a todos os colaboradores, revisores e relatores de problemas do Juntei e dos analisadores
da Yamato Security, e aos usuários que forneceram casos-limite. Os colaboradores atuais são listados
pelo GitHub na [página de colaboradores do Juntei](https://github.com/Yamato-Security/juntei/graphs/contributors).

## Licença { #license }

O Juntei é distribuído sob a
[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
(RPL-1.5), com copyright da Shirofune Security Co., Ltd. Seu código-fonte foi publicado sob a
AGPLv3 antes da versão 1.0.0. As licenças dos crates e de outros códigos e dados de terceiros com
os quais ele é construído estão em
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES).
