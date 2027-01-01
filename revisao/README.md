# Revisão de Rust — fundamentos

Material curto para revisar a base da linguagem: fundamentos, ownership, structs, coleções, `Option`, `match` e `Result`.

- [Roadmap até a API + GPUI](ROADMAP.md)

## Ordem sugerida

| Módulo | Guia | Exercícios |
|---|---|---|
| 1. Fundamentos | [01_fundamentos.md](01_fundamentos.md) | `src/bin/revisao_01_fundamentos.rs` |
| 2. Ownership e borrowing | [02_ownership_borrowing.md](02_ownership_borrowing.md) | `src/bin/revisao_02_ownership.rs` |
| 3. Structs e coleções | [03_structs_colecoes.md](03_structs_colecoes.md) | `src/bin/revisao_03_structs_colecoes.rs` |
| 4. Enums, `Option` e `match` | [04_option_match.md](04_option_match.md) | `src/bin/revisao_04_option_match.rs` |
| 5. `Result` e erros | [05_result_erros.md](05_result_erros.md) | `src/bin/revisao_05_result_erros.rs` |
| 6. Iterators, closures e combinators | [06_iterators_closures.md](06_iterators_closures.md) | `src/bin/revisao_06_iterators_closures.rs` |
| 7. Traits, generics e lifetimes | [07_traits_generics_lifetimes.md](07_traits_generics_lifetimes.md) | `src/bin/revisao_07_traits_generics.rs` |

## Como estudar

1. Leia o guia do módulo com calma.
2. Abra o arquivo de exercícios, leia os comentários e implemente as funções que estão com `todo!()`.
3. Rode os testes do módulo:

```bash
cargo test --bin revisao_01_fundamentos
cargo test --bin revisao_02_ownership
cargo test --bin revisao_03_structs_colecoes
cargo test --bin revisao_04_option_match
cargo test --bin revisao_05_result_erros
cargo test --bin revisao_06_iterators_closures
cargo test --bin revisao_07_traits_generics
```

Para rodar um teste específico:

```bash
cargo test --bin revisao_04_option_match buscar_nota
```

4. Se algo não compilar, leia a mensagem do compilador antes de pedir ajuda — ela costuma apontar exatamente o conceito envolvido.
5. Quando todos os testes do módulo passarem, siga para o próximo.

Os arquivos de exercícios compilam mesmo antes de você resolver: os testes vão falhar com `not yet implemented` até você trocar cada `todo!()` pela implementação.

## Dica

Não precisa decorar tudo de primeira. O importante é conseguir explicar:

- por que um valor foi movido ou emprestado;
- quando um método precisa de `&self` e quando precisa de `&mut self`;
- o que `HashMap::get` devolve;
- por que `match` em `Option` precisa tratar `Some` e `None`;
- a diferença entre `Option` e `Result`, e quando usar `?`;
- quando um iterator é lazy e quando um consumidor dispara a execução;
- como uma trait bound restringe um generic e quando um lifetime precisa ser anotado.
