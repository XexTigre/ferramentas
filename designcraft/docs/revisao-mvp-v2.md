# Revisão V2 — MVP de propostas antes de aplicar

Base: commit `de7eb07`. Revisão estática em 15 de outubro de 2026. V2 identifica esta revisão e seus grafos; não representa uma nova versão implementada do aplicativo.

## Objetivo e limite

O usuário pede uma prévia das alterações, com possibilidade de editar antes de aplicar. O MVP acordado cobre texto, tamanho de fonte e cores existentes nos objetos selecionados. O documento original deve ficar intacto durante a proposta; Aplicar deve produzir uma única ação de Desfazer; Descartar deve preservar o original.

Não são requisitos desta revisão: importação de imagens, reposicionamento, reorganização de páginas, edição completa de um canvas temporário, mesclagem automática de conflitos, persistência de propostas entre sessões, instalador Windows ou expansão do aplicativo original. Esses itens não devem ser usados para declarar o MVP incompleto.

## Grafo 1 — componentes existentes

As setas representam o caminho implementado. A conversa autenticada completa permanece sem validação; existência do código não comprova sucesso desse caminho com uma conta real.

```mermaid
flowchart LR
    U[Usuário] --> S[Seleção no original]
    S --> B[Snapshot da base: identidade e revisão]
    B --> P[Sessão isolada da proposta]
    U --> M[Campos manuais de texto, tamanho e cor]
    M --> P
    U --> C[Chat integrado]
    C --> A[Codex app-server]
    A --> MCP[MCP conectado ao canal da proposta]
    MCP --> V[Validar identidade e comandos permitidos]
    V --> P
    B --> R[Renderização comparável]
    P --> R
    R --> UI[Original e Proposta na interface]
    UI --> D{Decisão do usuário}
    D -->|Refinar| M
    D -->|Aplicar| G[Verificar conflito e prévia atual]
    G --> O[Incorporar ao original com um único Desfazer]
    D -->|Descartar| X[Invalidar proposta e preservar original]
```

Evidências: [núcleo da proposta](../crates/engine/src/proposal.rs), [backend e interface](../apps/designcraft/src/proposal.rs), [chat e roteamento](../apps/designcraft/src/chat.rs).

## Grafo 2 — lacunas para concluir o MVP

Somente os nós vermelhos e amarelos abaixo representam trabalho restante dentro do escopo. Defeito identificado por leitura deve receber reprodução e teste antes da correção.

```mermaid
flowchart TD
    OBJ[Prévia editável antes de aplicar]
    OBJ --> OK[Base implementada: isolamento, comparação, Aplicar, Descartar e Desfazer]
    OBJ --> F1[F1: preservar campos pendentes ao trocar de texto]
    OBJ --> F2[F2: liberar a conversa em falhas de preparação e protocolo]
    OBJ --> F3[F3: manter recuperação acessível após falha de renderização]
    OBJ --> V1[V1: validar pedido e refinamento pela conta ChatGPT]
    OBJ --> V2[V2: validar o caminho de ativação do modo de propostas]
    F1 --> T1[Reprodução com dois textos e edição ainda não atualizada]
    F2 --> T2[Simular falha de pasta, envio e resposta sem thread]
    F3 --> T3[Simular renderização falha e depois bem-sucedida]
    V1 --> T4[Pedido real, refinamento, Aplicar e Desfazer]
    V2 --> T5[Iniciar o MVP e comprovar que o chat não usa edição direta]
    classDef done fill:#e5f4e8,stroke:#287d3c,color:#163d20;
    classDef defect fill:#ffe5e5,stroke:#a32626,color:#621515;
    classDef validation fill:#fff3cd,stroke:#947000,color:#563f00;
    class OK done;
    class F1,F2,F3 defect;
    class V1,V2 validation;
```

### F1 — perda de ajustes manuais ao trocar de texto

Em `Preview::ui`, mudar `editor_story` substitui `editor_text` e limpa `pending_text` e `pending_size`. Assim, um ajuste digitado e ainda não atualizado pode desaparecer ao escolher outro texto. Não é corrupção do documento original, mas viola a expectativa de revisar a própria edição antes de aplicar.

Correção mínima proposta: bloquear a troca enquanto houver campos pendentes e oferecer Atualizar ou Descartar esses campos. Rascunhos por texto são uma alternativa posterior, não uma exigência para esta correção.

### F2 — conversa pode continuar ocupada após erro

`submit` marca a conversa como ocupada antes de criar a pasta de trabalho. Se a criação falhar, o erro retorna sem desfazer essa marcação. `request` pode apenas chamar `fail` após falha de envio. Uma resposta de thread sem identificação também chama `fail`, que não libera `busy`. Outros caminhos já limpam o estado, como erro RPC e encerramento da conexão; por isso, não se deve afirmar que toda falha trava a conversa.

Correção mínima proposta: finalizar a solicitação afetada, limpar turno/atividade e liberar seus controles em cada saída de falha. Erros de transporte devem invalidar a conexão quando necessário e tornar a recuperação acessível, sem descartar automaticamente uma proposta válida.

### F3 — falha de renderização pode manter Aplicar bloqueado

A interface coloca uma falha de renderização em `self.error`. Uma renderização posterior bem-sucedida atualiza `rendered_revision`, mas não limpa esse erro. Como `can_apply` exige `self.error.is_none()`, apenas recuperar a renderização pode não liberar Aplicar. Edições manuais bem-sucedidas limpam o erro, mas não devem ser necessárias para recuperar uma prévia.

Correção mínima proposta: distinguir erro de renderização de erro de edição e limpar somente o erro de renderização quando a nova prévia ficar pronta.

### V1 — fechamento da integração real

Já houve validação local de interface, edição manual, controle, MCP, aplicação e descarte. Ainda falta demonstrar uma conversa real autenticada que gera uma proposta, recebe um refinamento e termina em aplicação/descarte. Não pedir nem copiar credenciais em chat; usar o login suportado do Codex.

### V2 — acesso previsível ao modo de propostas

Hoje o modo depende de `DESIGNCRAFT_PROPOSALS=1`; sem a variável, existe o caminho anterior de edição direta. Manter a opção experimental é compatível com o MVP. O requisito mínimo é fornecer um caminho explícito para iniciar o modo e um teste que garanta seu roteamento isolado. Preferência persistente e mudança global do padrão são decisões de produto posteriores.

## Grafo 3 — estados esperados após as correções

Este é o contrato proposto para as correções, não uma descrição de todos os estados já implementados.

```mermaid
stateDiagram-v2
    [*] --> SemProposta
    SemProposta --> Preparando: criar proposta da seleção
    Preparando --> Pronta: geração e renderização concluídas
    Preparando --> FalhaRecuperavel: falha de geração ou renderização
    Pronta --> CamposPendentes: digitar ajuste manual
    CamposPendentes --> CamposPendentes: tentativa de trocar de texto bloqueada
    CamposPendentes --> Renderizando: atualizar campos
    CamposPendentes --> Pronta: descartar somente os campos pendentes
    Pronta --> Refinando: pedir ajuste no chat
    Refinando --> Renderizando: resposta concluída
    Refinando --> FalhaRecuperavel: resposta inválida ou interrupção com falha
    Renderizando --> Pronta: prévia da revisão atual pronta
    Renderizando --> FalhaRecuperavel: falha de renderização
    FalhaRecuperavel --> Renderizando: recuperar prévia existente
    FalhaRecuperavel --> Refinando: nova tentativa de geração
    FalhaRecuperavel --> SemProposta: descartar proposta
    Pronta --> Conflito: original alterado
    CamposPendentes --> Conflito: original alterado
    Refinando --> Conflito: original alterado
    Conflito --> SemProposta: descartar e gerar novamente
    Pronta --> Aplicada: Aplicar com validações aprovadas
    Pronta --> SemProposta: Descartar
    Aplicada --> OriginalRestaurado: um Desfazer
    OriginalRestaurado --> Aplicada: Refazer
```

