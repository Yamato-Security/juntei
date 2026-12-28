# Análise automática de coletas { #automatic-collection-parsing }

O `auto-parse` é a maneira mais rápida de transformar uma coleta de triagem do Windows com vários computadores em um
diretório de análise estruturado. Informe a raiz das evidências e um novo diretório de saída. Ele descobre
os sistemas coletados, identifica seus nomes de computador e executa em paralelo todos os analisadores compatíveis do
Juntei.

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT>
```

A saída padrão é CSV. Adicione uma linha do tempo JSONL para `jq` ou para importação em SIEM, mantendo esses resultados
CSV:

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT> -j <OUTPUT>/timeline.jsonl
```

!!! warning "Mantenha as árvores de saída e de evidências separadas"
    O Juntei recusa um diretório de saída que esteja dentro de `<EVIDENCE>` ou que contenha `<EVIDENCE>`. Isso
    impede que os dados gerados sejam redescobertos como evidência e impede que `--clobber`
    toque em arquivos da coleta de origem.

## Imagens de disco VHDX { #vhdx-disk-images }

Em volumes NTFS de imagens VHDX, E01 e Ex01, o Juntei lê em blocos os arquivos locais do Windows Overlay Filter (WOF) nos formatos XPRESS4K, XPRESS8K, XPRESS16K e LZX. Ele examina o conteúdo descompactado, ignora aliases de execução de aplicativos e junções de diretórios e registra arquivos ilegíveis em `ImageErrors`. Arquivos baixados do OneDrive e pastas do OneDrive são lidos como os demais arquivos e pastas. Links simbólicos e arquivos somente online não têm dados locais: viram marcadores vazios e só são registrados em `ImageErrors` quando um parser os leria.

Com `--vhdx`, `auto-parse` lê VHDX nativamente no **Linux, macOS e Windows**, usando [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser). Não exige montagem pelo sistema, FUSE ou privilégios de administrador.

```bash
# A directory of images, searched recursively
juntei auto-parse -d /cases/vhdx --vhdx -o parsed
# One image
juntei auto-parse -d host1.vhdx --vhdx -o parsed -j timeline.jsonl
```

Com `--image-layout auto`, um volume com `Windows` na raiz e sem marcadores de coleta é tratado como um disco para a recuperação de índices de diretório. Use `--image-layout collection` para uma coleta lógica, especialmente se ela tiver sido achatada na raiz do volume. Essa opção lê apenas índices exportados. Use `--image-layout disk` para recuperar explicitamente os índices nativos. As fontes nativas terminam em `:$INDEX_ALLOCATION:$I30`.

O Juntei copia os arquivos necessários à análise dos volumes NTFS da imagem para uma área de trabalho privada. Alguns exemplos são as seções do Registro, os metadados NTFS, os bancos de dados, os logs do IIS e de outros servidores Web, os logs do Firewall do Windows, as transcrições do PowerShell, os históricos do shell, os caches de miniaturas e as tarefas agendadas. Para os bancos de dados ESE, o Juntei também copia os logs de transações e os arquivos de ponto de verificação da mesma pasta para a [Reprodução de logs do ESE](ese-recover.md). Em geral, os demais arquivos comuns são representados por arquivos vazios com a hora de modificação original. Se o `persistence-hunter` precisar do conteúdo de um arquivo, como um programa de inicialização automática, ele o lê diretamente da imagem.

**Reserve espaço para os arquivos copiados**, além dos resultados. Regiões nulas são gravadas como lacunas quando permitido. Nomes, estrutura, hard links e horários de modificação são preservados. Os horários de modificação de origem do histórico do PowerShell e os horários de criação, modificação e acesso de origem de LNK e Jump Lists vêm de um snapshot dos metadados NTFS originais, nunca dos arquivos temporários. O término normal, mesmo com erros de parser, remove as cópias; uma interrupção forçada pode deixá-las. A origem permanece somente leitura; logs VHDX pendentes são aplicados apenas na memória.

A descoberta de computadores, a saída por computador, CSV/JSON/JSONL e `-j` usam o mesmo fluxo de análise dos diretórios de evidências comuns. `Image` em `manifest.json` identifica a imagem original, e `EvidenceRoot`, o caminho relativo dentro da árvore da imagem preparada. Imagens, volumes e arquivos ilegíveis, e nomes de arquivo que não podem ser representados com segurança, são relatados em `ImageErrors` e nas linhas com falha de `manifest.csv`. As evidências legíveis continuam sendo analisadas, e o processo termina com status 1 se alguma imagem de entrada estiver incompleta. Nomes inseguros ou ambíguos são rejeitados, em vez de renomeados silenciosamente. Além dos índices de diretório preparados como descrito acima, streams NTFS nomeados, como o fluxo de dados alternativo `Zone.Identifier`, não são extraídos; os artefatos já coletados que estão armazenados como arquivos comuns dentro de uma imagem de triagem continuam disponíveis.

O [`mount` separado](mount.md) expõe o sistema de arquivos a outros programas e ainda exige Linux FUSE. `auto-parse --vhdx` não o utiliza.

A preparação usa por padrão um diretório privado no sistema de arquivos de saída. Use `--temp-dir` para escolher um diretório existente em outro disco. Os metadados originais ficam separados no volume de saída, permitindo analisar arquivos já legíveis mesmo se o disco de preparação encher. Reserve espaço para cópias e resultados; se o volume de saída estiver cheio, os resultados não podem ser salvos. Ctrl+C interrompe os processos, limpa a área privada e sai com código 130. Um encerramento forçado, como SIGKILL ou falta de energia, ainda pode deixar cópias. Subdiretórios inacessíveis são ignorados na busca de imagens; uma raiz de entrada ilegível continua sendo um erro.

O diretório de preparação deve ficar fora do diretório de saída. No Linux e no macOS, SIGTERM e SIGHUP também interrompem os processos de análise e limpam a área de trabalho.

```bash
juntei auto-parse --vhdx -d evidence.vhdx -o parsed --temp-dir /large-disk/work
```

## Imagens de disco E01 e Ex01 { #e01-and-ex01-disk-images }

`--e01` lê imagens físicas EWF1 (`.E01`) e EWF2 (`.Ex01`) nativamente no **Linux, macOS e Windows**, sem FUSE, montagem do sistema ou privilégios de administrador. Usa [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) e o mesmo processamento NTFS descrito acima.

Informe o primeiro segmento de uma imagem dividida. Mantenha todos os arquivos associados, incluindo `.E02`, ao lado dele com seus nomes originais. Há suporte para discos inteiros (MBR/GPT) e volumes NTFS individuais. Use `--vhdx --e01` para diretórios mistos.

Valem os mesmos requisitos de espaço temporário e metadados de origem. Imagens E01 costumam conter discos inteiros, e todas as imagens são preparadas antes do início da análise, mas só são copiados os arquivos que os parsers leem, normalmente uma pequena parte do espaço usado. As imagens são somente leitura. Lacunas de aquisição e danos encontrados ao abrir ou ler aparecem em `ImageErrors` e `manifest.csv`; os resultados legíveis são preservados com código de saída 1. Apenas os dados acessados são verificados, não todos os blocos nem o hash da mídia completa. Arquivos lógicos `.L01` e `.Lx01` são recusados; não há opção de senha.

O comando separado `mount` ainda exige Linux FUSE; a análise automática nativa não.

```bash
juntei auto-parse --e01 -d evidence -o parsed
juntei auto-parse --e01 -d disk.E01 -o parsed
juntei auto-parse --vhdx --e01 -d evidence -o parsed -j timeline.jsonl
```

Em imagens VHDX e E01, o Juntei compara `SYSTEM\MountedDevices` com os GUIDs das partições GPT ou com as assinaturas de disco MBR e os deslocamentos em bytes. Só atribui letras quando a correspondência é única. Isso ajuda a localizar o banco de dados do Active Directory e seus logs em volumes diferentes. Consulte `ImageDriveMappings` em `manifest.json` para ver cada atribuição e sua origem.

Ao analisar uma única imagem, se outras evidências identificarem o terceiro volume NTFS legível como unidade D, confira o deslocamento em bytes exibido e use `--map-drive D=Volume-3`. Repita a opção para outras unidades sem repetir letras ou volumes. As atribuições manuais têm prioridade.

