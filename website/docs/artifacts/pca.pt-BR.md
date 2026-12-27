# Logs do Assistente de Compatibilidade de Programas { #program-compatibility-assistant-logs }

## O que os logs registram { #what-the-logs-record }

O serviço Assistente de Compatibilidade de Programas (PCA) (`PcaSvc`) monitora os programas em busca de
problemas de compatibilidade. Desde o Windows 11 22H2, ele também mantém três arquivos de texto. O
`parse-file pca` lê:

- **`PcaAppLaunchDic.txt`**: uma linha por programa, com o caminho completo e o último horário em que o
  programa foi iniciado (`LastLaunch`). Um programa executado novamente atualiza sua linha. Os testes da
  Sygnia encontraram inicializações a partir da área de trabalho e de janelas de outros programas
  (Explorador de Arquivos, a página de downloads de um navegador, 7-Zip), também via RDP, mas não
  inicializações a partir da linha de comando, por uma tarefa agendada ou com o PsExec.
- **`PcaGeneralDb0.txt` e `PcaGeneralDb1.txt`**: uma linha por evento de compatibilidade, com o horário,
  um tipo de registro, o caminho do programa, a descrição, o fornecedor e a versão do arquivo, o ID de
  programa dele e uma mensagem. A Sygnia identificou quatro tipos de registro:
  - `0`, um instalador que falhou ou foi encerrado durante a instalação (`InstallerFailed`);
  - `1`, um driver que o Windows bloqueou (`DriverBlocked`), com um motivo como `BlockReasonHvci`;
  - `2`, um programa que terminou com um código de saída diferente de zero (`AbnormalExit`), com o código;
  - `3`, uma chamada a um resolvedor do PCA (`PcaResolve`), com o nome e o resultado dele.

<span class="evidence-strength">Melhor conclusão:</span> o programa no caminho registrado foi
iniciado no horário registrado (`LastLaunch`), ou foi executado e terminou com o código registrado
(`AbnormalExit`). Um horário de inicialização é apenas a última inicialização que o dicionário de
inicializações registrou. A ausência de entradas não mostra que um programa nunca foi executado.

## Localização e coleta { #location-and-collection }

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

A entrada por diretório e o `auto-parse` encontram os arquivos pelo nome, em qualquer pasta. O Windows
grava em um dos bancos de dados gerais até ele atingir cerca de 2 MB; depois, limpa o outro e continua
nele, de modo que são mantidos entre 2 e 4 MB de eventos. Colete a pasta `pca` inteira. O Kumade a
coleta por padrão.

Os dados do Registro do Assistente de Compatibilidade de Programas (`Compatibility Assistant\Store`) são
um artefato separado: consulte [Compatibilidade de aplicativos](appcompat.md).

## Cuidados para o analista { #analyst-cautions }

- **Os horários estão em UTC.** A Sygnia constatou que os horários do dicionário de inicializações estão
  em UTC. Os bancos de dados gerais usam o mesmo relógio: na máquina virtual de teste pública, a última
  inicialização do MusicBee é às 16:07:48.304, e o registro de resolução do PCA que ela causou, às
  16:07:48.536.
- **Apenas algumas inicializações são registradas.** Um programa iniciado a partir da linha de comando,
  de um script, de um serviço, de uma tarefa agendada ou remotamente não deixa linha de inicialização. Na
  máquina virtual de teste pública, o FreeFileSync tem saídas anormais depois da sua última inicialização
  registrada: ele foi executado novamente de um jeito que o dicionário de inicializações não registrou.
- **Uma linha de inicialização pode perder o horário.** O Windows grava o dicionário de inicializações
  na página de código ANSI (CP-1252) e corta a linha no primeiro caractere fora dela, como uma letra
  cirílica ou japonesa. O caminho parcial é mantido sem `Time`, e `Problems` informa o motivo. A Sygnia
  também constatou que, a partir daí, o Windows deixa de adicionar novos programas ao arquivo.