Invariantes em todos os estados: nenhuma escrita no original antes de Aplicar; nenhuma aplicação enquanto a resposta estiver em andamento; nenhuma aplicação com campos pendentes, erro ou prévia desatualizada; chamadas de uma proposta encerrada não podem alterar outra proposta.

## Grafo 4 — sequência mínima de entrega

```mermaid
flowchart LR
    A[Reproduzir F1, F2 e F3 com testes de regressão] --> B[Corrigir somente os caminhos identificados]
    B --> C[Executar testes do motor, aplicativo e MCP]
    C --> D[Conferir na interface: ajustar, Aplicar, Desfazer e Descartar]
    D --> E[Validar V2: ativação e roteamento isolado]
    E --> F[Validar V1: conversa ChatGPT real]
    F --> G[MVP aprovado dentro do escopo acordado]
```

## Critérios de aceite

| ID | Cenário | Resultado necessário |
|---|---|---|
| A1 | Gerar e refinar uma proposta | Original e seu histórico não mudam |
| A2 | Editar campo e tentar trocar de texto | Ajuste preservado ou troca bloqueada com decisão explícita |
| A3 | Falhar preparação, envio ou resposta do Codex | Sem estado ocupado permanente; recuperação ou descarte acessível |
| A4 | Falhar uma renderização e recuperar | Prévia correta; Aplicar liberado somente com a revisão atual válida |
| A5 | Aplicar | Estado aprovado incorporado uma única vez |
| A6 | Desfazer e Refazer | Restauração fiel do original e da proposta aplicada |
| A7 | Descartar, depois receber resposta atrasada | Original intacto e resposta sem efeito sobre nova proposta |
| A8 | Alterar original ou trocar de documento | Aplicação recusada e vínculo do documento preservado |
| A9 | Iniciar o modo experimental | Chat roteado para a proposta, nunca para escrita direta no original |
| A10 | Pedido e refinamento pela conta real | Mesmo comportamento seguro demonstrado no fluxo integrado |

## Conclusão da revisão

A revisão anterior misturava conclusão do MVP com distribuição e expansão. Esta V2 restringe o fechamento a três correções de confiabilidade e duas validações do fluxo acordado. CI na raiz, atualização da documentação antiga e entrega Windows continuam úteis, mas não são funcionalidades faltantes da prévia editável. Windows passa a ser requisito de aceite da entrega quando essa plataforma for o alvo da publicação, sem exigir instalador para provar o MVP.

Esta revisão não modifica o aplicativo e não executa novos testes. Os problemas acima foram identificados por leitura; as reproduções propostas devem ser executadas antes de corrigir o código. A validação anterior de 450 testes não cobre automaticamente os novos cenários F1, F2 e F3.

---

## Emenda V3 — transições, recuperação e limites de responsabilidade

Data: 15 de outubro de 2026. Base de código: `de7eb07`. Esta emenda complementa a V2 neste mesmo arquivo, preserva seu escopo e não representa implementação das correções. Em caso de ambiguidade, as distinções abaixo prevalecem sobre os grafos e critérios da V2.

### 1. F1 ampliado: proteger campos pendentes em todas as transições

A perda identificada na V2 não se limita à troca pelo seletor. `Preview::call` limpa `editor_story` após qualquer `engine.execute` bem-sucedido, inclusive consultas como `story.get` e alterações de seleção como `text.select`. Algumas ações manuais restauram o identificador ao terminar com sucesso; uma falha intermediária pode deixar o identificador limpo. Depois, escolher novamente o texto substitui o campo e limpa suas marcações de pendência.

Reprodução adicional a preparar: manter conteúdo manual ainda não atualizado, iniciar uma mudança de tamanho/cor que altera a seleção e provocar falha na etapa seguinte; verificar que voltar ao texto não apaga o campo. Para consultas, verificar diretamente que consultar um texto não reinicializa o editor manual.

Correção mínima: separar consulta, seleção e mutação de conteúdo; não reinicializar o editor manual em uma consulta. Toda troca efetiva de alvo deve respeitar campos pendentes. A decisão Atualizar/Descartar campos deve ocorrer antes da troca, inclusive depois de uma falha. Não é necessário implementar rascunhos persistentes ou múltiplas propostas para resolver isso.

O código já bloqueia Enviar enquanto `has_pending_fields()` for verdadeiro. Essa proteção deve ser preservada e testada; não é uma funcionalidade ausente. O problema é outro caminho limpar indevidamente as pendências e reabrir os controles.

### 2. F2 refinado: finalizar a solicitação afetada sem liberar escrita atrasada

`fail` só registra mensagem e estado textual. Isso confirma os caminhos de risco descritos na V2, mas não justifica limpar indiscriminadamente todas as conversas ou fingir que um turno remoto foi interrompido.

Contrato mínimo de recuperação:

1. Falha antes do envio: liberar a conversa afetada e preservar a proposta e os campos.
2. Resposta inválida de criação/retomada: finalizar a preparação local e permitir nova tentativa ou descarte.
3. Falha de transporte com resultado incerto: encerrar ou desvincular a conexão/execução antiga e invalidar seu acesso de escrita antes de liberar a aplicação da proposta. Se houver escrita possivelmente em andamento, recuperar uma proposta consistente ou exigir descarte; apenas definir `busy=false` é insuficiente.
4. Interrupção: distinguir pedido de interrupção enviado de confirmação de término. Os controles não podem ficar presos se faltar um identificador de turno ou uma resposta esperada; o caminho de recuperação deve tornar a execução antiga incapaz de continuar editando a proposta.

A implementação atual já rejeita UID de proposta descartada/substituída. Essa proteção precisa continuar valendo durante reconexão e nova tentativa. O roteiro acima é requisito para a correção de F2; não afirma que a corrida foi reproduzida no aplicativo atual.

### 3. F3 refinado: erro de renderização não é erro de edição

Limpar todo `self.error` após qualquer renderização seria uma correção excessiva: poderia ocultar uma falha de atualização de texto, tamanho ou cor. A V3 exige rastrear separadamente a falha da prévia e preservar erros de edição ainda não resolvidos.

Na recuperação, uma renderização bem-sucedida libera apenas o impedimento causado pela renderização. Campos pendentes, conflito, turno em andamento ou revisão diferente continuam bloqueando Aplicar. Se a imagem anterior permanecer visível, ela deve continuar identificada como desatualizada e não pode servir como aprovação da revisão nova.

O código tenta renderizar novamente em cada passagem da interface enquanto a revisão renderizada estiver ausente e não houver resposta em andamento. A reprodução deve também observar se uma falha persistente gera tentativas repetidas sem interação; caso confirme impacto, limitar as tentativas ou fornecer Atualizar prévia. Esta observação é uma hipótese de comportamento/custo, não uma medição de travamento.

