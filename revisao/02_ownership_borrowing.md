# 2. Ownership e borrowing

## As três regras de ownership

1. Todo valor tem um único dono.
2. Só pode existir um dono por vez.
3. Quando o dono sai de escopo, o valor é liberado (`drop`).

## Move e Copy

Tipos que possuem recurso (como `String` e `Vec`) são **movidos** na atribuição ou quando passados para uma função:

```rust
let s1 = String::from("oi");
let s2 = s1;
// println!("{s1}"); // erro: s1 foi movido para s2
```

```rust
fn consumir(s: String) -> usize {
    s.len()
} // s é liberado aqui

let nome = String::from("Natan");
let tamanho = consumir(nome);
// nome não pode mais ser usado
```

Tipos simples e pequenos (`i32`, `f64`, `bool`, `char`, e tuplas só com tipos assim) são `Copy`: a atribuição copia os bits e o original continua válido.

```rust
let a = 10;
let b = a;
println!("{a}"); // ok
```

Para manter o valor depois de passar para uma função, escolha:

- passar por empréstimo (`&`) quando não precisa tomar posse;
- usar `.clone()` quando precisa realmente de uma cópia independente e o custo vale a pena.

## Borrowing: `&T` e `&mut T`

Emprestar não transfere a posse:

```rust
fn tamanho(s: &str) -> usize {
    s.len()
}

let nome = String::from("Natan");
let t = tamanho(&nome);
println!("{nome} ainda é dono");
```

Regras de empréstimo em um mesmo momento:

- vários empréstimos imutáveis (`&T`), **ou**
- exatamente um empréstimo mutável (`&mut T`),
- nunca os dois ao mesmo tempo;
- a referência sempre precisa apontar para um valor válido.

```rust
let mut v = vec![1, 2, 3];

let r = &v;
// v.push(4); // erro enquanto r existir
println!("{r:?}");

v.push(4); // ok: o empréstimo de r já terminou
```

O compilador considera um empréstimo ativo até o último uso dele (non-lexical lifetimes).

Para modificar via referência, ela precisa ser mutável:

```rust
fn adicionar(v: &mut Vec<i32>) {
    v.push(10);
}

let mut v = vec![1, 2];
adicionar(&mut v);
```

## `String` e `&str`

- `"texto"` é um `&'static str` embutido no binário.
- `String::from("x")`, `"x".to_string()` e `"x".to_owned()` criam uma `String` dona.
- `&String` pode ser usado onde se espera `&str` por coerção de deref.
- `trim()`, `split_whitespace()`, `&s[..]` devolvem pedaços emprestados; o `String` original precisa continuar vivo enquanto eles forem usados.

```rust
let s = String::from("hello world");
let fatia = &s[0..5]; // "hello", emprestado de s
```

## Iteração e posse

Isso é muito importante com `Vec` e `HashMap`:

```rust
let mut v = vec![1, 2, 3];

for x in &v {        // x: &i32, apenas lê
    println!("{x}");
}

for x in &mut v {    // x: &mut i32, pode alterar
    *x += 1;
}

for x in v {         // consome v: depois do laço, v não existe mais
    println!("{x}");
}
```

## Como ler erros comuns do compilador

- **borrow of moved value**: você usou um valor depois de movê-lo. Passe por empréstimo, clone ou devolva o valor da função.
- **cannot borrow as mutable, as it is also borrowed as immutable**: termine de usar a referência imutável antes de modificar.
- **cannot borrow as mutable more than once at a time**: use os empréstimos mutáveis em sequência, não simultaneamente.
- **lifetime may not live long enough**: você tentou devolver uma referência para algo que será liberado no fim da função.

## Checklist

- [ ] Sei explicar por que `String` move e `i32` copia.
- [ ] Sei quando usar `&`, `&mut` e `.clone()`.
- [ ] Entendo por que `for x in v` consome o `Vec` e `for x in &v` não.
- [ ] Sei que não posso ter `&mut` e `&` ativos ao mesmo tempo.
- [ ] Sei a diferença entre `String` e `&str`.
