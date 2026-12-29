# 4. Enums, `Option` e pattern matching

## Enums

Enums representam um valor que pode ser uma entre várias variantes. Variantes podem carregar dados:

```rust
#[derive(Debug, PartialEq, Eq)]
enum Situacao {
    Aprovado,
    Recuperacao,
    Reprovado,
}

#[derive(Debug, PartialEq)]
enum Forma {
    Circulo(f64),
    Retangulo { largura: f64, altura: f64 },
}
```

Para usar os valores, fazemos `match`:

```rust
fn area(forma: &Forma) -> f64 {
    match forma {
        Forma::Circulo(raio) => std::f64::consts::PI * raio * raio,
        Forma::Retangulo { largura, altura } => largura * altura,
    }
}
```

`match` precisa ser exaustivo: todas as variantes devem ser tratadas (ou usar `_` para o resto). Os braços precisam devolver o mesmo tipo.

## `Option<T>`

`Option` é um enum da biblioteca padrão:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

Ele existe porque Rust não tem `null`. `Some(valor)` significa que há um valor; `None` significa ausência.

```rust
let nota: Option<f64> = Some(8.5);
let sem_nota: Option<f64> = None;
```

Como `Option` é um enum, usamos `match`:

```rust
match nota {
    Some(valor) => println!("nota: {valor}"),
    None => println!("sem nota"),
}
```

Também dá para tratar só um caso com `if let`:

```rust
if let Some(valor) = nota {
    println!("nota: {valor}");
} else {
    println!("sem nota");
}
```

`while let` é útil para repetir enquanto um padrão casar:

```rust
let mut pilha = vec![1, 2, 3];
while let Some(top) = pilha.pop() {
    println!("{top}");
}
```

## Guardas e ordem no `match`

```rust
fn situacao(nota: Option<f64>) -> &'static str {
    match nota {
        Some(n) if n >= 7.0 => "Aprovado",
        Some(n) if n >= 5.0 => "Recuperacao",
        Some(_) => "Reprovado",
        None => "Sem nota",
    }
}
```

A ordem importa: o primeiro braço que casar é executado. `Some(_)` casa com qualquer `Some`, então precisa vir depois das condições mais específicas.

## Métodos úteis de `Option`

```rust
let nota = Some(8.5);

nota.is_some();        // true
nota.is_none();        // false
nota.unwrap_or(0.0);   // 8.5; se fosse None, devolveria 0.0
nota.map(|n| n * 2.0); // Some(17.0); em None continuaria None
```

`map` recebe uma closure; você vai ver closures com calma mais pra frente, mas já dá para entender a ideia: transformar o valor se ele existir.

`unwrap()` devolve o valor em `Some` e **entra em pânico** em `None`. `expect("mensagem")` faz o mesmo com uma mensagem sua. Evite em código que lida com entrada do usuário; use `unwrap_or`, `match` ou `if let`.

## `Option` e `Result`

- `Option<T>`: pode existir ou não existir um valor; não há detalhe de erro.
- `Result<T, E>`: deu certo (`Ok(T)`) ou falhou (`Err(E)`), com informação do erro.

`parse()` devolve `Result`; `HashMap::get()` devolve `Option`. Ambos são enums e ambos são tratados com `match`/`if let`.

## A ponte com `HashMap`

```rust
let nota = alunos.get("Natan"); // Option<&f64>

if let Some(valor) = nota {
    println!("nota: {valor}");
}

// ou, para obter um f64 copiado:
let nota: Option<f64> = alunos.get("Natan").copied();
```

Use `.copied()` quando o valor interno é `Copy` (como `f64`, `u32`). Para tipos que não são `Copy`, como `String`, use `.cloned()` se quiser um valor dono.

## Checklist

- [ ] Sei definir um enum com variantes simples e com dados.
- [ ] Entendo que `Option` é um enum com `Some` e `None`.
- [ ] Sei usar `match` de forma exaustiva e com guardas (`if`).
- [ ] Sei usar `if let` e `while let`.
- [ ] Sei ligar `HashMap::get` com `Option` e tratar os dois casos.
- [ ] Sei a diferença entre `Option` e `Result`.
