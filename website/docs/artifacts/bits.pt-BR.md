# Trabalhos do BITS { #bits-jobs }

## O que a fila registra { #what-the-queue-records }

O Serviço de Transferência Inteligente em Segundo Plano (BITS) faz downloads e uploads de arquivos em segundo
plano para outros programas: o Windows Update, o Microsoft Edge, o Defender e muitos outros programas o usam,
assim como o `bitsadmin` e o `Start-BitsTransfer` do PowerShell. Cada transferência é um **trabalho** (job) com
um ou mais **arquivos**. O BITS mantém sua fila em um banco de dados ESE, o `qmgr.db`: uma linha por trabalho
na tabela `Jobs` e uma por arquivo na tabela `Files`, cada uma com um GUID e um registro binário.

Um trabalho guarda seu nome, sua descrição, seu tipo (download, upload ou upload com resposta), o estado, a
prioridade, o SID do proprietário, o programa que o criou, uma linha de comando de notificação opcional que o
BITS executa como o proprietário quando o trabalho termina ou falha, as configurações de proxy, os erros, as
configurações de nova tentativa e três horários: quando o trabalho foi criado, quando foi alterado pela última
vez e quando terminou a transferência. Um arquivo guarda sua URL, o caminho local, o nome do arquivo
temporário, os tamanhos, os intervalos de bytes e o horário do arquivo na origem.

