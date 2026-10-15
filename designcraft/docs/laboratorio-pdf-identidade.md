# Laboratório fechado: melhorar PDF com identidade, público e até dez revisões

Estado: infraestrutura offline implementada e testes de mecanismo executáveis. Ainda não há prova de melhoria de um modelo em PDFs reais do usuário, nem executor autônomo de geração/julgamento por API. Não integrar à aplicação automática antes de resolver as proteções do MVP descritas na revisão acumulada.

## 1. O que a pesquisa fundamenta

Foram consultados repositórios oficiais em 15/10/2026. São referências de prática de design, não experimentos que provem superioridade geral de humanos sobre modelos. Não foi possível acessar diretamente algumas páginas externas de editoras/design; não foram usadas como evidência lida. Esta pesquisa não assume que todo modelo apenas produz a média nem que novidade, sozinha, seja boa.

- **GOV.UK:** os [critérios de contribuição](https://github.com/alphagov/govuk-design-system/blob/a1bfd60d1e0fcc2de52a1d357b934c3098ec62a6/src/community/contribution-criteria/index.md) exigem utilidade, singularidade e evidência de ser melhor ao substituir algo existente, além de pesquisa representativa com usuários. O [programa de pesquisa contínua](https://github.com/alphagov/govuk-design-system/blob/a1bfd60d1e0fcc2de52a1d357b934c3098ec62a6/src/community/continuous-research/index.md) mantém contato com necessidades reais.
- **IBM Carbon:** a [tipografia](https://github.com/carbon-design-system/carbon-website/blob/5e9cd1da43c32d3d3b991dc947b427f674da61a8/src/pages/elements/typography/overview.mdx) articula IBM Plex, escalas, pesos e hierarquia. O [sistema de cores](https://github.com/carbon-design-system/carbon-website/blob/5e9cd1da43c32d3d3b991dc947b427f674da61a8/src/pages/elements/color/overview.mdx) usa a identidade IBM, papéis consistentes e cores adicionais com propósito. A [filosofia](https://github.com/carbon-design-system/carbon-website/blob/5e9cd1da43c32d3d3b991dc947b427f674da61a8/src/pages/all-about-carbon/what-is-carbon.mdx) vincula decisões à pesquisa e ao usuário.

Consequência para este produto: o julgador recebe um público, uma tarefa, restrições e uma identidade particulares. Ele não recompensa uma imitação do visual GOV.UK/IBM nem uma aparência genérica de sofisticação. Sistemas de interface não são regras universais de composição editorial; o que se reaproveita é o método de decisão fundamentada.

## 2. Contrato mínimo do briefing

Antes de experimentar, registrar num arquivo imutável: público real, tarefa de leitura, contexto de uso (tela/impressão), propósito, personalidade da marca, elementos obrigatórios, referências aprovadas, exemplos rejeitados com motivo, conteúdo que deve permanecer e operações permitidas.

O SHA-256 desse arquivo fica fixado em cada execução. Mudar o briefing inicia outro experimento. Sem informação suficiente, a conclusão é **objetivo indeterminado**, não inventar uma personalidade ou uma nota de melhoria.

O protocolo inicial altera somente apresentação e mantém o texto extraível, sua ordem e a geometria das páginas. Reescrever conteúdo exige outro protocolo de fidelidade, não desativar a trava deste.

## 3. Três papéis distintos

1. **Gerador:** identifica um problema observável e faz a menor mudança suportada. Produz a proposta no documento editável e exporta o PDF candidato.
2. **Julgador de público/identidade:** compara A/B em ordem aleatória, com o briefing e imagens, sem saber qual é a proposta nova. Fundamenta preferência no uso e na marca; pode escolher empate ou rejeitar as duas.
3. **Verificador:** calcula fatos técnicos e aplica as travas. Não converte a explicação do gerador em prova de qualidade.

Preferir julgamentos humanos independentes para calibrar o julgador-modelo e manter um conjunto de teste separado. Usar outro contexto/modelo para criticar reduz algumas dependências, mas não prova independência estatística nem elimina vieses compartilhados.

O modelo simula uma perspectiva de usuário; não passa a ser o usuário real. Não é possível provar consciência, intenção interna ou experiência subjetiva pelo relatório. Podemos testar comportamento: especificidade das decisões, preservação, adaptação ao briefing, rejeição de alternativas ruins e qualidade avaliada às cegas.

## 4. Inspeção macro e micro por rodada

`designcraft-review-lab prepare` gera, para **cada página**, uma visão macro com até 480 px na aresta maior e quatro quadrantes micro a partir de um render de até 1920 px. São cinco vistas por página, em todas as rodadas: nenhuma página é silenciosamente omitida.

O MVP do laboratório limita documentos a 1–8 páginas e 32 MiB, imagens a 1920 px e cada subprocesso de captura a 30 segundos. PDFs sem texto extraível são recusados; não há OCR implícito. O pipeline usa Poppler (`pdfinfo`, `pdftotext`, `pdftoppm`) e roda separadamente da interface.

Essas imagens não garantem detectar todo defeito possível de impressão ou detalhe subpixel. Para um critério que requeira maior ampliação, criar protocolo/captura adequados; não dizer que 1920 px equivalem a inspeção de impressão em qualquer tamanho.

O julgador deve citar todas as vistas A/B. A ausência de uma citação reprova a evidência; a presença **não prova que o modelo viu, entendeu ou examinou de verdade**. A prova adicional é o teste de localização de defeitos controlados e sua concordância com avaliadores humanos.

## 5. Política de aceitação e matemática

Para cada comparação, obter notas 0–100 para: adequação à tarefa/público, fidelidade à identidade, distinção com propósito, hierarquia e execução. Os pesos iniciais de teste são `0.30, 0.25, 0.20, 0.15, 0.10`. São provisórios, não pesos matematicamente ótimos.

Com `w_i >= 0` e `sum(w_i)=1`:

`Q_t(x) = sum_i w_i * rating_t,i(x)`.

Aceitar um candidato somente se:

- Texto normalizado e geometria das páginas iguais aos da origem; arquivos e vistas não sofreram alteração após captura.
- Houver mudança visual em alguma vista e crescimento de arquivo dentro do limite.
- Não retornar a um estado visual já avaliado no mesmo experimento. O limite de crescimento usa o arquivo original, evitando composição de aumentos por rodada.
- Todas as dimensões avaliadas, e as notas macro/micro, forem pelo menos as do incumbente na mesma comparação.
- `Q_t(candidato) - Q_t(incumbente) >= epsilon`, com epsilon fixado antes da execução.
- Briefing, PDFs e todas as evidências corresponderem ao julgamento recebido.

O verificador preserva o último candidato aceito. Rejeições não o substituem. O limite é até dez rodadas válidas, não obrigação de gerar dez mudanças nem garantia de dez ganhos.

**Garantia demonstrável:** dadas medições/julgamentos válidos, o código aceita somente comparações que satisfazem essas condições. Para uma função de qualidade fixa e correta, a aceitação preservaria não regressão e ganho mínimo. Porém, notas de um modelo variam entre chamadas; não é válido somar dez ganhos observados e alegar melhoria real garantida de `10*epsilon`. Tampouco preservação de texto extraível prova preservação de links, tags, notas, acessibilidade, metadados ou semântica completa de qualquer PDF.

O limite de tokens do laboratório é aplicado ao **uso informado** no julgamento, não à cobrança do provedor. Ainda falta um executor que capture recibos de uso reais e imponha limites antes de cada chamada. Nada aqui autoriza chamar esse custo de auditado.

## 6. Escolha da configuração por experimento, não por promessa

Pré-registrar um conjunto finito de configurações viáveis, com versão/modelo explícitos e apenas opções efetivamente suportadas. Comparar prompt genérico de referência versus briefing específico; crítico separado versus autoavaliação; níveis de raciocínio suportados e políticas de contexto. Não tornar temperatura, seed ou um nome de modelo específico requisitos sem suporte confirmado.

Usar PDFs de calibração para ajustar a rubrica e reservar outros PDFs para teste. Fixar ordem aleatória A/B antes de julgar e verificar também a ordem invertida. Ocultar do julgador custo, nome da configuração e quantas revisões já foram aceitas. A posição A/B e uma resposta mais longa não podem funcionar como pistas de preferência.

Contraprovas necessárias:

- Candidato elegante que perde conteúdo.
- Candidato genérico que contradiz a marca.
- Candidato diferente, mas pior para a tarefa.
- Candidato sem mudança visual acompanhado de uma justificativa convincente.
- Defeito micro em página secundária.
- Mesmo PDF com dois briefings incompatíveis, para testar se o julgador responde à intenção específica.

Para comparar configurações, a unidade independente é o **documento**, não cada uma de suas dez revisões. Agregar repetições por documento antes do teste. A função `sign_test` implementa a cauda binomial unilateral para vitórias/derrotas de pares independentes; excluir empates conforme plano pré-registrado. Não usar amostras correlacionadas como independentes. Para K comparações exploradas, aplicar correção pré-registrada (por exemplo, limiar `alpha/K`) e não escolher apenas resultados favoráveis.

Uma configuração pode ser declarada melhor **entre as configurações comparadas, no domínio testado, com a incerteza relatada**. Isso não prova ótimo global nem comportamento em documentos inéditos. Medir tamanho do efeito e taxa de dano, além de significância.

## 7. Eficiência sem interferência na interface

O laboratório é um pacote separado; o aplicativo não depende dele. Captura e avaliação só rodam quando solicitadas, sem verificações novas a cada frame do editor. Os pacotes podem ser reutilizados quando o mesmo arquivo for comparado novamente, após verificar seus hashes. Não usar reutilização de arquivos como prova de que o modelo releu as vistas naquela rodada.

Registrar por execução: tempo de captura, tempo total das chamadas reais quando existirem, uso/custo auditável quando disponível, quantidade de vistas, rejeições e ganho avaliado por documento. Escolher a fronteira de Pareto entre qualidade, custo e latência, com margem de não inferioridade definida antes do teste. Não há prova atual de perda percentual de eficiência; ainda não houve inferência real neste laboratório.

## 8. Uso do laboratório implementado

Na raiz `designcraft/`, com Rust e Poppler instalados:

```sh
cargo build --locked -p designcraft-review-lab
cargo run --locked -p designcraft-review-lab -- prepare origem.pdf /caminho/novo-pacote-origem
cargo run --locked -p designcraft-review-lab -- prepare candidato.pdf /caminho/novo-pacote-candidato
cargo run --locked -p designcraft-review-lab -- evaluate experimento.json
cargo test --locked -p designcraft-review-lab --features poppler-tests
```

`prepare` não sobrescreve diretórios existentes. `evaluate` lê política, briefing, pacotes A/B e julgamentos externos; **não chama um modelo**. Veja os tipos `Run`, `Policy` e `Judgment` no pacote para o contrato JSON estrito. Os caminhos do manifesto são relativos ao arquivo de experimento; os arquivos originais de PDF precisam continuar acessíveis para verificar integridade.

Os arquivos em `crates/review-lab/examples/` são templates incompletos, com briefing a preencher e referências de pacote ausentes. Não são uma configuração calibrada. Substituir os campos e calcular novamente o hash antes do experimento real.

Os limites de entrada, pixels e subprocessos não são um sandbox nem um teto completo de memória de ferramentas externas. Usar corpus controlado e ferramentas atualizadas; não apresentar este laboratório como seguro para qualquer PDF hostil. A verificação de arquivos detecta alteração de artefatos em relação ao manifesto, mas não autentica um operador capaz de substituir manifesto e arquivos juntos.

Todos os julgamentos com `origin: fixture` tornam o relatório explicitamente uma simulação. Mesmo com `origin: model` ou `human`, a identidade do julgador é declarada pelo operador, não autenticada pelo laboratório. O relatório nunca se apresenta como prova universal de qualidade.

## 9. Evidências executadas e bloqueios reais

Os testes incluem dez rodadas em PDFs sintéticos realmente renderizados, perda de texto, alteração de geometria, regressão micro, evidência ausente, briefing errado, incumbente antigo, orçamento informado, candidato visualmente idêntico e arquivo de imagem adulterado. As notas são fixtures deliberadas; não foi demonstrada preferência estética real por modelo ou humano.

O projeto atual exporta PDFs a partir de documentos editáveis, mas não oferece reconstrução semântica geral de PDFs importados. Para geração, usar o arquivo editável `.designcraft`/IDML e sua exportação; somente um PDF arbitrário pode exigir um pipeline diferente. Isso deve ser estabelecido antes de escolher a configuração do modelo.

Para a prova solicitada pelo usuário ainda faltam: PDF e fonte editável quando disponível; briefing de público/identidade e referências aprovadas/rejeitadas; autenticação suportada para executar o modelo; integração do executor real; julgamentos humanos de calibração e corpus reservado. O perfil Codex local consultado está sem login. Não solicitar segredos em conversa nem copiar credenciais da plataforma.

Até esses passos, o resultado correto é **infraestrutura testada e protocolo de prova definido**, não “IA comprovadamente melhorou seu PDF”.