### 4. Retificação do grafo de estados: aba diferente não significa original alterado

`Proposal::check` distingue UID diferente de revisão/base diferente. Portanto:

- **Suspensa por aba diferente:** impedir chamadas e Aplicar enquanto outra aba estiver ativa. Voltar ao documento de origem deve permitir continuar se a base ainda for válida.
- **Conflito de revisão/base:** impedir Aplicar e exigir descarte/nova proposta, conforme a estratégia conservadora do MVP.
- **Documento de origem fechado:** não redirecionar a proposta para outro documento. O caminho mínimo é permitir descarte.

Uma mudança de revisão pode representar seleção/caret, e não conteúdo, porque o motor também incrementa revisão em ações de seleção. Isso é uma limitação conservadora a medir, não prova de corrupção. Afinar a detecção de conflitos pode ficar para depois; impedir sobrescrita continua sendo o critério do MVP.

```mermaid
stateDiagram-v2
    Pronta --> Suspensa: outra aba ativa
    Suspensa --> Pronta: voltar à origem com base válida
    Suspensa --> Conflito: base da origem mudou
    Pronta --> Conflito: revisão ou base mudou
    Pronta --> OrigemFechada: fechar documento de origem
    Suspensa --> OrigemFechada: fechar documento de origem
    OrigemFechada --> SemProposta: descartar
    Conflito --> SemProposta: descartar e gerar novamente
```

Este grafo corrige a interpretação das transições da V2; não cria mesclagem automática nem restauração de propostas.

### 5. Grafo de autorização para Aplicar

Todos os critérios são cumulativos. O grafo é um contrato de aceite, não uma afirmação de que as correções de recuperação já existem.

```mermaid
flowchart TD
    A[Usuário clica em Aplicar] --> B{Documento de origem ativo e base válida?}
    B -->|Não| X[Bloquear e explicar a causa]
    B -->|Sim| C{Sem geração ou escrita remota em andamento?}
    C -->|Não| X
    C -->|Sim| D{Campos manuais atualizados e sem erro de edição?}
    D -->|Não| X
    D -->|Sim| E{Prévia da revisão atual renderizada sem erro?}
    E -->|Não| X
    E -->|Sim| F[Revalidar a base e incorporar a proposta]
    F --> G[Registrar uma única ação de Desfazer]
    G --> H[Encerrar a proposta e rejeitar seu UID antigo]
```

### 6. Critérios adicionais de aceite V3

Os critérios A1–A10 continuam válidos com as retificações acima. Os casos abaixo detalham a regressão necessária; não acrescentam funcionalidades fora do MVP.

| ID | Cenário | Resultado necessário |
|---|---|---|
| A11 | Consultar texto com edição manual pendente | Consulta não limpa o alvo, o conteúdo digitado ou suas pendências |
| A12 | Falhar uma ação manual após alterar a seleção da proposta | Campo pendente preservado; retomada não o apaga nem libera Aplicar indevidamente |
| A13 | Recuperar a prévia enquanto ainda existe erro de edição | Somente o erro de renderização é resolvido; edição inválida continua impedindo Aplicar |
| A14 | Falhar o transporte e depois chegar uma escrita antiga | Recuperação não permite que a escrita antiga altere uma proposta revisada/aplicável |
| A15 | Trocar de aba e retornar sem mudar a base | Proposta reaparece utilizável, sem descarte obrigatório só pela troca de aba |
| A16 | Fechar a origem com proposta aberta | Nenhuma operação é redirecionada a outra aba; descarte continua acessível quando não houver execução ativa |
| A17 | Interromper durante preparação sem identificador de turno | Existe recuperação que encerra/desvincula a execução antiga sem manter a interface presa |
| A18 | Abrir o aplicativo sem o modo experimental | Documentação deixa claro que o modo anterior pode editar diretamente; esse caminho não conta como validação do MVP de propostas |

### 7. Decisão de escopo reafirmada

O fechamento continua sendo **três correções de confiabilidade (F1–F3) e duas validações (V1–V2)**. A V3 amplia a cobertura dos testes e evita correções que apenas ocultem o erro ou liberem os controles cedo demais. Não exige instalador, CI, novas ferramentas de layout, múltiplas propostas ou persistência entre sessões.

Para aprovar o fluxo completo, V1 ainda requer uma conversa real autenticada. Se essa execução não estiver disponível, o resultado deve ser declarado como MVP local validado, com integração de conversa pendente. Esta emenda é uma análise estática: não altera código funcional, não executa novos testes e não converte hipóteses de reprodução em falhas observadas.

---

## Emenda V4 — resultado real da aplicação e falhas parciais

Data: 15 de outubro de 2026. Base: `de7eb07`. Complementa V2 e V3, preservando-as integralmente. O objetivo continua restrito a visualizar, ajustar e decidir antes de alterar o original.

### 1. F4 — aplicação sem mudanças não pode prometer Desfazer

Novo achado confirmado por leitura: `Proposal::apply` retorna `Ok(false)` quando o documento proposto é igual à base. Nesse caminho não altera o original nem acrescenta uma entrada ao histórico. Entretanto, o tratamento da interface usa `Ok(_)` e mostra a mesma mensagem de sucesso usada quando houve alteração: **Proposta aplicada. Use Desfazer para reverter.**

Consequência: ao seguir essa orientação depois de aplicar uma proposta sem mudanças, o usuário pode desfazer uma edição anterior e independente. O isolamento permanece correto; a mensagem sobre o histórico é que não corresponde ao resultado.

Correção mínima proposta:

- `Ok(true)`: encerrar a proposta e informar que foi aplicada como uma ação de Desfazer.
- `Ok(false)`: encerrar a proposta e informar **Nenhuma alteração para aplicar**, sem recomendar Desfazer.
- `Err`: preservar a proposta quando seguro, mostrar a causa e não declarar aplicação concluída.

Não criar uma entrada vazia no histórico apenas para adequá-lo à mensagem. O teste existente `unchanged_draft_does_not_touch_history_or_dirty_state` já protege a ausência de efeito no motor; falta cobrir a interpretação desse retorno pela interface.

```mermaid
flowchart TD
    A[Aplicar com todas as validações aprovadas] --> B{Proposta difere da base?}
    B -->|Não| N[Preservar documento e histórico]
    N --> M[Informar: nenhuma alteração para aplicar]
    B -->|Sim| C[Incorporar proposta e registrar um Desfazer]
    C --> S[Informar: proposta aplicada]
    A -->|Falha de validação| E[Não declarar sucesso e explicar a causa]
```

### 2. Uma ação de Desfazer não significa geração transacional

O MCP `batch` executa etapas em sequência e documenta que etapas anteriores permanecem aplicadas se uma posterior falhar. No modo experimental, essas etapas atuam na sessão isolada. Portanto, uma falha parcial pode deixar uma proposta parcialmente modificada sem ter alterado o original.

Essa distinção retifica qualquer interpretação das revisões anteriores que equipare isolamento a rollback automático de toda a geração:

| Propriedade | Contrato do MVP |
|---|---|
| Falha durante geração/refinamento | Original permanece intacto; proposta pode conter etapas concluídas |
| Recuperação de falha parcial | Identificar a falha e o estado resultante; atualizar a prévia antes de permitir uma decisão |
| Aplicação final com mudanças | Incorporar exatamente o estado revisado, com uma entrada de Desfazer |
| Descarte | Eliminar a proposta, inclusive suas etapas parciais, sem modificar o original |

