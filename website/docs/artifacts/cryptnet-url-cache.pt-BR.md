# CryptnetUrlCache { #cryptneturlcache }

## O que o cache registra { #what-the-cache-records }

A CryptoAPI mantém em disco um cache do que baixa por URL: listas de certificados revogados (CRLs), respostas
OCSP, certificados de emissores e as listas de certificados confiáveis do Windows Update. Cada conta tem o seu
próprio cache. O `certutil -urlcache` usa o mesmo cache, então um arquivo que um atacante baixou com
`certutil -urlcache -f <URL> <file>` fica nele sob a URL de onde veio, além de no caminho em que foi salvo.

Cada entrada é formada por dois arquivos com o mesmo nome:

- **`MetaData\<name>`**: um cabeçalho de 116 bytes, seguido da URL e do ETag do servidor em UTF-16LE. O
  cabeçalho contém o horário da última sincronização, o tamanho do conteúdo e três estruturas que a Microsoft
  documenta em `wincrypt.h`: `CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (o tipo de objeto, um status de pré-busca e os
  horários this-update e next-update de uma CRL ou de uma resposta OCSP),
  `CRYPTNET_URL_CACHE_FLUSH_INFO` (quando a entrada pode ser removida) e
  `CRYPTNET_URL_CACHE_RESPONSE_INFO` (o horário Last-Modified do HTTP, o max-age e o ETag).
- **`Content\<name>`**: os bytes baixados, sem alterações.

O nome é o MD5 em maiúsculas da URL em UTF-16LE. O nome de uma resposta OCSP tem um segundo hash na frente:
`<hash>_<MD5 of the URL>`.

<span class="evidence-strength">Melhor conclusão:</span> um processo executado com a conta do cache baixou a
URL, ou verificou se a cópia em cache ainda estava atualizada, no horário da última sincronização. O arquivo
Content é o que o servidor devolveu. O cache não registra qual programa fez a requisição.

## Localização e coleta { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

O caminho `Packages` é o cache de um contêiner de aplicativo, seja de um aplicativo da Microsoft Store ou de um
aplicativo integrado. Colete as duas subpastas de cada cache: os arquivos MetaData sozinhos fornecem as URLs e os
horários, mas não o conteúdo baixado. A entrada por diretório e o `auto-parse` encontram todas as pastas
`CryptnetUrlCache`, e uma pasta copiada com outro nome é lida quando tem as subpastas `MetaData`
ou `Content`. O Kumade coleta por padrão o cache em `AppData\LocalLow` de todos os perfis,
inclusive os do SYSTEM e das contas de serviço.

## Cuidados para o analista { #analyst-cautions }

- **A maioria das entradas são verificações de certificados do próprio Windows.** CRLs, respostas OCSP,
  certificados de emissores e os CABs de listas de confiança de `ctldl.windowsupdate.com` aparecem em todos os
  computadores. Olhe primeiro os downloads cujo conteúdo não são dados de certificado. O resumo os lista: tudo,
  exceto conteúdo ASN.1 (DER), PEM ou vazio e os CABs dos tipos de objeto de listas de confiança.
- **Apenas a última sincronização é mantida.** Baixar a mesma URL de novo substitui a entrada, então o horário
  da última sincronização é o do download ou da revalidação mais recente, não o do primeiro. Uma query string
  diferente é uma URL diferente e, portanto, outra entrada.
- **A conta identifica o cache, não a ação de um usuário.** O `certutil` executado por um usuário grava no cache
  desse usuário. Executado como SYSTEM, por exemplo a partir de um serviço ou de uma tarefa agendada, ele grava em
  `systemprofile`. Serviços executados como LocalService ou NetworkService gravam no cache dessas contas. O Juntei
  coloca a conta em `Profile` e o pacote de um contêiner de aplicativo em `Package`.
- **Entradas podem ser excluídas.** `certutil -urlcache <URL> delete` remove uma entrada, e
  `certutil -urlcache * delete` remove todas. O Windows grava o arquivo Content de toda entrada, mesmo que vazio,
  então um arquivo MetaData sem o seu arquivo Content significa que o conteúdo foi removido depois (manualmente,
  ou por um antivírus que o colocou em quarentena). O Juntei mantém essas entradas e informa isso em `Problems`.
  Um arquivo Content sem o seu arquivo MetaData também é relatado, com os seus hashes.
- **Os horários do servidor descrevem o arquivo do servidor.** `LastModified`, o ETag, `ThisUpdate`,
  `NextUpdate` e `PublishTime` vêm do servidor ou do objeto baixado. Eles podem relacionar a mesma carga útil
  hospedada em outro lugar, mas não representam atividade no computador.
- **Os horários estão em UTC.** Todos os horários são FILETIMEs em UTC.
- **Um nome que não é o MD5 da sua URL** significa que os arquivos foram renomeados ou colocados ali por algo
  que não a CryptoAPI. `NameMatchesURL` é `false` e `Problems` informa isso.

## Analisar com o Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

CSV é o formato de arquivo padrão. Com `-t csv`, `-t json` ou `-t jsonl` sem `-o`, os registros vão para
stdout. Sem nenhuma das duas opções, apenas um resumo é exibido: os caches e as entradas contados por conta, os
tipos de objeto e de conteúdo, os downloads que não são dados de certificado e as entradas cujo arquivo Content
está faltando. Adicione `-C` para sobrescrever uma saída existente. A saída nunca é gravada sobre um dos arquivos
de entrada, mesmo com `-C`.

O Juntei grava um registro por entrada, cache por cache na ordem dos caminhos e, dentro de cada um, por nome de
arquivo. Com `-f`, o arquivo Content é lido da pasta `Content` ao lado da pasta MetaData. Danos não interrompem a
execução: um arquivo MetaData curto demais para o cabeçalho, uma URL ou um ETag que ultrapassa o final do arquivo,
ou um cabeçalho com outro layout mantém tudo o que pôde ser lido, e `Problems` informa o que estava errado.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `LastSyncTime` | Quando o Windows baixou a URL ou verificou a cópia em cache pela última vez (UTC, RFC 3339). Vazio para um arquivo Content sem o seu arquivo MetaData. |
| `URL` | A URL como foi requisitada, com a query string. |
| `Host` | O nome de host ou o endereço da URL. |
| `Profile` | A conta do cache: a pasta em `Users` ou `ServiceProfiles`, `SYSTEM` ou `SYSTEM (SysWOW64)`. Vazio quando o caminho não indica uma. |
| `Package` | O pacote do contêiner de aplicativo, para um cache em `Packages\<package>\AC`. |
| `ObjectType` | `None` (um download simples, como os do `certutil -urlcache`), `Blob`, `CRL`, `OCSP`, `AutoRootCab`, `DisallowedCertCab` ou `PinRulesCab` (as listas de confiança do Windows Update), ou `Unknown (n)`. |
| `ContentKind` | O que os primeiros bytes do arquivo Content mostram: `PE`, `ELF`, `CAB`, `ZIP`, `7z`, `RAR`, `GZIP`, `OLE`, `PDF`, `PEM`, `ASN.1` (uma única estrutura DER que ocupa o arquivo inteiro), `Text`, `Data` ou `Empty`. Vazio quando não há arquivo Content. |
| `ContentSize` | O tamanho do conteúdo informado pelo arquivo MetaData, ou o tamanho do arquivo Content quando não há arquivo MetaData. |
| `MD5`, `SHA1`, `SHA256` | Hashes do arquivo Content. |
| `ETag` | O ETag do servidor como foi enviado, com as aspas. |
| `LastModified` | O cabeçalho `Last-Modified` do servidor (UTC). |
| `MaxAge` | O `Cache-Control: max-age` do servidor, em segundos. |
| `ResponseType` | `HTTP`, ou `None` quando nenhum detalhe da resposta HTTP foi mantido. |
| `ResponseFlags` | `Validated` quando a cópia em cache foi verificada junto ao servidor, mais qualquer outra flag em hexadecimal. |
| `ThisUpdate`, `NextUpdate` | Os horários this-update e next-update de uma CRL, de uma resposta OCSP ou de uma lista de confiança (UTC). |
| `PublishTime` | O horário de publicação de uma lista de confiança (UTC). |
| `PreFetchStatus` | A atualização em segundo plano que o Windows faz de uma CRL, resposta OCSP ou lista de confiança: `Pending`, `OCSP offline` (erro 4304), `Unchanged` (erro 4350), `Invalid content` (erro 13) ou `Error n`. Vazio para um download simples. |
| `ExpireTime` | Quando o Windows pode remover a entrada (UTC). |
| `FlushExemptSeconds` | `Default` (o valor do Registro `CryptnetDefaultFlushExemptSeconds`, 28 dias, a menos que tenha sido alterado), `Disabled` (nunca é removida) ou um número de segundos. |
| `ProxyID` | Parte do hash MD5 que o Windows calcula a partir dos cabeçalhos `Via`, ETag e `Last-Modified` da resposta, em hexadecimal. Vazio quando é zero. |
| `NameMatchesURL` | Se o nome do arquivo (sem o eventual `<hash>_` inicial) é o MD5 da URL. |
| `SourceFile` | O arquivo MetaData, relativo ao diretório de entrada. |
| `ContentFile` | O arquivo Content, relativo ao diretório de entrada. |
| `Problems` | Um arquivo ausente ou danificado, um tamanho ou nome que não confere, ou texto que não é UTF-16 válido. Não suprima. |

JSON e JSONL mantêm os mesmos campos: `ContentSize` e `MaxAge` são números, `NameMatchesURL` é um
booleano, `Problems` é uma lista e valores vazios são `null`.

## Comportamento na linha do tempo { #timeline-behavior }

O `auto-parse` salva os registros como `NetworkActivity/CryptnetUrlCache.csv` (ou `.json`/`.jsonl`)
e os adiciona à linha do tempo combinada `-j`. O `super-timeline` gera um evento por entrada no seu
`LastSyncTime`, `CryptnetUrlCache download or revalidation`, com a URL como caminho e a conta do cache como
usuário. Os horários do servidor ficam nos detalhes.

## Estratégia de investigação { #investigation-strategy }

1. Leia a lista do resumo com os downloads que não são dados de certificado: executáveis, scripts, arquivos
   compactados e documentos obtidos por URL.
2. Procure downloads simples (`ObjectType` `None`) a partir de endereços IP ou hosts desconhecidos, e entradas
   nos caches do SYSTEM e das contas de serviço.
3. Pesquise os hashes em fontes de inteligência de ameaças e no disco: a cópia salva pode ter sido renomeada ou
   excluída enquanto o cache ainda a guarda.
4. Compare os horários da última sincronização com os eventos de criação de processos (Security 4688 ou
   Sysmon 1) do `certutil.exe` e com o Prefetch, e verifique as entradas cujo arquivo Content está faltando.

## Versões testadas { #tested-versions }

Nenhuma coleção pública tem arquivos do CryptnetUrlCache, então os testes usam caches sintéticos gravados no
mesmo layout que o Windows usa: caches de usuário, de contêiner de aplicativo, do SYSTEM e do NetworkService,
downloads no estilo do `certutil`, CRLs, respostas OCSP, CABs de listas de confiança, uma entrada sem o seu
arquivo Content, um arquivo Content sem o seu arquivo MetaData e arquivos MetaData danificados. O
CryptnetURLCacheParser de AbdulRhman Alfaifi lê neles as mesmas URLs, horários, tamanhos, ETags e MD5s. O layout
também foi conferido com caches reais que não são públicos.

## Mais detalhes { #further-details }

- [Redes](networks.md): perfis e interfaces de rede
- [Prefetch](prefetch.md): quando o `certutil.exe` foi executado
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