Atacantes usam o BITS para baixar ferramentas e para executar um programa de novo mais tarde: a linha de
comando de notificação é executada sempre que o trabalho é concluído ou falha, e um trabalho pode esperar por
dias (MITRE ATT&CK [T1197](https://attack.mitre.org/techniques/T1197/)).

<span class="evidence-strength">Melhor conclusão:</span> um programa executado como o proprietário colocou na
fila a transferência do arquivo no horário de criação e, no último salvamento, o BITS tinha o estado, os
tamanhos e o erro mostrados. Uma linha de comando de notificação em um trabalho atual será executada quando o
trabalho terminar. A fila não registra se o programa de notificação já foi executado.

## Localização e coleta { #location-and-collection }

```text
C:\ProgramData\Microsoft\Network\Downloader\qmgr.db
C:\ProgramData\Microsoft\Network\Downloader\edb.log, edb00001.log, ..., edb.chk, edbres*.jrs
```

Colete a pasta `Downloader` inteira. O BITS mantém o banco de dados aberto, então uma cópia feita em um
computador em execução costuma estar suja (dirty): suas alterações mais recentes estão apenas nos logs de
transação (`edb*.log`) e no checkpoint (`edb.chk`) ao lado dele. O `parse-ese bits` os reproduz em memória,
como todo comando `parse-ese`; consulte [Reprodução de logs do ESE](../commands/ese-recover.md). A entrada por
diretório e o `auto-parse` encontram todos os `qmgr.db` e, quando a evidência é uma imagem de disco, os logs são
copiados junto com o banco de dados.

O Windows Vista ao 8.1 (e o Server 2008 ao 2012 R2) guardavam a fila em `qmgr0.dat` e `qmgr1.dat`, em outro
formato. O `parse-ese bits` ainda não os lê: uma busca por diretório os lista como não lidos e continua.

## Cuidados para o analista { #analyst-cautions }

- **Trabalhos concluídos saem da fila.** Um trabalho é removido quando o programa que o criou o conclui ou o
  cancela, então os trabalhos atuais são os que ainda estão esperando, falhando, suspensos ou transferidos, mas
  ainda não confirmados. Versões mais antigas dos trabalhos e os registros de trabalhos removidos podem
  permanecer no arquivo do banco de dados: o Juntei os recupera por carving e os grava como registros `Carved`.
- **O estado é o do último salvamento.** O BITS grava um trabalho quando o estado dele muda, não a cada
  alteração de uma propriedade: uma descrição nova pode faltar até um salvamento posterior. Nos testes, um
  trabalho em erro transitório foi salvo como `Queued`, então o estado de erro transitório pode nunca aparecer.
- **A maioria dos trabalhos é legítima.** O Windows Update, o Edge e outros atualizadores usam o BITS todos os
  dias. Procure linhas de comando de notificação, trabalhos criados pelo `bitsadmin.exe` ou pelo
  `powershell.exe`, URLs que apontam para endereços IP ou hosts desconhecidos e caminhos locais em pastas de
  usuário, `Temp` ou `ProgramData`.
- **O proprietário é um SID.** O Juntei dá nome às contas conhecidas (SYSTEM, LOCAL SERVICE, NETWORK SERVICE)
  em `User`. Procure os outros SIDs no SAM, na chave `ProfileList` ou no Active Directory. A linha de comando de
  notificação é executada como o proprietário.
- **O criador é o primeiro programa.** `CreatorProgram` é o programa que criou o trabalho; um programa que o
  alterou depois não é registrado.
- **Um registro recuperado por carving é uma versão, não o trabalho.** Um trabalho recuperado mostra os campos e
  os horários daquela versão e lista os GUIDs dos arquivos que tinha naquele momento. O Juntei nunca o associa a
  arquivos pelo GUID: associe os valores de `FileID` manualmente e compare com o trabalho atual que tem o mesmo
  `JobID`.
- **O espaço livre guarda registros de outros programas.** Registros de arquivo recuperados sem um trabalho,
  como atualizações antigas do Edge, são comuns. Eles indicam que um arquivo foi transferido, mas não quando.
- **Os cabeçalhos personalizados são criptografados.** O BITS protege os cabeçalhos HTTP personalizados de um
  trabalho com a DPAPI; `CustomHeaders` só informa se o trabalho os tem.
- **O horário de origem vem do servidor.** `SourceFileTime` é o horário que o servidor informou para um arquivo
  baixado ou, em um upload, o horário da última gravação do arquivo local. Não é atividade neste computador.
- **Os horários estão em UTC.** Todos os horários são FILETIMEs em UTC.
- **Testado no Windows 11.** O layout dos registros não é documentado. Ele foi deduzido e conferido no
  Windows 11 (build 26300). Um campo com outro layout em outra versão interrompe a leitura daquele registro, que
  mantém o que foi lido e informa em `Problems` onde a leitura parou.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese bits <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find qmgr.db files
  -f, --file <FILE>      Parse one qmgr.db
      --no-log-replay    Read a dirty qmgr.db as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese bits -d evidence/ -o bits.csv
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.NotifyCommandLine != null)'
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.Record == "Current") | {JobName, State, RemoteName, LocalName}'
```

Use `-o` para salvar o arquivo em CSV, o formato padrão. Sem arquivo de saída, `-t json` ou
`-t jsonl` envia os registros para a saída padrão. Nos demais casos, o terminal resume os trabalhos
e arquivos atuais e recuperados, os trabalhos atuais por estado e proprietário e os primeiros 20
comandos de notificação distintos. Use `-C` para substituir um relatório. O Juntei protege os bancos
de entrada, seus logs de transações e as filas antigas encontradas na pesquisa em diretórios. Se
nenhum registro for lido, o relatório anterior é preservado.

O Juntei grava um registro por arquivo de cada trabalho, com os campos do trabalho repetidos, e um registro
para um trabalho sem arquivos. Os trabalhos atuais vêm primeiro, na ordem da tabela, com seus arquivos na ordem
em que o trabalho os lista; depois vêm os trabalhos recuperados, na ordem em que aparecem no arquivo do banco
de dados, os arquivos atuais que nenhum trabalho lista e os arquivos recuperados, também na ordem em que aparecem
no arquivo do banco de dados.
Cada registro recuperado distinto é gravado uma única vez, e as cópias de um registro atual ficam de fora.
Danos não interrompem a execução: um registro que não pode ser lido até o fim mantém o que foi lido, e
`Problems` informa onde a leitura parou.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `CreationTime` | Quando o trabalho foi criado (UTC, RFC 3339). |
| `ModificationTime` | Quando o trabalho foi alterado pela última vez (UTC). |
| `TransferCompletionTime` | Quando todos os arquivos do trabalho terminaram de ser transferidos (UTC). Vazio até lá. |
| `JobName` | O nome de exibição do trabalho, como o programa o definiu. |
| `Description` | A descrição do trabalho. |
| `JobID` | O GUID do trabalho, como o `bitsadmin` o mostra. |
| `JobType` | `Download`, `Upload` ou `UploadReply`. |
| `State` | `Queued`, `Connecting`, `Transferring`, `Suspended`, `Error`, `TransientError`, `Transferred`, `Acknowledged` ou `Cancelled`. |
| `Priority` | `Foreground`, `High`, `Normal` ou `Low`. |
| `OwnerSID` | O SID do proprietário do trabalho. |
| `User` | O nome do proprietário, para um SID conhecido. |
| `OwnerIntegrity` | O nível de integridade que o BITS registrou para o token do proprietário: `Low`, `Medium`, `High`, `System` e outros, ou o RID em hexadecimal. |
| `OwnerElevated` | Se o token do proprietário estava elevado. |
| `CreatorProgram` | O programa que criou o trabalho. |
| `NotifyCommandLine` | O comando que o BITS executa quando o trabalho é concluído ou falha. O BITS costuma armazenar o programa de novo no início dos parâmetros: nesse caso, este campo contém só os parâmetros; caso contrário, o programa seguido dos parâmetros. |
| `NotifyProgram`, `NotifyParameters` | O programa de notificação e seus parâmetros, como foram armazenados. |
| `NotifyFlags` | Quando o trabalho envia notificações: `JobTransferred`, `JobError`, `Disable`, `JobModification`, `FileTransferred`, `FileRangesTransferred` ou `None`. |
| `FileCount` | Quantos arquivos o trabalho lista. |
| `FileIndex` | A posição do arquivo na lista do trabalho, a partir de 1. |
| `FileID` | O GUID do arquivo. Para um arquivo recuperado, somente quando a linha do banco de dados em volta dele ainda existe. |
| `RemoteName` | A URL ou o caminho UNC do arquivo remoto (o destino, no caso de um upload). |
| `LocalName` | O arquivo local. |
| `TempName` | O arquivo temporário em que o BITS faz o download (`BIT*.tmp`) antes de renomeá-lo. |
| `BytesTotal` | O tamanho do arquivo. Vazio enquanto o BITS não o conhece. |
| `BytesTransferred` | Quantos bytes já foram transferidos. |
| `Ranges` | Os intervalos de bytes a baixar, como `offset:length` (`eof` até o fim). Vazio para o arquivo inteiro. |
| `SourceFileTime` | O horário da última gravação do arquivo remoto, em um download, ou do arquivo local, em um upload (UTC). |
| `VolumePath` | O volume do arquivo local, como um caminho de GUID de volume. |
| `ReplyFile` | O arquivo de resposta de um trabalho de upload com resposta. |
| `HttpMethod` | `GET`, ou `BITS_POST` para uploads. |
| `ProxyUsage` | `Preconfig` (as configurações do sistema), `NoProxy`, `Override` ou `AutoDetect`. |
| `ProxyList`, `ProxyBypassList` | Os proxies e os hosts que não passam por eles, para `Override`. |
| `CustomHeaders` | Se o trabalho tem cabeçalhos HTTP personalizados (armazenados criptografados, não exibidos). |
| `ACL-Flags` | Quais partes dos descritores de segurança dos arquivos o BITS copia: `Owner`, `Group`, `Dacl`, `Sacl` ou `None`. |
| `ErrorCode` | O último erro do trabalho, um HRESULT como `0x80072EE2` (tempo esgotado). |
| `ErrorContext` | Onde o erro ocorreu: `LocalFile`, `RemoteFile`, `GeneralTransport`, `RemoteApplication` e outros. |
| `TransientErrorCount` | Quantos erros transitórios o trabalho teve. |
| `RetryDelay` | Segundos que o BITS espera antes de tentar de novo após um erro transitório. |
| `NoProgressTimeout` | Segundos sem progresso antes que um erro transitório passe a ser um erro. |
| `MaxDownloadTime` | Segundos que o trabalho pode passar transferindo. |
| `TransferPolicy` | Os custos de rede em que o trabalho pode transferir, como flags `BITS_COST_STATE` em hexadecimal (`0x800000FF`: sempre). |
| `Record` | `Current` para uma linha da tabela `Jobs` ou `Files`, `Carved` para um registro encontrado nos bytes do arquivo. |
| `Page` | A página do banco de dados onde está a linha ou o registro recuperado. |
| `Offset` | Onde um registro recuperado começa no arquivo. |
| `SourceFile` | O banco de dados, relativo ao diretório de entrada. |
| `Problems` | Um registro que não pôde ser lido até o fim, uma linha cujo GUID difere do GUID do seu registro, um arquivo que nenhum trabalho lista ou um arquivo de trabalho sem linha. Não suprima. |

JSON e JSONL mantêm os mesmos campos: tamanhos, contagens, segundos, `Page` e `Offset` são números,
`OwnerElevated` e `CustomHeaders` são booleanos, `Ranges` é uma lista e valores vazios são `null`.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `NetworkActivity/BitsJobs.csv` (ou `.json`/`.jsonl`) e os adiciona à
linha do tempo combinada `-j`. O `super-timeline` gera até três eventos por registro, nos horários
`CreationTime` (`BITS job created`), `ModificationTime` (`BITS job last modified`) e
`TransferCompletionTime` (`BITS job transfer completed`) do trabalho, com a URL como caminho e o proprietário
como usuário. `SourceFileTime` fica nos detalhes. Um registro recuperado mantém seu deslocamento no ID do
evento, então seus eventos nunca são mesclados com os do trabalho atual.

## Estratégia de investigação { #investigation-strategy }

1. Leia as linhas de comando de notificação do resumo, atuais e recuperadas, e encontre os programas que elas
   executam.
2. Filtre os trabalhos criados pelo `bitsadmin.exe`, pelo `powershell.exe` ou por outros programas que não são
   atualizadores, e as URLs que apontam para endereços IP ou hosts incomuns.
3. Verifique para onde os arquivos foram (`LocalName`, `TempName`) no `$MFT`, no Diário USN e no histórico do
   Defender, e calcule o hash do que ainda estiver lá.
4. Compare os registros recuperados com os trabalhos atuais: um trabalho removido, ou uma URL ou linha de comando
   anterior, pode estar ali.
5. Correlacione os horários com o log de eventos `Microsoft-Windows-Bits-Client/Operational` (eventos 3,
   59 e 60: trabalho criado, transferência iniciada e transferência interrompida) e com os eventos de criação de
   processos do `bitsadmin.exe`.

## Versões testadas { #tested-versions }

Os testes usam uma fila real do Windows 11 (build 26300) com 16 trabalhos criados para esse fim: trabalhos do
SYSTEM e do NETWORK SERVICE, uploads e uploads com resposta, uma linha de comando de notificação, vários
arquivos passando por um proxy, trabalhos transferidos, com falha e suspensos e nomes com caracteres não ASCII,
além de versões anteriores dos trabalhos e downloads antigos do Edge no espaço livre. 568 valores conferiram
com o que o `Get-BitsTransfer` e o `bitsadmin` informaram para os mesmos trabalhos, e uma leitura independente
obteve os mesmos registros. Uma fila suja sintética, criada com o próprio ESE do Windows, é lida da mesma forma
que a recuperação do Windows a lê. O BitsParser da Mandiant lê os mesmos valores até onde seu layout alcança.
Filas do Windows 10 não foram testadas. Consulte [Validação dos analisadores](../resources/validation.md#bits-jobs).

## Mais detalhes { #further-details }

- [CryptnetUrlCache](cryptnet-url-cache.md): o que a CryptoAPI e o `certutil` baixaram
- [Persistence Hunter](../commands/persistence-hunter.md): recupera por carving as linhas de comando de notificação do BITS
- [Microsoft: Background Intelligent Transfer Service](https://learn.microsoft.com/en-us/windows/win32/bits/background-intelligent-transfer-service-portal)
- [Microsoft: BG_JOB_STATE](https://learn.microsoft.com/en-us/windows/win32/api/bits/ne-bits-bg_job_state)
- [Microsoft: IBackgroundCopyJob2::SetNotifyCmdLine](https://learn.microsoft.com/en-us/windows/win32/api/bits1_5/nf-bits1_5-ibackgroundcopyjob2-setnotifycmdline)
- [Microsoft: bitsadmin](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/bitsadmin)
- [MITRE ATT&CK: BITS Jobs (T1197)](https://attack.mitre.org/techniques/T1197/)
- [BitsParser](https://github.com/fireeye/BitsParser)
