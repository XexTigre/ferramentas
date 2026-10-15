# DesignCraft Review Lab

Laboratório offline de captura de evidências PDF e avaliação de até dez revisões. Não faz parte do loop da interface e não executa chamadas de modelo.

Leia o [protocolo, fontes humanas e limites das garantias](../../docs/laboratorio-pdf-identidade.md).

```sh
cargo run --locked -p designcraft-review-lab -- prepare documento.pdf /diretorio/novo
cargo run --locked -p designcraft-review-lab -- evaluate experimento.json
cargo test --locked -p designcraft-review-lab --features poppler-tests
```

Captura requer `pdfinfo`, `pdftotext` e `pdftoppm`. Testes sem a feature `poppler-tests` verificam apenas a política e a estatística. A feature executa também captura real em PDFs sintéticos e dez rodadas com julgamentos explicitamente simulados. Aprovar esse teste não comprova qualidade estética do modelo.
