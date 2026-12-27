# Cache de miniaturas { #thumbnail-cache }

## O que o cache de miniaturas registra { #what-the-thumbnail-cache-records }

O Explorer salva as miniaturas que exibe de imagens, vídeos, documentos, pastas e outros arquivos em um cache no
perfil de cada usuário, para não precisar criá-las de novo. As caixas de diálogo Abrir e Salvar como e outros
programas que pedem miniaturas ao shell usam o mesmo cache. Cada miniatura é guardada como a imagem que o Windows
criou (BMP, JPEG ou PNG), sob um ID de cache de 64 bits. O Windows Search armazena o mesmo ID para cada arquivo que
indexa (`System.ThumbnailCacheId`), o que liga uma miniatura ao caminho do seu arquivo.

Uma miniatura permanece no cache depois que o seu arquivo é excluído ou movido, ou que a unidade em que ele estava é
removida, até que o cache seja limpo (pela opção *Miniaturas* da Limpeza de Disco, por exemplo) ou que o Windows o
recrie. Ela mostra como o arquivo era quando a miniatura foi criada.

| Windows | Versão do formato | Arquivos de cache |
|---|---|---|
| Windows Vista | 20 | `thumbcache_32.db`, `_96`, `_256`, `_1024`, `_sr` |
| Windows 7 | 21 | Os mesmos do Windows Vista |
| Windows 8 | 30 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_1024`, `_sr`, `_wide`, `_exif` |
| Windows 8.1 | 31 | Os do Windows 8, mais `_1600` e `_wide_alternate` |
| Windows 10 e 11 | 32 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_768`, `_1280`, `_1920`, `_2560`, `_sr`, `_wide`, `_exif`, `_wide_alternate`, `_custom_stream` |

O número é o tamanho máximo das miniaturas daquele arquivo: o lado maior delas tem no máximo esse número de pixels.
A Microsoft não documenta o que `sr`, `wide`, `exif`, `wide_alternate` e `custom_stream` contêm. Todas as versões
também têm o `thumbcache_idx.db`, um índice que informa, para cada ID de cache, o deslocamento da entrada em cada
arquivo de cache. O índice do Windows Vista também guarda o horário da última modificação do arquivo a partir do
qual cada miniatura foi criada. Os arquivos `iconcache_*.db` da mesma pasta contêm ícones, não miniaturas, e o
Juntei não os lê.

<span class="evidence-strength">Melhor conclusão:</span> um programa executado como o usuário, normalmente o
Explorer, pediu uma miniatura de um arquivo ou pasta que tinha esse conteúdo naquele momento. O cache não registra
quando isso aconteceu nem, na maioria das entradas, onde o arquivo estava: o índice do Windows Search pode dar o
caminho.

## Locais e coleta { #locations-and-collection }

```text
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_*.db       the cache files
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_idx.db     the index
```

Colete a pasta `Explorer` inteira de cada perfil, também das cópias de sombra de volume: uma cópia mais antiga pode
conter miniaturas que os arquivos atuais já não têm. Colete junto o índice do Windows Search (`Windows.edb`, ou
`Windows.db` no Windows 11 22H2 e posteriores), para ligar as miniaturas a caminhos. O Explorer grava nos arquivos
enquanto o usuário está conectado.

## Cuidados para o analista { #analyst-cautions }

- Os caches não têm horários. Apenas o índice do Windows Vista tem um, o horário da última modificação do arquivo
  de origem (`FileModified`), que não é nem quando a miniatura foi criada nem quando foi exibida. Os registros do
  `$MFT` e do Diário USN dos arquivos de cache mostram quando eles mudaram.
- Um ID de cache identifica um arquivo, não uma imagem: o Windows dá o mesmo ID a todas as miniaturas de um
  arquivo, uma em cada tamanho. Ele não é um hash da imagem. O Windows Search o armazena para o arquivo indexado;
  por isso, a miniatura de um arquivo que nunca foi indexado não pode ser ligada a um caminho dessa forma.
