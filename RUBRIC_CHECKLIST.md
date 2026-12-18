# Rubric Checklist — ag-lint

## Restrições Técnicas
- [ ] Projeto desenvolvido em Rust (stable, Edition 2024) usando `Cargo.toml` idiomático e código-fonte/identificadores/commits em Inglês.
- [ ] Utilização de crates modernas e idiomáticas: `clap` (derive), `walkdir`, `serde` (derive), crate de YAML mantida (`serde_yaml_ng`) e `anyhow`.
- [ ] Tratamento explícito de erros com `Result` / `anyhow` (sem `.unwrap()` ou `.expect()` em caminhos de erro de utilizador/I/O).
- [ ] Validação e sanitização de inputs CLI e caminhos do sistema de ficheiros (compatível com Linux, macOS e Windows).
- [ ] Desenvolvimento incremental passo a passo com validação obrigatória (`cargo check`, `cargo clippy`, `cargo test`) no final de cada etapa.

## Marco 1 — Fundação e CLI Base (Prioridade Alta)
- [x] Inicializar projeto binário `ag-lint` com `cargo init` e `.gitignore` adequado (incluindo `/target` e `.env`).
- [x] Implementar CLI com `clap` (`derive`) suportando `--help`, `--version` e os subcomandos `ag-lint check` e `ag-lint sync`.
- [x] Aceitar caminho de projeto opcional no comando `check` (predefinição: diretório atual `.`) e validar que o caminho existe e é uma diretoria.

## Marco 2 — Análise e Linting (`ag-lint check`) (Prioridade Alta)
- [ ] Percorrer o repositório com `walkdir` para localizar `AGENTS.md` e todos os ficheiros `.agents/skills/*/SKILL.md` (ignorando `.git` e `target`).
- [ ] Extrair o bloco de frontmatter YAML delimitado por `---` nos ficheiros `SKILL.md` e reportar erro explícito quando estiver ausente ou mal delimitado.
- [ ] Validar o frontmatter YAML com `serde`, verificando sintaxe YAML válida e presença dos campos obrigatórios (`name` e `description`).
- [ ] Emitir aviso quando `AGENTS.md` ou qualquer `SKILL.md` exceder o limite de linhas configurado (predefinição: 500 linhas).
- [ ] Emitir aviso quando a `description` de uma skill for considerada vaga (vazia, menos de 20 caracteres ou menos de 4 palavras).
- [ ] Calcular e apresentar uma estimativa de tokens gastos no arranque do agente (heurística `caracteres / 4`, arredondado para cima, sobre `AGENTS.md` + frontmatter das skills).
- [ ] Apresentar um relatório claro por ficheiro (erros, avisos, contagem de linhas e estimativa de tokens) e terminar com código de saída `1` apenas em erros críticos (ou também em avisos com `--strict`).

## Marco 3 — Sincronização de Skills (`ag-lint sync`) (Prioridade Média)
- [ ] Descobrir skills válidas a partir da diretoria global (`~/.gemini/config/skills/` por predefinição, com opção `--source <dir>`).
- [ ] Sincronizar skills selecionadas (ou todas) para `.agents/skills/` no projeto atual, com modo cópia por predefinição e flag opcional `--symlink`.
- [ ] Suportar modo de pré-visualização (`--dry-run`) e proteger contra sobrescrita acidental de skills existentes sem confirmação/flag explícita (`--force`).
- [ ] Validar nomes de skills para prevenir path traversal ou escrita fora de `.agents/skills/`.

## Marco 4 — Requisitos Não Funcionais, Testes e Qualidade
- [ ] Escrever testes unitários para extração/validação de YAML, deteção de `description` vaga, limite de linhas e estimativa de tokens.
- [ ] Escrever testes de integração (usando diretorias temporárias) cobrindo `ag-lint check` (repositório válido, YAML partido, ficheiro grande) e `ag-lint sync`.
- [ ] Garantir que `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check` e `cargo test` passam sem erros nem avisos.

## Marco 5 — Entregáveis e Documentação
- [ ] Criar `README.md` claro com descrição do projeto, instruções de compilação/instalação e exemplos de utilização de `ag-lint check` e `ag-lint sync`.
- [ ] Garantir repositório limpo (sem ficheiros temporários, segredos ou artefactos não versionados) e todos os critérios aplicáveis verificados.
