# Abas do Bloco de Notas { #notepad-tabs }

## O que os arquivos registram { #what-the-files-record }

O Bloco de Notas do Windows 11, o aplicativo da Microsoft Store, abre com as abas que tinha quando foi fechado pela
última vez, incluindo o texto não salvo. Ele guarda essa sessão em duas pastas da sua pasta de pacote:

- **`TabState`**: um arquivo `<GUID>.bin` por aba. Uma aba aberta a partir de um arquivo guarda o caminho do arquivo,
  o tamanho e o horário da última gravação dele como o Bloco de Notas os leu ou salvou, a codificação e os finais de
  linha. Toda aba guarda a seleção, as configurações (quebra automática de linha, leitura da direita para a esquerda,
  caracteres de controle Unicode e, nas versões com suporte a Markdown, a formatação) e o texto. Enquanto o Bloco de
  Notas está em execução, cada alteração é acrescentada depois do texto como um bloco de edição: onde ela começa,
  quantos caracteres foram excluídos e os caracteres digitados ou colados. Quando é fechado, o Bloco de Notas grava o
  texto alterado por cima do texto antigo e descarta os blocos. Ao lado de um arquivo de aba, o Bloco de Notas pode
  manter dois pequenos arquivos de estado (`<GUID>.0.bin` e `<GUID>.1.bin`) com uma seleção e configurações mais
  recentes para essa aba.
- **`WindowState`**: duas cópias por janela, `<GUID>.0.bin` e `<GUID>.1.bin`. Cada uma lista as abas da janela em
  ordem pelos seus IDs, a aba ativa e a posição e o tamanho da janela. O Bloco de Notas grava as cópias alternadamente;
  por isso, a mais antiga fica uma alteração atrás e ainda pode listar uma aba que acabou de ser fechada.

O Bloco de Notas não guarda o texto não salvo em nenhum outro lugar: uma anotação digitada em uma aba sem título, ou
alterações em um arquivo que nunca foram salvas, existem apenas nesses arquivos. Cada parte dos arquivos termina com
uma soma de verificação CRC32.

<span class="evidence-strength">Melhor conclusão:</span> quando o Bloco de Notas gravou sua sessão pela última vez,
o Bloco de Notas desse usuário tinha essas abas abertas com esse texto, e esses arquivos estavam abertos nele. Os
arquivos não dizem quando uma aba foi aberta nem quando o texto foi digitado.