- `Identifier` normalmente é o ID de cache em hexadecimal minúsculo, sem zeros à esquerda. Para alguns itens, o
  Windows grava outra coisa: uma unidade (`C:\`), o identificador de classe de uma pasta do shell
  (`::{645FF040-5081-101B-9F08-00AA002F954E}` é a Lixeira) ou o rótulo do volume, o seu número de série e o número
  de referência de arquivo NTFS do arquivo em hexadecimal, separados por `?` (`?180b1e67?1000000006353` é a entrada
  0x6353 da MFT, com número de sequência 1, em um volume sem rótulo cujo número de série é 180B-1E67). Yogesh Khatri
  descobriu que o Windows 8 e posteriores também podem gravar um nome de arquivo ou um caminho UNC para arquivos em
  unidades removíveis e compartilhamentos de rede e para alguns arquivos excluídos. Esses identificadores são pistas
  mesmo quando o Windows Search não tem nada.
- `HeaderChecksum` e `DataChecksum` são as somas de verificação CRC-64 que o Windows gravou. `invalid` significa que
  a entrada foi danificada ou alterada depois que o Windows a gravou. Para dados com mais de 1.024 bytes, a soma de
  verificação do Windows cobre apenas os primeiros 1.024 bytes e 4 bytes a cada 400 depois deles; por isso, `valid`
  não prova que nenhum byte mudou. `SHA256` cobre a imagem inteira.
- `Width` e `Height` vêm da própria imagem; a partir do Windows 8, `StoredWidth` e `StoredHeight` são o que o
  cabeçalho da entrada informa. Eles são iguais em todos os caches gravados pelo Windows que foram testados.
- `InIndex` é `false` quando o índice não aponta para a entrada: por exemplo, uma cópia mais antiga de uma
  miniatura que ficou no arquivo, ou um índice copiado em um momento diferente do arquivo de cache.
  Uma linha sem `Cache` é uma entrada de índice cujas entradas de cache não foram lidas: os arquivos de cache não
  foram coletados ou já não contêm a miniatura.
- As entradas recuperadas por carving (`Carved` é `true`) foram encontradas no espaço livre de um arquivo de cache
  ou após um dano: miniaturas que o Windows já não usa. Nenhum dos caches gravados pelo Windows que foram testados
  tinha alguma.
- O Windows 8.1 e posteriores gravam valores de `IndexFlags` que muitas vezes contêm o tamanho da imagem de origem
  (`0x0000000000384258` para uma imagem de 900 × 600), mas não de forma confiável. O Juntei os mostra como foram
  gravados.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file thumbcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find thumbcache_*.db files
  -f, --file <FILE>      Parse one cache file (with the thumbcache_idx.db beside it) or an index

Output:
  -o, --output <FILE>       Save one record per entry
  -t, --output-type <TYPE>  csv, json, or jsonl
  -x, --extract <DIR>       Save each cached image, a folder per cache file
  -C, --clobber             Overwrite existing output and images
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
juntei parse-file thumbcache -d evidence/ -t jsonl | jq 'select((.Identifier // "") | test("[?:]"))'
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para stdout.
Sem nenhuma das duas opções, apenas um resumo é exibido: os arquivos de cache e os índices lidos, as entradas com
dados de imagem e as recuperadas por carving, as entradas de índice sem entrada de cache, as entradas com soma de
verificação divergente e as entradas por usuário. A saída nunca é gravada sobre um dos arquivos de entrada, mesmo
com `-C`.

Com `-d`, o Juntei lê os arquivos chamados `thumbcache_*.db`, pasta por pasta, e associa os arquivos de cache de
cada pasta ao `thumbcache_idx.db` dela. Um arquivo com nome de cache de miniaturas que não é um cache é contado no
resumo e ignorado. Com `-f`, o Juntei lê o arquivo qualquer que seja o nome, e um arquivo de cache é lido com o
`thumbcache_idx.db` ao lado dele, se houver um.

Danos não interrompem a execução. O Juntei segue as entradas a partir da primeira; onde não é possível seguir uma
entrada, ele procura no restante do arquivo entradas cuja soma de verificação de cabeçalho confere, e procura no
espaço livre da mesma forma. Uma entrada truncada, que declara mais bytes do que o arquivo tem ou que tem um
identificador ou uma imagem que ultrapassa o final da entrada mantém o que pôde ser lido, e `Problems` diz o que estava
errado. Arquivos de cache maiores que 4 GiB, índices maiores que 64 MiB e caches de versões de pré-lançamento do
Windows 8 (versões 26 e 28) não são lidos.

### Imagens { #images }

O `--extract` cria uma pasta para cada arquivo de cache que tem dados de imagem, `<DIR>/<user>/<cache file>/`, ou
`<DIR>/<cache file>/` quando o caminho não nomeia um usuário. Quando dois arquivos de cache ficariam na mesma pasta,
como um arquivo de cache e a sua cópia vinda de uma cópia de sombra de volume, a segunda pasta é numerada
(`thumbcache_256.db_2`). Cada imagem é salva como o Windows a armazenou, com o nome do seu arquivo de cache e o
`EntryIndex`: `thumbcache_256.db_0007.jpg`, com `.bmp`, `.jpg` ou `.png` conforme o tipo, ou `.bin` quando os dados
não são uma imagem que o Juntei reconhece. Entradas sem dados não salvam nada. Uma imagem que já existe não é
substituída sem `-C`, e o `Problems` da entrada correspondente informa isso. Os próprios arquivos de cache nunca são
substituídos, nem mesmo com `-C`.

## Campos de saída { #output-fields }

| Campo | Significado |
|---|---|
| `SourceFile` | O arquivo de cache, ou o `thumbcache_idx.db` para uma entrada de índice sem entrada de cache, relativo ao diretório de entrada (o seu nome com `-f`). |
| `User` | O usuário em cuja pasta de perfil o arquivo está, obtido do caminho. |
| `Cache` | O cache em que a entrada está, obtido do cabeçalho do arquivo: de `16` a `2560`, `sr`, `wide`, `exif`, `wide_alternate` ou `custom_stream` (`type 14` para um tipo que a versão não nomeia). Vazio para uma entrada de índice. |
| `EntryIndex` | O número da entrada no arquivo, contado a partir de 0 na ordem do arquivo, como no nome da sua imagem. |
| `CacheID` | O ID de cache, com 16 dígitos hexadecimais. Consulte [Relacionar uma miniatura ao seu arquivo](#link-a-thumbnail-to-its-file). |
| `Identifier` | A string de identificação da entrada. Consulte os cuidados acima. |
| `ImageType` | `BMP`, `JPEG` ou `PNG`, pela assinatura dos dados, ou `unknown`. Vazio quando a entrada não tem dados. |
| `Width`, `Height` | O tamanho da imagem em pixels, obtido do seu cabeçalho. |
| `DataSize` | O tamanho dos dados da imagem em bytes, conforme o cabeçalho da entrada. 0 para uma entrada sem miniatura. |
| `SHA256` | O SHA-256 dos dados da imagem. |
| `ImageFile` | Com `--extract`: a imagem salva. |
| `FileModified` | Windows Vista: o horário da última modificação do arquivo a partir do qual a miniatura foi criada, obtido do índice (UTC). |
| `InIndex` | `true` quando o índice aponta para esta entrada, `false` quando não aponta, e vazio quando nenhum índice da mesma versão foi lido ao lado do arquivo de cache. |
| `IndexCaches` | Os caches que o índice nomeia para o ID de cache, unidos com `; `. |
| `IndexFlags` | Os flags da entrada de índice do ID de cache, em hexadecimal, como foram gravados. |
| `HeaderChecksum`, `DataChecksum` | `valid` ou `invalid`: se as somas de verificação CRC-64 da entrada conferem. `DataChecksum` fica vazio quando os dados não puderam ser lidos. |
| `Extension` | Windows Vista: a extensão de arquivo que a entrada guarda. |
| `StoredWidth`, `StoredHeight` | Windows 8 e posteriores: o tamanho da miniatura no cabeçalho da entrada. |
| `FormatVersion`, `WrittenBy` | A versão do formato e as versões do Windows que a gravam: `Windows Vista`, `Windows 7`, `Windows 8`, `Windows 8.1` ou `Windows 10 or 11`. |
| `Offset` | Onde a entrada começa no arquivo de cache, ou onde a entrada de índice começa no índice. |
| `Carved` | `true` para uma entrada encontrada no espaço livre ou após um dano. |
| `Problems` | Danos: uma entrada truncada, um identificador ou uma imagem que ultrapassa a sua entrada, tamanhos que a entrada não pode ter, uma imagem que não pôde ser salva, uma entrada de índice que aponta para um deslocamento em que o arquivo de cache não tem entrada com o seu ID de cache. Não suprima. |

JSON e JSONL têm os mesmos campos, com números e booleanos tipados, `null` para valores que uma entrada não tem e
`IndexCaches` e `Problems` como listas. Danos fora de qualquer entrada, como dados após a última entrada ou um
índice cujo cabeçalho conta mais entradas do que ele contém, são relatados nas mensagens da execução.

## Relacionar uma miniatura ao seu arquivo { #link-a-thumbnail-to-its-file }

O índice do Windows Search guarda `System_ThumbnailCacheId` entre as propriedades de cada item: em
`OtherProperties` na saída CSV e em `Properties` em JSON e JSONL. Tanto o
`parse-ese windows-search` (`Windows.edb`) quanto o `parse-sqlite windows-search` (`Windows.db` do
Windows 11 22H2 e posteriores) o mostram como um número decimal; escrito em hexadecimal com 16 dígitos, ele é o
`CacheID`. Este script imprime o caminho de cada item indexado que tem uma miniatura, com o cache que a guarda:

```bash
juntei parse-file thumbcache -d evidence/ -t jsonl > thumbcache.jsonl
juntei parse-ese windows-search -d evidence/ -t jsonl > search.jsonl
python3 link-thumbnails.py thumbcache.jsonl search.jsonl
```

```python
import json, sys

thumbs = {}
for line in open(sys.argv[1], encoding="utf-8"):
    row = json.loads(line)
    thumbs.setdefault(row["CacheID"], []).append(row)

for line in open(sys.argv[2], encoding="utf-8"):
    item = json.loads(line)
    for prop in item.get("Properties") or []:
        if prop["Name"] == "System_ThumbnailCacheId" and isinstance(prop["Value"], int):
            cache_id = f"{prop['Value']:016X}"
            for row in thumbs.get(cache_id, []):
                print(item["ItemPath"], cache_id, row["Cache"], row["SourceFile"], sep="\t")
```

Uma miniatura cujo ID de cache não está no índice ainda pode ser associada por meio de uma cópia mais antiga do
índice vinda de uma cópia de sombra de volume, pelo seu `Identifier` ou visualmente.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva as entradas como `FileExistence/Thumbcache.csv` (ou `.json`/`.jsonl`) e as adiciona à linha
do tempo combinada `-j`. Ele não salva as imagens: para obtê-las, execute `parse-file thumbcache
--extract` nas pastas coletadas. A partir de imagens de disco, os arquivos de cache e os índices são copiados. Com
`-Z`, os horários `FileModified` do Windows Vista são exibidos no deslocamento escolhido.

O `super-timeline` gera um evento a partir de cada horário `FileModified` do Windows Vista, `Thumbnail source file
last modified (Windows Vista thumbnail index)`, com o ID de cache, o cache e os detalhes da imagem. Cada cache que
guarda a miniatura gera uma linha e, portanto, um evento com o mesmo horário. Os caches do Windows 7 e posteriores
não têm horários; por isso, o `super-timeline` não gera eventos a partir deles.

## Estratégia de investigação { #investigation-strategy }

1. Salve as imagens com `--extract` e examine-as: imagens, documentos, prévias de pastas e quadros de vídeo podem
   mostrar conteúdo que desde então foi excluído.
2. Ligue os IDs de cache a caminhos com o índice do Windows Search, como mostrado acima. Examine o `Identifier`
   das entradas que não se ligam: unidades, volumes, mídias removíveis e caminhos de rede apontam para arquivos
   fora dos discos do próprio computador.
3. Compare os valores de `SHA256` entre usuários, entre computadores e com imagens encontradas em outros lugares:
   uma miniatura idêntica em dois perfis sugere que os dois usuários viram a mesma imagem.
4. Use os horários do `$MFT` e os registros do Diário USN dos arquivos de cache, e as cópias deles nas cópias de
   sombra de volume, para restringir quando as miniaturas foram gravadas.

## Versões testadas { #tested-versions }

Os testes usam os caches públicos do Windows 11 do DFIR Artifact Museum e o banco de dados do Windows Search do
mesmo computador (7 ligações por ID de cache), caches que o Windows 11 versão 26H2 (build 26300) gravou em uma VM de
laboratório para imagens feitas para os testes, cujos IDs de cache o Windows informou por meio da sua API de
miniaturas e da propriedade do Windows Search, e caches sintéticos de todas as versões do formato, com arquivos
danificados. Os caches de teste do Windows Vista, 7, 8.1, 10 e 11 do dissect.thumbcache da fox-it, os caches do
Windows 7 dos Greendale specimens e os caches do Windows 10 do museu também foram lidos e comparados, mas não fazem
parte dos testes. Não havia caches gravados pelo Windows 8 (versão 30) disponíveis: essa versão segue o layout
publicado. Consulte [Validação dos analisadores](../resources/validation.md#thumbnail-caches).

## Mais detalhes { #further-details }

- [Índice do Windows Search](windows-search.md): os caminhos dos arquivos a que as miniaturas pertencem
- [Lixeira](recycle-bin.md), [$MFT](mft.md) e [Diário USN](usn-journal.md): se esses arquivos ainda existem
- [libwtcdb: formato do banco de dados do cache de miniaturas do Windows Explorer](https://github.com/libyal/libwtcdb/blob/main/documentation/Windows%20Explorer%20Thumbnail%20Cache%20database%20format.asciidoc)
- [Thumbcache Viewer](https://github.com/thumbcacheviewer/thumbcacheviewer)
- [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)
- [Velociraptor artifact exchange: Windows.Forensics.ThumbCache](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/ThumbCache.yaml)