Não é necessário introduzir transações no motor inteiro. O mínimo é tornar o resultado parcial reconhecível e revisável. Não interpretar uma chamada MCP com erro como prova de que nenhuma etapa da proposta ocorreu, nem transformar o fim do turno em confirmação automática de sucesso.

No código atual, falhas de `Preview::call` retornam ao MCP; esse caminho não usa o mesmo registro de erro da edição manual em `Preview::edit`. Assim, a cobertura deve verificar o que o usuário realmente vê após uma falha de batch, em vez de presumir que `self.error` representa todos os erros da geração.

### 3. Correspondência entre a revisão mostrada e o estado aplicado

A prévia guarda `rendered_revision`, e `can_apply` compara essa revisão com a revisão atual da sessão temporária. Essa proteção já existe e deve ser preservada. A aplicação incorpora o documento proposto diretamente; não repete os comandos usados para produzi-lo.

Ainda é necessário provar em regressão que uma edição posterior, uma falha parcial ou uma resposta atrasada nunca permite aplicar um estado diferente daquele efetivamente apresentado como atual. Verificar apenas que o botão fica habilitado em algum momento não comprova essa propriedade.

A comparação atual exibe uma página por vez, enquanto a aplicação incorpora o documento proposto. Histórias encadeadas podem mudar em várias páginas. Isso não exige comparar todas as páginas simultaneamente, mas o uso deve deixar explícito que a decisão aplica a proposta inteira. O teste deve incluir uma história encadeada e comprovar a navegação entre páginas da mesma revisão.

O MVP não promete WYSIWYG de toda a interface do editor: a comparação usa o renderizador de página com `printing_only: true`. Elementos não imprimíveis podem não aparecer nessa prévia. Para um alvo que não possa ser verificado visualmente por esse caminho, a correção mínima é explicar a limitação e impedir uma aprovação apresentada como visualmente validada, ou delimitar explicitamente esses alvos como não suportados. A reprodução deve conferir esse cenário antes de escolher a solução.

### 4. Grafo de recuperação de uma geração parcial

Este é o comportamento de aceite proposto, não uma afirmação de implementação completa.

```mermaid
flowchart LR
    A[Gerar ou refinar na sessão isolada] --> B[Executar etapa permitida]
    B --> C{Próxima etapa falhou?}
    C -->|Não| D[Concluir geração e atualizar prévia]
    C -->|Sim| E[Preservar original e identificar estado parcial]
    E --> F[Encerrar ou desvincular escrita antiga com segurança]
    F --> G[Mostrar erro e prévia atual do estado resultante]
    G --> H{Decisão explícita do usuário}
    H -->|Refinar| A
    H -->|Descartar| X[Eliminar proposta]
    H -->|Aceitar estado revisado| V[Executar todas as validações de Aplicar]
    D --> V
```

Aceitar o estado parcial exige que a falha tenha sido tratada e que o usuário possa revisar o resultado atual. Não significa ignorar um erro de edição ainda pendente ou liberar Aplicar enquanto houver escrita remota em andamento.

### 5. Critérios adicionais V4

| ID | Cenário | Resultado necessário |
|---|---|---|
| A19 | Aplicar uma proposta sem mudanças | Original, estado de salvamento e histórico preservados; mensagem sem promessa de Desfazer |
| A20 | Alterar a proposta e desfazer suas alterações antes de Aplicar | Mesmo tratamento de proposta sem mudanças, sem consumir uma edição anterior do original |
| A21 | Batch com etapa válida seguida de etapa inválida | Original intacto; estado parcial da proposta identificável e revisável |
| A22 | Proposta mudou depois da última renderização válida | Aplicar bloqueado até a prévia corresponder à revisão nova |
| A23 | Aplicar proposta que muda uma história encadeada | Todas as alterações correspondem à proposta revisada; um Desfazer restaura a história completa |
| A24 | Seleção não imprimível ou não verificável na prévia atual | Limitação explícita; não afirmar que uma alteração invisível foi visualmente validada |

### 6. Atualização da conclusão

A frase da V3 sobre **três correções** deve ser lida, após esta emenda, como **quatro correções delimitadas: F1, F2, F3 e F4**, além das validações V1 e V2. F4 trata somente da mensagem e do contrato de histórico para aplicação sem mudanças. Os cenários de geração parcial e correspondência visual detalham a confiabilidade do fluxo já acordado; não autorizam expansão de funcionalidades.

F1–F4 são achados de revisão estática, com mecanismos descritos no código. As consequências dependentes de sequência, falha ou interação ainda devem ser reproduzidas. Não foram executados novos testes nem feitas mudanças funcionais nesta emenda. O arquivo registra a revisão; o aplicativo continua na implementação de referência.

---

## Emenda V5 — preservação do conteúdo e significado da seleção

Data: 15 de outubro de 2026. Base: `de7eb07`. Preserva V2, V3 e V4. Esta análise examina os efeitos dos comandos já usados pelo MVP; não acrescenta ferramentas de edição ou formatos.

### 1. F5 — substituir texto pode apagar estruturas e formatação não solicitadas

Achado por leitura do caminho completo: o botão **Atualizar texto da proposta** usa `story.setText`. O MCP `set_story_text` também utiliza essa operação. Em `crates/doc/src/edit.rs`, `Document::set_story_text`:

- Usa o primeiro formato de parágrafo para os novos parágrafos.
- Usa o primeiro formato de caracteres para todo o novo texto.
- Limpa tabelas, notas, âncoras, referências cruzadas, referências de índice e objetos associados à história.

Esse comportamento pertence à operação de substituição integral do motor; não é uma implementação inesperada desse comando. A lacuna do MVP é oferecer uma edição genérica de texto sem delimitar suficientemente esses efeitos para o usuário e para o chat.

O original continua protegido enquanto a alteração está na proposta. Porém, Aplicar incorpora também essas remoções se o usuário aprovar o estado resultante. Uma imagem da página não necessariamente evidencia a perda de referências ou de outras estruturas não visuais.

Reprodução prioritária: abrir uma história com dois estilos de caractere ou parágrafo, criar uma proposta e clicar em Atualizar texto sem mudar seu conteúdo. Conferir se a operação altera a formatação e os metadados apesar de o texto continuar igual. Esse caso complementa F4: texto igual não garante documento igual, portanto a proteção de no-op do motor pode não ser acionada.

Correção mínima, sem expandir o MVP:

1. Identificar previamente se a operação integral atingiria estruturas ou formatação que devem ser preservadas.
2. Para conteúdo fora do subconjunto seguro, bloquear a substituição integral com explicação, tanto na interface quanto no backend do chat.
3. Permitir tamanho/cor ou outras ações já suportadas apenas se não dependerem da substituição destrutiva do conteúdo.
4. Se for escolhida edição por intervalo para preservar o restante, usar comandos existentes e provar a preservação com testes. Não assumir que substituir o intervalo inteiro resolve automaticamente todos os metadados.

O MVP não precisa editar tabelas, notas ou objetos ancorados. Precisa evitar removê-los silenciosamente ao editar o texto que os contém. Apenas mudar o prompt do Codex não protege o botão manual nem impede uma chamada de ferramenta inadequada.

### 2. Esclarecimento obrigatório: seleção de trecho versus história inteira

