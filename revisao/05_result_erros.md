# 5. `Result` e tratamento de erros

Até agora você já viu `Result` aparecendo em `parse()` e `read_line()`, mas sem parar para estudar o tipo. Neste módulo a ideia é entender por que ele existe e como tratar erros sem `unwrap()`.

## Por que `Result` existe?

Em Rust não existe exceção como em outras linguagens. Uma operação que pode falhar devolve um valor do tipo `Result`:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

- `Ok(valor)` significa que deu certo e o resultado é `valor`.
- `Err(erro)` significa que falhou e `erro` explica o motivo.

`Result` é um enum como `Option`, então também usamos `match` e `if let`.

## `Option` x `Result`

| Tipo | Pergunta que responde |
|---|---|
| `Option<T>` | Pode existir um valor ou não (`Some`/`None`) |
| `Result<T, E>` | Deu certo (`Ok`) ou falhou com um motivo (`Err`) |

Exemplos do dia a dia:

```rust
let numero: Result<u32, _> = "20".parse::<u32>();
let linha: Result<usize, _> = std::io::stdin().read_line(&mut texto);
```

`parse()` falha quando o texto não é um número; `read_line()` falha quando não consegue ler a entrada.

## Tratando com `match`

```rust
match "20".trim().parse::<u32>() {
    Ok(numero) => println!("número: {numero}"),
    Err(erro) => println!("não deu para converter: {erro}"),
}
```

Se precisar usar o valor depois, uma função pode devolver o `Result` para quem chamou decidir o que fazer:

```rust
fn parse_idade(entrada: &str) -> Result<u32, std::num::ParseIntError> {
    entrada.trim().parse::<u32>()
}
```

## `unwrap()` e `expect()`

```rust
let numero = "20".parse::<u32>().unwrap();
let numero = "20".parse::<u32>().expect("idade inválida");
```

Os dois servem para pegar o valor de `Ok`. Se vier `Err`, o programa **entra em pânico e fecha**.

Use `unwrap()` só quando você tem certeza absoluta ou em testes/protótipos. Em entrada de usuário, prefira `match`, `if let` ou o operador `?`.

## O operador `?`

Dentro de uma função que devolve `Result`, o `?` faz o seguinte:

- se o valor for `Ok(x)`, ele extrai `x` e continua;
- se for `Err(e)`, ele **retorna o erro imediatamente** para quem chamou a função.

```rust
fn somar_textos(a: &str, b: &str) -> Result<u32, std::num::ParseIntError> {
    let a = a.trim().parse::<u32>()?;
    let b = b.trim().parse::<u32>()?;
    Ok(a + b)
}
```

Detalhe importante: o tipo de erro do `?` precisa bater com o tipo de erro do retorno da função. Se precisar mudar o erro, existe `map_err` (você vai ver com calma junto com closures).

## Convertendo `Option` em `Result`

Muitas vezes temos um `Option` (por exemplo, `HashMap::get`) e queremos explicar o motivo da ausência com um `Result`:

```rust
fn buscar_nota(alunos: &HashMap<String, f64>, nome: &str) -> Result<f64, String> {
    match alunos.get(nome) {
        Some(nota) => Ok(*nota),
        None => Err(String::from("aluno não encontrado")),
    }
}
```

## Erros customizados com enum

Dá para criar nosso próprio tipo de erro usando enum:

```rust
#[derive(Debug, PartialEq, Eq)]
enum ErroIdade {
    Vazia,
    NaoEhNumero,
}

fn parse_idade(entrada: &str) -> Result<u32, ErroIdade> {
    let texto = entrada.trim();

    if texto.is_empty() {
        return Err(ErroIdade::Vazia);
    }

    match texto.parse::<u32>() {
        Ok(idade) => Ok(idade),
        Err(_) => Err(ErroIdade::NaoEhNumero),
    }
}
```

Assim quem chama consegue distinguir diferentes tipos de falha.

## Checklist

- [ ] Sei a diferença entre `Option` e `Result`.
- [ ] Sei tratar `Result` com `match` e `if let`.
- [ ] Sei por que `unwrap()` é perigoso em entrada de usuário.
- [ ] Sei usar `?` em uma função que retorna `Result`.
- [ ] Sei converter um `Option` em `Result` explicando o erro.
- [ ] Sei criar um enum simples para representar erros.