- **Os bancos de dados gerais alteram os caminhos.** Os caminhos ficam em letras minúsculas, a letra da
  unidade é removida, as pastas muitas vezes são substituídas por variáveis como `%programfiles%` e
  `%USERPROFILE%`, e o nome de usuário é substituído (`%USERNAME%`, ou caracteres `x` depois de
  `\users\`). Relacione-os com o dicionário de inicializações e com outros artefatos pelo final dos
  caminhos.
- **`ProgramID` é o ID de programa do Amcache.** Procure-o em `InventoryApplication` e
  `InventoryApplicationFile` do Amcache.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file pca <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      Parse one file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -d evidence/ -t jsonl | jq 'select(.EventType == "LastLaunch")'
juntei parse-file pca -f PcaGeneralDb0.txt -o pca-db0.csv
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para
stdout. Sem nenhuma das duas opções, apenas um resumo é exibido: os arquivos e os registros contados, as
inicializações mais recentes e os programas com mais saídas anormais. Adicione `-C` para sobrescrever uma
saída existente. A saída nunca é gravada sobre um dos arquivos de entrada, mesmo com `-C`.

O Juntei grava um registro por linha, na ordem do arquivo. Danos não interrompem a execução. Um arquivo
vazio, ou um arquivo com o nome certo mas sem nenhuma linha no seu formato, é relatado e ignorado. Uma
linha truncada ou com uma data que não existe mantém seu registro, e `Problems` informa o que estava
errado.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `Time` | O horário gravado, como UTC (RFC 3339, terminando em `Z`), com precisão de milissegundos. Vazio quando a linha não tem um horário válido. |
| `TimeZone` | `UTC` quando há um `Time`. |
| `Log` | `PcaAppLaunchDic`, `PcaGeneralDb0` ou `PcaGeneralDb1`. |
| `EventType` | `LastLaunch`, `InstallerFailed`, `DriverBlocked`, `AbnormalExit`, `PcaResolve`, ou `Other` para outro tipo de registro. |
| `RecordType` | O tipo de registro do banco de dados geral, como foi gravado (de `0` a `4`). Outras ferramentas o chamam de status de execução. |
| `Path` | O caminho do programa, como foi gravado. |
| `PathUser` | Pasta de perfil em `Users` na raiz do volume. Fica em branco para nomes mascarados, compartilhamentos de rede e pastas aninhadas em outros locais. O caminho por si só não identifica quem iniciou o programa. |
| `Description` | A descrição do arquivo, do banco de dados geral. |
| `Vendor` | O fornecedor (empresa) do arquivo, do banco de dados geral. |
| `Version` | A versão do arquivo, do banco de dados geral. |
| `ProgramID` | O ID de programa do Amcache, do banco de dados geral. |
| `ExitCode` | O código de saída de uma saída anormal, tirado da mensagem (`0xc0000005`). |
| `Message` | A mensagem do banco de dados geral, como foi gravada. |
| `SourceFile` | O arquivo lido, relativo ao diretório de entrada, ou o nome dele com `-f`. |
| `Line` | O número da linha no arquivo. |
| `Problems` | Uma linha cortada ou danificada, texto inválido ou um caminho que não é Unicode. Não suprima. |

JSON e JSONL mantêm os mesmos campos: `Line` é um número, `Problems` é uma lista e valores vazios são
`null`.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `ProcessExecution/PCA.csv` (ou `.json`/`.jsonl`) e os adiciona à
linha do tempo combinada `-j`. Com `-Z`, os horários são exibidos nesse deslocamento. O `super-timeline`
gera um evento a partir do `Time` de cada registro: `PCA last launch`, `PCA abnormal process exit`,
`PCA installer failed`, `PCA driver blocked` ou `PCA resolve called`.

## Estratégia de investigação { #investigation-strategy }

1. Liste os registros `LastLaunch` em pastas graváveis pelo usuário (`Downloads`, `AppData`, `Temp`) e
   em unidades removíveis ou de rede, com os horários deles.
2. Procure programas que não existem mais no disco: a linha de inicialização permanece depois que o
   arquivo é excluído.
3. Leia os registros `AbnormalExit` em busca de ferramentas que travaram ou foram interrompidas, e os
   registros `DriverBlocked` em busca de drivers vulneráveis que um atacante tentou carregar.
4. Relacione `ProgramID` com o Amcache para obter os hashes do arquivo, e compare os horários com o
   Prefetch, o BAM e os logs de eventos.

## Versões testadas { #tested-versions }

Os testes usam arquivos públicos com resultados que outras ferramentas leram de forma independente:

- Arquivos do Windows 11 Pro 22H2 do DFIRArtifactMuseum, da máquina virtual do artigo de Andrew Rathbun,
  conferidos com o PCAParser dele: todas as 231 linhas, com todos os campos iguais.
- Os arquivos de teste do plaso, conferidos com os analisadores de PCA do plaso.
- Arquivos escritos para os testes a partir da pesquisa da Sygnia: um caminho em CP-1252, uma linha
  cortada em um caractere fora do CP-1252, finais de linha CRLF, um registro do banco de dados geral de
  cada tipo, linhas truncadas, datas que não existem e um arquivo vazio.

## Mais detalhes { #further-details }

- [Compatibilidade de aplicativos](appcompat.md): os dados do Registro do Assistente de Compatibilidade de Programas
- [Amcache](amcache.md): os IDs de programa, com hashes
- [Sygnia: Um mergulho no novo artefato PCA do Windows 11](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR: Novo artefato de evidência de execução do Windows 11 Pro (22H2)](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [Analisadores de PCA do plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