`Preview::begin` autoriza uma história quando existe uma seleção de texto nela ou um quadro selecionado que pertence a ela. O alvo autorizado guarda o identificador da história; os limites do trecho original não são usados como fronteira pelo validador de comandos.

Na interface manual:

- O campo carrega o texto completo da história.
- Atualizar texto substitui a história completa.
- Atualizar tamanho e Alterar cor selecionam `anchor: 0` até `focus: len` antes de formatar.

Portanto, destacar uma palavra no original não significa que os controles manuais atuarão somente nela. Isso não prova escrita em outro documento, mas pode contrariar a expectativa criada pela instrução de selecionar um texto. Em histórias encadeadas, os efeitos podem aparecer em quadros de outras páginas.

O fechamento exige escolher e comunicar um contrato único:

| Alternativa | Proteção necessária | Impacto no escopo |
|---|---|---|
| Manter história inteira como unidade do MVP | Rotular os controles como história inteira e explicar o alcance antes da edição; deixar claro que destacar uma palavra não limita a ação a ela | Menor mudança, compatível com o MVP atual |
| Respeitar o trecho destacado | Guardar e validar os limites do trecho; definir como eles acompanham edições; impedir que ferramentas ultrapassem esse alvo | Mais trabalho; só necessário se esse comportamento for escolhido |

Não exigir as duas alternativas. Para a entrega cirúrgica, história inteira claramente delimitada e protegida contra substituição destrutiva é suficiente, desde que não seja apresentada como edição limitada ao trecho selecionado.

### 3. O tamanho exibido não representa necessariamente o tamanho atual

O campo `size` começa em 12 pontos e não é preenchido a partir dos atributos da história ao escolher outro texto. Assim, um título de 84 pontos pode aparecer ao lado de um campo de 12 pontos. O botão aplica esse valor como um novo tamanho.

A mudança só chega ao original depois da aprovação e isso preserva o isolamento. Mesmo assim, o campo não deve parecer uma leitura confiável da formatação atual.

Ajuste mínimo de apresentação: rotular como **Novo tamanho**. Alternativamente, carregar o tamanho atual quando for uniforme e indicar **Misto** quando houver valores diferentes. A alternativa mais completa não é requisito para fechar o MVP.

### 4. Grafo de proteção do alvo antes da edição

Contrato proposto para corrigir F5 e tornar o alcance da edição explícito; não representa código já implementado.

```mermaid
flowchart TD
    A[Selecionar alvo da proposta] --> B[Identificar história e alcance efetivo]
    B --> C[Mostrar se a edição atinge a história inteira]
    C --> D{Operação substitui o conteúdo integral?}
    D -->|Não| E[Validar tamanho ou cor no alvo declarado]
    D -->|Sim| F{Há estruturas ou formatação que seriam perdidas?}
    F -->|Sim| G[Bloquear substituição integral e explicar a limitação]
    F -->|Não| H[Executar edição na proposta isolada]
    E --> H
    H --> I[Renderizar revisão e manter as validações de Aplicar]
    G --> J[Preservar proposta, original e campos pendentes]
```

Se houver uma edição por intervalo já validada para o caso concreto, ela pode substituir o bloqueio; não deve ser presumida segura sem os testes correspondentes.

### 5. Critérios adicionais V5

| ID | Cenário | Resultado necessário |
|---|---|---|
| A25 | Atualizar texto sem mudança numa história com formatação variada | Não achatar silenciosamente a formatação; preservar ou bloquear com explicação |
| A26 | Editar texto de história com notas, tabelas, referências ou objetos associados | Preservar estruturas não solicitadas ou recusar a substituição integral, também pelo MCP |
| A27 | Destacar uma palavra e usar os controles manuais | Alcance comunicado corresponde ao alcance real; não prometer edição só da palavra se a ação atingir toda a história |
| A28 | História encadeada em mais de uma página | Explicação de alcance e navegação de prévia permitem revisar os efeitos da mesma proposta |
| A29 | Escolher um texto cujo tamanho atual difere de 12 pontos | Campo identifica novo valor ou representa corretamente tamanho atual/misto |
| A30 | Backend rejeitar uma substituição integral fora do subconjunto seguro | Nenhuma remoção de metadados; campos manuais preservados e recuperação/discarde acessíveis |

### 6. Conclusão acumulada e limite da revisão

O conjunto passa a **cinco correções delimitadas (F1–F5) e duas validações (V1–V2)**. F5 é proteção do conteúdo existente, não solicitação de novas funcionalidades de texto rico. O esclarecimento do alcance e a identificação de Novo tamanho podem ser resolvidos com contrato e apresentação compatíveis com o MVP.

A revisão distingue efeitos comprováveis por leitura de cenários ainda não reproduzidos. Não foram executados testes novos, não foi alterado o aplicativo e não foi comprovada perda real em um documento de usuário. As reproduções A25–A30 devem orientar a correção antes de declarar a preservação validada.

---

## Emenda V6 — prontidão, reconexão e continuidade da proposta

Data: 15 de outubro de 2026. Base: `de7eb07`. Complementa as emendas anteriores sem ampliar o escopo do MVP. Esta rodada detalha F2 e as validações V1–V2; não adiciona um sexto problema independente apenas para aumentar a lista.

### 1. F2 inclui falhas antes da primeira conversa

A recuperação precisa cobrir também `initialize`, `account/read` e `config/read`, e não apenas criação de thread, turnos e interrupção.

Na implementação atual:

- O processo Codex pode existir em `self.connection` mesmo depois de uma resposta RPC de erro.
- O botão Reconectar aparece apenas quando `self.connection.is_none()`.
- Um erro de inicialização pode deixar `ready=false`; um erro de leitura de configuração pode deixar `configured=false`.
- Enviar exige prontidão, autenticação e configuração, portanto pode continuar indisponível mesmo com o processo aberto.

O caminho de erro pode, assim, mostrar uma mensagem sem oferecer recuperação pela interface. Isso é diferente de uma conversa presa em `busy=true`: ambas as situações pertencem a F2, mas exigem reproduções próprias.

Correção mínima: permitir recuperação quando uma etapa necessária falhar, mesmo que o processo ainda exista. A recuperação deve reinicializar apenas os componentes necessários e preservar a proposta manual e seus campos. Não tratar ausência de prontidão como prova de credencial inválida nem pedir novo login para qualquer erro.

### 2. O canal da proposta e o processo Codex são componentes diferentes

`Chat::new` cria o canal local experimental com `control_server::start(...).ok()`. Uma falha vira `None`, descartando a causa nessa camada. Posteriormente, `thread_config` informa que o canal isolado não iniciou.

Reconectar o Codex chama `Connection::start`, mas não recria esse canal da proposta. Portanto, uma recuperação que reinicie apenas o app-server não resolve todos os erros de integração do MVP.

Correção mínima proposta: preservar a causa da falha local, distinguir seu estado do estado do Codex e permitir tentar novamente o canal quando necessário. Se a recuperação substituir uma ligação usada por uma execução antiga, manter as regras de revogação e vínculo da V3. Não é necessário trocar o protocolo ou criar outro sistema de transporte.

### 3. Falta de chat não deve inutilizar a edição manual

Os campos manuais e a renderização da proposta são locais. Para uma proposta válida sem execução remota ativa ou incerta, uma falha de autenticação/configuração do chat não deve, sozinha, impedir editar, revisar, aplicar ou descartar manualmente.

