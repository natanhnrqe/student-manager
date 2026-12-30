# 6. Iterators, closures e combinators

Até agora você percorreu listas com `for`. Neste módulo vamos usar iterators e closures para expressar a mesma ideia de forma mais direta — e entender quando isso ajuda ou complica.

## Iterators básicos

Um iterator é uma sequência de itens que pode ser percorrida. Coleções como `Vec`, `HashMap` e slices têm métodos que criam iterators:

```rust
let numeros = vec![10, 20, 30];



for n in &numeros {        // n: &i32
    println!("{n}");
}

for n in &mut numeros {    // n: &mut i32
    *n += 1;
}

for n in numeros {         // consome o Vec (n: i32)
    println!("{n}");
}
```

Também dá para criar iterators diretamente:

```rust
(1..=5).map(|n| n * 2); // 2, 4, 6, 8, 10 (lazy, ainda não executou)
```

## Closures

Closure é uma função anônima:

```rust
let dobrar = |n: i32| n * 2;
println!("{}", dobrar(5)); // 10
```

O tipo normalmente é inferido pelo contexto:

```rust
let numeros = vec![1, 2, 3, 4];
let pares: Vec<i32> = numeros.iter().filter(|n| **n % 2 == 0).copied().collect();
```

Closures podem capturar variáveis do ambiente:

```rust
let limite = 10;
let menores: Vec<i32> = numeros.iter().filter(|n| **n < limite).copied().collect();
```

## Lazy x consumidor

Adapters como `map`, `filter` e `take` são **lazy**: eles só constroem o pipeline. Quem dispara a execução é um consumidor como `collect`, `sum`, `count`, `find`, `any`, `all` ou `fold`.

```rust
let numeros = vec![1, 2, 3, 4, 5];

let dobrados: Vec<i32> = numeros.iter().map(|n| n * 2).collect();
let soma: i32 = numeros.iter().sum();
let quantidade = numeros.iter().filter(|n| **n > 2).count();
```

`collect` muitas vezes precisa de anotação de tipo para saber o que você quer:

```rust
let dobrados: Vec<i32> = numeros.iter().map(|n| n * 2).collect();
let texto = "abc";
let letras: Vec<char> = texto.chars().collect();
```

## Exemplo da aula: playlist de músicas

```rust
#[derive(Debug)]
struct Musica {
    titulo: String,
    duracao_seg: u32,
    favorita: bool,
}

let playlist = vec![
    Musica { titulo: String::from("Abertura"), duracao_seg: 120, favorita: true },
    Musica { titulo: String::from("Interlúdio"), duracao_seg: 45, favorita: false },
    Musica { titulo: String::from("Final"), duracao_seg: 240, favorita: true },
];
```

### Filtrar e mapear

```rust
let favoritas: Vec<String> = playlist
    .iter()
    .filter(|m| m.favorita)
    .map(|m| m.titulo.clone())
    .collect();
```

- `playlist.iter()` empresta cada `Musica` (`&Musica`).
- `filter` mantém só as favoritas.
- `map` transforma cada `&Musica` em uma `String` (precisa de `clone` para criar uma `String` dona).
- `collect` junta tudo em `Vec<String>`.

### Somar durações

```rust
let duracao_total: u32 = playlist
    .iter()
    .map(|m| m.duracao_seg)
    .sum();
```

### Contar e encontrar

```rust
let longas = playlist
    .iter()
    .filter(|m| m.duracao_seg > 180)
    .count();

let primeira_favorita = playlist
    .iter()
    .find(|m| m.favorita);

let tem_favorita = playlist.iter().any(|m| m.favorita);
let todas_curtas = playlist.iter().all(|m| m.duracao_seg < 300);
```

`find` devolve `Option<&Musica>`: `Some` se achar, `None` se não achar.

### `fold` — acumular do zero

`fold` recebe um valor inicial e uma closure com `(acumulador, item)`:

```rust
let duracao_total: u32 = playlist
    .iter()
    .fold(0, |total, musica| total + musica.duracao_seg);
```

É parecido com o padrão:

```rust
let mut total = 0;
for musica in &playlist {
    total += musica.duracao_seg;
}
```

## Combinators em `Option` e `Result`

Métodos como `map`, `filter` e `and_then` também existem em `Option`, e `map`/`map_err` em `Result`.

```rust
let numero = Some(21);
let dobro = numero.map(|n| n * 2);              // Some(42)
let par = Some(8).filter(|n| n % 2 == 0);      // Some(8)

let nada: Option<i32> = None;
let valor = nada.unwrap_or(0);                 // 0

let convertido = "21".trim().parse::<i32>().map(|n| n * 2); // Ok(42)
let erro = "abc".parse::<i32>().map_err(|e| format!("falhou: {e}"));
```

`and_then` encadeia uma operação que também devolve `Option`:

```rust
fn primeira_letra(texto: &str) -> Option<char> {
    texto.chars().next()
}

let inicial = Some("rust").and_then(primeira_letra); // Some('r')
```

A ideia é a mesma em todos: **se o valor existir/der certo, transforme; se não, propague `None`/`Err` sem `unwrap`**.

## Erros comuns

- esquecer o consumidor (`collect`, `sum`, `count`...) e achar que o iterator já executou;
- não anotar o tipo do `collect` quando o compilador não consegue inferir;
- esquecer que `iter()` entrega referências (`&T`), então às vezes é preciso `*` ou `.clone()`;
- usar `unwrap()` em `Option`/`Result` dentro de uma closure quando `map`/`and_then`/`unwrap_or` resolveria.

## Checklist

- [ ] Sei a diferença entre `&vec`, `&mut vec` e `vec` em um `for`.
- [ ] Sei escrever uma closure simples e entender quando preciso usar `*`.
- [ ] Sei encadear `.iter().filter(...).map(...).collect()`.
- [ ] Sei usar `sum`, `count`, `find`, `any`, `all` e `fold`.
- [ ] Sei usar `Option::map`/`and_then` e `Result::map`/`map_err`.