```bash
juntei auto-parse --e01 -d disk.E01 --map-drive D=Volume-3 -o parsed
```

## Fuso horário da saída { #output-time-zone }

Por padrão, os carimbos de data/hora analisados ficam em UTC, independentemente do fuso horário local do computador do analista. O UTC
usa a forma dos logs de eventos do Windows `2026-10-20T08:46:38.2001668Z`: uma data/hora ISO 8601, `T`
entre a data e a hora, e `Z` para UTC. Os dígitos fracionários disponíveis são preservados.
O `GeneratedUTC` do `manifest.json` também usa essa forma. O `Start time` e o `End time` do console
estão no horário local do computador do analista, como `2026-11-04 09:15:02`, qualquer que seja o fuso horário
da saída.

Escolha um deslocamento fixo de exibição com `-Z, --timezone`:

```bash
juntei auto-parse -d evidence/ -o parsed-jst/ --timezone "+09:00"
juntei auto-parse -d evidence/ -o parsed-offset/ -Z "-01:00"
juntei auto-parse -d evidence/ -o parsed-half-hour/ -Z "+02:30"
```

Um deslocamento é um valor `HH:MM` com sinal e dois dígitos (horas `00–23`, minutos `00–59`). Nomes como
`JST`, valores abreviados como `+9` e intervalos inválidos produzem um erro com um exemplo de sintaxe.
Omita a opção ou use `--timezone "+00:00"` para UTC. Um deslocamento fixo não aplica as regras de horário
de verão.

A opção se aplica aos carimbos de data/hora analisados nos resultados CSV, JSON e JSONL de cada artefato e
à exportação JSONL adicional de `-j`. Por exemplo, `2026-10-20T08:46:38.2001668Z` passa a ser
`2026-10-20T17:46:38.2001668+09:00`; ambos descrevem o mesmo instante.

Os nomes dos campos permanecem estáveis, incluindo os nomes existentes terminados em `UTC`. Os valores convertidos trazem
explicitamente o deslocamento selecionado. O `OutputTimeZone` de ambos os manifestos registra o deslocamento de exibição
solicitado, enquanto `GeneratedUTC` continua sendo metadado da execução em UTC. Os logs de cada analisador mantêm os resumos nativos em UTC dos analisadores.

Números brutos de FILETIME/epoch, dicionários de valores do Registro, a configuração de fuso horário da origem, metadados
de texto, valores apenas de data e valores de relógio local sem deslocamento conhecido são preservados. O Juntei
não adiciona `Z` a um horário local desconhecido. Os relógios de itens de shell derivados de FAT (`Item*UTC` em
ShellBags/OpenSaveMRU e `TargetItems` de LNK/Jump Lists) não têm deslocamento registrado; seus rótulos legados
UTC ou o sufixo `Z` exibido não provam que estejam em UTC, por isso a opção de deslocamento os preserva.
As colunas CSV que contêm resumos em texto livre mantêm
o texto registrado; JSON/JSONL preserva os carimbos de data/hora analisados aninhados como campos estruturados.

Em UTC, a saída existente do analisador é usada diretamente. Um deslocamento explícito diferente de zero adiciona uma passagem de
formatação em streaming dentro de cada worker do analisador; ela altera os valores exibidos sem alterar as evidências.

Se um deslocamento levar um carimbo de data/hora para fora dos anos `0000–9999`, esse valor mantém seu deslocamento
explícito original. Valores com mais de nove dígitos fracionários também permanecem inalterados, em vez de
serem arredondados. O Juntei registra um aviso no arquivo `*-logs.txt` do analisador e converte os demais
carimbos de data/hora. Um CSV/JSON malformado ou um erro de saída ainda faz a tarefa falhar e deixa inalterado o
arquivo de resultado original afetado.

## O que ele descobre { #what-it-discovers }

O Juntei procura recursivamente diretórios chamados `Windows` que contenham um diretório `System32`, `Prefetch`
ou `AppCompat`, sem diferenciar maiúsculas de minúsculas. O reconhecimento dos dois últimos também dá suporte a coletas
direcionadas que contêm apenas Prefetch ou Amcache. Isso exclui diretórios de perfis de usuário como
`AppData\Roaming\Microsoft\Windows`. Instalações legadas aninhadas, como
`C:\Windows.old\Windows`, são atribuídas ao volume coletado externo, em vez de se tornarem computadores
duplicados. A profundidade máxima padrão é 10. Isso abrange caminhos comuns do Velociraptor, como:

```text
<EVIDENCE>/<collection>/uploads/auto/C%3A/Windows
```

Altere o limite somente quando a coleta estiver aninhada em um nível mais profundo:

```bash
juntei auto-parse -d evidence -o parsed --max-depth 15
```

Para cada sistema descoberto, o nome do computador é escolhido nesta ordem:

1. `hostname` no `client_info.json` do ancestral mais próximo (com seu valor mantido como `FQDN` no manifesto).
2. `ComputerName` em um hive `SYSTEM` do Registro coletado.
3. O nome útil mais próximo de um diretório da coleta, ignorando a unidade e a estrutura `uploads/auto` do
   Velociraptor e removendo um sufixo como `_F.…`.

Os nomes são ajustados para uso seguro como nomes de diretório. Nomes duplicados recebem um sufixo numérico tanto no
diretório de saída quanto no valor `Comp`, para que sistemas distintos continuem distinguíveis no JSON.
O manifesto mantém o nome do host exatamente como foi descoberto em um campo `Hostname` separado.

Depois de listar os sistemas, o `auto-parse` exibe uma linha `Timezone:` logo acima de
`Parser tasks`. Ela mostra o fuso horário de saída selecionado: `UTC` por padrão, ou um valor como
`UTC+09:00` quando `--timezone "+09:00"` é usado. O rótulo é verde e o valor usa a
cor de texto padrão do terminal, como os outros valores do resumo. `-K, --no-color` mantém a linha sem cores.
A configuração de fuso horário dos sistemas coletados está disponível nos resultados de
[Informações do sistema](../artifacts/system-info.md).

## Analisadores que ele executa { #parsers-it-runs }

