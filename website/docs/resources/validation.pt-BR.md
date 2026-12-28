# Validação dos analisadores { #parser-validation }

Os crates de analisadores mantidos pelo Juntei são testados com evidências públicas e implementações
independentes. Essas comparações ajudam a detectar regressões e diferenças de interpretação; elas
não tornam nenhum analisador infalível. Preserve as evidências de origem, analise os campos de problemas ou
danos de cada registro e valide as constatações relevantes com outro artefato ou outra implementação.

As declarações abaixo preservam as informações de validação que antes ficavam no README principal
do Juntei. Consulte os repositórios dos analisadores indicados para conhecer as fixtures de teste e os detalhes de implementação atuais.

## Amcache { #amcache }

O Juntei usa o [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser), um
fork sob Apache-2.0 do
[amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) da Security Ronin. Sua
[documentação de saída](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)
define todos os campos de executáveis, dispositivos, constatações e resumo.

## Trabalhos do BITS { #bits-jobs }

O `parse-ese bits` lê o `qmgr.db` com o leitor ESE do
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) e decodifica por conta própria os
registros de trabalhos e de arquivos, que a Microsoft não documenta. Não havia nenhuma fila pública disponível,
então os testes usam uma fila real do Windows 11 (build 26300) com 16 trabalhos criados para esse fim em um
computador de laboratório, com os dados sensíveis removidos. Para esses trabalhos, 568 valores conferiram com o
que o Windows informou logo depois que o BITS carregou a fila copiada (`Get-BitsTransfer -AllUsers` e
`bitsadmin /info /verbose`): nomes, descrições, tipos, estados, prioridades, proprietários com seus níveis de
integridade, linhas de comando e flags de notificação, os três horários do trabalho, proxies, flags de ACL,
erros, configurações de nova tentativa, políticas de transferência, métodos HTTP, arquivos de resposta e, de cada
arquivo, a URL, o caminho local, o tamanho e os bytes transferidos. Uma decodificação independente em Python, que
lê as linhas com o `dissect.esedb` da Fox-IT, obteve os mesmos 58 registros com todos os 2.552 valores,
incluindo os registros recuperados por carving. O
[BitsParser](https://github.com/fireeye/BitsParser) da Mandiant leu os mesmos nomes, descrições, estados,
prioridades, proprietários, comandos de notificação, horários de criação, caminhos, URLs e tamanhos até onde
seu layout alcança; ele não lê trabalhos nem arquivos de upload, nem os horários de um trabalho que contém um
erro, e o seu `ModifiedTime` é outro horário guardado no trabalho, e não o horário de modificação que o Windows
informa.

Uma fila suja criada com o próprio ESE do Windows (alterações confirmadas, uma remoção e uma transação aberta) é
lida com o log reproduzido da mesma forma que o `esentutl /r` do Windows a recupera: os mesmos 15 trabalhos e
18 arquivos. Uma cópia suja real, não publicada porque não foi possível remover os dados sensíveis do seu log,
deu as mesmas linhas que a recuperação feita pelo Windows. O
[bits_parser](https://github.com/ANSSI-FR/bits_parser) da ANSSI lê as filas `qmgr0.dat` e `qmgr1.dat` do
Windows Vista ao 8.1, que o Juntei ainda não lê: não havia nenhuma amostra pública delas para validar um leitor
com o mesmo rigor.

## Banco de dados da autoridade de certificação do AD CS { #ad-cs-certification-authority-database }

O `parse-ese certlog` lê o banco de dados da AC com o leitor ESE do
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) e decodifica os certificados com um leitor
próprio da sua codificação DER. Ele foi comparado com uma leitura independente: o leitor ESE do
`dissect.database` para as linhas, o pacote `cryptography` do Python e o `pyasn1` para os certificados e as
extensões da Microsoft, e as regras documentadas para os nomes, os códigos e as observações de identidade. No
banco de dados público de uma AC do Windows Server 2019 que vem dos testes do dissect.database, todos os 528
campos das suas 11 solicitações coincidiram. Um banco de dados sintético, gravado pelo próprio ESE do
Windows 11 no mesmo layout, foi deixado sujo com seus logs de transação: a reprodução em memória do Juntei
gerou os mesmos 16 registros que a cópia recuperada com `esentutl /r`, e todos os 768 campos coincidiram com a
leitura independente dessa cópia (para isso, o dissect.database passou a ler a compressão LZ4 do ESE do
Windows 11 com o decodificador do `dissect.util`). Os números de série, os hashes e a validade que a AC
armazena coincidiram com os certificados nos dois bancos de dados.

## CryptnetUrlCache { #cryptneturlcache }

O `parse-file cryptnet-url-cache` lê os arquivos por conta própria, seguindo as estruturas que a Microsoft
documenta em `wincrypt.h`. Nenhuma coleção pública tem esses arquivos, então os testes usam caches sintéticos.
O [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser) de AbdulRhman Alfaifi
lê os mesmos valores de URL, horário da última sincronização, horário Last-Modified, tamanho do conteúdo, ETag e
MD5 do arquivo Content em todas as entradas que consegue ler. O layout também foi conferido com caches reais que
não são públicos.

## DPAPI { #dpapi }

O `parse-dpapi` lê os arquivos e faz a criptografia por conta própria, com os crates do RustCrypto para os hashes e
as cifras e o `num-bigint` para a etapa RSA das chaves de backup do domínio (o crate `rsa` foi evitado por causa do
seu aviso de segurança em aberto sobre um ataque de temporização, RUSTSEC-2023-0071). Cada segredo foi comparado com
o impacket 0.13.1, da Fortra: o seu módulo `dpapi` para chaves mestras, CREDHIST, credenciais, cofres e chaves de
Wi-Fi, e o `secretsdump` para o `DPAPI_SYSTEM` dos hives `SYSTEM` e `SECURITY`, com as etapas das chaves de
navegador vinculadas ao aplicativo (AES-GCM e ChaCha20-Poly1305) feitas separadamente com o pycryptodome. A
comparação apenas executou o impacket; nada do seu código está no Juntei.

| Arquivos de teste | Material de chaves | Segredos comparados | Diferentes |
|---|---|---:|---:|
| Coleta sintética (`synthetic/C`) | Senha local, dois hashes NT, `DPAPI_SYSTEM` dos hives | 29, e os dois valores de `DPAPI_SYSTEM` | 0 |
| Contas de domínio sintéticas (`synthetic/C/Users`) | Chave de backup do domínio (`.pvk`) | 3 | 0 |
| Conta do Windows 11 26H2 após uma alteração de senha (`lab/after`) | A nova senha, com a cadeia do CREDHIST | 15 | 0 |
| A mesma conta antes da alteração (`lab/before`) | A senha antiga | 1 | 0 |

Os segredos sintéticos são todos os da coleta, exceto uma chave de Wi-Fi armazenada em texto claro. Eles incluem uma
chave mestra no estilo do Windows Vista com HMAC-SHA-1 e 3DES, chaves abertas somente pelo CREDHIST, as duas formas
do hash NT de contas de domínio e as chaves de máquina e de usuário do SYSTEM sob o `DPAPI_SYSTEM` atual e o antigo.
No computador do laboratório, uma execução com os seus próprios hives `SYSTEM` e `SECURITY` e as suas chaves de
máquina também abriu uma credencial de tarefa agendada que o Windows armazenou para a conta, uma chave de Wi-Fi
protegida com a chave de máquina e chaves de navegador vinculadas ao aplicativo cujas duas camadas do DPAPI o
Windows gravou, como SYSTEM e como a conta, em torno de conteúdos criados para o teste (flags 1, 2 e 3 e uma chave
simples): o impacket forneceu os mesmos 24 segredos. Esses arquivos contêm as chaves do computador e não são
publicados. Os testes do Juntei também verificam que nenhum segredo chega à saída CSV, JSON ou JSONL, ao resumo, ao
log ou à super linha do tempo sem `--reveal`, e que arquivos danificados e truncados são informados sem interromper
a execução. Os detalhes e as somas de verificação estão em `test_files/dpapi/README.md`.

## Tabela Mestre de Arquivos { #master-file-table }

O crate mft do [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) é um fork mantido do crate
[mft](https://github.com/omerbenamram/mft) de Omer Ben-Amram. Em oito arquivos `$MFT` — a amostra do
crate, o caso de invasão do NIST e seis arquivos do DFIR Artifact Museum —, 1.048.733 linhas e colunas CSV
coincidiram, na mesma ordem, com as de um analisador de referência. As comparações abrangeram a saída padrão, `--all-times`,
`--short-names` e `--cutoff`; a apresentação dos carimbos de data/hora foi a diferença intencional.

## Log de transações NTFS ($LogFile) { #ntfs-transaction-log-logfile }

O crate logfile do [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) é mantido a partir do
[Sootmark ntfslog](https://github.com/Sootmark/ntfslog). Sua validação abrange seis logs completos do DFIR
Artifact Museum, fixtures públicas das versões 1.1 e 2.0, metadados de redo/undo decodificados e gravações
do diário comparadas com dados NTFS analisados de forma independente. Consulte o repositório do analisador para ver a
cobertura detalhada e as diferenças conhecidas.

O Juntei adiciona testes de CLI que comparam cada campo CSV com o JSON e o JSONL no volume de teste público do go-ntfs
(2.129 registros), verificam os dados de redo/undo separados e os comprimentos dos payloads brutos, testam logs danificados,
recusam a sobrescrita de evidências e impedem que os caminhos atuais do MFT sigam números de registro reutilizados.
Os casos de regressão distinguem os registros do MFT afetados do atributo aberto pelo qual eles são gravados,
verificam os metadados planos de entradas de diretório/atributos de dados e impedem o pareamento de MFT entre volumes.
Os testes de `auto-parse` com vários volumes abrangem arquivos CSV separados e um único arquivo JSONL com procedência.

O comando também foi verificado em seis logs do Windows coletados de forma privada: todos os 708.465 registros CSV
exportados coincidiram campo a campo com o JSONL, e as exportações de `auto-parse` por host mantiveram as mesmas contagens
de registros. As evidências de origem não são distribuídas com o repositório. Essas verificações confirmam a consistência
da saída, não que toda transação registrada represente uma ação do usuário concluída.

## Transcrições do PowerShell { #powershell-transcripts }

O `parse-file powershell-transcript` lê os arquivos por conta própria. As transcrições do Windows PowerShell 5.1 do
plaso, em inglês e em alemão, dão os valores do cabeçalho, os comandos e a saída que os testes do plaso esperam. As
transcrições que o PowerShell 7.6.6 gravou (interativa com cabeçalhos de invocação, uma execução com `-Command`, um
cabeçalho mínimo com uma sessão anexada, uma sessão cujo processo foi encerrado à força e transcrição por política) são
lidas sessão por sessão.

## Históricos de shells Unix e REPLs { #unix-shell-and-repl-histories }

O `parse-file shell-history` lê os arquivos por conta própria, seguindo o código de cada programa que os grava e os
lê: bash 5.3, zsh, fish, ksh93, CPython 3.14, libedit e Node.js 22 e 24. As amostras de bash, zsh e fish do plaso
dão as entradas e os horários que os testes do plaso esperam. O bash, o zsh, o fish, o ksh93, o Python, a libedit e
o Node.js gravaram históricos para os testes, e cada programa leu o seu arquivo de volta com os mesmos comandos e
horários que o Juntei: `history -r` (bash, com `HISTTIMEFORMAT`), `fc -R` (zsh), `history` (fish), `hist -l`
(ksh93), `read_history_file` (o novo REPL do Python), `read_history()` (libedit) e `setupHistory()` (Node.js 24).
Uma leitura separada de cada arquivo de teste em Python dá as mesmas linhas, tanto em CSV quanto em JSON.

## Prefetch { #prefetch }

O [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) é um fork mantido do
[frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) da ForensicRS. Sua saída decodificada foi
comparada com a [libscca](https://github.com/libyal/libscca), a implementação independente de Prefetch
da libyal.

## Logs do Assistente de Compatibilidade de Programas { #program-compatibility-assistant-logs }

O `parse-file pca` lê os arquivos por conta própria. Nos arquivos do Windows 11 22H2 do DFIRArtifactMuseum,
todas as 231 linhas do [PCAParser](https://github.com/AndrewRathbun/PCAParser) de Andrew Rathbun coincidem
campo a campo, e os arquivos de teste do plaso dão os valores que os analisadores de PCA do plaso esperam.

## Logs de uso do CLR do .NET { #net-clr-usage-logs }

O `parse-file clr-usage-logs` lê os logs por conta própria. Uma leitura independente, escrita em Python para a
comparação e sem nenhum código em comum com o Juntei (o módulo `csv` do Python para os valores e expressões regulares
para os três formatos de linha do runtime), encontra o mesmo valor em todas as colunas dos 31 logs do conjunto de
teste, tanto na saída CSV quanto na JSON e na JSONL, e relata problemas exatamente nos logs em que o Juntei relata
problemas. Os logs são 19 que o `clr.dll` 4.8.10011.0 gravou em uma VM de laboratório com o Windows 11 versão 26H2
(ARM64) para programas de teste e o Windows PowerShell, executados como um usuário, SYSTEM, LocalService e
NetworkService nos runtimes x64, x86 e ARM64, e 12 logs sintéticos: vazio, preenchido com NUL, cortado, com
preenchimento, UTF-16 e UTF-8 com marca de ordem de bytes, quebras de linha LF, bytes que não são UTF-8, uma linha de
60.000 caracteres, linhas malformadas, arquiteturas misturadas e a pasta de um aplicativo empacotado. As execuções na
VM também estabeleceram quando o runtime grava um log: apenas em um encerramento normal, no máximo uma vez em 24
horas, substituindo o arquivo, nunca acima de 32 KiB e, nesse build, apenas com
`AllowPotentiallyInsecureAutoNgenBehaviors` definido.

## Diário USN { #usn-journal }

O crate usn do [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) é um fork mantido
do [Sootmark usn](https://github.com/Sootmark/usn). Em seis diários reais, os caminhos das pastas pai que o Juntei
reconstrói levando em conta o tempo coincidiram com os de um analisador independente sempre que esse analisador resolveu um caminho. O Juntei
também resolveu 4.321 registros que a comparação deixou sem resolução. Seu carver não produziu nenhum registro
falso nos testes com 880 MB de dados do `$MFT`.

## Índices de diretórios ($I30) { #directory-indexes-i30 }

O módulo `i30` do crate mft do [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) lê os registros INDX
e seu slack. Em dois fluxos `$I30` de um volume criado com o ntfs-3g (o
`test_files/i30/` do Juntei) e em três amostras públicas de `$I30` gravadas pelo Windows, suas entradas em uso e no
slack coincidiram com as do [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs) de Maxim Suhanov, com os
mesmos nomes e horários. Quando o dfir_ntfs relata uma referência ao pai acima de 32 bits (bytes que sobrescreveram
o pai), o Juntei deixa o pai vazio.

## Setor de inicialização ($Boot) { #boot-sector-boot }

O crate boot do [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) é de autoria própria da Yamato
Security. Nos cinco arquivos `$Boot` públicos do DFIR Artifact Museum (Windows 10, 11 e
Server 2012 R2), todos os campos coincidiram com os de um analisador de referência. Em volumes criados com `mkntfs`, com setores de 512,
1.024 e 4.096 bytes e clusters de 4 KiB a 64 KiB, os tamanhos, os clusters do `$MFT` e do `$MFTMirr`
e os números de série coincidiram com o `fsstat` do The Sleuth Kit. O `$Boot` do Windows 11 do Museum
tem o número de série do volume registrado pelo arquivo LNK do mesmo host, e os cinco arquivos têm o
mesmo código de inicialização.

## Descritores de segurança ($Secure:$SDS) { #security-descriptors-securesds }

O crate secure do [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) é de autoria própria da Yamato
Security. Nos cinco fluxos `$SDS` do Museum (7.808 descritores, 60.781 ACEs), os
IDs de segurança, hashes, deslocamentos, proprietários, grupos, flags de controle e contagens de ACEs coincidiram com os de um analisador
de referência, e o tipo, os flags, a máscara, o SID e os tipos de objeto de cada ACE coincidiram com o `dissect.ntfs`. Cada
hash registrado é o do seu descritor, cada cópia espelhada coincide com sua entrada, e todo descritor tem
SDDL, incluindo as condições de suas 3.384 ACEs de callback.

## SRUM { #srum }

O [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) se baseia nos crates
[ese](https://github.com/Sootmark/ese) e [srum](https://github.com/Sootmark/srum) do Sootmark. Em
11 bancos de dados reais, todas as colunas das 45.255 entradas emitidas coincidiram com uma decodificação independente dos
valores expostos pelo `dissect.esedb`.

## Registro de acesso do usuário { #user-access-logging }

O `parse-ese ual` lê os bancos de dados do UAL com o mesmo leitor ESE. Em 16 bancos de dados reais (308 linhas,
145 delas linhas de clientes), todos os valores coincidiram com uma decodificação independente dos valores expostos
pelo `dissect.esedb`. Em todas as linhas de clientes, o primeiro dia com contagem foi o dia UTC de `InsertDate`,
o último, o dia UTC de `LastAccess`, e as contagens somavam `TotalAccesses`.

## Contas do Active Directory { #active-directory-accounts }

O `parse-ese ntds` lê o `ntds.dit` com o mesmo leitor ESE e a mesma reprodução dos logs de transação que o
`gpo-analysis`. Todas as colunas exportadas de todas as entidades de segurança (todas, exceto `SourceFile` e
`Problems`) foram comparadas com uma leitura independente: o dissect.database 1.1 da Fox-IT para os objetos e seus
atributos, e o leitor ESE do dissect para as linhas da `link_table`, que o leitor ESE do impacket (0.13.1) leu da
mesma forma, linha por linha. O próprio script de comparação decodificou, a partir das especificações da
Microsoft, os metadados das associações a grupos, os metadados de replicação das exclusões, os horários
LargeInteger e os flags de conta e de grupo.

| Banco de dados | Entidades de segurança | Valores comparados | Diferentes |
|---|---:|---:|---:|
| Controlador de domínio do DFIR Artifact Museum, como está (`--no-log-replay`) | 97 | 4.365 | 0 |
| O mesmo, com os logs reproduzidos (o dissect lendo a cópia gravada pelo `ese-recover`) | 97 | 4.365 | 0 |
| Controlador de domínio do GOAD (testes do dissect.database) | 183 | 8.235 | 0 |
| Amostra `fve` do dissect.database | 93 | 4.185 | 0 |
| Amostra `large` do dissect.database | 41.346 | 1.860.570 | 0 |

Os dois leitores ESE concordaram em todas as linhas da `link_table` (84, 137, 90 e 29.063 linhas). O banco de
dados do GOAD tem uma associação a grupo removida: os metadados do valor datam a remoção do mesmo segundo que o seu
`link_deltime`. Nenhuma das amostras contém delegação restrita ou baseada em recursos, conta de serviço
gerenciada de grupo, conta com data de expiração ou associação desativada, por isso testes de unidade cobrem esses casos
com valores sintéticos. Os testes também verificam que nenhum valor de um atributo secreto (hashes de senha,
credenciais suplementares, valores secretos de relações de confiança e da LSA, a PEK) chega a algum formato de
saída. Um banco de dados do AD LDS é informado e não é lido, e cópias truncadas e danificadas mantêm o que é
legível. Os detalhes e as somas de verificação estão em `test_files/ntds/README.md`.

## Navegadores web { #web-browsers }

O [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) é um fork mantido dos crates browser,
sqlite e plist do Sootmark, escolhido após compará-lo com outra biblioteca Rust e com o Plaso, o Velociraptor
(SQLiteHunter) e o Hindsight nos mesmos bancos de dados. O `parse-sqlite browser` foi comparado com a biblioteca
`sqlite3` lendo uma cópia de cada banco de dados com seu arquivo `-wal`, em 38 bancos de dados públicos: os arquivos
de teste do Plaso (Chrome 8 a 68, Firefox 2 a 118), perfis criados pelo Chromium 150 e pelo Firefox 140, e os bancos
de dados de teste de histórico de formulários do ys-browser-parser. Todas as 293 visitas, 21 downloads, 692 cookies
e 41 entradas de formulários coincidiram. Entradas excluídas só foram recuperadas onde entradas haviam sido
excluídas: as duas páginas e as duas visitas excluídas do histórico do Firefox 140, com seus horários, URLs e
títulos, e as entradas de formulários excluídas dos bancos de dados de teste.

## Linha do tempo do Windows { #windows-timeline }

O `parse-sqlite activities-cache` lê o `ActivitiesCache.db` com o leitor SQLite do
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), aplicando o arquivo `-wal`. Ele foi
comparado nos três bancos de dados públicos do DFIR Artifact Museum (dois do Windows 10 e um do Windows 11, cujas
tabelas estão todas no arquivo `-wal`) e em bancos de dados sintéticos:

- com a biblioteca `sqlite3` do Python lendo uma cópia de cada banco de dados com seu arquivo `-wal`, e os campos
  decodificados separadamente: todos os 2.637 valores das 84 atividades coincidiram, assim como todos os 285
  valores dos registros sintéticos;
- com o leitor próprio de SQLite e WAL do `dissect.database`: todos os 1.255 valores comparados coincidiram;
- com o analisador `windows_timeline` do Plaso: seus 33 eventos de aplicativo em uso têm os mesmos horários de
  início, aplicativos e durações, e seus 44 outros eventos, os mesmos horários de início, nomes de exibição e
  descrições (lidos de cópias sem as atividades de configurações, cujas cargas úteis em base64 interrompem a
  consulta do Plaso).

Todo estado confirmado dos arquivos `-wal` dos bancos de dados do museu (57 e 146 commits) também foi lido com o
`sqlite3`: nenhuma atividade foi excluída neles, e o Juntei não recupera nenhuma. As versões mais antigas de linhas
que os logs guardam são estados anteriores de atividades que ainda estão na tabela. No banco de dados sintético, a
atividade excluída e a operação enviada são as duas linhas que o Juntei recupera.

## Capability Access Manager { #capability-access-manager }

O `parse-sqlite capability-access` lê o `CapabilityAccessManager.db` e o `CapabilityConsentStorage.db` com o leitor
SQLite do [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), aplicando os arquivos `-wal`.
Não foi encontrado nenhum banco de dados público com uma licença que permita incluí-lo no repositório, então o
significado das linhas foi verificado em uma VM de laboratório com Windows 11 (build 26300): a localização foi usada
pelo PowerShell e por um programa de teste, como usuário e como SYSTEM, enquanto scripts registravam os horários.
Cada uso gerou uma linha quando terminou, com horários de início e fim a menos de 0,05 segundo dos registrados; as
strings de `FileID` são `0000` seguido do SHA-1 dos arquivos dos programas (conferido com `sha1sum`); as 14
configurações correspondem ao `Value` das chaves `ConsentStore` do Registro (1 `Allow`, 2 `Deny`, 3 `Prompt`).

- A biblioteca `sqlite3` do Python, lendo uma cópia de cada banco de dados com seu arquivo `-wal`, com os valores
  das tabelas de consulta, os horários, o SHA-1 e os nomes das configurações decodificados separadamente: todos os
  434 valores dos 44 registros atuais dos bancos de dados de teste coincidiram, assim como todos os valores de
  quatro cópias dos próprios bancos de dados da VM feitas durante o teste (até 89 registros cada).
- Todo estado confirmado de cada arquivo `-wal` foi lido com o `sqlite3`: as linhas excluídas que o Juntei recupera
  de frames do `-wal` estão em um estado anterior e não no último, e a linha sem commit não está em nenhum.
- O teste do plugin `cam` do dissect.target e seu banco de dados de teste (usados localmente, fora do repositório):
  o mesmo uso do microfone pelo Edge, o mesmo uso pelo Gravador de Som e a mesma linha de identidade, e todos os 38
  valores das suas três linhas atuais.

## Dados de diagnóstico { #diagnostic-data }

O `parse-sqlite event-transcript` lê o `EventTranscript.db` com o mesmo leitor SQLite. Ele foi comparado no banco de
dados público do Plaso (Windows 10, 2.526 eventos), no banco de dados de uma VM de laboratório com Windows 11 (22
eventos, com seu arquivo `-wal`) e em bancos de dados sintéticos:

- com o teste do Plaso: 2.526 eventos, e o nome, o hash, o horário, as palavras-chave, os binários que o
  registraram, o produtor, o grupo de provedores, o tamanho da carga útil, o iKey e a versão do primeiro evento;
- com a biblioteca `sqlite3` do Python lendo uma cópia de cada banco de dados com seu arquivo `-wal`, e os horários,
  os valores das tabelas de consulta, as tags e as cargas úteis decodificados separadamente: todos os 50.860 valores
  dos 2.543 eventos atuais dos bancos de dados de teste coincidiram, assim como todos os 440 valores dos 22 eventos
  da VM;
- todo estado confirmado do arquivo `-wal` do banco de dados sintético foi lido com o `sqlite3`: o evento excluído
  que o Juntei recupera de um frame do `-wal` está em um estado anterior e não no último, e o evento sem commit não
  está em nenhum.

No banco de dados do Plaso, o `timestamp` de cada evento é o `time` da sua carga útil. Na VM de laboratório, os
horários dos eventos estavam 4 dias e 10 horas atrás do relógio do sistema, com a mesma diferença em todos os
eventos; o `AggregationStartTime` da carga útil de um `AppInteractivitySummary` mostrava o relógio do sistema.

## Notificações do Windows { #windows-notifications }

O `parse-sqlite notifications` lê o `wpndatabase.db` com o leitor SQLite do
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), aplicando o arquivo `-wal`. Ele foi
comparado no banco de dados público do Windows 10 do Plaso e em bancos de dados criados para os testes: dois que
reproduzem o que o Windows 11 build 26300 armazenou em uma VM de laboratório para toasts fictícios disparados pelo
PowerShell com três IDs de aplicativo (um com todas as alterações ainda no arquivo `-wal`, outro após a condensação,
remoções e um checkpoint), e bancos de dados sintéticos com todos os tipos de notificação, valores incomuns e cargas
úteis danificadas.

- Um script Python que não compartilha código com o Juntei leu uma cópia de cada banco de dados com a biblioteca
  `sqlite3` do Python, converteu os horários por conta própria e leu as cargas úteis com o ElementTree: todos os
  1.566 valores dos 122 registros ativos coincidiram, exceto um, uma entidade definida pela declaração de tipo de
  documento de uma carga útil sintética, que o ElementTree expande e o Juntei mantém como escrita. Em quatro cópias
  do próprio banco de dados da VM de laboratório, com notificações reais de outros aplicativos (não publicadas), de
  263 a 274 registros e até 2.724 valores em cada uma coincidiram.
- Todo estado confirmado de cada arquivo `-wal` foi lido com o `sqlite3`: cada notificação excluída que o Juntei
  recupera sem problemas é uma linha de um estado anterior, com o mesmo ID, tipo, ordem, tag, horário de chegada e
  carga útil (2 de 2 e 33 de 34 nas duas reproduções, 77 de 79 em uma cópia da VM). As demais são formas que cabem
  em uma linha mas não contêm um horário válido, e isso é indicado em `Problems`.
- Os valores de teste do Plaso para o seu banco de dados (o primeiro manipulador e o primeiro toast, com seus
  horários) são iguais.
- Na VM de laboratório, o horário de chegada de cada toast ficou entre os horários que o script registrou antes e
  depois de dispará-lo, a expiração foi a que o script definiu (ou, sem ela, três dias depois), o horário de
  inicialização coincidiu com o informado pelo WMI e o horário de criação de um manipulador coincidiu com o primeiro
  toast do aplicativo.

## Internet Explorer e Edge legado (WebCache) { #internet-explorer-and-legacy-edge-webcache }

O `parse-ese webcache` lê o `WebCacheV01.dat` com o
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser). Ele foi comparado com o leitor ESE do
`dissect.database` nos dois bancos de dados WebCache públicos do Plaso: um do Internet Explorer 11 e um sujo do
Windows 10 com o histórico, os downloads e os cookies do Edge legado. Todas as 4.156 linhas coincidiram, valor por
valor: 44 contêineres, 182 entradas de histórico, 6 downloads, 170 cookies e 3.754 outras entradas. A comparação
decodificou os registros de download por conta própria. Os registros que os bancos de dados marcam como excluídos
ficaram de fora de ambos.

## Índice do Windows Search { #windows-search-index }

O `parse-ese windows-search` lê o `Windows.edb` com o leitor ESE do
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). Ele foi comparado com o `esedbexport` da
libyal e com o SIDR da Stroz Friedberg em três índices públicos, todos deixados sujos: o índice do Windows 7 do
Plaso (`SystemIndex_0A`) e os índices do Windows 10 e do Windows 11 do DFIR Artifact Museum
(`SystemIndex_PropertyStore`, revisões 110 e 200 do formato ESE). Todos os caminhos, proprietários, tipos, nomes
de computador, tamanhos e horários coincidiram: 6.691 valores do repositório de propriedades do Windows 11 em
relação ao `esedbexport`, 6.332 do Windows 10 em relação ao SIDR, e as strings do Windows 7 em suas três
codificações em relação ao `esedbexport`. Parte do índice do Windows 10 está apenas em páginas folha que suas
páginas de ramo não alcançam; as duas ferramentas as leem, e o Juntei também. Uma coluna do coletor difere por
design: o ESE marca `Priority` como NULL assim que um item é rastreado, o que as duas ferramentas imprimem a
partir dos bytes que restam no registro.

O `parse-sqlite windows-search` lê o índice SQLite do Windows 11 22H2 e posteriores com o leitor SQLite do
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser). No par 22H2 do DFIR Artifact Museum,
ele foi comparado com o módulo `sqlite3` do Python, que precisa da collation linguística do coletor registrada para
abrir o `Windows-gather.db`, e com uma decodificação independente de cada valor pelo tipo variante que sua linha de
metadados nomeia. Todos os 572 itens coincidiram, com todos os 20.646 valores de propriedades e as 572 linhas do
coletor: 13.536 valores CSV e 25.954 valores JSON. O plugin `search` do dissect.target da Fox-IT, que lê apenas o
`Windows.db`, concordou em 3.736 caminhos, tamanhos, tipos, resumos e horários (dentro dos 2 microssegundos que sua
conversão de ponto flutuante perde). Seu próprio leitor SQLite ignora os 227 valores armazenados em células
interiores da árvore B, que o SQLite e o Juntei leem. Um par sintético cujas linhas mais recentes estão apenas em
seus logs de escrita antecipada foi lido como o SQLite o lê, sem alteração em nenhum arquivo.

## Outlook { #outlook }

O `parse-file outlook` lê arquivos PST, OST, `.msg` e `.oft` com o
[ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser), cujo leitor de PST e OST é um fork do
[outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) da Microsoft e cujo leitor de `.msg` foi escrito a partir
das especificações abertas da Microsoft.

- **PST e OST**: 66 arquivos PST e OST públicos (Apache Tika, artemis, os exemplos do Aspose.Email, o DFIR Artifact
  Museum, Enron, os exemplos do GroupDocs, java-libpst, os dados de teste da libyal, outlook-pst-rs e pst-extractor)
  foram comparados com a libpff, propriedade por propriedade: cada propriedade de cada repositório, pasta, mensagem,
  destinatário e anexo, e os dados de cada anexo. 324.175 valores foram iguais e nenhum diferiu sem explicação. Os
  demais são o que só o ys-outlook-parser lê (15.846 valores de mensagens, destinatários e anexos em que a libpff
  falha, e de um repositório que ela não consegue abrir; 8.223 de itens ocultos), células de destinatários que a libpff
  dá como vazias ou zero embora suas linhas digam que estão ausentes (49.077), IDs de entrada e tipos de pastas
  calculados como o MAPI faz (2.004), e objetos e mensagens incorporadas que a libpff dá como seus dados brutos (480).
  Nenhum dos dois leitores consegue ler dois dos arquivos.
- **`.msg` e `.oft`**: 214 arquivos públicos, com 2.404 mensagens, destinatários e anexos e 41.002 propriedades, foram
  comparados com o extract-msg: 110.114 valores foram iguais, e cada uma das 791 diferenças tem explicação: 601 são
  erros do extract-msg com horários, 35 vêm de arquivos ANSI que ele decodifica na página de código errada, e as demais
  são o que ele omite ou acrescenta.
- **Entrada danificada**: mais de 260.000 arquivos `.msg` mutados e 160.000 PSTs mutados, além de arquivos criados de
  propósito, foram lidos sem travamento, sem congelamento e sem uso ilimitado de memória.

## Atalhos LNK { #lnk-shortcuts }

O [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) é um fork mantido do crate
[shell](https://github.com/Sootmark/shell) do Sootmark. Ele foi comparado em 1.118 atalhos
públicos. Das 30 colunas CSV em comum com o analisador de referência, 16 valores individuais diferiram:
13 caminhos de destino envolvendo itens danificados, truncados, de espaço reservado, MTP ou do Painel de Controle; duas
listas de blocos de dados extras envolvendo blocos desconhecidos ou truncados; e uma referência MFT que o
analisador de referência leu a partir de bytes diferentes. O Juntei relata as estruturas danificadas em vez de
normalizá-las silenciosamente.

## Jump Lists { #jump-lists }

O [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) usa o trabalho do Sootmark sobre
arquivos compostos e Jump Lists, com os links incorporados decodificados pelo `ys-lnk-parser`. Em 77 Jump Lists
públicas, todas as 13.057 células de comparação em comum — incluindo carimbos de data/hora com precisão de 100 ns — coincidiram com o
analisador de referência. Seis arquivos que a referência recusou (listas personalizadas vazias, um rodapé ausente ou um arquivo
que não era uma Jump List) foram decodificados ou relatados explicitamente pelo Juntei.

## Abas do Bloco de Notas { #notepad-tabs }

O `parse-file notepad-tabs` lê os arquivos por conta própria. Um leitor independente em Python, escrito para a
comparação a partir das descrições do formato feitas por ogmini e AbdulRhman Alfaifi e que não compartilha código
com o Juntei, fornece o mesmo valor em todos os 1.449 campos dos 63 registros dos arquivos de teste do laboratório,
de ogmini e sintéticos, e em mais quatro snapshots da sessão do laboratório. As únicas diferenças estão nos arquivos
sintéticos danificados, em que o Juntei mantém o que pode ser lido e o leitor mais rigoroso não: um texto cortado, a
parte legível de um bloco de edição cortado, os registros de arquivos de estado sem arquivo de aba e de uma cópia de
janela cortada, e a aba posicionada pela única cópia de janela com uma lista de abas inteira (que falha na sua
verificação CRC32). Um horário de arquivo depois do ano 9999 fica vazio no Juntei, com um problema relatado.

O [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser) 0.2.0 de Alfaifi, compilado a partir do
código-fonte, lê 125 arquivos de aba: os arquivos do laboratório em oito momentos da sessão, os arquivos de ogmini,
os arquivos sintéticos e as amostras do próprio notepad_parser, das quais as grandes ficaram fora dos testes do
Juntei. Todos os 1.541 valores comparados coincidem com os do Juntei: o tipo de aba, o caminho, o tamanho, o horário
do arquivo (com precisão de segundos, como o notepad_parser o mostra), o SHA-256, a codificação, os finais de linha,
o texto com os blocos de edição aplicados, o número de blocos e, nas abas sem arquivo de estado, a seleção e as
configurações.

Os arquivos do laboratório vêm do Bloco de Notas 11.2609 no Windows 11, operado com pressionamentos de tecla em uma
VM. O horário armazenado de cada aba de arquivo é igual, com precisão de 100 nanossegundos, ao horário da última
gravação do arquivo, como estava definido antes de o Bloco de Notas abri-lo ou como o próprio salvamento do Bloco de
Notas o deixou, e o texto reaplicado de cada aba coincide com o que foi digitado.

## Lixeira { #recycle-bin }

O `parse-file recycle-bin` é um analisador próprio do Juntei. Nas amostras públicas do
[rifiuti2](https://github.com/abelcheung/rifiuti2), todo registro que o rifiuti2 lê teve o mesmo horário de
exclusão (ao segundo, como o rifiuti2 o exibe), tamanho e caminho: 25 registros em três pastas de arquivos `$I` do
Windows Vista e do Windows 10. O Juntei também lê o que o rifiuti2 rejeita: uma pasta que mistura as duas versões de
`$I`, um cabeçalho `$I` sem caminho e registros truncados, cada um com seu dano relatado. Os arquivos `$I` dos dados
de teste do Plaso fornecem os horários, tamanhos e caminhos que os testes do Plaso esperam.

## Cache de bitmaps do RDP { #rdp-bitmap-cache }

O `parse-file rdp-cache` é um analisador próprio do Juntei. Em kofu, um dos seis hosts da coleta do CODE BLUE 2026
CTF, cada um dos 1.911 blocos dos seus três arquivos `Cache????.bin` é, pixel a pixel, a imagem que o
[bmc-tools](https://github.com/ANSSI-FR/bmc-tools) gera. O mesmo vale para os 1.980 blocos do `Cache0000.bin` público
do desafio "Phantom Connection" do ApoorvCTF 2025, 105 deles com 64 × 48 pixels. O bmc-tools lê todos os blocos como
se tivessem 64 pixels de largura, então os blocos mais estreitos da borda direita de uma tela saem distorcidos; o
Juntei lê cada bloco com a sua própria largura.

Não foi encontrado nenhum cache `.bmc` público com blocos: as amostras acima, como outros clientes do Windows 10 e
posteriores, têm apenas um `bcache24.bmc` vazio. Por isso, a leitura de `.bmc` foi testada com arquivos construídos
conforme o formato: blocos não compactados das quatro profundidades de cor, blocos pequenos seguidos do final de um
bloco anterior, slots danificados e 3.000 blocos aleatórios de 16 bits compactados com RLE que usam todas as ordens
(orders) do MS-RDPBCGR 3.1.9, sem nenhuma ordem que continue além do final da primeira linha de um bloco. O Juntei e o
bmc-tools decodificam todos os 3.000 para os mesmos pixels. Quando uma ordem começa na primeira linha e continua além
dela, os dois diferem: o Juntei segue a especificação e o decodificador do FreeRDP, que mantêm as regras da primeira
linha durante toda a ordem, enquanto o bmc-tools muda de regras no meio dela.

## Caches de miniaturas { #thumbnail-caches }

O `parse-file thumbcache` é um analisador próprio do Juntei. Uma leitura independente escrita em Python para a
comparação, que não compartilha código com o Juntei, encontra o mesmo valor em todos os campos de 830 entradas e
entradas de índice (18.234 campos) de caches de todas as versões do formato: os caches do Windows 10 e do Windows 11
do DFIR Artifact Museum, os caches de teste do Windows Vista, 7, 8.1, 10 e 11 do
[dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache), os caches do Windows 7 dos
[Greendale specimens](https://github.com/dfirlabs/greendale-specimens) da dfirlabs, caches que o Windows 11 versão
26H2 gravou em uma VM de laboratório antes e depois de criar miniaturas de imagens feitas para os testes, e caches
sintéticos do Windows Vista ao 11. Todas as somas de verificação de cabeçalho e de dados dos caches que o Windows
gravou conferem, e nenhuma entrada foi recuperada deles por carving. Os testes do Juntei incluem os caches do
Windows 11 do museu, as entradas das três imagens de teste da VM de laboratório e os caches sintéticos, com arquivos
danificados.

O dissect.thumbcache, executado como um programa separado, lê as mesmas 820 entradas, com os mesmos IDs de cache,
identificadores, extensões e SHA-256 das imagens; ele não lê caches do Windows 8 (versão 30 do formato). Ele também
lê as mesmas entradas de índice, exceto nos índices do Windows 8.1, em que lê cada slot 4 bytes depois de onde ele
começa: ali, os seus IDs de cache contêm bytes de flags, e nenhum dos 51 IDs de cache que ele lê do seu próprio
índice de teste do Windows 8.1 é o ID de uma entrada nos caches ao lado dele. O Juntei lê os slots a partir do byte 120, onde a
contagem de slots e o tamanho do arquivo os colocam e onde os seus deslocamentos apontam para entradas com os mesmos
IDs de cache. Não havia caches gravados pelo Windows 8 disponíveis; os sintéticos seguem a descrição da libwtcdb.

Os IDs de cache são os que o Windows Search mantém. Na VM de laboratório, os IDs de miniatura que o Windows retornou
pela sua API de miniaturas (`IThumbnailCache`) e o `System.ThumbnailCacheId` dos arquivos eram os valores `CacheID`
das suas entradas, e 13 itens do `Windows.db` da VM se ligam aos seus caches. Os índices do Windows 11 e do
Windows 10 do museu ligam 7 e 8 itens (o último tanto na cópia limpa quanto na suja), e o índice do Windows 7 do
Greendale, 5, conforme descrito em
[Relacionar uma miniatura ao seu arquivo](../artifacts/thumbcache.md#link-a-thumbnail-to-its-file).

## ShimCache { #shimcache }

O [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) é um fork mantido
do [shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) da
Security Ronin, com suporte a hives do Registro e
logs de transação. Em 20 hives `SYSTEM` públicos (24 conjuntos de controles e 7.290 entradas), além de 17
valores AppCompatCache avulsos, todas as entradas coincidiram com o caminho, o horário, o flag de execução, os flags e a
posição emitidos pelo analisador de referência.

## Quarentena do Microsoft Defender { #microsoft-defender-quarantine }

O [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) é um
fork mantido do crate
[defender](https://github.com/Sootmark/defender) do Sootmark. Uma pasta de quarentena gravada no formato do Defender
pelas ferramentas de teste do analisador é decodificada de forma consistente pelo leitor de quarentena independente do
`dissect.target`.

## Logs de proteção do Microsoft Defender { #microsoft-defender-protection-logs }

O `parse-file defender-logs` lê os logs com o `read_mplog` do mesmo analisador. Nos três logs de proteção
públicos do DFIRArtifactMuseum, o analisador lê todas as linhas que o
[mplog_parser](https://github.com/Intrinsec/mplog_parser) da Intrinsec lê, e também as entradas que ele
deixa passar. Os testes do Juntei contam as entradas de cada tipo no próprio texto dos logs e verificam se
todo valor que o analisador lê está em uma coluna ou em `Details`.

## Logs de ferramentas de acesso remoto { #remote-access-tool-logs }

O `parse-file remote-access` lê por conta própria os logs de texto das ferramentas. O AnyDesk 9.8.3 no
Windows 11 e o AnyDesk 8.1.0 no Ubuntu, dos dados de laboratório do DLEAPP, produziram todas as linhas de
conexão, linhas de transferência e eventos de rastreamento que o DLEAPP espera, nas mesmas linhas e com os
mesmos horários; apenas duas linhas de comando diferem, pelo espaço final que o Juntei remove. As listas de
conexões do TeamViewer 15.50.5, dos arquivos de teste do plaso, produziram os valores do plaso, e o log
produziu as 1.013 entradas do plaso; convertida com o deslocamento das linhas `Start:` do log, a sessão do
log coincide com o início e o fim da conexão de entrada. Os testes também comparam a lista de conexões do
AnyDesk com os logs de rastreamento das mesmas solicitações. Não foram encontrados arquivos reais do
Atera nem do ScreenConnect que possam ser publicados: os testes deles usam arquivos escritos a partir das linhas
publicadas pela Synacktiv, pelo JPCERT/CC e pela Trend Micro (Atera) e a partir do formato de
configurações do .NET (ScreenConnect).

## Arquivos de tarefas agendadas { #scheduled-task-files }

O `parse-file scheduled-tasks` lê o XML por conta própria, seguindo o esquema do Agendador de Tarefas da Microsoft.
Uma leitura independente, escrita com o ElementTree do Python para a comparação, encontra os mesmos valores nos
detalhes de registro, nas configurações, nos gatilhos (com a base de cada limite), na entidade de segurança e nas ações
em todos os 204 arquivos de tarefas das máquinas Windows 10 e Windows Server 2022 do DFIR Artifact Museum, 5.976
campos ao todo, e a saída CSV contém os mesmos valores que a JSONL. Os arquivos de teste sintéticos cobrem todos os tipos de gatilho e de ação,
todas as configurações, UTF-16 nas duas ordens de bytes, UTF-8, preenchimento, elementos desconhecidos e arquivos
danificados; o ElementTree recusa os danificados, por isso os testes verificam o que o Juntei mantém deles.

Os arquivos `.job` do Agendador de Tarefas 1.0 são lidos seguindo a seção 2.4 do
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
da Microsoft, com o analisador `winjob` do plaso como segunda referência. Uma leitura independente, escrita para a
comparação com o módulo `struct` do Python e apenas a partir da especificação, lê todos os campos da seção de tamanho
fixo, o horário da última execução, as cadeias de caracteres, os dados de usuário e os reservados, todos os valores
dos gatilhos (com os dias, as semanas e os meses de cada tipo de gatilho) e a assinatura do job. Ela tira os nomes
`SCHED_*` da lista de constantes de erro e de sucesso do Agendador de Tarefas da Microsoft, que tem os mesmos 43 nomes
da tabela do Juntei. No arquivo de teste do Windows 7 do plaso, `wintask.job`, e nos 17 arquivos sintéticos com
conteúdo `.job`, ela encontra os mesmos valores em todos os 3.181 campos, e a saída CSV contém os mesmos valores que a
JSONL (792 células). O `wintask.job` também dá os valores que os testes do plaso esperam: a última execução em
2013-08-24 12:42:00.112, um gatilho diário a partir de 2013-07-12 15:42 sem data de término, o programa, os
parâmetros e o autor `Brian`. Os arquivos sintéticos cobrem as versões de produto do Windows Vista, 7, 8, 8.1 e
10, todos os campos e tipos de gatilho, os códigos de status, a assinatura do job, versões e valores desconhecidos,
deslocamentos fora do arquivo, cadeias maiores que o arquivo, contagens de gatilhos maiores que o arquivo, 300
gatilhos e arquivos truncados. Em 3.000 cópias desses arquivos com bytes aleatórios alterados, inseridos ou cortados,
as duas leituras concordam em todos os 280.413 campos das 2.952 cópias que ainda contêm uma tarefa, e o Juntei lê
todas as cópias sem parar. O Juntei lê o campo que a especificação chama de tamanho do array de gatilhos como uma
contagem de gatilhos, como o Windows o grava e o plaso o lê. Nenhum outro arquivo `.job` público com licença
compatível foi encontrado (o DFIR Artifact Museum só tem XML de tarefas).

## Logs do Firewall do Windows { #windows-firewall-logs }

O `parse-file firewall` lê os logs por conta própria, pelo cabeçalho `#Fields` de cada log. Uma leitura independente,
escrita em Python para a comparação e sem nenhum código em comum com o Juntei, encontra o mesmo valor em todos os
campos dos 530 registros dos 16 logs de teste (11.660 campos), tanto na saída CSV quanto na JSON e na JSONL, e o mesmo
número de problemas em cada registro. Os logs são três que o Windows 11 versão 26H2 gravou em uma VM de laboratório
(o log atual, com uma linha `INFO-EVENTS-LOST`, e dois arquivos `pfirewall.log.old` de rotações diferentes, um
deles com preenchimento NUL, com todos os endereços substituídos), o log de teste público do plaso no layout de 17 campos e logs sintéticos com o layout do
Windows Vista ao Windows 10, outras ordens de campos e formatos de horário, cabeçalhos repetidos e ausentes e linhas
danificadas. O log do plaso dá as 15 entradas que os testes do plaso esperam e todos os dez valores que eles verificam
em uma delas: o horário, os dois endereços e as duas portas, o tamanho, as flags TCP e os números de sequência, de
confirmação e de janela. Os testes do Juntei também comparam cada registro dos logs do Windows 11 com os campos da
linha correspondente.

## Logs de acesso de servidores web { #web-server-access-logs }

O `parse-file web-access-logs` lê os logs por conta própria, seguindo os formatos documentados do mod_log_config
do Apache httpd, do módulo de log do Nginx e da AccessLogValve do Tomcat. Os logs de teste são o log de teste do
Apache do plaso, um log do Nginx do DFIR Artifact Museum, logs que o Apache httpd 2.4.71, o Nginx 1.30.6 e o
Apache Tomcat 10.1.63 gravaram para os testes (dez logs nos formatos common e combined, `vhost_common` do
Apache, `vhost_combined` do Debian, `main` do Nginx e formatos com campos extras) com as mesmas 29 solicitações, entre elas
ataques e os escapes que cada servidor grava, e arquivos sintéticos com variantes raras, linhas danificadas,
cópias rotacionadas e gzip e arquivos que não são logs de acesso.

Uma leitura independente, escrita em Python para a comparação, confronta cada linha com expressões regulares
construídas a partir dos formatos documentados e decodifica os escapes com as regras de cada servidor, tiradas
do código-fonte dele. Nos 23 logs de acesso, com 391 linhas, ela encontra as mesmas 11 linhas que não são linhas
de log de acesso e os mesmos 18 valores em cada uma das outras 380 linhas (6.840 valores), e a saída CSV contém
os mesmos valores que a JSONL (9.384 células). O log de teste do Apache do plaso dá as 14 entradas e os valores
que os testes do plaso esperam; o Juntei também mantém a linha 8, que o plaso ignora com um aviso, e decodifica o
`\"` que o plaso mantém.

Para a varredura Sigma, as solicitações de cada arquivo foram gravadas em um log IIS W3C com os mesmos campos e
verificadas com `parse-file iis --sigma`. As 20 regras de detecção incluídas que se aplicam aos dois deram os
mesmos 148 alertas nas mesmas 362 solicitações. Em 3.000 cópias dos arquivos de teste com bytes aleatórios
alterados, inseridos ou cortados, o Juntei leu todos os arquivos sem parar.

## Artefatos derivados do Registro { #registry-derived-artifacts }

O [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) é comparado com o
[yarp](https://github.com/msuhanov/yarp) quanto a chaves e valores alocados, reprodução de transações de hives sujos,
recuperação de células livres, slack de célula, dados além dos bins do hive e registros removidos ou substituídos pela reprodução.
As comparações específicas de artefatos incluem:

- serviços, valores e ações de falha de hives `SYSTEM` do Windows 7 e de um Windows 11 sujo;
- RecentDocs decodificado com o yarp e a libfwsi em nove hives `NTUSER.DAT` públicos;
- tarefas agendadas decodificadas de forma independente com o yarp em sete hives `SOFTWARE` públicos, abrangendo
  Windows 7–11, Server 2012 R2 e Server 2022; e
- estruturas de contas do SAM comparadas com o `dissect.target` em sete hives `SAM` públicos.

Consulte os [Agradecimentos](../acknowledgements.md) para ver a lista completa de ferramentas de referência, pesquisas sobre
formatos, especificações e fontes de evidências públicas.

## Repositório WMI { #wmi-repository }

Testado com dados do Windows 7, Windows 10 22H2, Windows 11 e Windows Server 2016 e 2019.

Todas as 5.936 instâncias indexadas nos três repositórios públicos do Windows 7 coincidiram com a referência corrigida do python-cim. A comparação incluiu namespace, classe, 24.356 valores de propriedades e os dois horários do cabeçalho com precisão de microssegundo. Os objetos embutidos foram comparados pelo deslocamento.

[Mandiant FLARE, Windows 7](https://github.com/mandiant/flare-wmi/tree/b0a5a094ff9ca7d7a1c4fc711dc00c74dec4b6b1/python-cim/tests/repos/win7) · [Sootmark WMI, python-cim](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)

```bash
cargo test --locked --test wmi_repository_cli
```
