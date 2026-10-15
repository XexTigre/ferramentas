# Validação da variante pt-BR + Codex/MCP

## Auditoria de tradução

- Catálogo compartilhado da UI: 1247 chaves detectadas.
- Chaves pt-BR disponíveis: 1533.
- Chaves compartilhadas ausentes no pt-BR: **0**.
- Duplicatas no catálogo pt-BR: **0**.
- Varredura de literais visíveis (`label`, `button`, `heading`, `hover`, `hint`, `RichText`) fora dos testes: sobraram somente `A` e `T`, usados como letras/ícones de ferramenta.
- Textos que escapavam do catálogo em Sobre/Contribuidores/Modelos, impressão, preferências e painel de tabela foram ligados ao i18n.

## Integração local

Foram revisados estaticamente os seguintes caminhos:

```text
Chat do DesignCraft
  -> codex app-server (stdio)
  -> thread/start ou thread/resume
  -> MCP designcraft_editor
  -> designcraft-cli mcp --connect PORT --document-uid UID
  -> servidor de controle em 127.0.0.1
  -> ControlRequest limitado ao UID
```

Testes de regressão adicionados ao código:

- histórico serializado não restaura turnos marcados como em execução;
- caminhos de documentos diferentes geram históricos diferentes;
- `documentUid` é lido e encaminhado pelo servidor de controle;
- o backend MCP remoto inclui `documentUid` nas requisições quando escopado.

## Validação estrutural executada neste ambiente

- diff completo contra o ZIP original para limitar as mudanças aos arquivos esperados;
- scanner de delimitadores Rust em todos os `.rs` modificados: sem chaves, colchetes ou parênteses desbalanceados;
- busca de referências às assinaturas antigas do servidor de controle e das telas de créditos: nenhuma pendência detectada;
- auditoria automática do catálogo pt-BR: cobertura e unicidade aprovadas.

## Limite desta validação

O ambiente em que esta variante foi preparada não contém `rustc`, `cargo` nem `rustfmt`, e não foi possível baixar o toolchain Rust 1.95 nele. Portanto, `cargo check` / `cargo test` **não foram executados aqui**. O script `build-windows.ps1` foi incluído para fazer a compilação real no Windows com o toolchain exigido pelo próprio workspace.

Antes de substituir uma instalação que você usa para trabalho, compile em uma pasta separada e teste com um documento de cópia.
