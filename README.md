# ferramentas
Ferramentas integradas com a conta ChatGPT Codex para usar o agente em tarefas,
traduzir aplicativos e preparar pequenas funcionalidades com etapas e custos.

## DesignCraft PT-BR

Código-fonte em [designcraft/](designcraft/), com [MVP de propostas antes de aplicar](designcraft/docs/experimental-proposals.md) e uma candidata Windows com instalador e pacote portátil.

O inicializador Windows ativa as propostas revisáveis. O workflow executa os
gates do workspace, testa captura PDF com Poppler 26.09.0 fixado por hash,
compila o NSIS e verifica instalação/desinstalação em pasta de teste com espaços
e acentos. Ele gera artefatos também em pull requests; publicar uma prévia no
GitHub exige despacho manual do workflow.

A candidata instala em %LOCALAPPDATA%\DesignCraft-PTBR-MVP-Candidato e usa
%APPDATA%\DesignCraft-PTBR-MVP-Candidato. Esses caminhos mantêm separados os
DesignCraft que já estavam instalados. A conta Codex e os documentos reais
ainda precisam passar pela validação local antes da troca; veja
[entrega Windows](designcraft/docs/entrega-windows-mvp.md).
