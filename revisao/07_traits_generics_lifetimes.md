# 7. Traits, generics e lifetimes

Neste módulo você aprende três ferramentas que aparecem o tempo todo em Rust (e vão aparecer muito em Axum/GPUI):

- **generics**: escrever código uma vez para vários tipos;
- **traits**: definir comportamentos que tipos diferentes podem implementar;
- **lifetimes**: dizer ao compilador por quanto tempo uma referência é válida.

## 1. Generics — um código, vários tipos

Sem generics, para comparar dois valores de tipos diferentes você repetiria a função:

```rust
fn maior_i32(a: i32, b: i32) -> i32 { if a >= b { a } else { b } }
fn maior_f64(a: f64, b: f64) -> f64 { if a >= b { a } else { b } }
```

Com generic, `T` é um “tipo que será escolhido depois”:

```rust
fn maior<T: PartialOrd>(a: T, b: T) -> T {
    if a >= b { a } else { b }
}

let a = maior(10, 4);       // T = i32
let b = maior(2.5, 7.1);    // T = f64
let c = maior("banana", "abacaxi"); // T = &str
```

`T: PartialOrd` é uma **trait bound**: diz que `T` pode ser qualquer tipo que saiba comparar com `>=`, `>` etc.

Também dá para usar generics em structs e enums:

```rust
struct Caixa<T> {
    valor: T,
}

let c = Caixa { valor: 42 };
let c2 = Caixa { valor: String::from("olá") };
```

O compilador gera uma versão especializada para cada tipo usado (monomorphization), então generics não têm custo de performance em tempo de execução.

## 2. Traits — comportamento compartilhado

Uma trait define um conjunto de métodos que um tipo pode implementar. Pense nela como um “contrato” ou “interface”.

Exemplo com uma biblioteca:

```rust
trait Descrevivel {
    fn descricao(&self) -> String;

    // método com implementação padrão: pode ser sobrescrito, mas não é obrigatório
    fn etiqueta(&self) -> String {
        format!("Item: {}", self.descricao())
    }
}

struct Livro {
    titulo: String,
    paginas: u32,
}

struct Filme {
    titulo: String,
    minutos: u32,
}

impl Descrevivel for Livro {
    fn descricao(&self) -> String {
        format!("{} ({} páginas)", self.titulo, self.paginas)
    }
}

impl Descrevivel for Filme {
    fn descricao(&self) -> String {
        format!("{} ({} minutos)", self.titulo, self.minutos)
    }
}
```

Agora uma função genérica pode aceitar qualquer tipo que implemente `Descrevivel`:

```rust
fn mostrar<T: Descrevivel>(item: &T) {
    println!("{}", item.etiqueta());
}

fn mostrar_impl(item: &impl Descrevivel) {
    println!("{}", item.etiqueta());
}

mostrar(&Livro { titulo: String::from("Dom Casmurro"), paginas: 256 });
mostrar_impl(&Filme { titulo: String::from("Matrix"), minutos: 136 });
```

`fn mostrar<T: Descrevivel>(item: &T)` e `fn mostrar_impl(item: &impl Descrevivel)` são equivalentes para esse caso.

Várias bounds:

```rust
fn mostrar_e_clonar<T: Descrevivel + Clone>(item: &T) -> T {
    item.clone()
}
```

Ou com `where`, que fica melhor quando há muitas bounds:

```rust
fn processar<T>(item: &T)
where
    T: Descrevivel + Clone,
{
    // ...
}
```

## 3. Traits da biblioteca padrão

Você já usa traits o tempo todo, às vezes sem perceber:

- `Debug`: permite imprimir com `{:?}` (normalmente via `#[derive(Debug)]`)
- `Clone`: permite `.clone()`
- `PartialEq`: permite comparar com `==`
- `Display`: permite imprimir com `{}`

Exemplo implementando `Display` na mão:

```rust
use std::fmt;

impl fmt::Display for Livro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({} páginas)", self.titulo, self.paginas)
    }
}
```

Depois disso:

```rust
let livro = Livro { titulo: String::from("Dom Casmurro"), paginas: 256 };
println!("{livro}"); // usa Display
```

`From` também é uma trait muito usada para conversões:

```rust
impl From<&str> for Livro {
    fn from(titulo: &str) -> Self {
        Livro {
            titulo: titulo.to_string(),
            paginas: 0,
        }
    }
}

let livro: Livro = "Dom Casmurro".into(); // usa From automaticamente
```

## 4. Lifetimes — referências válidas

Lifetime é o tempo durante o qual uma referência é válida. Na maioria das vezes o compilador infere tudo sozinho. Só precisamos anotar quando ele precisa de ajuda para relacionar referências.

### Função que devolve referência

```rust
fn maior_titulo<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
```

Leitura da assinatura: `'a` é um rótulo que diz “as duas entradas e a saída compartilham um tempo de vida válido”. O retorno será um pedaço de `a` ou de `b`, então ele não pode viver mais do que os dois.

O `'a` não muda o tempo de vida em si: quem decide é quem chama a função. A anotação só deixa claro para o compilador qual é a relação.

### Struct guardando referência

Se um struct guarda uma referência, ele também precisa de lifetime:

```rust
struct Trecho<'a> {
    titulo: &'a str,
    pagina: u32,
}

fn criar_trecho<'a>(titulo: &'a str, pagina: u32) -> Trecho<'a> {
    Trecho { titulo, pagina }
}
```

O `Trecho` só pode existir enquanto a `str` original existir.

### O erro clássico: devolver referência para valor local

```rust
fn criar_texto() -> &str {
    let texto = String::from("oi");
    &texto // ERRO: texto é liberado no fim da função
}
```

O compilador impede isso porque `&texto` apontaria para memória que deixa de existir. Soluções:

- devolver a `String` dona: `fn criar_texto() -> String`;
- devolver uma referência recebida como parâmetro;
- devolver `&'static str` se for literal.

### Quando não precisa anotar

```rust
fn tamanho(texto: &str) -> usize { // sem lifetime explícito
    texto.len()
}

impl Livro {
    fn titulo(&self) -> &str { // retorno ligado a self por elision
        &self.titulo
    }
}
```

As regras de elision cobrem a maioria dos casos. Você só vai anotar quando houver mais de uma referência de entrada e a saída precisar dizer de qual delas depende.

## 5. Juntando tudo

```rust
trait Pontuavel {
    fn pontos(&self) -> u32;
}

fn maior_pontuacao<T: Pontuavel>(itens: &[T]) -> Option<u32> {
    itens.iter().map(|item| item.pontos()).max()
}

fn trecho_mais_longo<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
```

- `T: Pontuavel` é trait bound.
- `&[T]` é um slice genérico.
- `.iter().map(...).max()` usa iterator + closure da aula 06.
- `'a` liga as referências de entrada e saída.

## Checklist

- [ ] Sei escrever uma função genérica com `T` e uma trait bound.
- [ ] Sei definir uma trait, implementá-la para um struct e usar método padrão.
- [ ] Sei a diferença entre `Debug` e `Display`.
- [ ] Entendo para que serve `<'a>` em uma função que devolve referência.
- [ ] Entendo por que um struct com referência precisa de lifetime.
- [ ] Sei que não posso devolver referência para uma variável local.
