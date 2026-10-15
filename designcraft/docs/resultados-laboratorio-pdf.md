# Resultados locais do laboratório PDF — 15/10/2026

## O que foi implementado

Pacote Rust `designcraft-review-lab`, separado do editor, com captura PDF macro/micro e avaliação offline de até dez pares de versões. Configuração vinculada ao hash do briefing, preservação de texto extraível e geometria, limite de crescimento total do arquivo e recusa de estados visuais repetidos. Política de julgamento orientada a público e identidade, com referências humanas documentadas no [protocolo](laboratorio-pdf-identidade.md).

Não foi implementado um executor autônomo de chamadas de modelo. O avaliador consome julgamentos externos e não consegue autenticar a identidade ou verificar a percepção interna de quem os forneceu. As cinco correções do editor identificadas na revisão acumulada também não foram implementadas por este laboratório.

## Testes executados

- 12 testes aprovados, zero falhas e zero ignorados, com `cargo test --locked -p designcraft-review-lab --features poppler-tests`.
- Um teste percorre exaustivamente 2.187 combinações discretas de notas e verifica as condições de não regressão declarada nas decisões aceitas. Não é prova sobre todas as notas contínuas ou sobre a verdade das avaliações.
- Captura real de PDFs sintéticos, dez rodadas completas, conteúdo removido e artefato de imagem adulterado.
- Rejeição de mudança de geometria, nota micro inferior, briefing errado, evidência incompleta, incumbente antigo, orçamento informado excedido, ganho insuficiente e repetição de estado visual.
- Crescimento do arquivo limitado contra o original, sem composição de 20% a cada rodada.
- Clippy com `-D warnings` aprovado; formatação Rust verificada.
- `cargo xtask layers` aprovado: 21 crates, nenhuma violação. O laboratório é classificado como ferramenta de teste e não pode virar uma dependência normal do aplicativo sem infringir a regra.

Testes sem a feature Poppler exercitam somente a política/estatística; não são evidência de captura de PDF.

## Demonstração pela CLI

Foi exportado o documento de exemplo do DesignCraft, com quatro páginas, e produzidos dez candidatos que alteram o tamanho do título. Foram gerados 11 pacotes, um por PDF, com **220 imagens** no total: 44 macro e 176 micro. Em cada comparação há as vistas do incumbente e do candidato, com vínculos por hash.

Os julgamentos foram deliberadamente simulados para testar o caminho positivo de dez rodadas, inclusive alternância A/B. O relatório identifica o resultado como `fixture_simulation_not_quality_proof`. Dez aceitações nessa demonstração não significam dez melhorias reais de design nem uma preferência humana.

Captura dos 11 pacotes: 39.616 ms somados, entre 3.552 e 3.670 ms por PDF de quatro páginas nesta máquina. Uma captura final com a versão final do programa levou **3.494 ms** para quatro páginas e 20 vistas. Os números não incluem inferência e não predizem tempo em outros documentos ou máquinas.

Artefatos locais da demonstração: `/workspace/designcraft-env/review-lab-demonstration/`, incluindo `run.json`, `report.json`, PDFs e pacotes. São fixtures do exemplo, não dados do usuário ou julgamentos reais.

## Impacto no aplicativo

A árvore de dependências do executável `designcraft` não contém o laboratório. Nenhuma rotina nova foi inserida na interface nem no processamento de cada frame. Todos os blocos preexistentes do Cargo.lock, incluindo versões, checksums e relações de dependência, foram preservados; foram acrescentados apenas os pacotes necessários ao laboratório.

Isso demonstra separação arquitetural, não uma porcentagem universal de eficiência. O custo de inferência, latência de rede e qualidade por moeda continuam sem medição real. O contador de tokens atual é informado pelo julgamento e não é recibo de cobrança.

## O que ainda não foi comprovado

- Que um modelo/configuração melhora PDFs reais para uma marca específica.
- Que o julgador-modelo concorda com usuários humanos representativos.
- Que uma configuração é superior às alternativas em corpus reservado.
- Que o modelo examinou ou compreendeu as vistas apenas porque as citou.
- Que preservação do texto extraível equivale a preservação de toda a semântica, acessibilidade e metadados do PDF.
- Funcionamento no Windows, testes completos de CI ou integração de geração com a conta ChatGPT.

O perfil Codex local consultado estava sem login. Para seguir: fornecer PDF/fonte editável e briefing real, integrar execução autenticada e recibos, calibrar o julgador com avaliações humanas cegas e executar as comparações reservadas. Nenhuma chave deve ser enviada no chat.

Este resultado é infraestrutura de teste comprovada em seu escopo, não prova de qualidade final ou de pensamento interno de um modelo. As alterações permanecem locais, sem commit ou envio ao GitHub nesta etapa.
