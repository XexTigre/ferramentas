# DesignCraft pt-BR + Chat Codex/MCP

Esta variante mantém o DesignCraft original e acrescenta duas camadas: tradução brasileira ampliada e um painel de chat local que usa o Codex instalado na máquina para controlar o documento pelo MCP já existente no projeto.

## Fluxo

```text
USUÁRIO
  │
  ▼
DESIGNCRAFT (UI pt-BR)
  │
  ├── painel direito: Chat do Codex
  │      │
  │      ▼
  │   codex app-server  ← conta já autenticada no Codex local
  │      │
  │      ▼
  │   MCP designcraft_editor
  │      │
  │      ▼
  └── designcraft-cli mcp --connect <porta> --document-uid <UID>
             │
             ▼
      canal local 127.0.0.1
             │
             ▼
      DOCUMENTO EXATO DA CONVERSA
             │
             ├── inspect_document / render_page
             ├── execute / batch / texto / imagem
             └── histórico normal de Desfazer
```

## Proteções adicionadas

- O canal do editor fica somente em `127.0.0.1`.
- Cada conversa é ligada ao UID do documento que a originou.
- Se outra aba ficar ativa, uma chamada MCP daquela conversa é recusada em vez de editar o arquivo errado.
- O thread do Codex recebe apenas o MCP `designcraft_editor`; plugins existentes, pesquisa web, shell e ferramentas de execução são desativados nessa conversa.
- O sandbox do thread é `read-only`; a alteração do documento acontece pelas ferramentas MCP do próprio DesignCraft.
- O prompt interno instrui a inspecionar e renderizar antes de afirmar que uma alteração foi concluída.
- O histórico é persistido por caminho de arquivo em `codex/chat-history.json` dentro da pasta de configuração do DesignCraft.
- Documentos ainda não salvos mantêm histórico apenas durante a execução; quando são salvos, a conversa é migrada para a chave do caminho definitivo.

## Como compilar no Windows

O workspace declara Rust 1.95. O executável principal e `designcraft-cli.exe` devem ficar lado a lado, porque o chat inicia o MCP por esse CLI.

No PowerShell, na raiz do projeto:

```powershell
.\build-windows.ps1
```

O script gera:

```text
dist\DesignCraft-PTBR-Codex\
  designcraft.exe
  designcraft-cli.exe
```

O Codex precisa estar instalado e autenticado na mesma conta que você pretende usar. O DesignCraft procura o executável no `PATH`, em instalações npm comuns e em `.codex\bin`. Se necessário, defina antes de abrir o programa:

```powershell
$env:DESIGNCRAFT_CODEX_BIN = 'C:\caminho\para\codex.exe'
```

## Uso

1. Abra ou crie um documento.
2. Abra o painel **IA** à direita.
3. Confirme que aparece **Conectado à sua conta do ChatGPT**.
4. Escreva a alteração e pressione **Ctrl+Enter** ou **Enviar**.
5. A alteração é executada no documento aberto daquela conversa.
6. Use **Desfazer** para voltar a ação mais recente; o Desfazer normal do editor continua disponível.
7. Ao reabrir um documento salvo, o histórico daquela conversa reaparece.

## Observação sobre distribuição pública

Esta variante foi preparada para uso local com o Codex já instalado/autenticado na máquina. Para distribuir o aplicativo a terceiros como integração oficial de conta ChatGPT, use o fluxo atual de **Sign in with ChatGPT** e os tokens OAuth próprios da aplicação, em vez de depender do login local compartilhado do Codex.
