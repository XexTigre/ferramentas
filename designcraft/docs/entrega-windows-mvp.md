# Entrega Windows do MVP — 15/10/2026

O código-fonte permanece aberto no repositório. O instalador reúne o editor,
a CLI e o laboratório separado, cria um atalho com `DESIGNCRAFT_PROPOSALS=1`
e instala no perfil do usuário, sem elevação. Requer Windows 10/11 x64.
Não inclui Codex, conta, assinatura do modelo ou Poppler.

## Evidências desta entrega

- Rust 1.95.0, lockfile fixado, build release dos três executáveis para
  `x86_64-pc-windows-gnu` no Linux, com recursos Windows obrigatórios.
- Formato PE x64 e dependências diretas restritas a DLLs do Windows.
- 487 testes nativos aprovados; um auxiliar de subprocesso ignorado na execução
  direta, conforme a suíte. Mais 12 testes do laboratório com Poppler aprovados.
- Clippy do laboratório sem avisos, formatação dos arquivos Rust alterados,
  21 crates sem violações de camadas e 58 assets atribuídos.
- Binários Windows executados via Wine 10: editor exibiu o exemplo e respondeu
  `document.inspect` com quatro páginas; captura visual conferida; CLI exportou
  PDF de quatro páginas; laboratório avaliou dez rodadas com notas simuladas.

O `cargo xtask ci` completo foi executado e parou em diferenças de formatação
preexistentes em arquivos fora desta alteração. Seus passos posteriores não
foram executados pelo agregador; os checks acima foram executados separadamente.
Não há alegação de CI completo aprovado, validação WASM ou teste em Windows real.

## Reproduzir no Windows

Execute `build-windows.ps1` com Rust 1.95.0. Para o instalador, use NSIS 3.11
ou superior, com `INPUT_DIR` apontando para `dist/DesignCraft-PTBR-Codex` e
`OUTPUT_FILE` para o arquivo de saída. O workflow na raiz
`.github/workflows/windows-mvp.yml` automatiza o build MSVC, o empacotamento,
o checksum e a publicação de uma prévia baixável no GitHub Releases para cada
commit compilado da branch `main`. A execução remota depende do runner do
GitHub Actions. A entrega local usa o build GNU descrito acima.

## Limites funcionais

A abertura e a exportação foram verificadas via Wine; a conversa real com Codex
continua pendente de autenticação e teste com a conta do usuário. O laboratório
não chama um modelo: valida evidências e avaliações fornecidas. Dez rodadas
simuladas não comprovam ganho estético. A calibração com julgamento humano,
PDFs reais e conjunto de validação separado continua necessária.

## Correção de compatibilidade do NSIS

O pacote NSIS 3.13.0 instalado pelo Chocolatey no runner não fornece o stub
`amd64-unicode`. O script agora usa o stub Unicode x86 padrão, que executa em
Windows x64 e instala os mesmos três programas x64. Uma verificação na abertura
do instalador impede instalação em Windows de 32 bits. A arquitetura do
instalador não altera a arquitetura dos aplicativos.

O upload de artefatos também executa após falhas, preservando os binários
portáteis já compilados caso uma etapa posterior de empacotamento falhe.
