# 1. Fundamentos

## Variáveis e mutabilidade

Em Rust, variáveis são imutáveis por padrão:

```rust
let x = 10;
// x = 11; // erro: não é mutável

let mut y = 10;
y = 11; // ok
```

Shadowing cria uma nova variável com o mesmo nome:

```rust
let y = 10;
let y = y + 1; // agora y vale 11
```

O tipo normalmente é inferido. Às vezes é preciso anotar, especialmente em `parse`:

```rust
let idade: u32 = "20".parse().unwrap();
// ou
let idade = "20".parse::<u32>().unwrap();
```

## Tipos que você já usou

- inteiros: `i32` (com sinal), `u32` (sem sinal), entre outros
- números decimais: `f64`
- booleanos: `bool`
- texto dono: `String`
- texto emprestado: `&str`
- `Vec<T>`, `HashMap<K, V>`, `Option<T>`, `Result<T, E>`

## Funções

```rust
fn dobro(x: i32) -> i32 {
    x * 2 // última expressão sem `;` é o retorno
}

fn par_ou_impar(x: i32) -> &'static str {
    if x % 2 == 0 {
        return "par"; // return antecipado
    }
    "impar"
}
```

Se a função não retorna valor, o retorno é `()`.

## Controle de fluxo

`if/else` também é uma expressão:

```rust
let situacao = if media >= 7.0 {
    "Aprovado"
} else {
    "Reprovado"
};
```

Os dois braços precisam ter o mesmo tipo. Sem `else`, o `if` retorna `()`.

Laços:

```rust
for i in 0..5 { /* 0, 1, 2, 3, 4 */ }
for i in 1..=5 { /* 1, 2, 3, 4, 5 */ }

while condicao {
    // ...
}

loop {
    if algo {
        break;
    }
}
```

## Strings, entrada e `parse`

`String` é um texto dono do seu conteúdo e pode crescer. `&str` é um empréstimo de texto.

```rust
use std::io;

let mut entrada = String::new();
io::stdin().read_line(&mut entrada).unwrap();
```

Pontos importantes:

- `read_line` inclui o `\n` no final; `trim()` remove espaços e quebras de linha.
- `trim()` devolve `&str` (um pedaço do `String` original), não um novo `String`.
- `parse()` converte texto em número e devolve `Result<T, E>`, não o número direto.

```rust
let numero = " 20 ".trim().parse::<u32>();
match numero {
    Ok(n) => println!("número: {n}"),
    Err(_) => println!("número inválido"),
}
```

`unwrap()` existe para protótipos e testes, mas em entrada de usuário ele derruba o programa quando o valor é inválido.

## Formatação

```rust
let nome = "Natan";
let media = 8.5;

println!("{nome}");          // captura variável
println!("{media:.2}");      // duas casas decimais (precisa ser número)
println!("{:?}", vec![1, 2]); // Debug (precisa de #[derive(Debug)] em structs)
```

`{media:.2}` em uma `String` não formata número: ela nem tem casas decimais.

## Erros comuns dessa fase

- esquecer `mut` na variável passada para `read_line(&mut ...)`;
- chamar `parse()` sem deixar o tipo claro;
- achar que `trim()` devolve `String`;
- comparar ou formatar texto como se fosse número antes de fazer `parse`.

## Checklist

- [ ] Sei a diferença entre `let` e `let mut`.
- [ ] Sei quando usar `if/else` como expressão.
- [ ] Sei escrever `for`, `while` e `loop` com `break`.
- [ ] Sei ler uma linha com `read_line`, limpar com `trim` e converter com `parse`.
- [ ] Sei o que é `Result` o suficiente para tratar um `parse`.
