# 3. Structs, métodos e coleções

## Structs

```rust
#[derive(Debug, Clone, PartialEq)]
struct Produto {
    nome: String,
    preco: f64,
    quantidade: u32,
}

let p = Produto {
    nome: String::from("Teclado"),
    preco: 120.0,
    quantidade: 3,
};
```

Quando a variável tem o mesmo nome do campo, pode usar atalho:

```rust
let nome = String::from("Mouse");
let p = Produto { nome, preco: 50.0, quantidade: 2 };
```

`#[derive(...)]` gera implementações prontas:

- `Debug` permite imprimir com `{:?}`;
- `Clone` permite usar `.clone()`;
- `PartialEq` permite comparar com `==`.

## `impl`, métodos e funções associadas

```rust
impl Produto {
    // função associada: não recebe self; chama com Produto::new(...)
    fn new(nome: &str, preco: f64, quantidade: u32) -> Self {
        Self {
            nome: nome.to_string(),
            preco,
            quantidade,
        }
    }

    // método de leitura: recebe &self
    fn valor_total(&self) -> f64 {
        self.preco * self.quantidade as f64
    }

    fn is_disponivel(&self) -> bool {
        self.quantidade > 0
    }

    // método que modifica: recebe &mut self
    fn atualizar_quantidade(&mut self, nova_quantidade: u32) {
        self.quantidade = nova_quantidade;
    }
}
```

- `Self` é um apelido para o tipo dentro do `impl` (`Produto`).
- `&self` empresta o struct para leitura.
- `&mut self` empresta para modificação; a variável também precisa ser `mut`.
- `self` puro consome o struct (use com cuidado).

## `Vec<T>`

```rust
let mut notas = vec![8.0, 7.5, 9.0];

notas.push(6.5);
notas.remove(0); // remove pelo índice e desloca os demais

println!("{}", notas.len());
println!("{}", notas[0]);       // panics se o índice não existir
println!("{:?}", notas.get(99)); // Option<&f64>: None se não existir
```

`get` devolve `Option`, o que já é uma ponte para o próximo módulo.

## `HashMap<K, V>`

```rust
use std::collections::HashMap;

let mut estoque: HashMap<String, u32> = HashMap::new();

estoque.insert(String::from("Teclado"), 34);
estoque.insert(String::from("Mouse"), 12);

let qtd = estoque.get("Teclado"); // Option<&u32>
let existe = estoque.contains_key("Mouse"); // bool
estoque.remove("Mouse"); // remove e devolve Option<u32>

for (produto, quantidade) in &estoque {
    println!("{produto}: {quantidade}");
}
```

Detalhes:

- `get` devolve `Option<&V>`, então você precisa tratar o caso de não existir.
- `insert` devolve `Option<V>`: o valor antigo, se já existia uma chave igual.
- A ordem de iteração de um `HashMap` não é garantida.
- Para contar ocorrências, o padrão é usar `entry`:

```rust
let mut contagem: HashMap<String, usize> = HashMap::new();

for palavra in texto.split_whitespace() {
    *contagem.entry(palavra.to_string()).or_insert(0) += 1;
}
```

`or_insert(0)` devolve uma referência mutável para o contador (o `*` acessa o valor para incrementar).

## Coleções e ownership

```rust
let mut produtos = vec![
    Produto::new("Teclado", 120.0, 3),
    Produto::new("Mouse", 50.0, 0),
];

for p in &produtos {
    println!("{}", p.is_disponivel());
}

for p in &mut produtos {
    p.atualizar_quantidade(10);
}

for p in produtos {
    println!("{:?}", p); // aqui `produtos` foi consumido
}
```

Funções que só leem uma lista devem receber `&[T]` (slice), que aceita tanto `Vec<T>` quanto array:

```rust
fn soma_quantidades(produtos: &[Produto]) -> u32 {
    let mut total = 0;
    for p in produtos {
        total += p.quantidade;
    }
    total
}
```

## Checklist

- [ ] Sei criar struct, acessar campos e implementar métodos.
- [ ] Sei a diferença entre `Produto::new` e `produto.valor_total`.
- [ ] Sei quando usar `&self` e quando usar `&mut self`.
- [ ] Sei usar `Vec`: `push`, `remove`, `len`, `get`, iteração.
- [ ] Sei usar `HashMap`: `insert`, `get`, iteração e `entry`.
- [ ] Sei que iterar direto em `vec` consome, enquanto `&vec` empresta.
