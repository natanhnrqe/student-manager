# Roadmap — do Rust básico ao Student Manager (API + GPUI)

Objetivo final: uma API HTTP em Rust (Axum) para gerenciar alunos/notas e um app desktop em GPUI consumindo essa API.

> Observação: GPUI é uma biblioteca de UI nativa (desktop), não um framework web para navegador. O desenho do projeto é: **API web em Axum** + **cliente desktop em GPUI**. Se a ideia for interface no navegador, o caminho natural seria Leptos/Dioxus/Yew.

## Regra das aulas e revisões

- **Aula**: apresenta um conceito com um exemplo guiado.
- **Revisão**: usa o mesmo conceito em outro contexto, com nomes e exemplos diferentes, e menos dicas.
- Exemplo: se a aula de structs/coleções usa `Produto` e estoque, a revisão usa `Livro` e biblioteca; se a aula de `Result` usa notas/alunos, a revisão usa banco/cupom.

## Fase 0 — Base (concluída)

- 01 Fundamentos
- 02 Ownership e borrowing
- 03 Structs e coleções
- 04 Enums, `Option` e `match`
- 05 `Result` e tratamento de erros

## Fase 1 — Rust intermediário

| Módulo | Tema | Prática/checkpoint |
|---|---|---|
| 06 | Iterators, closures e combinators (`map`, `filter`, `fold`, `collect`, `Option`/`Result`) | Processar listas e relatórios em memória |
| 07 | Traits, generics e lifetimes | Abstrair validação/repositório; traits como `From`, `Display`, `Iterator` |
| 08 | Módulos, Cargo, testes e erros com contexto (`thiserror`/`anyhow`, `From`) | Separar `lib`/`bin`, testes unitários e de integração |
| 09 | Smart pointers e interior mutability (`Box`, `Rc`, `Arc`, `RefCell`, `Mutex`, `RwLock`) | Entender estado compartilhado antes de Axum/GPUI |
| 10 | Concorrência: threads, canais, `Send`/`Sync` | Compartilhar estado com segurança |
| 11 | Async Rust: futures, `async/await`, `tokio`, tasks, timeout; cliente HTTP com `reqwest` | Pequeno CLI/cliente assíncrono |

## Fase 2 — API web (Axum)

| Módulo | Tema | Prática/checkpoint |
|---|---|---|
| 12 | HTTP + Axum I: rotas, handlers, extractors, `Json`, status codes, `serde` | API "hello world" com CRUD em memória |
| 13 | SQLite + `sqlx`: schema, migrations, pool, queries, transações | Repositório de alunos persistente |
| 14 | Arquitetura: camadas handler/serviço/repositório, `AppState`, configuração, `tracing`, erros com `IntoResponse` | Base do Student Manager API |
| 15 | Autenticação e segurança: hash de senha (`argon2`), login, JWT/sessão, middleware, autorização | Rotas protegidas |
| 16 | Testes de API: unitários, integração com banco de teste, `tower::ServiceExt` | Suíte de testes cobrindo CRUD e erros |
| 17 | Projeto: Student Manager API v1 | CRUD de alunos, cursos/turmas, notas/matrículas; validação; documentação; testar com `curl`/Insomnia |

## Fase 3 — Cliente desktop (GPUI)

| Módulo | Tema | Prática/checkpoint |
|---|---|---|
| 18 | GPUI fundamentos: app, janela, `div`, layout, estilos, texto, input, botão | Tela estática de lista |
| 19 | Estado e eventos: `Entity`/model, `cx`, `update`, subscriptions, actions | Formulário e lista com estado local |
| 20 | GPUI + API: tarefas assíncronas, `reqwest`, DTOs com `serde`, loading/erro/vazio | Listar alunos da API |
| 21 | CRUD completo na UI: criar/editar/excluir, busca, validação e confirmação | Student Manager desktop funcional |
| 22 | Polimento: tema, navegação, atualização após mutações, tratamento de erros, build de release | MVP do app desktop |

## Pós-MVP — aprofundando Rust

- macros declarativas;
- traits avançados, trait objects, `impl Trait`;
- `Pin`, internals de futures;
- `unsafe` apenas quando necessário;
- profiling, builds de release, CI, Docker/deploy;
- migração de SQLite para PostgreSQL, se fizer sentido.

## Estrutura sugerida do workspace final

```text
student-manager/
├── crates/
│   ├── student-manager-api/      # Axum + SQLx
│   ├── student-manager-core/     # domínio/DTOs compartilhados
│   └── student-manager-desktop/  # GPUI + reqwest
└── Cargo.toml                    # workspace
```
