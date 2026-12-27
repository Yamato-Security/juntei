# Credenciais e chaves do DPAPI { #dpapi-credentials-and-keys }

## O que o DPAPI protege { #what-dpapi-protects }

A Data Protection API (DPAPI) é o mecanismo com que o Windows e muitos programas guardam segredos em disco: senhas
salvas no Gerenciador de Credenciais (Credential Manager) e no cofre (vault), chaves de Wi-Fi, senhas de tarefas
agendadas e a chave com que um navegador Chromium criptografa suas senhas e cookies salvos. Cada segredo é um
“blob” do DPAPI criptografado com uma chave mestra, e cada chave mestra é armazenada criptografada com algo que só
o seu dono tem: a senha do usuário ou, para os segredos do próprio computador, o segredo LSA `DPAPI_SYSTEM`.

O `juntei parse-dpapi` lê esses arquivos em conjunto, porque um blob pouco significa sem a chave mestra que ele
indica:

- **Sem nenhuma chave**, ele informa o que está armazenado em texto claro: de cada chave mestra, a versão, os
  algoritmos, as iterações e as seções, e se ela é a chave preferida (com a sua expiração); de cada entrada do
  CREDHIST, os algoritmos; de cada credencial do cofre, o esquema, o nome amigável e a última gravação; de cada
  perfil de Wi-Fi, o nome da rede e a segurança; de cada navegador, o tipo de chave; e, de cada item protegido,
  qual chave mestra ele exige e de quem ela é.
- **Com uma senha, um hash NT, uma chave de backup do domínio, uma chave mestra ou o `DPAPI_SYSTEM`**, ele abre as
  chaves mestras, segue a cadeia do CREDHIST até as chaves criadas com senhas anteriores e lê os itens protegidos:
  de cada credencial, o destino, o nome de usuário, o tipo, a persistência e a última gravação; de cada credencial
  do cofre, o destino e o nome de usuário.
