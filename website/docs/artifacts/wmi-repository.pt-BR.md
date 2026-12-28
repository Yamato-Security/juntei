# Repositório WMI { #wmi-repository }

**Qual evento acionaria um comando ou script armazenado e o que seria executado?**

O Windows Management Instrumentation (WMI) permite ao administrador definir uma ação para quando uma condição for atendida. Uma mudança no estado de um serviço, por exemplo, pode gerar uma mensagem no log. A assinatura pode persistir após a reinicialização. Examine em conjunto a condição, a ação e a conta para avaliar se são esperadas.

**Uma assinatura no índice não comprova que estava ativa ou que a ação foi executada.**

## Obter uma cópia consistente { #collection }

Mantenha o arquivo de dados, o índice e os arquivos de mapeamento do mesmo computador e instantâneo na mesma pasta. É necessário pelo menos um mapeamento legível. Um backup de outra data pode apontar para páginas diferentes. Analise uma cópia sem reconstruir o repositório.

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## Analisar com o Juntei { #parsing }

Use `-d` para busca recursiva ou `-f` para um arquivo de dados. Informe `--computer` apenas para dados de um único computador conhecido. Com `-t` sem `-o`, os registros vão para a saída padrão. O formato padrão em arquivo é CSV. JSONL facilita a leitura de scripts com quebras de linha.

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## Acompanhar uma assinatura { #subscriptions }

Comece pelas linhas `Binding`. No mesmo computador e arquivo de origem, relacione `FilterRecordID` e `ConsumerRecordID` aos respectivos `RecordID`. O filtro define o que monitorar e o consumidor indica a ação. O namespace monitorado pode ser diferente do que contém a assinatura.

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | Campo |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

Referências ausentes, remotas, ambíguas ou sem suporte mantêm o texto original. A ausência do destino pode decorrer de uma coleta incompleta. Não associe registros de cópias distintas ou apenas por nomes parecidos.

Um grupo de administradores pode constar como criador. O criador, a conta de execução e o usuário conectado podem ser distintos.

Compare a ação ao inventário de software esperado. Procure o registro da assinatura no log WMI Activity ou nos eventos 19–21 do Sysmon. Para comprovar a execução, pesquise separadamente a criação de processos em Security 4688 ou Sysmon 1. Trate o texto dos scripts como conteúdo não confiável.

## Campos de saída { #fields }

| Campo | Interpretação |
| --- | --- |
| `RecordType`, `State` | Tipo de linha e estado da decodificação. A classe define a estrutura e a instância guarda os valores. |
| `Comp`, `CompSource` | Computador e origem do nome. A análise automática informa como o identificou. Fica em branco se desconhecido. |
| `User`, `UserSource`, `CreatorSID` | SID do criador e nome conhecido quando disponível. Um SID sem resolução continua numérico. |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | Namespace, método de identificação e caminho completo do namespace filho. |
| `NamespaceOwnerSID`, `NamespaceDACL` | Proprietário do descritor de segurança do namespace e permissões discricionárias na ordem registrada. As máscaras representam direitos numéricos do WMI. Os bytes originais ficam nas propriedades. |
| `Class`, `SuperClass`, `Name` | Classe, classe pai e nome da instância, se houver. |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | Origem do evento, linguagem de consulta, condição e restrição de acesso do filtro. |
| `ExecutablePath`, `CommandLineTemplate` | Executável e modelo de comando armazenados. Os argumentos podem incluir substituições. |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | Mecanismo de script, arquivo referenciado e conteúdo embutido. Apenas o nome do arquivo não fornece o conteúdo. |
| `Filter`, `Consumer`, `MaintainSecurityContext` | Caminhos originais do filtro e do consumidor e indicação de preservação do contexto de segurança. |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | Estado de resolução de cada referência e ID local se houver correspondência única. |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | Horas de cabeçalho em UTC. Não são horários de criação. Consulte [Comportamento na linha do tempo](#timeline-behavior). |
| `Properties` | Tipos declarados das propriedades ou valores tipados das instâncias. O CSV armazena o mesmo objeto como JSON em uma célula. `CIMObjectOffset` indica uma posição na região de dados. Objetos embutidos não são decodificados de forma recursiva. |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | Caminho relativo da origem e arquivos associados na mesma pasta. Usa a geração de mapeamento legível mais recente. |
| `IndexKey`, `IndexPage`, `RecordID` | Caminho no índice, página lógica do índice e identidade do objeto (página lógica e ID da entrada). Inclua o arquivo de origem na identificação. |
| `LogicalPage`, `Offset`, `Size` | Página lógica do objeto, deslocamento físico do primeiro fragmento e tamanho indexado em bytes. As páginas seguintes podem estar separadas. |
| `Problems` | Erros de leitura ou decodificação. Verifique-os antes de concluir que um valor estava ausente. |

## Comportamento na linha do tempo { #timeline-behavior }

As horas de cabeçalho não indicam quando um objeto foi criado ou alterado. Em testes no Windows 11, cada classe e instância gravada enquanto o serviço WMI estava em execução recebeu o horário em que o serviço abriu o repositório, mais 100 nanossegundos por gravação. Um objeto criado dias depois do início do serviço mostrava o horário de início. `InstanceTime2UTC` repete o `ClassTimeUTC` da classe da instância.

`ClassTimeUTC` e `InstanceTime1UTC` mostram apenas que o Windows gravou o objeto pela última vez nesse horário ou depois. Por isso, `super-timeline` não coloca as linhas do WMI na linha do tempo e as conta como registros sem horário. Para datar o registro de uma assinatura, use o log WMI Activity ou os eventos 19–21 do Sysmon.

## Cobertura e limites { #limits }

O Juntei mantém os mapas de objetos e de índice do mesmo arquivo juntos. Se as cópias de uma geração forem diferentes, ele prefere um par completo e depois o par com mais registros decodificados. Só tenta uma geração anterior quando não consegue decodificar nenhum objeto da mais recente. Um arquivo de mapa que não pode ser lido também deixa o inventário incompleto, porque sua geração é desconhecida e pode ser a mais recente. Consulte `MappingFile` e `Problems` para ver qual cópia foi usada e por quê.

Ao comparar as cópias, o Juntei verifica os carimbos de data e hora, os SIDs dos criadores e as permissões dos namespaces. Se as quantidades de registros e de problemas forem iguais, ele prefere a cópia com mais associações totalmente resolvidas e, em seguida, com mais pontos de extremidade resolvidos. Se o empate persistir, ele escolhe o primeiro arquivo em ordem de nome e informa o empate.

`Indexed` indica acesso pelo índice selecionado. `IndexWithWarnings` sinaliza um problema no repositório. `Partial` mantém os campos legíveis. `Undecoded` identifica um problema na entrada ou no objeto. Os estados não distinguem assinaturas ativas e excluídas.

O [Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) pesquisa separadamente cadeias nos dados brutos que podem resistir à exclusão. Reconstruir o repositório ou reutilizar páginas pode eliminar vestígios. Nenhum dos métodos lista provedores WMI ao vivo.

Há suporte para o formato 2.2 da época do Vista, com identificadores de 64 caracteres. O formato anterior do XP não tem suporte. Os limites de leitura do índice e de volume de dados decodificados crescem com o tamanho dos arquivos do repositório, então um repositório grande de servidor é lido por completo. A profundidade de herança também é limitada. Qualquer limite atingido é informado na saída.

Testado com dados do Windows 7, Windows 10 22H2, Windows 11 e Windows Server 2016 e 2019.

## Saiba mais { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [Repositório WMI](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