## Localização e coleta { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState\
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\WindowState\
```

Colete as duas pastas de todos os perfis. A entrada por diretório e o `auto-parse` leem todos os arquivos nomeados
com um GUID (`<GUID>.bin`, `<GUID>.0.bin` e `<GUID>.1.bin`) em uma pasta chamada `TabState` ou `WindowState`, e leem
juntas as duas pastas que ficam sob a mesma pasta `LocalState`. O usuário é a pasta de perfil em que fica a pasta do
pacote.

Quando uma aba é fechada, o Bloco de Notas exclui os arquivos dela, depois de perguntar se o texto não salvo deve ser
salvo. O arquivo de uma aba fechada pode permanecer como arquivo excluído no `$MFT`, no Diário USN ou no espaço não
alocado, e a cópia mais antiga de WindowState ainda pode mencioná-la. As configurações do Bloco de Notas ficam no
arquivo `Settings\settings.dat` do pacote, que este comando não lê. O Bloco de Notas clássico do Windows 10 e de
versões anteriores não guarda sessão, e outros editores, como o Notepad++, guardam a sua em outro lugar.

## Cuidados para o analista { #analyst-cautions }

- **Somente a última sessão.** O texto que foi salvo, descartado ou fechado não está mais nesses arquivos, assim como
  as edições que o Bloco de Notas gravou no texto na última vez que foi fechado. Nos testes, os blocos de edição só
  estavam nos arquivos enquanto o Bloco de Notas estava em execução; por isso, arquivos coletados de um computador
  ligado podem tê-los. O Juntei os reaplica, de modo que `Text` é o que a aba mostrava.
- **A aba de um arquivo salvo sem alterações não guarda texto.** As versões recentes do Bloco de Notas não guardam
  texto, tamanho nem horário para essa aba: o texto está no arquivo. As versões de 2024
  guardavam o texto e também um SHA-256 do arquivo. Em uma aba com alterações não salvas, `Text` contém as alterações,
  e o arquivo no disco pode ser diferente.
- **`FileModified` é o horário do arquivo, não do usuário.** É o horário da última gravação do arquivo quando o Bloco
  de Notas o leu ou o salvou pela última vez, com precisão de 100 nanossegundos, e o Bloco de Notas o guarda para
  perceber quando o arquivo muda no disco. As versões recentes só o guardam enquanto a aba tem alterações não salvas.
  Se o horário da última gravação do arquivo no `$MFT` for diferente, o arquivo mudou depois que o Bloco de Notas o
  leu.
- **O texto excluído é uma reconstrução.** `DeletedText` lista em ordem os caracteres que os blocos de edição
  removeram: uma sequência de toques em Backspace ou Delete é uma entrada, e um texto selecionado e substituído pela
  digitação é outra. A lista inclui cada erro de digitação e cobre apenas as edições desde a última vez que o Bloco de
  Notas foi fechado. Abas de Markdown não têm blocos de edição: o Bloco de Notas grava todo o texto delas de novo.
- **Quebras de linha e posições.** O Bloco de Notas guarda as quebras de linha como CR dentro da aba; o Juntei as
  mostra como LF. Os finais de linha do próprio arquivo ficam em `LineEndings`. As seleções contam unidades de código
  UTF-16, e uma quebra de linha conta como uma. Nos testes, `LineEndings` foi CRLF para um arquivo cujas quebras de
  linha eram apenas CR.
- **A janela pode estar uma alteração atrás.** A cópia atual de WindowState é a mais recente que está inteira e passa
  na verificação CRC32. Uma aba que nenhuma janela lista não tem posição; verifique se todos os arquivos de WindowState
  foram coletados.
- **Com danos, fica o que pode ser lido.** Um arquivo de aba truncado ou que falha em uma verificação CRC32 mantém os
  valores lidos antes do dano, e `Problems` informa o que está errado. Um bloco de edição danificado é aplicado como
  foi lido. Confira esse texto com outras fontes.
- **O usuário vem da pasta.** Uma cópia fora da pasta de pacote de um perfil não tem usuário.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Notepad's TabState and WindowState folders
  -f, --file <FILE>      Parse one tab or WindowState file and the files of the same tab or window

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -d evidence/ -t jsonl | jq 'select(.TabStatus == "Unsaved" or .TabStatus == "Modified")'
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t json
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para stdout. Sem
nenhuma das duas opções, apenas um resumo é exibido: as pastas do Bloco de Notas por usuário, as abas por tipo e
status, os arquivos de WindowState e cada aba com texto não salvo, com o início do texto e o número de edições não
salvas. Adicione `-C` para sobrescrever uma saída existente. A saída nunca é gravada sobre um dos arquivos de entrada,
mesmo com `-C`.

Com `-f`, o Juntei também lê os arquivos da mesma aba (ou a outra cópia da mesma janela) na mesma pasta: um arquivo de
aba traz junto seus arquivos de estado, e um arquivo de estado traz seu arquivo de aba. Um arquivo com outro nome, como
uma cópia exportada, é reconhecido pelo conteúdo. Arquivos com mais de 128 MiB não são lidos. Danos não interrompem a
execução: um arquivo que não é do Bloco de Notas, ou que está vazio, é listado como não lido, e todo o resto mantém o
que pôde ser lido.

## Campos de saída { #output-fields }

Cada arquivo de aba (ou arquivo de estado sem arquivo de aba) é uma linha `Tab`, e cada cópia de WindowState é uma
linha `Window`. As linhas Tab seguem a ordem das abas da sua janela; as linhas Window vêm depois, com a cópia atual
primeiro.

| Campo | Interpretação |
|---|---|
| `RecordType` | `Tab` ou `Window`. |
| `User`, `UserSource` | O perfil em que as pastas estão, e `ProfilePath`. Vazio para uma cópia fora de um perfil. |
| `TabID` | O GUID da aba, tirado do nome do arquivo. |
| `TabType` | `File` (aberta de um arquivo ou salva em um arquivo) ou `Untitled`. Vazio para um arquivo de estado sem arquivo de aba. |
| `TabStatus` | `Saved` (uma aba de arquivo sem alterações não salvas), `Modified` (uma aba de arquivo com alterações não salvas), `Unsaved` (uma aba sem título com texto) ou `Empty` (uma aba sem título sem texto). Vazio quando o arquivo está cortado antes do indicador de alterações não salvas do Bloco de Notas. |
| `FilePath` | O arquivo de uma aba `File`, como o Bloco de Notas o gravou. |
| `FileModified` | O horário da última gravação do arquivo em UTC quando o Bloco de Notas o leu ou o salvou. Consulte os cuidados acima. |
| `SavedFileSize` | O tamanho do arquivo em bytes quando o Bloco de Notas o leu ou o salvou. Vazio quando o Bloco de Notas não guardou tamanho nem horário. |
| `FileSHA256` | O SHA-256 do arquivo, nas versões de 2024; as versões recentes não guardam nenhum. |
| `Encoding` | `ANSI`, `UTF-16LE`, `UTF-16BE`, `UTF-8 with BOM` ou `UTF-8`. |
| `LineEndings` | `CRLF`, `CR` ou `LF`, como o Bloco de Notas os registrou para o arquivo. |
| `Text` | O texto da aba com as edições não salvas reaplicadas e as quebras de linha como LF. Vazio para uma aba de arquivo salvo que não guarda texto. |
| `UnsavedChunks` | O número de blocos de edição depois do texto: as edições desde a última vez que o Bloco de Notas foi fechado. |
| `DeletedText` | O texto que os blocos de edição removeram, uma entrada por sequência de exclusões, até 65.536 caracteres. |
| `SelectionStart`, `SelectionEnd` | A seleção ou a posição do cursor, em unidades de código UTF-16. |
| `WordWrap`, `RightToLeft`, `ShowUnicode` | As configurações da aba de quebra automática de linha, leitura da direita para a esquerda e caracteres de controle Unicode. |
| `Formatting` | `Unformatted`, `Markdown` ou `Markdown syntax`, nas versões com suporte a Markdown. |
| `Options` | Os bytes de opções depois das configurações, em hexadecimal, como armazenados. |
| `WindowID` | O GUID da janela: em uma linha Tab, a janela cuja cópia atual lista a aba. |
| `TabPosition`, `IsActiveTab` | O lugar da aba nessa janela, a partir de 1, e se ela era a aba ativa. |
| `TabCount`, `TabOrder` | Em uma linha Window: quantas abas ela lista e os IDs delas em ordem. |
| `ActiveTabID`, `ActiveTabPosition` | A aba ativa e o lugar dela, a partir de 1. |
| `MissingTabFiles` | Abas que a janela lista sem um arquivo de aba na pasta `TabState` lida com ela, como uma aba fechada depois que a cópia mais antiga foi gravada. |
| `WindowLeft`, `WindowTop`, `WindowRight`, `WindowBottom`, `WindowWidth`, `WindowHeight` | A posição e o tamanho da janela em pixels, como armazenados. Uma janela maximizada pode começar em valores negativos, como -8. |
| `Sequence` | O número de sequência do arquivo de estado ou da cópia de WindowState: o mais alto é o mais recente. |
| `IsCurrent` | Se esta cópia de WindowState é a usada para posicionar as abas. |
| `SlackBytes` | Bytes depois da soma de verificação de uma cópia de WindowState. O Bloco de Notas não reduz os arquivos; por isso, eles podem conter partes de listas de abas mais antigas. O Juntei os conta e não os decodifica. |
| `SourceFile` | O arquivo de aba, o arquivo de estado ou a cópia de WindowState, relativo ao diretório de entrada. |
| `StateFile` | O arquivo de estado cuja seleção e configurações são mostradas. Vazio quando elas vêm do arquivo de aba. |
| `Problems` | Verificações CRC32 com falha, arquivos e blocos de edição truncados, valores fora do intervalo, arquivos de estado que pertencem a outra versão do arquivo de aba e abas que uma janela lista mas que não têm arquivo. Não suprima. |

JSON e JSONL mantêm os mesmos campos: contagens, posições e valores de janela são números, as configurações são
`true` ou `false`, `DeletedText`, `TabOrder`, `MissingTabFiles` e `Problems` são listas e os valores vazios são `null`.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `FileAndFolderOpening/NotepadTabs.csv` (ou `.json`/`.jsonl`) e os adiciona à
linha do tempo combinada `-j`. O `super-timeline` gera um evento a partir do `FileModified` de cada aba, rotulado
`Notepad tab stored file modification`, com `FilePath` como caminho e o usuário. Os horários em que os próprios
arquivos de aba foram gravados vêm do `$MFT` ([`parse-ntfs mft`](mft.md)), não deste comando.

## Estratégia de investigação { #investigation-strategy }

1. Leia o resumo: as abas com texto não salvo e o início de cada uma aparecem listados por usuário.
2. Leia o `Text` das abas `Unsaved` e `Modified` e, depois, `DeletedText` para ver o que foi removido desde a última
   vez que o Bloco de Notas foi fechado.
3. Use `FilePath` como uma lista dos arquivos que o usuário tinha abertos no Bloco de Notas e compare-a com
   [Jump Lists](jump-lists.md), [Atalhos LNK](lnk.md), [RecentDocs](recentdocs.md) e o `$MFT`. Compare `FileModified`
   com os horários do próprio arquivo.
4. Examine a cópia mais antiga de WindowState e `MissingTabFiles` em busca de uma aba fechada recentemente, e o `$MFT`
   e o Diário USN em busca de arquivos `TabState` excluídos e dos horários em que o Bloco de Notas gravou os arquivos.

## Versões testadas { #tested-versions }

Os testes usam arquivos que o Bloco de Notas 11.2609 gravou no Windows 11 (build 26300) em uma VM de laboratório: abas
de arquivo em todas as codificações com finais de linha CRLF e LF, salvas e alteradas sem salvar, uma aba sem título
com edições de Backspace e Delete e uma linha em japonês, uma aba fechada sem salvar, uma aba de Markdown e uma segunda
janela, copiados enquanto o Bloco de Notas estava em execução e depois que ele foi fechado. Arquivos de teste públicos
cobrem o Bloco de Notas 11.2504 (Notepad-State-Library de ogmini), versões de 2024 com texto em árabe da direita para a
esquerda e o build 26200 com Markdown (notepad_parser de AbdulRhman Alfaifi). Arquivos sintéticos e danificados cobrem
o restante. Um leitor independente em Python e o notepad_parser fornecem os mesmos valores. Consulte
[Validação](../resources/validation.md#notepad-tabs).

## Mais detalhes { #further-details }

- [Notepad-State-Library de ogmini](https://github.com/ogmini/Notepad-State-Library) e
  [posts do blog dele sobre o Bloco de Notas do Windows](https://ogmini.github.io/tags.html#Windows-Notepad)
- [AbdulRhman Alfaifi: Exploring Windows Artifacts: Notepad Files](https://u0041.co/posts/articals/exploring-windows-artifacts-notepad-files/)
  e [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser)
- [Jump Lists](jump-lists.md) e [Atalhos LNK](lnk.md): outros rastros de arquivos que um usuário abriu
- [$MFT](mft.md): os horários dos próprios arquivos de aba e os arquivos de aba excluídos