Em contrapartida, uma falha ocorrida durante geração não autoriza liberar Aplicar sem estabelecer que a execução antiga deixou de poder escrever. Essa separação é essencial: disponibilidade do serviço e integridade do estado não são a mesma condição.

Não unificar todos os erros do aplicativo em um bloqueio global de `can_apply`. Preservar a distinção entre erro do chat, erro do canal local, erro de edição, erro de renderização e conflito com o original. Não exigir uma grande refatoração: estados explícitos e tratamento localizado são suficientes para o MVP.

### 4. Nova conversa não é necessariamente nova proposta

O botão Nova conversa substitui o histórico da conversa do documento, mas não limpa `self.proposal`. Esse comportamento pode preservar uma proposta em andamento e não constitui, por si só, defeito de isolamento.

O contrato deve ser claro: iniciar conversa nova pode continuar a proposta existente; não deve prometer que ela voltou ao original. Aplicar e Descartar encerram a proposta, mas não inserem automaticamente um registro correspondente nas mensagens da conversa.

Para V1, testar o próximo pedido depois de Aplicar e depois de Descartar. O chat deve trabalhar sobre a base atual, inspecionar o novo alvo e não confundir uma proposta descartada com uma edição já incorporada. Não é necessário apagar o histórico nem implementar persistência de propostas. Se o contexto anterior gerar ambiguidade, fornecer estado atual confiável na próxima solicitação é suficiente; mensagens de conteúdo do documento não podem substituir essa informação de controle.

### 5. Grafo de recuperação por componente

Este é um contrato proposto, não a descrição de uma recuperação já implementada.

```mermaid
flowchart TD
    A[Integração não está pronta] --> B{Qual componente falhou?}
    B -->|Inicialização ou configuração do Codex| C[Oferecer recuperação do app-server ou da etapa necessária]
    B -->|Login necessário confirmado| D[Oferecer login suportado do Codex]
    B -->|Canal local da proposta| E[Mostrar causa e permitir recriar o canal]
    C --> F[Revalidar prontidão sem apagar a proposta]
    D --> F
    E --> F
    A --> G{Há escrita remota ativa ou incerta?}
    G -->|Não| H[Manter edição e revisão manual disponíveis]
    G -->|Sim| I[Desvincular ou encerrar execução antiga com segurança]
    I --> J[Estabelecer estado consistente da proposta]
    J --> H
    H --> K[Aplicar e Descartar seguem os critérios já definidos]
```

O grafo não exige login quando a operação é apenas manual e não promete que reiniciar um processo recupera automaticamente todas as conexões.

### 6. Critérios adicionais V6

| ID | Cenário | Resultado necessário |
|---|---|---|
| A31 | `initialize` falha com processo Codex ainda aberto | Erro identificável e ação de recuperação acessível, sem reiniciar todo o editor |
| A32 | `config/read` falha após autenticação bem-sucedida | Nova tentativa/configuração recuperável; não solicitar login indevidamente |
| A33 | Canal local da proposta falha ao iniciar | Causa apresentada e tentativa de recuperação do componente correto; reiniciar só Codex não conta como solução |
| A34 | Chat indisponível, proposta local válida e sem execução remota incerta | Edição manual, revisão, aplicação e descarte continuam utilizáveis conforme suas próprias validações |
| A35 | Nova conversa com proposta ainda aberta | Continuidade ou reinício comunicados corretamente, sem perda silenciosa de campos/proposta |
| A36 | Novo pedido depois de Aplicar ou Descartar | Nova proposta usa a base atual; histórico antigo não provoca edição com vínculo ou pressuposto inválido |

### 7. Consolidação e condição para encerrar as revisões

Continuam válidos **F1–F5 e V1–V2**. A V6 adiciona cobertura de estados e recuperação, não novas funcionalidades. Os critérios A1–A36 são cenários de aceite e regressão; não representam 36 defeitos comprovados nem 36 tarefas independentes.

A próxima evidência útil é reproduzir e testar os mecanismos identificados, priorizando F5 (preservação de conteúdo), F1 (campos pendentes), F2 (recuperação), F3 (prévia recuperável) e F4 (mensagem de aplicação sem mudanças). Repetir revisões estáticas não substitui essa validação nem aumenta a prontidão do aplicativo.

Esta emenda foi produzida por leitura. Não houve alteração funcional, execução de novos testes, validação de login real ou envio ao GitHub. O arquivo é um registro acumulado de revisão, não comprovação de que suas correções foram implementadas.

---

## Emenda V7 — revisão fundamentada em pesquisa web de 1 a 15 de outubro de 2026

Data de consulta: 15 de outubro de 2026. Janela interpretada: 01/10/2026 a 15/10/2026, inclusive. Base do DesignCraft: `de7eb07`. Preserva V2–V6 e o escopo do MVP.

### 1. Método e limites das evidências

Foram consultados diretamente os feeds, páginas de releases e arquivos dos repositórios oficiais OpenAI Codex e Model Context Protocol. As datas abaixo são as datas exibidas nas publicações/commits; não foram deduzidas do número da versão. Não foi feita uma busca exaustiva de todas as publicações da quinzena.

As notas de release foram lidas como estavam disponíveis na data da consulta; não foi obtida uma captura histórica de cada edição dessas páginas. Uma nota pode agrupar mudanças e backports: a data da release não prova a data individual de cada PR listado.

A página em `developers.openai.com/codex/app-server/` não ficou acessível nesta pesquisa por resposta 403 do proxy. Foi usada documentação do repositório oficial fixada na tag `rust-v0.162.0`, evitando tratar o conteúdo de `main` como se fosse uma publicação datada da janela. A documentação fixada é apoio técnico vinculado à versão; não se afirma que cada parágrafo foi escrito na data da release.

### 2. Fontes oficiais com vínculo temporal verificável