[**295 artefatos individuais em 72 famílias**](../overview/supported-evidence.md#individual-artifacts)

A falha de um analisador não interrompe os outros. O `auto-parse` executa estas tarefas para cada computador
descoberto. As tarefas usam os mesmos comandos agrupados por origem da análise manual, como
`parse-ntfs mft`, `parse-registry amcache`, `parse-ese srum` e `parse-file prefetch`:

- Amcache
- [Arquivos de Política de Grupo](../artifacts/group-policy.md#files) (`parse-file group-policy`)
- [Estado das políticas no Registro](../artifacts/group-policy.md#registry) (`parse-registry group-policy`)
- `$MFT`
- Registros de redo/undo do NTFS no `$LogFile`
- Registros do Prefetch e uma linha do tempo de execução do Prefetch separada
- Diário USN
- Índices de diretórios `$I30`
- Setores de inicialização `$Boot` e descritores de segurança `$Secure:$SDS`
- SRUM
- Registro de acesso do usuário (UAL)
- [Banco de dados da autoridade de certificação do AD CS](../artifacts/certlog.md): cada solicitação de
  certificado de uma AC, com o certificado emitido e observações quando ela indica uma identidade diferente
  da do solicitante
- [Listas de revogação de certificados](../artifacts/certlog.md#crls)
- Análise de Política de Grupo do `ntds.dit` de um controlador de domínio, com o SYSVOL e todos os computadores coletados
- Contas do Active Directory no `ntds.dit` de um controlador de domínio: usuários, computadores, grupos,
  contas de serviço gerenciadas e contas de confiança, com seus flags, delegação, horários e associações a grupos
- Linha do tempo do Windows (`ActivitiesCache.db`): atividades, uploads pendentes e linhas excluídas recuperadas
- [Capability Access Manager](../artifacts/capability-access.md) (`CapabilityAccessManager.db`,
  `CapabilityConsentStorage.db`): usos da câmera, do microfone, da localização e de outras funcionalidades,
  solicitações e configurações de privacidade
- [Dados de diagnóstico](../artifacts/event-transcript.md) (`EventTranscript.db`): os eventos que o Windows
  guardou para o Visualizador de Dados de Diagnóstico
- Notificações do Windows (`wpndatabase.db`): toasts, blocos, selos e notificações brutas com seu texto, os
  aplicativos registrados para notificações, os canais push e as notificações excluídas recuperadas
- Histórico, downloads, cookies e histórico de formulários de navegadores web (navegadores baseados no Chromium e no Firefox)
- WebCache do Internet Explorer e do Edge legado: histórico, downloads, cookies e entradas do cache
- Trabalhos do BITS (`qmgr.db`): cada download e upload na fila, com URL, caminho local, proprietário, estado,
  erros e linha de comando de notificação, e os registros anteriores recuperados do banco de dados por carving
- Índice do Windows Search: cada arquivo, pasta, e-mail e página web indexados, com seus metadados e seu extrato de texto, a partir do `Windows.edb` e dos bancos de dados SQLite do Windows 11 22H2 e posteriores, em uma única tabela
- Arquivos PST, OST, MSG e OFT do Outlook: pastas, itens, destinatários, anexos, contatos, itens de calendário e tarefas
- Atalhos LNK
- Jump Lists
- [Abas do Bloco de Notas](../artifacts/notepad-tabs.md): as abas do Bloco de Notas do Windows 11 com seus arquivos,
  configurações e texto (edições não salvas reaplicadas) e a ordem das abas das suas janelas
- Lixeira: caminhos originais, tamanhos, horários de exclusão e usuários dos itens excluídos
- [Caches de miniaturas](../artifacts/thumbcache.md): cada miniatura que o Explorer guardou em cache, com o ID de
  cache, o tipo de imagem, o tamanho e o SHA-256 (as imagens não são salvas)
- Arquivos de tarefas agendadas (`Windows\System32\Tasks` e `Windows\Tasks\*.job`): as ações, a conta, os gatilhos,
  as configurações e os detalhes de registro de cada tarefa, e a última execução de um arquivo `.job`
- Caches de bitmaps do RDP: os blocos das telas remotas que um usuário viu, com uma imagem de colagem de cada
  arquivo de cache
- Logs do AnyDesk, TeamViewer, Splashtop, RustDesk, Atera e ScreenConnect: conexões, solicitações de
  sessão, IDs e endereços remotos, autenticações, transferências de arquivos, comandos e fins de sessão
- ShimCache
- Persistence Hunter (131 verificações de persistência entre fontes, com perfis de permissão/bloqueio)
- Histórico de detecções do Defender: cada detecção com status, usuário, processo e recursos,
  incluindo ameaças que nunca foram colocadas em quarentena
- Metadados da quarentena do Defender
- Histórico das caixas de diálogo Abrir e Salvar como
- todas as chaves e valores do Registro, incluindo dados excluídos recuperáveis
- serviços, RecentDocs, TaskCache, contas SAM, locais de inicialização automática do Registro, UserAssist, BAM,
  programas instalados, MuiCache, ShellBags e dispositivos USB
- informações do sistema: nomes, versão do Windows, fuso horário, último desligamento, perfis e SIDs
- a política de auditoria: quais eventos de segurança o sistema estava configurado para registrar
- configuração de inicialização (BCD e BCD-Template)
- perfis de rede, interfaces, compartilhamentos, proxies de porta e rotas
- nomes e horários dos segredos LSA, e logons de domínio em cache em uso (nada é descriptografado)
- [Credenciais e chaves do DPAPI](../artifacts/dpapi.md): chaves mestras, CREDHIST, arquivos do Gerenciador de
  Credenciais, cofres, perfis de Wi-Fi e chaves de navegadores Chromium, com o que o próprio `DPAPI_SYSTEM` do
  computador abre (nenhuma senha é recebida e nenhum segredo é revelado)
- [Logs do Assistente de Compatibilidade de Programas](../artifacts/pca.md)
- [Logs de uso do CLR do .NET](../artifacts/clr-usage-logs.md)
- [Repositório WMI](../artifacts/wmi-repository.md)
- [Histórico do PowerShell](../artifacts/powershell-history.md), [Transcrições do PowerShell](../artifacts/powershell-transcripts.md), [Histórico de shells Unix e REPLs](../artifacts/shell-history.md)
- [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md)
- [Logs do Firewall do Windows](../artifacts/firewall.md)
- [Logs W3C do IIS e HTTPERR](execution.md#parse-file-iis)
- [Logs de acesso web](../artifacts/web-access-logs.md) (Apache, Nginx e Tomcat)
- [Logs de proteção do Defender](../artifacts/defender-logs.md)
- [Compatibilidade de aplicativos](../artifacts/appcompat.md), [FeatureUsage, RecentApps e itens fixados na barra de tarefas](../artifacts/featureusage.md), [Histórico de aplicativos](../artifacts/app-history.md)
- [Listas MRU](../artifacts/mru.md), [Microsoft Office](../artifacts/office.md), [Configurações de segurança](../artifacts/security-settings.md)

O Persistence Hunter mantém todas as severidades (`--min-severity info`), incluindo correspondências parciais com a lista de permissões.
`LOW` é uma classificação a ser investigada; a ausência de metadados de assinatura também pode produzi-la para comandos
maliciosos. O inventário automático não descarta essas entradas usando o limite padrão médio do
comando manual.

O hunter usa um worker dentro de cada processo de analisador automático. Isso evita que `auto-parse -T <N>`
multiplique seu orçamento de processos por outro pool do tamanho do número de CPUs em cada processo filho. O
`persistence-hunter -T <N>` independente controla as próprias threads de worker do hunter.

A saída CSV do `$MFT` inclui todos os carimbos de data/hora e os nomes curtos. A saída do Registro inclui os dados brutos e uma
interpretação como FILETIME dos valores `REG_QWORD`. A saída JSON e JSONL do SRUM inclui metadados de estado
dos valores. Os arquivos do Defender e os fluxos residentes do `$MFT` **não são extraídos** automaticamente.

Com `--mft-slack`, a saída do `$MFT` também inclui os nomes de arquivo que restaram no slack dos registros FILE, como [`parse-ntfs mft -x`](../artifacts/mft.md) os grava: linhas marcadas com `FromSlack` em CSV e `SlackFileNames` em JSON e JSONL. `--code-page` se aplica a arquivos LNK, Jump Lists, ShellBags e OpenSaveMRU.

Um artefato que não foi coletado gera uma tarefa `skipped` normal, não uma falha.

## Layout da saída { #output-layout }

Os resultados são organizados por computador e por categoria investigativa. Os diretórios de categoria usam
PascalCase, como `Accounts` e `FileAndFolderOpening`. As tabelas do Amcache e das Jump Lists ficam
diretamente em suas categorias, com prefixos nos nomes de arquivo. Os nomes dos diretórios de computador mantêm a grafia descoberta. Os diretórios de saída
existentes não são migrados; escolha um novo diretório de saída ao deixar a nomenclatura antiga. Cada analisador grava um arquivo
`<artifact>-logs.txt` ao lado de seus resultados, inclusive quando o artefato não foi coletado.
O CSV mantém tabelas separadas porque cada artefato tem colunas diferentes:

```text
<OUTPUT>/
├── manifest.json
├── manifest.csv
├── HOST1/
│   ├── Accounts/
│   │   ├── CertLog.csv
│   │   ├── CertLog-CRLs.csv
│   │   ├── CertLog-logs.txt
│   │   ├── DPAPI.csv
│   │   ├── DPAPI-logs.txt
│   │   ├── Registry-LsaSecrets.csv
│   │   ├── Registry-LsaSecrets-logs.txt
│   │   ├── Registry-SAM.csv
│   │   └── Registry-SAM-logs.txt
│   ├── Applications/
│   │   ├── Registry-AppHistory.csv
│   │   ├── Registry-AppHistory-logs.txt
│   │   ├── Registry-InstalledPrograms.csv
│   │   └── Registry-InstalledPrograms-logs.txt
│   ├── BrowserActivity/
│   │   ├── Browser-Cookies.csv
│   │   ├── Browser-Downloads.csv
│   │   ├── Browser-FormHistory.csv
│   │   ├── Browser-History.csv
│   │   ├── Browser-logs.txt
│   │   ├── WebCache-Containers.csv
│   │   ├── WebCache-Cookies.csv
│   │   ├── WebCache-Downloads.csv
│   │   ├── WebCache-Entries.csv
│   │   ├── WebCache-History.csv
│   │   └── WebCache-logs.txt
│   ├── Communication/
│   │   ├── Notifications.csv
│   │   ├── Notifications-logs.txt
│   │   ├── Outlook-Attachments.csv
│   │   ├── Outlook-Calendar.csv
│   │   ├── Outlook-Contacts.csv
│   │   ├── Outlook-Files.csv
│   │   ├── Outlook-Folders.csv
│   │   ├── Outlook-Items.csv
│   │   ├── Outlook-Recipients.csv
│   │   ├── Outlook-Tasks.csv
│   │   └── Outlook-logs.txt
│   ├── ExternalDevices/
│   │   ├── Registry-USB.csv
│   │   └── Registry-USB-logs.txt
│   ├── FileAndFolderOpening/
│   │   ├── JumpLists-AutomaticDestinations.csv
│   │   ├── JumpLists-CustomDestinations.csv
│   │   ├── JumpLists-logs.txt
│   │   ├── LNK.csv
│   │   ├── LNK-logs.txt
│   │   ├── NotepadTabs.csv
│   │   ├── NotepadTabs-logs.txt
│   │   ├── Registry-Office.csv
│   │   ├── Registry-Office-logs.txt
│   │   ├── Registry-MRU.csv
│   │   ├── Registry-MRU-logs.txt
│   │   ├── Registry-OpenSaveMRU.csv
│   │   ├── Registry-OpenSaveMRU-logs.txt
│   │   ├── Registry-RecentDocs.csv
│   │   ├── Registry-RecentDocs-logs.txt
│   │   ├── Registry-ShellBags.csv
│   │   └── Registry-ShellBags-logs.txt
│   ├── FileExistence/
│   │   ├── RecycleBin.csv
│   │   ├── RecycleBin-logs.txt
│   │   ├── Registry-Amcache-Devices.csv
│   │   ├── Registry-Amcache-Files.csv
│   │   ├── Registry-Amcache-Summary.csv
│   │   ├── Registry-Amcache-logs.txt
│   │   ├── Registry-ShimCache.csv
│   │   ├── Registry-ShimCache-logs.txt
│   │   ├── Thumbcache.csv
│   │   ├── Thumbcache-logs.txt
│   │   ├── WindowsSearch.csv
│   │   └── WindowsSearch-logs.txt
│   ├── FileSystem/
│   │   ├── Boot.csv
│   │   ├── Boot-logs.txt
│   │   ├── I30.csv
│   │   ├── I30-logs.txt
│   │   ├── LogFile.csv
│   │   ├── LogFile-logs.txt
│   │   ├── MFT.csv
│   │   ├── MFT-logs.txt
│   │   ├── SecureSDS.csv
│   │   ├── SecureSDS-logs.txt
│   │   ├── UsnJournal.csv
│   │   └── UsnJournal-logs.txt
│   ├── NetworkActivity/
│   │   ├── BitsJobs.csv
│   │   ├── BitsJobs-logs.txt
│   │   ├── CryptnetUrlCache.csv
│   │   ├── CryptnetUrlCache-logs.txt
│   │   ├── FirewallLogs.csv
│   │   ├── FirewallLogs-logs.txt
│   │   ├── IIS-Requests.csv  # when IIS logs are found
│   │   ├── IIS-SigmaAlerts.csv  # with --sigma or --sigma-rules
│   │   ├── IIS-logs.txt
│   │   ├── Registry-Networks.csv
│   │   ├── Registry-Networks-logs.txt
│   │   ├── SRUM-NetworkConnections.csv
│   │   ├── SRUM-NetworkUsages.csv
│   │   ├── SRUM-PushNotifications.csv
│   │   ├── WebAccessLogs-Requests.csv
│   │   ├── WebAccessLogs-SigmaAlerts.csv
│   │   └── WebAccessLogs-logs.txt
│   ├── LateralMovement/
│   │   ├── GPO-GPOs.csv  # and the other GPO-<Table>.csv tables, from a domain controller
│   │   ├── GPO-logs.txt
│   │   ├── NTDS.csv  # accounts, computers and groups, from a domain controller
│   │   ├── NTDS-logs.txt
│   │   ├── RdpCache/  # collages; also every tile with --extract-rdp-tiles
│   │   ├── RdpCache.csv
│   │   ├── RdpCache-logs.txt
│   │   ├── Registry-RemoteAccess.csv
│   │   ├── Registry-RemoteAccess-logs.txt
│   │   ├── RemoteAccessLogs.csv
│   │   ├── RemoteAccessLogs-logs.txt
│   │   ├── UAL-Clients.csv
│   │   ├── UAL-RoleAccess.csv
│   │   ├── UAL-SystemIdentity.csv
│   │   └── UAL-logs.txt
│   ├── Persistence/
│   │   ├── PersistenceHunter.csv
│   │   ├── PersistenceHunter-logs.txt
│   │   ├── Registry-BCD.csv
│   │   ├── Registry-BCD-logs.txt
│   │   ├── Registry-Persistence.csv
│   │   ├── Registry-Persistence-logs.txt
│   │   ├── Registry-Services.csv
│   │   ├── Registry-Services-logs.txt
│   │   ├── Registry-TaskCache.csv
│   │   ├── Registry-TaskCache-logs.txt
│   │   ├── ScheduledTasks.csv
│   │   ├── ScheduledTasks-logs.txt
│   │   ├── WMIRepository.csv
│   │   └── WMIRepository-logs.txt
│   ├── ProcessExecution/
│   │   ├── ActivitiesCache.csv
│   │   ├── ActivitiesCache-logs.txt
│   │   ├── CapabilityAccess.csv
│   │   ├── CapabilityAccess-logs.txt
│   │   ├── Registry-AppCompat.csv
│   │   ├── Registry-AppCompat-logs.txt
│   │   ├── Registry-FeatureUsage.csv
│   │   ├── Registry-FeatureUsage-logs.txt
│   │   ├── Registry-BAM.csv
│   │   ├── Registry-BAM-logs.txt
│   │   ├── Registry-MuiCache.csv
│   │   ├── Registry-MuiCache-logs.txt
│   │   ├── Prefetch.csv
│   │   ├── Prefetch-logs.txt
│   │   ├── PrefetchTimeline.csv
│   │   ├── PrefetchTimeline-logs.txt
│   │   ├── PCA.csv
│   │   ├── PCA-logs.txt
│   │   ├── CLRUsageLogs.csv
│   │   ├── CLRUsageLogs-logs.txt
│   │   ├── SRUM-AppResourceUseInfo.csv
│   │   ├── SRUM-AppTimelineProvider.csv
│   │   ├── Registry-UserAssist.csv
│   │   └── Registry-UserAssist-logs.txt
│   ├── Registry/
│   │   ├── Registry-Dump.csv
│   │   └── Registry-Dump-logs.txt
│   ├── SecurityProducts/
│   │   ├── Registry-SecuritySettings.csv
│   │   ├── Registry-SecuritySettings-logs.txt
│   │   ├── DefenderHistory.csv
│   │   ├── DefenderHistory-logs.txt
│   │   ├── DefenderLogs.csv
│   │   ├── DefenderLogs-logs.txt
│   │   ├── DefenderQuarantine.csv
│   │   ├── DefenderQuarantine-logs.txt
│   │   └── DefenderQuarantined/  # only with -x
│   ├── ShellHistory/
│   │   ├── PowerShellHistory.csv
│   │   ├── PowerShellHistory-logs.txt
│   │   ├── PowerShellTranscripts.csv
│   │   ├── PowerShellTranscripts-logs.txt
│   │   ├── ShellHistory.csv
│   │   └── ShellHistory-logs.txt
│   └── SystemInformation/
│       ├── EventTranscript.csv
│       ├── EventTranscript-logs.txt
│       ├── GroupPolicy.csv
│       ├── GroupPolicy-logs.txt
│       ├── Registry-AuditPolicy.csv
│       ├── Registry-AuditPolicy-logs.txt
│       ├── Registry-GroupPolicy.csv
│       ├── Registry-GroupPolicy-logs.txt
│       ├── Registry-SystemInfo.csv
│       ├── Registry-SystemInfo-logs.txt
│       ├── SRUM-IdentityMap.csv
│       ├── SRUM-VfuProvider.csv
│       └── SRUM-logs.txt
└── HOST2/
    └── …
```

| Categoria | Artefatos |
|---|---|
| `Accounts` | Contas locais SAM, nomes e horários dos segredos LSA, chaves mestras, credenciais, cofres, perfis de Wi-Fi e chaves de navegador do DPAPI, solicitações de certificado do AD CS |
| `Applications` | Histórico de aplicativos (vestígios de ferramentas de terceiros) |
| `Applications` | Programas instalados |
| `BrowserActivity` | Histórico, downloads, cookies e histórico de formulários de navegadores web, com as entradas excluídas recuperadas; WebCache do Internet Explorer e do Edge legado |
| `Communication` | Arquivos PST, OST, MSG e OFT do Outlook: pastas, itens, destinatários, anexos, contatos, itens de calendário e tarefas; notificações do Windows (`wpndatabase.db`) |
| `ExternalDevices` | Dispositivos e volumes USB |
| `FileAndFolderOpening` | Jump Lists, atalhos LNK, Microsoft Office, listas MRU, abas do Bloco de Notas, caixas de diálogo Abrir e Salvar como, RecentDocs, ShellBags |
| `FileExistence` | Amcache, Lixeira, ShimCache, caches de miniaturas, índice do Windows Search |
| `FileSystem` | `$Boot`, `$I30`, `$LogFile`, `$MFT`, `$Secure:$SDS`, Diário USN |
| `NetworkActivity` | Trabalhos do BITS (downloads e uploads na fila); cache de URLs da CryptoAPI (downloads do `certutil -urlcache`, CRLs e respostas OCSP); logs do Firewall do Windows (conexões permitidas e pacotes descartados); solicitações do IIS e, com `--sigma`, seus alertas Sigma; perfis de rede, interfaces, compartilhamentos, proxies de porta e rotas; conexões, tráfego e notificações push do SRUM; logs de acesso do Apache, do Nginx e do Tomcat com seus alertas Sigma |
| `LateralMovement` | Conexões de saída dos usuários por Área de Trabalho Remota, PuTTY e WinSCP, unidades mapeadas e compartilhamentos; logs do AnyDesk, TeamViewer, Splashtop, RustDesk, Atera e ScreenConnect; caches de bitmaps do RDP (os blocos das telas remotas); Registro de acesso do usuário (os clientes das funções de um servidor); Política de Grupo do `ntds.dit` e do SYSVOL de um controlador de domínio; contas, computadores e grupos do Active Directory do `ntds.dit` |
| `Persistence` | Constatações do Persistence Hunter, configuração de inicialização (BCD), inicializações automáticas do Registro, serviços, TaskCache, arquivos de tarefas agendadas (`Windows\System32\Tasks` e `Windows\Tasks\*.job`), Repositório WMI |
| `ProcessExecution` | Compatibilidade de aplicativos, BAM e DAM, Capability Access Manager (usos da câmera, do microfone e da localização), logs de uso do CLR do .NET, FeatureUsage e itens fixados, MuiCache, Prefetch, linha do tempo do Prefetch, atividade de aplicativos/CPU do SRUM, UserAssist, Linha do tempo do Windows (`ActivitiesCache.db`) |
| `Registry` | Chaves e valores gerais dos hives, incluindo registros recuperados |
| `SecurityProducts` | Histórico de detecções do Defender; metadados da quarentena do Defender e conteúdo extraído opcional; configurações de segurança (Defender, UAC, proteção de credenciais, RDP, firewall, registro em log) |
| `ShellHistory` | Histórico de comandos do PowerShell PSReadLine; o horário de modificação do arquivo é metadado, sem horários de execução dos comandos; os históricos dos shells Unix (Git Bash e WSL) e dos prompts do Python e do Node.js |
| `SystemInformation` | Nomes, versão do Windows, fuso horário, último desligamento, perfis, SIDs e política de auditoria; dados de diagnóstico (`EventTranscript.db`); energia/capacidade, mapas de identidade e provedores desconhecidos do SRUM |

As categorias ajudam a organizar as investigações; não são prova de uma atividade específica. Por exemplo,
entradas do Amcache e do ShimCache, por si sós, não estabelecem execução. O SRUM registra o uso de recursos;
consulte o guia de artefatos antes de tirar conclusões sobre a execução de um programa.

CSV, JSON e JSONL usam as mesmas categorias. Um arquivo `<artifact>-logs.txt` por tarefa de analisador contém seu
comando exato e suas mensagens; por exemplo, `HOST1/FileSystem/MFT-logs.txt` e
`HOST1/ProcessExecution/Prefetch-logs.txt`. JSON e JSONL usam os mesmos nomes de arquivo de log.
O Amcache e as Jump Lists têm, cada um, um log compartilhado ao lado de suas tabelas prefixadas. As tabelas dos provedores do SRUM são colocadas diretamente
em `NetworkActivity`, `ProcessExecution` e `SystemInformation`, com um arquivo compartilhado
`SystemInformation/SRUM-logs.txt`. Nenhum subdiretório `logs/` é criado.

Os nomes de arquivo CSV padrão são `Registry-SAM.csv`, `LNK.csv`, `RecycleBin.csv`, `RdpCache.csv`, `Registry-RecentDocs.csv`, `Registry-ShimCache.csv`, `LogFile.csv`,
`I30.csv`, `MFT.csv`, `UsnJournal.csv`, `Boot.csv`, `SecureSDS.csv`, `Registry-Networks.csv`, `Registry-Persistence.csv`, `Registry-Services.csv`, `Registry-TaskCache.csv`, `Registry-BCD.csv`,
`PersistenceHunter.csv`,
`PCA.csv`,
`CLRUsageLogs.csv`,
`BitsJobs.csv`,
`CryptnetUrlCache.csv`,
`FirewallLogs.csv`,
`NotepadTabs.csv`,
`WebAccessLogs-Requests.csv`, `WebAccessLogs-SigmaAlerts.csv`,
`NTDS.csv`,
`PowerShellHistory.csv`, `PowerShellTranscripts.csv`,
`ShellHistory.csv`,
`ScheduledTasks.csv`, `WMIRepository.csv`,
`Registry-LsaSecrets.csv`,
`DPAPI.csv`,
`GroupPolicy.csv`, `Registry-GroupPolicy.csv`,
`PrefetchTimeline.csv`, `Prefetch.csv`, `Registry-UserAssist.csv`, `Registry-AppCompat.csv`, `Registry-Office.csv`, `Registry-FeatureUsage.csv`, `Registry-AppHistory.csv`, `Registry-MRU.csv`, `Registry-SystemInfo.csv`, `Registry-RemoteAccess.csv`, `RemoteAccessLogs.csv`, `Registry-OpenSaveMRU.csv`, `Registry-InstalledPrograms.csv`, `Registry-BAM.csv`, `Registry-MuiCache.csv`, `Registry-ShellBags.csv`, `Registry-USB.csv`, `Registry-SecuritySettings.csv`, `Registry-AuditPolicy.csv`, `Registry-Dump.csv`,
`DefenderHistory.csv`, `DefenderLogs.csv`, `DefenderQuarantine.csv`, `Thumbcache.csv`, `WindowsSearch.csv`, `ActivitiesCache.csv`, `Notifications.csv`, `CapabilityAccess.csv` e `EventTranscript.csv`. As tabelas derivadas do Registro usam o prefixo `Registry-`, incluindo
`Registry-ShimCache.csv`, `Registry-UserAssist.csv`, `Registry-BAM.csv` e `Registry-SystemInfo.csv`.
As chaves e valores gerais dos hives ficam em `Registry-Dump.csv`. As tabelas do Amcache são
`FileExistence/Registry-Amcache-Devices.csv`, `Registry-Amcache-Files.csv`
e `Registry-Amcache-Summary.csv`. As Jump Lists usam
`FileAndFolderOpening/JumpLists-AutomaticDestinations.csv` e
`JumpLists-CustomDestinations.csv`. Não há subdiretórios para o Amcache nem para as Jump Lists.
As tabelas do SRUM usam nomes de arquivo `SRUM-` diretamente sob sua categoria, por exemplo
`NetworkActivity/SRUM-NetworkConnections.csv`.
As solicitações do IIS ficam em `NetworkActivity/IIS-Requests.csv`, com `IIS-logs.txt`. Com `--sigma` ou
`--sigma-rules`, as correspondências com as regras ficam em `IIS-SigmaAlerts.csv`; consulte
[Logs W3C do IIS e HTTPERR](execution.md#parse-file-iis).
As tabelas do Registro de acesso do usuário ficam em `LateralMovement`, um arquivo por tabela, como
`UAL-Clients.csv` e `UAL-SystemIdentity.csv`, com `UAL-logs.txt`; consulte
[Registro de acesso do usuário (UAL)](../artifacts/ual.md#automatic-parsing).
As tabelas da Política de Grupo ficam em `LateralMovement`, um arquivo por tabela, como `GPO-GPOs.csv` e
`GPO-Affected.csv`, com `GPO-logs.txt`; consulte
[Análise de Política de Grupo](gpo-analysis.md#in-auto-parse-and-super-timeline).
As contas do Active Directory ficam em `LateralMovement/NTDS.csv`, ao lado das tabelas da Política de Grupo,
com `NTDS-logs.txt`; consulte [Contas do Active Directory](../artifacts/ntds.md#automatic-parsing).
Os registros do DPAPI ficam em `Accounts/DPAPI.csv`, com `DPAPI-logs.txt`. Eles contêm metadados e o que o próprio
`DPAPI_SYSTEM` do computador abre, com apenas o tamanho dos segredos; consulte
[Credenciais e chaves do DPAPI](../artifacts/dpapi.md#automatic-parsing).
Os registros do cache de bitmaps do RDP ficam em `LateralMovement/RdpCache.csv`, e a colagem de cada arquivo de
cache fica em `LateralMovement/RdpCache/<user>/<cache file>/`, com todos os blocos ao lado quando
`--extract-rdp-tiles` é informado; consulte [Cache de bitmaps do RDP](../artifacts/rdp-cache.md#automatic-parsing).
As tabelas dos navegadores web ficam em `BrowserActivity`: `Browser-History.csv`, `Browser-Downloads.csv`,
`Browser-Cookies.csv` e `Browser-FormHistory.csv`, com `Browser-logs.txt`; consulte
[Navegadores web](../artifacts/browser.md#automatic-parsing). As tabelas WebCache do Internet Explorer e do Edge
legado também ficam lá: `WebCache-History.csv`, `WebCache-Downloads.csv`,
`WebCache-Cookies.csv`, `WebCache-Entries.csv` e `WebCache-Containers.csv`, com
`WebCache-logs.txt`; consulte [Internet Explorer e Edge legado](../artifacts/webcache.md#automatic-parsing).
As tabelas do Outlook ficam em `Communication`: `Outlook-Files.csv`, `Outlook-Folders.csv`,
`Outlook-Items.csv`, `Outlook-Recipients.csv`, `Outlook-Attachments.csv`, `Outlook-Contacts.csv`,
`Outlook-Calendar.csv` e `Outlook-Tasks.csv`, com `Outlook-logs.txt`; consulte
[Outlook](../artifacts/outlook.md#automatic-parsing). As notificações do Windows ficam em
`Communication/Notifications.csv`, com `Notifications-logs.txt`; consulte
[Notificações do Windows](../artifacts/notifications.md#timeline-behavior).
Consulte a [tabela completa de posicionamento do SRUM](../artifacts/srum.md#categorized-auto-parse-output).

Os logs correspondem ao nome do artefato com iniciais maiúsculas, como `Registry-SAM-logs.txt`, `PrefetchTimeline-logs.txt`
e `Registry-UserAssist-logs.txt`. Os arquivos JSON/JSONL usam as mesmas raízes de nome, por exemplo `MFT.jsonl`; o
identificador `Artifact` do registro é `mft` para consultas. As saídas com várias tabelas têm
`Registry-Amcache-logs.txt` ou `JumpLists-logs.txt` ao lado de suas tabelas. O log compartilhado do SRUM fica
em `SystemInformation`.


O `manifest.json` registra o `Hostname` original descoberto, a identidade `Comp` única da saída/dos registros,
a procedência do nome do host, os caminhos das evidências, a `Category` do artefato, as linhas de comando, a duração, o código
de saída, o caminho do resultado, o caminho do log, a linha do tempo JSONL solicitada e qualquer erro de exportação, se a extração do Defender foi solicitada,
e se cada tarefa
foi concluída com sucesso, concluída parcialmente, ignorada ou falhou. Uma tarefa que leu bancos de dados ESE sujos os lista em
`EseLogReplay`, com os logs de transação reproduzidos ou o motivo pelo qual não foram reproduzidos.

O auto-parse não grava nenhum caminho absoluto, de modo que os resultados podem ser compartilhados sem mostrar onde estão as evidências,
os resultados ou o Juntei no sistema de análise:

- Os caminhos das evidências são relativos ao diretório de evidências. O terminal lista cada computador com seu
  diretório nas evidências (`HOST1: ./HOST1_F`), e os analisadores são executados no diretório de evidências e
  recebem esses caminhos. As colunas de caminho de origem dos resultados (`SourceFile`, `SourcePath`, …), os logs
  e os campos `EvidenceRoot` e `WindowsDirectories` dos manifestos mostram onde cada arquivo está nas
  evidências (`./HOST1_F/C/Windows/Prefetch/CMD.EXE-6D6290C5.pf`).
- Os caminhos de resultados dos manifestos e dos logs (`Output`, `OutputFiles`, `Log`, `JSON-Timeline`, os
  caminhos de saída em `Command`) e o `ExtractedFile` do Defender são relativos ao diretório de saída
  (`./HOST1/ProcessExecution/Prefetch.csv`, `../siem.jsonl` para uma linha do tempo ao lado dele). `Command`
  começa com o nome do programa (`juntei`); seus caminhos de evidências são relativos ao diretório de
  evidências, e seus caminhos de saída, ao diretório de saída.
- `EvidenceDirectory` e `OutputDirectory` são os nomes dos dois diretórios. `ManifestVersion` 2
  marca os manifestos que registram os caminhos de resultados a partir do diretório de saída; manifestos anteriores não têm
  `ManifestVersion` e os registram como foram fornecidos a `-o`. Uma nova execução com `-C` lê ambos.
- O terminal mostra um caminho de saída ou de linha do tempo como foi fornecido quando ele é relativo, e a partir do
  diretório atual quando é absoluto (`../results/`).

Depois do número de processos paralelos, o terminal mostra o tamanho total dos arquivos dos
sistemas Windows encontrados (`Total filesize: 26.1 MiB`).

A mensagem de progresso mostra o computador e o artefato ativos, seguidos de um tamanho aproximado
da entrada, por exemplo `HOST1 / prefetch (~2.0 MiB)`. Um grupo de arquivos usa o tamanho combinado; cada
tarefa de MFT, LogFile ou Diário USN mostra o tamanho individual de sua entrada. As estimativas excluem os logs de transação
auxiliares e os arquivos de enriquecimento e não preveem o tamanho da saída analisada.

O `manifest.csv` fornece o mesmo índice de tarefas como uma tabela adequada para planilhas, com uma linha por
tarefa de analisador. Ele inclui `Comp`, o `Hostname` original, `FQDN`, `HostnameSource`, `EvidenceRoot`,
`Artifact`, `Category`, `OutputType`, `Purpose`, `Status`, `DurationMs`, `ExitCode`, `Output`, `OutputFiles`, `Log`,
`Error` e `Command`. `Purpose` é `artifact` para os resultados categorizados ou `json_timeline` para
a passagem JSONL nativa adicional usada com CSV. `OutputType` é o formato real de saída do analisador.
`Command` é um array JSON com o executável e seus argumentos, preservando espaços e aspas.
Para o SRUM, `Output` é o diretório do computador, `OutputFiles` é um array JSON com os caminhos de saída
exatos de seus provedores, e `Category` indica a localização do log compartilhado (`SystemInformation`).
Os arquivos são categorizados individualmente; `OutputFiles` também aparece no manifesto JSON.

Filtre `Status` por `skipped` ou `failed` para encontrar as tarefas que exigem análise; o `Error` de uma tarefa ignorada
pode estar vazio, com a explicação em seu arquivo `Log`.

Verifique também as tarefas WMI marcadas como `partial`. Se a decodificação deixar lacunas ou exigir uma geração anterior, o `auto-parse` mantém as linhas legíveis, inclui essas linhas na exportação JSONL combinada quando solicitada e termina com o código 1. Uma recuperação completa a partir de outra cópia da mesma geração gera apenas um aviso.

O resumo do terminal inclui o número total e o tamanho dos arquivos regulares existentes no momento sob o
diretório de saída, incluindo os dois manifestos, os logs dos analisadores e os arquivos extraídos. Links simbólicos
não são seguidos. Os tamanhos são escalonados automaticamente com o mesmo formatador de `Total filesize`, com
unidades como `KiB`, `MiB` e `GiB`:

```text
Results saved: output/ ( 125 files / 40.5 MiB )
```

As tabelas do Amcache e do SRUM usam `-Source1`, `-Source2` etc. quando vários bancos de dados de origem
foram coletados. O log compartilhado do analisador registra os caminhos originais e finais, e os registros JSON/JSONL
mantêm a procedência da origem. As tarefas CSV do Amcache/das Jump Lists listam seus caminhos exatos de tabela em
`OutputFiles` do manifesto; seu `Output` é o diretório da categoria investigativa. As exportações JSON e JSONL
do Amcache e das Jump Lists já são arquivos únicos chamados `Registry-Amcache.json[l]` e
`JumpLists.json[l]`. A linha do tempo combinada de `-j` mantém o mesmo conteúdo dos registros e os mesmos valores de `Artifact`.
`--clobber` usa o manifesto anterior para limpar as saídas registradas, incluindo nomes anteriores,
preservando os arquivos de categoria não relacionados. Uma coleta normal de um único volume grava os registros do `$MFT` e do Diário USN diretamente em
`FileSystem/MFT.csv` e `FileSystem/UsnJournal.csv`. Volumes coletados adicionais usam arquivos irmãos
numerados, como `FileSystem/MFT-2.csv` e `FileSystem/MFT-2-logs.txt`.

## Cópias de sombra do Kumade { #kumade-shadow-copies }

Passe a exportação completa do Kumade para `-d`. Mantenha `Plan.json` ou `Manifest.jsonl` junto às
pastas dos volumes. Não é preciso criar nem montar instantâneos. O formato antigo `C/VSS1_…` requer
espaço temporário no diretório de saída para isolar uma cópia dos arquivos atuais.

Cada origem tem seu inventário. `SourceVolume` e `KumadeSourceID` identificam o volume e a pasta de
origem. `SourceKind` distingue a coleta direta (`Live`), a cópia criada durante a coleta
(`CollectorSnapshot`) e as cópias anteriores (`Historical`). `ShadowCopyID` e `ShadowCopyCreatedUTC`
indicam o ID e o horário de criação quando conhecidos.

Abra `SystemInformation/ShadowCopyFindings.csv` na pasta histórica para localizar eventos EVTX e
chaves do Registro presentes apenas na cópia anterior, além de valores ausentes ou alterados.
`ComparisonUnavailable` sinaliza uma lacuna. Retenção, rotação e escopo da coleta também explicam
diferenças. A hora do evento ou da última gravação da chave não indica quando um dado desapareceu.

## Ingestão de JSON e em SIEM { #json-and-siem-ingestion }

Todo registro JSON ou JSONL recebe dois campos de nível superior:

- `Comp`: o sistema de origem.
- `Artifact`: o analisador do Juntei que produziu o registro, como `mft` ou `prefetch-timeline`.

`-j, --json-timeline <FILE>` cria um arquivo JSONL adicional, independentemente do formato dos resultados
individuais. Todas as saídas categorizadas e seus logs são mantidos:

```bash
# Default CSV tables plus a SIEM timeline
juntei auto-parse -d evidence -o parsed -j parsed/timeline.jsonl

# Pretty JSON results plus a SIEM timeline
juntei auto-parse -d evidence -o parsed-json -t json -j parsed-json/timeline.jsonl

# Individual JSONL results plus a consolidated JSONL timeline
juntei auto-parse -d evidence -o parsed-jsonl -t jsonl -j parsed-jsonl/timeline.jsonl
```

O nome do arquivo é usado como fornecido; caminhos relativos são relativos ao diretório de trabalho atual.
Ele pode estar na raiz da saída, em outro subdiretório de saída não reservado ou fora do diretório
de saída. Evidências, manifestos, resultados/logs por computador e diretórios temporários dos analisadores não podem
ser usados como destino. Um arquivo existente exige `-C`; uma exportação que falha o mantém intacto.

No **modo CSV**, o Juntei executa uma passagem JSONL nativa adicional para que o arquivo do SIEM preserve os tipos
numéricos e booleanos, os dados aninhados, os campos brutos e os metadados que as tabelas CSV podem omitir. As
tarefas extras compartilham o mesmo limite de concorrência `-T`, não extraem novamente o conteúdo da quarentena e
têm logs auxiliares `*-json-timeline-logs.txt` separados. Ambos os manifestos distinguem sua finalidade e
seu formato de saída. Os arquivos JSONL temporários são removidos após uma execução bem-sucedida; eles são mantidos se um
analisador ou a exportação falhar. Planeje o tempo de processamento extra e o espaço temporário em disco.

No **modo JSON**, o Juntei transmite os resultados existentes para um JSONL compacto sem analisar novamente as
evidências. Os relatórios do Amcache são expandidos nos mesmos registros individuais de resumo, arquivo e dispositivo
do JSONL nativo. No **modo JSONL**, os registros anotados existentes são combinados diretamente.
Todos os modos usam a mesma estrutura de registro para SIEM. O conjunto de dados mantém os carimbos de data/hora e os campos
nativos dos artefatos; ele não inventa um carimbo de data/hora de evento comum nem ordena globalmente artefatos heterogêneos.

Uma tabela `Findings` é preservada apenas se estiver presente em um relatório antigo; as novas saídas do analisador não a criam.

```bash
jq -c 'select(.Comp == "HOST1" and .Artifact == "prefetch")' parsed/timeline.jsonl
jq -r 'select(.Artifact == "mft") | .FullPath? // empty' parsed/timeline.jsonl
```

O `manifest.json` registra o caminho `JSON-Timeline` solicitado e qualquer `JSON-TimelineError`. Seus registros
de tarefa, e o `manifest.csv`, continuam apontando para as saídas de artefatos mantidas. As tarefas CSV bem-sucedidas exclusivas da linha do tempo
referenciam o arquivo JSONL final em vez dos arquivos temporários excluídos. Se algum analisador falhar, a
execução termina sem sucesso e a linha do tempo contém apenas os resultados bem-sucedidos; inspecione os manifestos
e os logs das categorias antes de tratá-la como completa. O resumo de contagem/tamanho de arquivos abrange os arquivos dentro
do diretório de saída; uma linha do tempo externa é relatada separadamente como `JSONL timeline: <FILE>`.

## Desempenho { #performance }

As tarefas dos analisadores são processos separados, de modo que artefatos que exigem muita CPU podem ser executados ao mesmo tempo, e um dano em
um analisador não consegue encerrar a execução inteira. Por padrão, o Juntei usa o número de CPUs lógicas. Limite a
concorrência quando as evidências estiverem em um disco lento ou o sistema tiver pouca memória:

```bash
juntei auto-parse -d evidence -o parsed -T 4
```

## Uso { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei auto-parse -d <EVIDENCE> -o <OUTPUT> [OPTIONS]

Web Server Sigma:
      --sigma               Scan IIS, Apache, Nginx and Tomcat requests with the bundled webserver Sigma rules
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)

Input:
  -d, --directory <EVIDENCE>       Evidence directory containing one or more collected Windows systems
      --max-depth <DEPTH>          Maximum directory depth at which to discover a Windows directory [default: 10]
      --vhdx                       Parse VHDX images natively on Linux, macOS and Windows (read-only; temporary disk space required)
      --e01                        Parse E01/Ex01 images natively (split images from their first segment; temporary disk space required)
      --temp-dir <DIR>             Directory for private image staging (default: output filesystem)
      --image-layout <LAYOUT>      Source layout for native directory indexes (auto detects Windows at the volume root) [default: auto] [possible values: auto, disk, collection]
      --map-drive <LETTER=VOLUME>  Assign a drive letter in one image, e.g. D=Volume-3 (repeatable)
      --no-log-replay              Read ESE databases without replaying transaction logs

Output:
  -o, --output <DIR>                  New directory in which to create per-computer results
  -t, --output-type <TYPE>            Output type: csv (default), json, or jsonl [default: csv]
  -j, --json-timeline <FILE>          Create a single JSONL timeline to import into a SIEM
  -Z, --timezone <OFFSET>             Display parsed timestamps using a fixed UTC offset (UTC by default) [default: +00:00]
  -C, --clobber                       Overwrite outputs in an existing directory (never deletes unrelated files)
  -x, --extract-defender-quarantined  Extract Defender-quarantined files
      --extract-rdp-tiles             Save each RDP bitmap cache tile as a BMP image too, not only the collages

Performance:
  -T, --threads <N>  Parser processes to run at once (default: logical CPU count)

Parsing:
      --code-page <NUMBER>  Windows code page for ANSI strings in LNK files, Jump Lists, ShellBags and OpenSaveMRU [default: 1252]
      --mft-slack           Recover the file names left in the slack of $MFT records

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

Use um novo diretório de saída sempre que for viável. `-C` remove ou sobrescreve apenas os destinos exatos
gerados por esta execução, para que um artefato agora ausente não deixe um resultado desatualizado. Ele não exclui
arquivos não relacionados nem a árvore de saída inteira. Ele também remove os diretórios
`SecurityProducts/DefenderQuarantined/` e `LateralMovement/RdpCache/` de cada computador, e o diretório
reservado `defender-quarantined/` do layout plano anterior, antes da análise, quer a nova execução use `-x` ou
`--extract-rdp-tiles`, quer não.

Use um diretório de saída novo ao deixar um layout plano mais antigo. Os arquivos CSV/JSON anteriores
não são realocados nem excluídos automaticamente.

!!! danger "Trate o conteúdo extraído do Defender como malware"
    `-x, --extract-defender-quarantined` grava o conteúdo em quarentena em disco, no diretório
    `SecurityProducts/DefenderQuarantined/` de cada computador. Os fluxos binários recuperados terminam em `.quarantined`, e o Juntei
    remove a permissão de execução. Cada descritor de segurança binário também recebe um relatório legível `.security_descriptor.txt`
    com proprietário, permissões e SDDL. Nunca execute os payloads recuperados. Use um sistema de análise
    isolado e espere que o antivírus ou o EDR gere alertas sobre o conteúdo recuperado ou o remova.

Consulte [como ler o descritor de segurança recuperado](../artifacts/defender-quarantine.md#reading-the-recovered-security-descriptor)
para conhecer os campos do relatório e suas limitações forenses.

O auto-parse também lê as conexões remotas dos usuários (RDP, PuTTY, WinSCP e unidades mapeadas).

## Criar uma super linha do tempo cronológica { #build-a-chronological-super-timeline }

Depois da análise, use o [`super-timeline`](super-timeline.md) para expandir os carimbos de data/hora
registrados em eventos rotulados. Adicione `--sort` para ordená-los considerando todos os computadores e
artefatos:

```bash
juntei super-timeline -d output/ -o SuperTimeline.csv --sort
```

A exportação `-j, --json-timeline` já existente continua sendo um arquivo JSONL que combina os registros
nativos. Ela preserva os esquemas dos analisadores; não expande campos de carimbo de data/hora nem ordena
eventos. Guarde-a, junto com os resultados individuais dos analisadores, para a revisão no nível das
evidências.

## Histórico do PowerShell { #powershell-history }

Arquivos `<Host>_history.txt` diretamente em uma pasta `PSReadLine` são descobertos recursivamente e copiados durante o staging de VHDX/E01. Arquivos com o mesmo sufixo fora dessa pasta são excluídos; analise explicitamente cópias renomeadas ou em locais personalizados com `parse-file powershell-history -f <FILE>`.

Os resultados são salvos como `ShellHistory/PowerShellHistory.csv` (ou `.json`/`.jsonl` conforme o formato escolhido), com as entradas habituais do manifesto e do log do parser. `FileLastWriteTime` é o horário de modificação do arquivo de origem, incluindo metadados originais da imagem, nunca um horário de execução de comando. `auto-parse -Z` altera seu deslocamento de exibição junto com os outros horários de saída; o parser independente não tem opção `-Z`. A linha do tempo combinada de `-j` inclui as linhas do histórico. Elas não têm horários; por isso, o `super-timeline` não gera eventos a partir delas e as conta como registros sem horário. Veja [Histórico do PowerShell](../artifacts/powershell-history.md).

## Transcrições do PowerShell { #powershell-transcripts }

Arquivos chamados `PowerShell_transcript.*.txt` são encontrados em qualquer pasta e copiados durante o staging de VHDX/E01. Os resultados são salvos como `ShellHistory/PowerShellTranscripts.csv` (ou `.json`/`.jsonl` conforme o formato escolhido). Os horários são o horário local do computador, sem deslocamento; por isso, o `-Z` os mantém como foram gravados e o `super-timeline` precisa de `--assume-offset` para posicioná-los. Comandos sem horário de início ficam apenas nos resultados da análise. Veja [Transcrições do PowerShell](../artifacts/powershell-transcripts.md).

## Históricos de shells Unix e REPLs { #unix-shell-and-repl-histories }

Os arquivos `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `.local\share\fish\fish_history`, `.python_history` e `.node_repl_history` são encontrados nos perfis de usuário, de serviço e do sistema e nas pastas pessoais das distribuições do WSL (`rootfs\home\<user>` e `rootfs\root`, além de `lxss\home\<user>` e `lxss\root` na primeira versão do WSL), e são copiados durante o staging de VHDX/E01. Os mesmos nomes em outras pastas ficam de fora. Os resultados são salvos como `ShellHistory/ShellHistory.csv` (ou `.json`/`.jsonl` conforme o formato escolhido). Os horários estão em UTC; por isso, o `-Z` os exibe no deslocamento escolhido, e o `super-timeline` gera um evento a partir de cada entrada com horário. A maioria das entradas não tem horário e fica apenas nos resultados da análise. Veja [Histórico de shells Unix e REPLs](../artifacts/shell-history.md).

## Abas do Bloco de Notas { #notepad-tabs }

Arquivos nomeados com um GUID (`<GUID>.bin`, `<GUID>.0.bin` e `<GUID>.1.bin`) nas pastas `TabState` e `WindowState` são encontrados em qualquer perfil e copiados durante a preparação das imagens VHDX/E01. Os mesmos nomes em outras pastas são ignorados. Os resultados são salvos como `FileAndFolderOpening/NotepadTabs.csv` (ou `.json`/`.jsonl` conforme o formato escolhido). Os horários de arquivo armazenados estão em UTC; por isso, o `-Z` os exibe no deslocamento escolhido, e o `super-timeline` gera um evento a partir do horário de arquivo armazenado de cada aba. Veja [Abas do Bloco de Notas](../artifacts/notepad-tabs.md).

## Caches de miniaturas { #thumbnail-caches }

Os arquivos `thumbcache_*.db`, entre eles o `thumbcache_idx.db`, são encontrados em qualquer pasta e copiados durante o staging de VHDX/E01. Os resultados são salvos como `FileExistence/Thumbcache.csv` (ou `.json`/`.jsonl` conforme o formato escolhido), uma linha por miniatura em cache. As imagens não são salvas; para obtê-las, execute `parse-file thumbcache --extract <DIR>` nas pastas `Explorer` coletadas. Apenas o índice do Windows Vista tem horários, os da última modificação dos arquivos de origem: o `-Z` os exibe no deslocamento escolhido, e o `super-timeline` gera um evento a partir de cada um. Veja [Cache de miniaturas](../artifacts/thumbcache.md).
