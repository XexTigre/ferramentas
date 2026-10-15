# Entrega da candidata Windows do DesignCraft PT-BR

## Estado

A entrega segue como **candidata** até o workflow do Windows passar e a validação local concluir editor, conta Codex e laboratório PDF. O instalador não deve ser tratado como substituto da versão em uso antes desses gates.

O caminho originalmente reservado para a candidata já estava ocupado por uma instalação DesignCraft 0.7.1 em execução. Para permitir teste paralelo, esta candidata usa:

- Aplicativo: %LOCALAPPDATA%\DesignCraft-PTBR-MVP-Candidato
- Perfil: %APPDATA%\DesignCraft-PTBR-MVP-Candidato
- Ferramentas Poppler: %LOCALAPPDATA%\DesignCraft-PTBR-MVP-Tools\poppler-26.09.0

Os diretórios DesignCraft, DesignCraft-PTBR e DesignCraft-PTBR-MVP existentes ficam fora do pacote. O instalador não copia configurações, histórico ou credenciais entre esses perfis.

## Conteúdo e empacotamento

packaging/windows/payload.json é a fonte da lista de arquivos instalados. build-windows.ps1 confere cada origem, prepara uma pasta limpa, grava versão/commit e hashes e gera as macros NSIS de instalação, remoção e limpeza das pastas vazias. O NSIS coloca cada arquivo no caminho declarado pelo manifesto. A desinstalação preserva perfil, documentos e conteúdo que não pertença ao manifesto.

O instalador é gravado ao lado da pasta portátil. O arquivo portátil é produzido em ZIP sem o instalador. Os dois artefatos recebem checksum e são originados do mesmo pacote e commit.

## Laboratório PDF

O DesignCraft não redistribui o Poppler no instalador. Install-ReviewLabTools.ps1 baixa a versão 26.09.0 do pacote para Windows, compara o SHA-256 registrado em TERCEIROS.txt, exige as três ferramentas e seus arquivos de licença e não altera o PATH do sistema. Executar-Laboratorio.cmd acrescenta o binário Poppler ao ambiente daquele processo.

O laboratório continua sendo uma ferramenta separada. prepare captura evidências PDF; evaluate aplica as regras a avaliações fornecidas. O laboratório não executa um modelo nem comprova qualidade estética. Veja laboratorio-pdf-identidade.md para limites e critérios.

## Gates automatizados

No Windows, o workflow confere o formato do crate de laboratório alterado e executa Clippy, os testes do workspace, conferência de assets/camadas e verificações WASM. Também roda testes de captura PDF com Poppler, compila os três executáveis e exporta PDF pela CLI. Depois compila e instala o NSIS no destino padrão por usuário e em um caminho de teste com espaços e acentos, confere cada arquivo e checksum, executa a CLI e o laboratório, rejeita um arquivo inválido, reinstala e desinstala a candidata.

O teste acrescenta um arquivo manual na pasta de instalação antes da remoção e exige que ele permaneça; também exige a retirada do atalho e da entrada do Registro. O job de compilação tem somente permissão de leitura. A publicação de uma prévia só ocorre por despacho manual na branch main, após o usuário concluir a validação local desta candidata.

## Validação local e retorno

Antes de usar documentos reais, criar/restaurar um backup com o DesignCraft fechado e testar a restauração. Usar cópias de documentos e comparar a exportação com a versão atual. A conversa Codex deve usar a instalação e autenticação local, e o laboratório deve revisar um PDF conhecido e um PDF exportado pela candidata.

Manter a instalação anterior disponível por sete dias de uso efetivo. Se houver perda de conteúdo, falha ao salvar, edição do documento errado, falha de autenticação ou exportação que prejudique o trabalho, interromper o teste e voltar à instalação anterior. A remoção da instalação antiga depende de revisão do período e confirmação do usuário.
