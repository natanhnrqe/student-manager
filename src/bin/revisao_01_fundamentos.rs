//! Exercícios rápidos: fundamentos
//!
//! Rode com:
//! `cargo test --bin revisao_01_fundamentos`
//!
//! Implemente as funções marcadas com `todo!()`. Os testes no fim do arquivo
//! mostram o comportamento esperado.

#![allow(dead_code, unused_variables)]

/// Retorne "Aprovado" se `nota >= 7.0`, "Recuperacao" se `nota >= 5.0`,
/// e "Reprovado" caso contrário.
fn classificar_nota(nota: f64) -> &'static str {
    if nota >= 7.0 {
        "Aprovado"
    } else if nota >= 5.0 {
        "Recuperacao"
    } else {
        "Reprovado"
    }
}

/// Some os números pares de 1 até `limite` (inclusive).
/// Ex.: somar_pares(10) == 2 + 4 + 6 + 8 + 10 == 30.
fn somar_pares(limite: u32) -> u32 {
    let mut soma = 0;

    for numero in 1..=limite {
        if numero % 2 == 0 {
            soma += numero;
        }
    }

    soma
}

/// Retorne a contagem de palavras separadas por espaço.
/// Espaços extras no começo, no meio ou no fim não devem contar.
fn contar_palavras(texto: &str) -> usize {
    texto.split_whitespace().count()
}

/// Classifica um único número para o FizzBuzz.
fn fizzbuzz_numero(numero: u32) -> String {
    if numero % 3 == 0 && numero % 5 == 0 {
        String::from("FizzBuzz")
    } else if numero % 3 == 0 {
        String::from("Fizz")
    } else if numero % 5 == 0 {
        String::from("Buzz")
    } else {
        numero.to_string()
    }
}

/// Para cada número de 1 até `n` (inclusive):
/// - múltiplo de 3 e 5 -> "FizzBuzz"
/// - múltiplo de 3 -> "Fizz"
/// - múltiplo de 5 -> "Buzz"
/// - caso contrário -> o próprio número em string
/// Junte tudo com um espaço, sem espaço sobrando no final.
/// Para n == 0, retorne uma string vazia.
fn fizzbuzz(n: u32) -> String {
    let mut partes: Vec<String> = Vec::new();

    for numero in 1..=n {
        partes.push(fizzbuzz_numero(numero));
    }

    partes.join(" ")
}

/// Faça trim e converta o texto para u32.
/// Retorne o Result do parse (não use unwrap).
fn parse_idade(entrada: &str) -> Result<u32, std::num::ParseIntError> {
    entrada.trim().parse::<u32>()
}

fn main() {
    println!("Rode: cargo test --bin revisao_01_fundamentos");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifica_notas() {
        assert_eq!(classificar_nota(8.0), "Aprovado");
        assert_eq!(classificar_nota(7.0), "Aprovado");
        assert_eq!(classificar_nota(6.9), "Recuperacao");
        assert_eq!(classificar_nota(5.0), "Recuperacao");
        assert_eq!(classificar_nota(4.9), "Reprovado");
    }

    #[test]
    fn soma_pares_ate_o_limite() {
        assert_eq!(somar_pares(0), 0);
        assert_eq!(somar_pares(1), 0);
        assert_eq!(somar_pares(5), 6);
        assert_eq!(somar_pares(10), 30);
    }

    #[test]
    fn conta_palavras_ignorando_espacos_extras() {
        assert_eq!(contar_palavras("  olá   mundo  "), 2);
        assert_eq!(contar_palavras(""), 0);
        assert_eq!(contar_palavras("rust"), 1);
    }

    #[test]
    fn fizzbuzz_basico() {
        assert_eq!(fizzbuzz(0), "");
        assert_eq!(fizzbuzz(5), "1 2 Fizz 4 Buzz");
        assert_eq!(fizzbuzz(15).split_whitespace().last(), Some("FizzBuzz"));
        assert_eq!(fizzbuzz(15).split_whitespace().count(), 15);
    }

    #[test]
    fn faz_parse_da_idade_com_trim() {
        assert_eq!(parse_idade(" 20 ").unwrap(), 20);
        assert!(parse_idade("abc").is_err());
        assert!(parse_idade("-1").is_err());
        assert!(parse_idade("").is_err());
    }
}
