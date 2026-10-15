# Propostas com revisão antes de aplicar (MVP experimental)

Ative com `DESIGNCRAFT_PROPOSALS=1` ao iniciar o executável nativo. Sem essa variável, o comportamento anterior do chat permanece disponível. Não há alteração no formato dos documentos ou do histórico de conversas.

1. Selecione os quadros ou um texto no documento original.
2. Clique em **Criar proposta da seleção**, ou envie uma mensagem pelo chat autenticado.
3. Compare **Original** e **Proposta**, na mesma página e escala. Use o seletor de página para conferir outras páginas.
4. Escolha um texto da seleção. Ajuste o conteúdo e clique em **Atualizar texto da proposta**; ajuste o tamanho e clique em **Atualizar tamanho**. A lista de cores usa as amostras existentes no documento. Esses controles funcionam sem login Codex.
5. Com login ChatGPT, peça refinamentos no chat. As ferramentas atuam na proposta isolada; não alteram o original.
6. Clique em **Aplicar** para incorporar a proposta ao documento, ou **Descartar** para mantê-lo intacto. Uma aplicação completa corresponde a uma ação de Desfazer; Refazer também funciona.

## Limites intencionais

- Texto, tamanho de fonte e cores existentes, nos objetos selecionados na criação da proposta. Um texto encadeado é uma história compartilhada: editar seu conteúdo pode afetar todos os quadros dessa história.
- Uma proposta por vez. Ela existe apenas durante a sessão, sem gravação nem retomada após fechar o aplicativo.
- O MVP não cria objetos/páginas, não importa imagens, não salva ou exporta arquivos pelo backend de propostas. Refluxo automático que cria páginas fica desativado na sessão temporária.
- Propostas que encontram uma alteração no original exigem descarte e nova geração. Não há mesclagem automática.
- Aplicar e Descartar ficam indisponíveis durante uma resposta. Interrompa e aguarde sua conclusão antes de descartar.
- Campos com alterações ainda não atualizadas e prévias desatualizadas bloqueiam Aplicar.
- A aplicação não salva o arquivo em disco; use o fluxo normal de salvar do editor.

## Arquitetura e proteção

`crates/engine/src/proposal.rs` cria uma sessão separada, compartilha a base imutável por Arc e registra identidade/revisão do original. A aplicação verifica identidade, revisão, estado de interação e base original antes de registrar um único snapshot no histórico existente. Não usa a execução parcial de um batch para editar o original.

`apps/designcraft/src/proposal.rs` reutiliza o backend Headless e o renderizador existentes, com uma lista explícita de comandos permitidos. O transporte local existente recebe uma identidade exclusiva por proposta. Chamadas sem vínculo, atrasadas ou de uma proposta descartada são rejeitadas. Arquivos não são gravados pelo backend de propostas.

O chat experimental utiliza um canal separado do controle normal do aplicativo. A integração e a seleção de ferramentas são redirecionadas somente quando a opção experimental está ativa. O protocolo MCP original e os outros clientes continuam disponíveis.

## Validação

Testes direcionados: `cargo test --locked -p designcraft-engine --lib proposal::tests` e `cargo test --locked -p designcraft --bin designcraft proposal::tests`.

Regressão: `cargo test --locked -p designcraft -p designcraft-mcp -p designcraft-engine --lib --bins`.

Conversa real autenticada e entrega Windows precisam de validação em ambiente compatível. Não considerar testes locais do backend como prova de uma conversa real pela conta ChatGPT.