- **Os próprios segredos** (senhas, chaves de Wi-Fi, chaves de navegador, chaves mestras) só são gravados com
  `--reveal`. Caso contrário, a saída mostra apenas o tamanho de cada segredo. Consulte
  [Segredos e `--reveal`](#reveal).

<span class="evidence-strength">Melhor conclusão:</span> esta conta salvou uma credencial para este destino com
este nome de usuário, gravada pela última vez neste horário; ou o computador armazenou uma chave para esta rede
Wi-Fi. Uma credencial salva mostra que alguém a salvou naquele perfil, não que ela foi usada, nem quando foi usada.

## Arquivos e o que cada um comprova { #files-and-what-each-proves }

| Registro | Arquivo | O que comprova |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | A conta tinha chaves do DPAPI, e qual chave era a preferida e até quando. Os algoritmos da chave mostram a geração do Windows que a criou (SHA-512 e AES-256 desde o Windows 7; um HMAC SHA-1 e 3DES antes disso). Uma seção `DomainKey` indica uma conta de domínio; a expiração do `Preferred` menos 90 dias é aproximadamente quando a chave atual foi criada. |
| `MasterKey` | `Preferred` | Qual chave mestra é a atual e quando o Windows criará uma nova. A expiração aparece na linha dessa chave. Com `-f`, a chave que ele indica é lida da mesma pasta. |
| `CredHist` | `Protect\CREDHIST` | A senha da conta foi alterada: uma entrada para cada senha anterior. Depois de aberta, cada entrada fornece os hashes daquela senha anterior, que abrem as chaves mestras ainda criptografadas com ela. |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | Uma entrada do Gerenciador de Credenciais: credenciais salvas da Área de Trabalho Remota, de compartilhamentos de rede e outras credenciais do Windows (`cmdkey`, “Remember my credentials”) e, no perfil do SYSTEM, as senhas de tarefas agendadas configuradas para serem executadas como outra conta. Sem chaves, só a chave mestra e a descrição podem ser lidas. |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | O cofre (`Web Credentials` ou `Windows Credentials`) e a chave mestra que abre as suas duas chaves. |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | Uma entrada do cofre: senhas da web do Internet Explorer e do Edge legado e senhas que aplicativos salvaram com o `PasswordVault` do Windows. O esquema, o nome amigável e a última gravação ficam em texto claro; o destino, o nome de usuário e o segredo exigem as chaves do cofre. |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | O computador conhecia esta rede sem fio: o nome, a autenticação e a criptografia. A chave dela é protegida com a chave de máquina do SYSTEM. |
| `BrowserKey` | `User Data\Local State` | O navegador Chromium (Chrome, Edge, Brave, Opera, Vivaldi e outros) tinha um perfil para este usuário, e a chave com que ele criptografa as senhas e os cookies salvos (`encrypted_key` e, a partir do Chrome 127, a `app_bound_encrypted_key`, vinculada ao aplicativo). |

O `parse-dpapi` lê apenas as chaves dos navegadores. Ele não descriptografa `Login Data` nem `Cookies`; a página
[Navegadores web](browser.md) lê os campos não criptografados desses arquivos.

## Localização e coleta { #location-and-collection }

```text
%APPDATA%\Microsoft\Protect\<SID>\<GUID>, Preferred       each user's master keys
%APPDATA%\Microsoft\Protect\CREDHIST                       each user's password history
%APPDATA%\Microsoft\Credentials\                           roaming credentials (Enterprise)
%LOCALAPPDATA%\Microsoft\Credentials\                      local credentials (Local machine)
%LOCALAPPDATA%\Microsoft\Vault\<GUID>\, %APPDATA%\Microsoft\Vault\<GUID>\
%LOCALAPPDATA%\<vendor>\<browser>\User Data\Local State   (Opera: %APPDATA%\Opera Software\Opera Stable\Local State)
C:\Windows\System32\Microsoft\Protect\S-1-5-18\            machine keys
C:\Windows\System32\Microsoft\Protect\S-1-5-18\User\       SYSTEM's user keys
C:\Windows\System32\config\systemprofile\AppData\...       SYSTEM's credentials and vaults
C:\Windows\ServiceProfiles\LocalService\..., NetworkService\...
C:\ProgramData\Microsoft\Vault\
C:\ProgramData\Microsoft\Wlansvc\Profiles\Interfaces\<interface GUID>\<profile GUID>.xml
C:\Windows\System32\config\SYSTEM, SECURITY                DPAPI_SYSTEM (with their logs)
```

Colete a pasta `Protect` inteira de cada usuário junto com as credenciais e os cofres: um blob não pode ser aberto
sem a sua chave mestra, e uma chave mestra criada com uma senha anterior precisa do `CREDHIST`. As pastas `Protect`
são ocultas e as chaves de máquina só podem ser lidas pelo SYSTEM. A entrada de diretório encontra esses arquivos
pelo local onde o Windows os guarda, em qualquer profundidade, de modo que as pastas de uma coleta ou de uma imagem
montada podem ser informadas como estão. O `DPAPI_SYSTEM` é lido de um hive `SYSTEM` e de um hive `SECURITY` na
mesma pasta, ou do único hive `SYSTEM` e do único hive `SECURITY` encontrados, com os seus logs de transação
reproduzidos. O `-f` lê um único arquivo de qualquer nome, reconhecido pelo nome ou pelo conteúdo, e o
`--master-keys <DIR>` acrescenta uma pasta de chaves mestras coletadas em outro lugar.

## Material de chaves { #key-material }

O que cada um abre:

| Material de chaves | Abre |
|---|---|
| `--password [USER=]PASSWORD` | As chaves mestras desse usuário. Contas locais as protegem com o SHA-1 da senha; contas de domínio, com o hash NT e, a partir do Windows 10 versão 1607, com uma chave PBKDF2 derivada dele. O Juntei tenta as três formas. |
| `--ntlm-hash [USER=]HASH` | As chaves mestras de uma conta de domínio, nas duas formas do hash NT. Essa opção não abre as chaves de uma conta local, que exigem a própria senha. |
| `--pvk FILE` | As chaves mestras de todos os usuários do domínio, quaisquer que sejam as suas senhas, por meio da seção `DomainKey` da chave mestra. O arquivo é a chave de backup do DPAPI do domínio como um arquivo `.pvk` não criptografado (uma chave privada RSA), o formato em que as ferramentas comuns a exportam. |
| `--dpapi-system HEX` | As chaves de máquina e de usuário do SYSTEM e as chaves de LOCAL SERVICE e NETWORK SERVICE: chaves de Wi-Fi, credenciais do SYSTEM (senhas de tarefas agendadas) e a camada do SYSTEM das chaves de navegador vinculadas ao aplicativo. Esse valor só é tentado em chaves mestras da pasta `Protect` do SYSTEM (`Windows\System32\Microsoft\Protect\S-1-5-18` e a sua pasta `User`) e dos perfis de LOCAL SERVICE e NETWORK SERVICE, fora de qualquer pasta `Users` da coleta, e em uma chave mestra informada com `-f` cujo SID é desconhecido ou de um serviço. Informe a chave de máquina e depois a chave de usuário (40 bytes no total, em hexadecimal; `0x`, `:` e espaços são ignorados, e o segredo de 44 bytes com a sua versão também funciona). Sem essa opção, o valor é lido dos hives `SYSTEM` e `SECURITY` que o `-d` encontra, tanto o atual quanto o antigo. |
| `--master-key GUID:HEX` | Itens protegidos com essa chave mestra, informada como a chave de 64 bytes ou o seu SHA-1 de 20 bytes, obtida por exemplo de uma imagem de memória. Cada item é verificado com a assinatura da chave, então uma chave errada resulta em `Wrong password or key`. A linha da própria chave mestra indica `GivenKey` e não repete a chave. |
| `CREDHIST` (encontrado com `-d`) | Depois que o arquivo é aberto com a senha ou o hash atual, a sua entrada mais recente fornece os hashes da senha anterior, esses abrem a entrada seguinte, e assim por diante. As chaves mestras ainda criptografadas com qualquer uma dessas senhas também passam a abrir (`KeySource` `CredHist`). |

Uma senha ou um hash é associado a um usuário com `USER=`, em que `USER` é o nome de uma pasta de perfil, como em
`--password analyst=...`, ou um SID, como em `--ntlm-hash S-1-5-21-...-1105=...`. Um valor sem `USER=` é tentado
para todos os usuários. Nomes de usuário do Windows não podem conter `=`, então o primeiro `=` encerra o usuário;
informe uma senha que contenha `=` como `*=PASSWORD` para tentá-la para todos os usuários. Cada opção pode ser
repetida. Uma chave mestra fora de uma pasta `Protect\<SID>` só é tentada com valores informados para um SID,
porque o SID faz parte da chave.

O Windows cria uma nova chave mestra a cada 90 dias e mantém as antigas, de modo que blobs antigos continuam
abrindo. Quando um usuário altera a senha, o Windows criptografa novamente as chaves mestras existentes com a nova
senha e acrescenta a senha antiga ao CREDHIST. Um arquivo de chave mestra de antes da alteração, como um de uma
cópia de sombra de volume ou de uma coleta anterior, continua criptografado com a senha antiga, e o CREDHIST o
abre. Quando um administrador redefine uma senha, a antiga não é acrescentada ao CREDHIST, porque o Windows não a
conhece: as chaves criptografadas com ela só abrem com a própria senha antiga ou com a chave de backup do domínio.

## Segredos e `--reveal` { #reveal }

Para `-o`, escolha uma pasta com acesso restrito fora da árvore de evidências. O Juntei rejeita links simbólicos como destino do relatório. Com `-C`, só substitui o relatório anterior após a gravação bem-sucedida do novo arquivo. No Linux e no macOS, apenas o proprietário tem acesso por padrão. No Windows, verifique as permissões da pasta. Se você redirecionar a saída padrão, o shell controlará a criação do arquivo.

Sem `--reveal`, a saída tem as mesmas colunas, mas `Secret` e `SecretFormat` ficam vazios e `SecretLength`
informa o tamanho do segredo em bytes. Nenhum hash nem outro valor derivado de um segredo é gravado. Com
`--reveal`, o Juntei exibe no stderr um aviso de uma linha informando que a saída contém senhas e chaves
descriptografadas, e `Secret` contém:

- o segredo de uma credencial ou de uma credencial do cofre, como texto quando é um texto válido sem caracteres de
  controle; caso contrário, em hexadecimal (`Hex`). Senhas de domínio (`CredentialType` `Domain password` e
  `Domain visible password`) e credenciais do cofre são lidas como UTF-16LE (`SecretFormat` `UTF-16LE`). As demais
  credenciais contêm o que o programa que as salvou gravou: UTF-16LE nas ferramentas do próprio Windows e muitas vezes
  UTF-8 em outros programas, como os credential helpers do Git. O Juntei as mostra como UTF-8 quando são texto UTF-8
  válido; caso contrário, como UTF-16LE. Alguns bytes podem ser lidos como texto das duas formas (o texto UTF-16LE
  `東山` é o texto UTF-8 `qgq\`), e então `Problems` informa que o segredo também pode ser lido como texto UTF-16LE;
- uma chave de Wi-Fi como está gravada no perfil (uma frase secreta como texto, uma chave bruta em hexadecimal);
- em hexadecimal: chaves mestras (64 bytes), as duas chaves da política do cofre uma após a outra, chaves de
  navegador (32 bytes) e, de uma entrada do CREDHIST, o SHA-1 e depois o hash NT da senha anterior (36 bytes).

Senhas, hashes e chaves informados na linha de comando nunca são gravados na saída, no log, em `Problems` nem em
mensagens de erro. Uma opção com valor malformado é identificada pelo nome, não pelo valor. Mesmo assim, essas
senhas, hashes e chaves podem ficar no histórico do shell e nos logs de processos do computador de análise. Guarde
uma saída com segredos revelados com o mesmo cuidado que as evidências de onde ela veio. O `auto-parse` nunca
revela nada e não recebe senhas.

## Uso legal e ético { #legal-and-ethical-use }

Descriptografar uma credencial pode exigir autorização legal, como um mandado judicial, o consentimento do
proprietário ou a política da sua organização, mesmo quando você tem a posse das evidências. Use apenas senhas,
hashes e chaves que você está autorizado a usar, abra apenas o que a investigação exige e trate o que você revelar
como evidência. Não use uma credencial recuperada para fazer logon em um sistema ou serviço, a menos que isso seja
explicitamente autorizado.

## Cuidados para o analista { #analyst-cautions }

- **Os horários vêm apenas do conteúdo dos arquivos.** Chaves mestras e entradas do CREDHIST não contêm horário, e
  a última gravação de um arquivo do Gerenciador de Credenciais fica na parte criptografada, por isso só aparece
  quando o arquivo é aberto. A última gravação de uma credencial do cofre fica em texto claro. Horários do sistema
  de arquivos nunca são usados.
- **Uma credencial não é um logon.** Uma credencial salva comprova que o perfil a salvou. Verifique os eventos de
  logon e os logs de RDP e SMB dos dois lados antes de afirmar que ela foi usada.
- **`Wrong password or key` tem várias causas possíveis:** a senha errada, uma senha de outra conta, um hash NT
  informado para uma conta local, uma chave criada com uma senha anterior sem o seu CREDHIST ou uma chave mestra de
  outro computador. `Master key missing` significa que o item indica uma chave mestra que não foi encontrada:
  colete a pasta `Protect` do dono ou informe-a com `--master-keys`.
- **O usuário** vem da pasta do perfil e da pasta `Protect\<SID>` do mesmo perfil (`UserSource`). Um item cuja chave
  mestra foi encontrada recebe o dono dessa chave (`Master key`) quando o perfil não indica nenhum ou indica outro:
  chaves de Wi-Fi, que são abertas pelas chaves do SYSTEM, ou itens em uma pasta de perfil que contém chaves de dois
  SIDs. Uma entrada do CREDHIST indica o SID a que pertence.
- **Chaves de navegador vinculadas ao aplicativo.** O Chrome 127 e versões posteriores criptografam a chave em três
  camadas: uma etapa do serviço de elevação do Chrome, marcada por um flag, depois a chave DPAPI do usuário e depois a
  chave de usuário do SYSTEM. O Juntei as abre na ordem inversa. Os flags `1` (AES-256-GCM) e `2` (ChaCha20-Poly1305)
  são abertos; o flag `3` criptografa a chave com uma chave do armazenamento de chaves CNG do Windows, que o Juntei
  não lê, e é informado como `Not supported`, com o flag em `Flags`. Uma chave armazenada sem a etapa do flag (32
  bytes) é lida como está.
- **Danos** são informados sem interromper a execução: um arquivo truncado ou danificado mantém o que pôde ser lido, e
  `Problems` informa o que estava errado. Uma entrada danificada do CREDHIST interrompe a cadeia nessa entrada, de
  modo que senhas mais antigas não podem ser alcançadas. Chaves mestras e entradas do CREDHIST com mais de 100.000
  iterações PBKDF2 (o Windows 10 e o 11 gravam 8.000) não são tentadas, e uma execução para de tentar chaves após
  100.000.000 de iterações PBKDF2 (cerca de um minuto), para que arquivos plantados não possam travá-la: os dois casos
  são informados como `Not tried`. Se uma execução atingir esse limite, informe cada senha ou hash apenas para o
  respectivo usuário (`USER=`) ou analise menos arquivos.

## Analisar com o Juntei { #parse-with-juntei }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-dpapi <-d <DIR>|-f <FILE>> [OPTIONS]

Input:
  -d, --directory <DIR>    Directory to search recursively for master keys, CREDHIST, credentials, vaults, Wi-Fi profiles, Chromium Local State files and SYSTEM and SECURITY hives
  -f, --file <FILE>        File path to one master key, Preferred, CREDHIST, credential, vault (.vpol, .vcrd), Wi-Fi profile (.xml) or Local State file
      --master-keys <DIR>  Directory to search for master keys as well (repeatable)

Keys:
      --password <[USER=]PASSWORD>  A user's password: [USER=]PASSWORD, USER a profile folder name or SID; without USER= it is tried for every user, and *=PASSWORD tries a password containing = for every user (repeatable)
      --ntlm-hash <[USER=]HASH>     A user's NT hash: [USER=]HASH, 32 hexadecimal digits (repeatable)
      --pvk <FILE>                  Domain backup key: an unencrypted .pvk file, for domain users' master keys (repeatable)
      --master-key <GUID:HEX>       A decrypted master key: GUID:HEX, the 64-byte key or its 20-byte SHA-1 (repeatable)
      --dpapi-system <HEX>          DPAPI_SYSTEM: the machine key then the user key in hexadecimal (repeatable). Read from SYSTEM and SECURITY hives that -d finds

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving
      --reveal              Write decrypted passwords and keys to the Secret column (otherwise only their length)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
# What is there, without keys (and what the collected hives' DPAPI_SYSTEM opens)
juntei parse-dpapi -d evidence/HOST1 -o dpapi.csv
# A user's password, with the secrets
juntei parse-dpapi -d evidence/HOST1 --password 'analyst=<password>' --reveal -o dpapi-revealed.csv
# Every domain user, with the domain backup key
juntei parse-dpapi -d evidence/ --pvk backupkey.pvk -t jsonl
# One credential file, with its owner's Protect folder collected elsewhere
juntei parse-dpapi -f Credentials/<FILE> --master-keys Protect/ --ntlm-hash '<SID>=<hash>'
```

Sem `-o` ou `-t`, só um resumo é exibido: os arquivos encontrados, as chaves mestras, quantos valores de
`DPAPI_SYSTEM` os hives forneceram e os registros de cada tipo, com quantos foram descriptografados. Com `-t csv`,
`-t json` ou `-t jsonl` e sem `-o`, os registros vão para o stdout. Adicione `-C` para sobrescrever uma saída
existente. Quando nenhum arquivo é encontrado, o Juntei exibe `No DPAPI files (...) were found in <DIR>`. Arquivos
maiores que 16 MiB (64 MiB no caso de `Local State`) são informados e não são lidos.

## Campos de saída { #output-fields }

| Campo | Interpretação |
|---|---|
| `RecordType` | `MasterKey`, `CredHist`, `Credential`, `VaultPolicy`, `VaultCredential`, `WifiProfile` ou `BrowserKey`. |
| `Decrypted` | `Yes` quando a parte protegida foi aberta (ou a chave de Wi-Fi está em texto claro); caso contrário, `No`. |
| `KeySource` | O que abriu o item: `Password`, `NTLMHash`, `CredHist` (uma senha anterior do CREDHIST), `DomainBackupKey`, `DPAPISystem`, `GivenKey` ou `Unprotected` (uma chave de Wi-Fi em texto claro). Uma chave de navegador vinculada ao aplicativo lista a origem de cada camada. |
| `Reason` | Por que não foi aberto: `No key given`, `Wrong password or key`, `Master key missing`, `Master key damaged`, `Vault policy missing`, `Damaged`, `Not supported`, `Not tried` ou `No secret stored`. |
| `MasterKeyGUID` | O GUID da chave mestra, ou da chave mestra de que um item precisa (duas para uma chave vinculada ao aplicativo: a do SYSTEM e depois a do usuário). |
| `User`, `UserSID`, `UserSource` | O dono, e o que indica isso: `Profile folder`, `Protect folder`, `System profile`, `Master key` ou `CREDHIST entry`. |
| `LastWritten` | A última gravação de uma credencial (depois de aberta) ou de uma credencial do cofre, em UTC. |
| `PreferredExpiryTime`, `Preferred` | Para uma chave mestra: a expiração que o arquivo `Preferred` atribui a ela (UTC) e se esse arquivo a indica. |
| `Version`, `Flags` | A versão da chave mestra ou da entrada do CREDHIST e os flags da chave mestra; os flags de uma credencial; o flag de uma chave vinculada ao aplicativo. |
| `HashAlgorithm`, `CipherAlgorithm`, `Rounds` | Como a chave mestra ou a entrada do CREDHIST é protegida, por exemplo `SHA-512`, `AES-256` e `8000`. |
| `Sections` | As seções do arquivo da chave mestra: `MasterKey`, `BackupKey`, `CredHist` e `DomainKey`. |
| `CredHistGUID`, `DomainKeyGUID` | A entrada do CREDHIST a que a chave mestra ou a entrada está vinculada, e o GUID da chave de backup do domínio. |
| `Description` | A descrição do blob, por exemplo `Local Credential Data`, `Enterprise Credential Data` ou `Google Chrome`. |
| `Name` | O nome do cofre, o nome amigável da credencial do cofre ou o nome do perfil de Wi-Fi. |
| `Target`, `TargetAlias`, `Identity` | Para que serve uma credencial (por exemplo `Domain:target=TERMSRV/rdp.example.test` ou `LegacyGeneric:target=...`), o seu alias e o nome de usuário salvo com ela. Para credenciais do cofre, o recurso e o nome de usuário. |
| `CredentialType`, `Persist` | `Generic`, `Domain password`, `Domain certificate`, `Domain visible password` etc.; `Session`, `Local machine` ou `Enterprise` (acompanha o perfil móvel). |
| `Comment`, `CredentialAttributes` | O comentário de uma credencial e os nomes dos seus atributos. Os valores dos atributos não são gravados, pois podem conter segredos. |
| `Schema` | O nome do esquema de uma credencial do cofre, obtido do seu arquivo `.vsch` ou dos esquemas conhecidos do Windows; caso contrário, o seu GUID. |
| `SSID`, `Authentication`, `Encryption`, `KeyType` | O nome e a segurança de uma rede Wi-Fi, e o tipo da chave (`passPhrase` ou `networkKey`); para uma chave de navegador, `encrypted_key` ou `app_bound_encrypted_key`. |
| `Browser`, `ProfilePath` | O navegador, deduzido do caminho do `Local State`, e a sua pasta `User Data`. |
| `Secret`, `SecretLength`, `SecretFormat` | Consulte [Segredos e `--reveal`](#reveal). |
| `SourceFile` | O arquivo, relativo ao diretório de entrada. |
| `Problems` | Um arquivo truncado ou danificado, um blob cuja assinatura não confere com a sua chave mestra, um layout desconhecido e observações semelhantes. Não suprima. |

JSON e JSONL mantêm os mesmos campos: números são números, `Problems` é uma lista e valores vazios são `null`.

## Análise automática { #automatic-parsing }

O `auto-parse` executa o `parse-dpapi -d` em cada computador coletado e salva os registros como
`Accounts/DPAPI.csv` (ou `.json`/`.jsonl`), com `DPAPI-logs.txt`. Ele não fornece senhas e nunca revela nada: os
registros contêm os metadados descritos acima e o que o próprio `DPAPI_SYSTEM` do computador abre (perfis de
Wi-Fi, credenciais do SYSTEM e chaves de máquina), com apenas o tamanho dos segredos. Execute você mesmo o
`parse-dpapi` com material de chaves para abrir o restante. Em imagens VHDX e E01, os arquivos do DPAPI, os
esquemas dos cofres e os hives `SYSTEM` e `SECURITY` são copiados durante o staging.

## Comportamento na linha do tempo { #timeline-behavior }

O `super-timeline` gera três tipos de evento, com o usuário, a chave mestra, a origem da chave e o destino, o nome de
usuário, o tipo e o comentário da credencial nos detalhes. Nenhum evento contém um segredo, nem mesmo a partir de
uma saída gerada com `--reveal`.

| Evento | Origem | Caminho |
|---|---|---|
| `Credential Manager credential last written` | `LastWritten` de uma credencial aberta | O destino; caso contrário, o arquivo |
| `Vault credential last written` | `LastWritten` | O destino; caso contrário, o arquivo |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | O GUID da chave mestra |

A expiração é um prazo, não algo que aconteceu, mas ela data a chave atual: o Windows a definiu 90 dias depois de
criar a chave, então ela mostra que o DPAPI estava em uso naquele perfil cerca de 90 dias antes da expiração.

## Estratégia de investigação { #investigation-strategy }

1. Execute primeiro o `parse-dpapi` sem chaves, ou leia `Accounts/DPAPI.csv`: isso mostra quais perfis contêm
   credenciais e cofres, quais redes Wi-Fi o computador conhecia e o que as próprias chaves do computador abrem,
   sem tocar em nenhum segredo.
2. Leia as credenciais do SYSTEM que foram abertas: destinos `Domain:batch=TaskScheduler:Task:{GUID}` são tarefas
   agendadas armazenadas com uma senha, e o nome de usuário mostra a conta com que elas são executadas. Compare-as
   com [Arquivos de tarefas agendadas](scheduled-tasks.md) e [TaskCache](taskcache.md).
3. Com autorização e material de chaves, abra as credenciais dos usuários. Destinos `TERMSRV/<host>` são logons
   salvos da Área de Trabalho Remota, e destinos `Domain:target=<host>`, compartilhamentos de rede e outros logons
   do Windows: compare-os com [Acesso remoto (lado do usuário)](remote-access.md),
   [Cache de bitmaps do RDP](rdp-cache.md) e os eventos de logon dos computadores remotos.
4. Use `LastWritten` e a expiração da chave preferida para situar na linha do tempo quando as credenciais foram
   salvas, e as entradas do CREDHIST para contar as alterações de senha.

## Versões testadas { #tested-versions }

Os testes usam uma coleta sintética gravada pelo próprio gerador do Juntei (`test_files/dpapi/`): uma conta local
com três senhas, uma chave mestra no estilo do Vista com HMAC-SHA-1 e 3DES, uma cadeia de CREDHIST, oito arquivos
do Gerenciador de Credenciais, um cofre com uma credencial da web e uma credencial de aplicativo, chaves do Chrome,
do Edge, do Brave e do Chromium com os flags de vinculação ao aplicativo 1, 2 e 3, duas contas de domínio com uma
chave de backup do domínio, hives SYSTEM e SECURITY com `DPAPI_SYSTEM`, chaves de máquina e chaves de usuário do
SYSTEM, uma credencial de tarefa agendada, perfis de Wi-Fi e 16 arquivos danificados. Arquivos que o Windows 11
versão 26H2 (build 26300) gravou para uma conta local temporária cobrem uma alteração de senha real: chaves
mestras de antes e de depois, CREDHIST, seis credenciais, um cofre com duas credenciais e as chaves do Edge 159 e
do Brave 1.101 (Chromium 159). O módulo `dpapi` e o `secretsdump` do impacket abrem cada um desses segredos com o
mesmo resultado; consulte [Validação](../resources/validation.md#dpapi). O Edge e o Brave do computador do
laboratório não gravaram chaves vinculadas ao aplicativo, então as etapas dos flags foram testadas com conteúdos
criados para os testes: nos arquivos sintéticos e, no computador do laboratório, dentro de duas camadas do DPAPI
que o Windows gravou. Nenhuma chave gravada pelo próprio Chrome estava disponível.

## Mais detalhes { #further-details }

- [Segredos LSA](lsa-secrets.md): se o computador contém o `DPAPI_SYSTEM` e quando ele foi definido
- [Contas locais SAM](sam.md) e [Contas do Active Directory](ntds.md): as contas por trás dos SIDs
- [Navegadores web](browser.md): o histórico, os downloads e os cookies dos navegadores
- [Redes](networks.md): quando o computador se conectou a uma rede Wi-Fi
- [Microsoft: CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft: Solucionar problemas da API de Proteção de Dados](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft: Estrutura CREDENTIALW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [Módulo DPAPI do impacket](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