| Fonte | Data exibida | Informação relevante | Relação com o MVP |
|---|---|---|---|
| [Codex 0.160.0](https://github.com/openai/codex/releases/tag/rust-v0.160.0) | 01/10/2026 | Notas descrevem recuperação de mensagens não enviadas após reconexão, resolvendo submissões incertas antes de reenviar; também citam exposição de erros de inicialização SQLite | Fundamenta testar F2 sem duplicar geração ou esconder falhas de preparação |
| [Codex 0.161.0](https://github.com/openai/codex/releases/tag/rust-v0.161.0) | 07/10/2026 | Retomada de thread com histórico comprometido mais recente; retentativas que respeitam orientação do servidor; esclarecimento sobre credenciais em keyring | Fundamenta V1, recuperação e uso do login suportado, sem copiar arquivos de credenciais |
| [Codex 0.162.0](https://github.com/openai/codex/releases/tag/rust-v0.162.0) | 08/10/2026 | Notas incluem respeito a Retry-After e aos padrões de modelo/raciocínio do servidor no TUI | Fundamenta registrar a versão testada e não presumir que defaults ou retentativas do TUI existem no painel próprio |
| [Revisão oficial do guia de segurança de servidores MCP locais](https://github.com/modelcontextprotocol/modelcontextprotocol/commit/8e12bf3c8f01f374146acfa19b8ece0018bfc86c) | 05/10/2026 | Integra documentação que explica o domínio de confiança de processos MCP locais e que stdio não constitui sandbox | Fundamenta testar as restrições no backend da proposta, sem atribuí-las ao transporte |

A data de 05/10 é da revisão integrada ao repositório, não uma nova versão da especificação MCP. O diretório do documento contém `2026-07-28`; isso identifica sua organização por versão, não a data da mudança consultada.

Referências técnicas fixadas:

- [README do app-server na tag 0.162.0](https://github.com/openai/codex/blob/rust-v0.162.0/codex-rs/app-server/README.md).
- [Guia de segurança MCP no commit consultado](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/8e12bf3c8f01f374146acfa19b8ece0018bfc86c/docs/docs/2026-07-28/tutorials/security/local-server-security.mdx).

### 3. Retentativa não pode significar repetir uma edição incerta

As notas da 0.160.0 tratam recuperação de mensagens no TUI. Isso não comprova que `Chat::request`, `submit` ou a interface personalizada do DesignCraft herdem esse comportamento. O painel implementa seu próprio estado de solicitações e seu próprio tratamento de erro.

Aplicação às correções F2/V1:

- Distinguir pedido não enviado de pedido enviado cujo resultado não foi confirmado.
- No segundo caso, estabelecer o estado da execução e da proposta antes de reenviar.
- Não usar reconexão como prova de que o pedido anterior não ocorreu.
- Não repetir automaticamente uma edição só porque o transporte retornou timeout.
- Se o próprio cliente adicionar retentativas, evitar tempestade de pedidos e respeitar sinais de espera disponibilizados pela camada usada; não presumir que todo erro JSON-RPC contém cabeçalho HTTP ou Retry-After.

Não é solicitado implementar agora uma fila durável de mensagens. O mínimo é impedir dupla execução na recuperação do fluxo existente e oferecer uma decisão recuperável quando o estado for incerto.

### 4. Retomar a conversa não comprova prontidão para editar

A release 0.161.0 relata uma correção de atualidade do histórico em retomadas. Isso reforça a necessidade de testar a integração completa, mas não demonstra que o histórico local do DesignCraft esteja sincronizado nem que o novo canal da proposta já esteja pronto.

O README do app-server fixado na 0.162.0 também distingue estado de conta, configuração e notificações de atualização. Em particular, suas orientações sobre `account/updated` pedem releitura do estado atual, em vez de usar uma notificação enfileirada como autorização definitiva. Esse detalhe deve ser aplicado de acordo com a versão/capacidade realmente suportada, sem impor campos experimentais novos como requisito universal.

Para V1, verificar separadamente:

1. Processo/protocolo inicializados na versão testada.
2. Conta e configuração utilizáveis para a sessão.
3. Conversa criada ou retomada com estado consistente.
4. Ferramenta MCP conectada à proposta atual e com identidade válida.
5. Resultado renderizado da revisão atual.
6. Decisão explícita do usuário e aplicação no original correto.

Uma etapa não substitui a seguinte. Modelo listado, mensagem recuperada ou `thread/resume` bem-sucedido não comprovam que a edição foi gerada no alvo certo.

### 5. Stdio e sandbox read-only não substituem as regras da proposta

O guia oficial MCP consultado afirma: **“The stdio transport is not a sandbox.”** Ele descreve servidores locais como processos do sistema operacional que compartilham um domínio de confiança com seu cliente, salvo isolamento adicional imposto pelo ambiente.

No DesignCraft, o thread usa `sandbox: read-only`, mas as alterações do documento são efetuadas por ferramentas MCP. Não há fundamento para afirmar que esse parâmetro, sozinho, impeça uma ferramenta de modificar o original ou gravar arquivos.

O que sustenta o contrato específico do MVP é a combinação já existente de sessão isolada, identidade da proposta, validação do documento de origem, lista explícita de comandos permitidos e bloqueio das operações de arquivo nesse backend. Essas proteções precisam permanecer no código mesmo quando o prompt manda agir com cuidado.

Isso não transforma o servidor local em um ambiente totalmente isolado do sistema operacional. A fronteira comprovável do MVP é o encaminhamento controlado das operações da proposta. Esta emenda não exige containers, VPN, novo sistema de autenticação local ou instalação de servidores de terceiros.

### 6. Compatibilidade deve ser registrada, não inferida

O histórico desta implementação registra teste com Codex CLI 0.159.2; a pesquisa encontrou releases estáveis posteriores na janela pedida. O localizador do aplicativo escolhe um executável disponível, sem demonstrar por si só compatibilidade de todas as operações usadas.

Correção de processo para V1/V2: registrar versão exata, sistema operacional e resultado dos RPCs essenciais. Escolher uma versão estável candidata para teste; não elevar automaticamente a versão mínima nem recomendar uma versão alpha apenas por ser mais recente. A existência de uma correção upstream não confirma que ela está no executável instalado, nem corrige código próprio do painel.

```mermaid
flowchart TD
    A[Executável Codex encontrado] --> B[Registrar versão e plataforma]
    B --> C[Validar inicialização e capacidades utilizadas]
    C --> D[Revalidar conta e configuração atuais]
    D --> E[Criar ou retomar conversa]
    E --> F[Verificar MCP vinculado à proposta atual]
    F --> G[Gerar e renderizar estado revisável]
    G --> H[Aplicar somente por decisão explícita]
    C -->|Incompatível ou falha| R[Mostrar causa e oferecer recuperação]
    F -->|Vínculo inválido| R
```

### 7. Grafo de rastreabilidade da pesquisa

As relações representam orientação de teste/revisão, não prova de correção ou de vulnerabilidade no DesignCraft.

```mermaid
flowchart LR
    S1[Codex 0.160.0: reconexão e submissões incertas] --> F2[F2: recuperação sem duplicar edição]
    S2[Codex 0.161.0: histórico retomado e autenticação] --> V1[V1: conversa real e retomada consistente]
    S3[Codex 0.162.0: retentativas e defaults do servidor] --> V2[V2: ambiente e integração explicitamente validados]
    S4[MCP: stdio não é sandbox] --> I[Preservar isolamento e restrições no backend]
    F2 --> T[Executar os cenários de regressão do MVP]
    V1 --> T
    V2 --> T
    I --> T
```

### 8. Critérios adicionais V7

| ID | Cenário | Resultado necessário |
|---|---|---|
| A37 | Recuperar pedido com resultado incerto | Verificar execução/estado antes de reenviar; nenhuma edição duplicada |
| A38 | Retomar conversa depois de queda e novo vínculo de proposta | Histórico/contexto coerentes e ferramenta atuando somente na proposta atual |
| A39 | Atualização ou erro de conta/configuração | Revalidar estado utilizável; não tratar notificação antiga ou simples processo aberto como prontidão |
| A40 | Executar com versão Codex diferente da validada | Compatibilidade testada ou erro recuperável; versão e plataforma constam do resultado |
| A41 | Tentar salvar arquivo ou alterar alvo fora do escopo pelo MCP | Rejeição no backend, independentemente do prompt e do sandbox do thread |
| A42 | Avaliar uma correção descrita em release upstream | Distinguir comportamento do TUI/app-server de comportamento implementado pelo painel próprio |

### 9. Conclusão da pesquisa

A pesquisa fundamenta e refina F2, V1 e V2 e confirma a importância de preservar a proteção de escopo no backend. Não altera a lista de **cinco correções F1–F5** nem acrescenta funcionalidades ao MVP. F1, F3, F4 e F5 continuam achados do código local; as fontes externas não são prova de suas ocorrências.

Não houve atualização do Codex, modificação funcional, novo teste do aplicativo, login real ou publicação desta revisão. Os achados web estão limitados às fontes efetivamente consultadas e às distinções temporais acima. A próxima etapa útil permanece executar os cenários e corrigir os mecanismos locais, em vez de considerar esta revisão uma validação do produto.

---

## Emenda V8 — canais concorrentes, timeout e revogação efetiva

Data: 15 de outubro de 2026. Base: `de7eb07`. Preserva V2–V7. Reutiliza o fundamento documental da V7 sobre submissões incertas e fronteiras de confiança; não houve nova pesquisa web nesta rodada.

### 1. Precisão do isolamento: operações da proposta versus todas as operações do editor

O aplicativo mantém o controle normal, vinculado a `DesignApp`, e cria um canal separado para o modo de propostas. O controle normal continua aceitando comandos do editor. Quando uma requisição normal inclui `documentUid`, ele verifica o documento ativo; o UID é opcional nesse caminho. Já o canal experimental exige vínculo válido com a proposta atual por `scoped_call`.

Consequentemente, **o original fica intacto pelas operações da proposta**. Isso não significa que o aplicativo bloqueie edições feitas pelo usuário ou por outro cliente conectado ao controle normal.

Esse comportamento é compatível com o MVP: uma edição independente pode ocorrer, mas a proposta deve detectá-la como conflito e não sobrescrevê-la. Não é necessário proibir a edição normal do documento ou alterar todos os clientes MCP existentes.

Retificação de interpretação das emendas anteriores: os critérios de original intacto devem observar o efeito da operação da proposta e distinguir alterações externas deliberadas. Não declarar falha de isolamento só porque outro cliente editou o original pelo canal normal; verificar se a aplicação da proposta foi recusada e a edição externa preservada.

```mermaid
flowchart LR
    P[Chat no modo de propostas] --> CP[Canal da proposta com vínculo obrigatório]
    CP --> D[Sessão temporária]
    E[Usuário ou cliente do editor] --> CN[Controle normal do editor]
    CN --> O[Documento original]
    D --> A[Aplicar com identidade e base revalidadas]
    O --> B[Comparar base atual com base da proposta]
    B --> A
    A -->|Base válida e aprovação explícita| O
    A -->|Base mudou| X[Recusar sem apagar a edição externa]
```

Loopback e UID não são um sistema geral de autenticação entre todos os processos do computador. Essa observação delimita a afirmação de segurança do MVP; não exige implementar uma nova plataforma de autenticação nesta entrega.

### 2. F2 aprofundado: timeout do transporte não remove a operação da fila

Em `control_server::serve`, a requisição é enviada à fila e a resposta é aguardada por até 60 segundos. Se a espera expira, o servidor devolve erro `timeout`. O caminho não remove a requisição nem transmite ao consumidor uma marca de cancelamento dessa execução.

No processamento do canal da proposta, `Chat::poll` pode executar a chamada enfileirada e só depois tentar enviar a resposta. Uma falha no envio dessa resposta é ignorada. Assim, é possível que uma operação ainda seja executada depois de seu solicitante ter recebido timeout, se a proposta e sua base continuarem válidas.

Este é um mecanismo identificado por leitura. Não foi provocada uma espera de 60 segundos nem demonstrado esse atraso em execução nesta revisão. O efeito é potencialmente uma edição tardia na proposta; não é prova de edição direta no original.

Dois contratos distintos precisam ser testados:

- **Timeout:** resultado incerto. Inspecionar e reconciliar antes de repetir a operação.
- **Cancelamento confirmado:** execução revogada ou concluída em estado conhecido. Somente então liberar decisões que dependam de ausência de escrita pendente.

Correção mínima a projetar dentro de F2: estabelecer a validade das operações pendentes quando a execução é encerrada ou substituída. Pode ser feita por revogação da geração de escrita, descarte/recriação da proposta ou marca de validade verificada antes de executar. A escolha deve preservar a proposta quando isso for comprovadamente seguro; não requer transformar todo o protocolo em um sistema de tarefas persistentes.

### 3. UID novo protege a próxima proposta; não deduplica a atual

A identidade exclusiva permite rejeitar uma chamada antiga depois de descartar e criar outra proposta. Porém, uma chamada repetida enquanto o mesmo UID ainda é válido pode executar novamente. Não existe, no caminho revisado, garantia de deduplicação baseada em uma chave de operação persistida.

Algumas ações são idempotentes em situações específicas, mas isso não pode ser generalizado. Por exemplo, repetir uma inserção por `story.replaceRange` pode produzir conteúdo duplicado ou atuar sobre posições que já mudaram. Um número de requisição JSON-RPC correlaciona pedido e resposta; sozinho, não prova deduplicação nem cancelamento.

Esta conclusão reforça A37 da V7. Não é obrigatório adicionar um mecanismo de deduplicação a todos os comandos: para o MVP, impedir replay automático de operações incertas e recuperar um estado confirmado pode ser suficiente.

```mermaid
flowchart TD
    A[Pedido enviado ao canal da proposta] --> B{Resposta chegou?}
    B -->|Sim| C[Tratar resultado confirmado]
    B -->|Timeout ou conexão perdida| I[Marcar resultado como incerto]
    I --> R[Reconciliar execução e estado da proposta]
    R --> E{Execução antiga ainda pode escrever?}
    E -->|Sim| V[Revogar ou encerrar antes de liberar Aplicar]
    V --> R
    E -->|Não| S[Inspecionar e renderizar o estado confirmado]
    S --> U[Usuário decide refinar, aplicar ou descartar]
```

Esse grafo é um contrato de recuperação proposto. Não afirma que o app-server interrompa automaticamente o backend local depois de um timeout.

### 4. Critérios adicionais V8

| ID | Cenário | Resultado necessário |
|---|---|---|
| A43 | Cliente normal edita o original enquanto existe proposta | Aplicar é recusado; edição independente e proposta não são silenciosamente sobrepostas |
| A44 | Chat experimental monta sua configuração MCP | Porta e UID apontam para a proposta atual, sem fallback silencioso para o canal normal |
| A45 | Requisição expira antes de a fila ser processada | Recuperação reconhece resultado incerto; não informa cancelamento sem confirmação |
| A46 | Operação enfileirada chega após revogação/substituição | Não modifica a proposta atual nem o original, mesmo que seu solicitante já tenha desconectado |
| A47 | Repetir edição não idempotente após timeout | Caminho de recuperação impede replay automático ou demonstra deduplicação válida |
| A48 | Liberar Aplicar após falha de transporte | Estado revisado é conhecido e nenhuma execução antiga conserva escrita sobre ele |

### 5. Consolidação e próxima ação verificável

Continuam **F1–F5 e V1–V2**. A V8 aprofunda F2 e os critérios de isolamento; não adiciona um novo defeito independente, não exige bloquear outros clientes e não altera o escopo funcional.

Os critérios A1–A48 precisam ser agrupados por mecanismo para implementação e teste; não são 48 correções independentes. Para a fila/timeout, o teste pode usar um consumidor e uma espera controlados, sem tornar cada regressão lenta com uma espera real de 60 segundos. Deve preservar a semântica do caminho de produção, em vez de testar apenas uma simulação que ignora a fila.

Nenhum teste novo foi executado nesta emenda. Nenhuma funcionalidade foi corrigida ou publicada. O ganho desta rodada é precisar as garantias que devem ser demonstradas; a prontidão do aplicativo só aumenta quando os cenários forem reproduzidos e as correções validadas.
