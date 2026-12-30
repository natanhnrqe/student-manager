//! Exercícios rápidos: Result e tratamento de erros
//!
//! Rode com:
//! `cargo test --bin revisao_05_result_erros`
//!
//! Implemente as funções marcadas com `todo!()`. Os testes no fim do arquivo
//! mostram o comportamento esperado.

#![allow(dead_code, unused_variables)]

use std::collections::HashMap;

/// Retorne Ok(a / b) se `b` for diferente de zero.
/// Caso contrário, retorne Err com a mensagem "divisão por zero".
fn dividir(a: f64, b: f64) -> Result<f64, String> {
    if b != 0.0 {
        Ok(a / b)
    } else {
        Err("divisão por zero".to_string())
    }
}

#[derive(Debug, PartialEq, Eq)]
enum ErroIdade {
    Vazia,
    NaoEhNumero,
}

/// Converta o texto para u32:
/// - faça trim;
/// - se ficar vazio, retorne Err(ErroIdade::Vazia);
/// - se o parse falhar, retorne Err(ErroIdade::NaoEhNumero);
/// - se der certo, retorne Ok(idade).
fn parse_idade(entrada: &str) -> Result<u32, ErroIdade> {
    let texto = entrada.trim();

    if texto.is_empty() {
        return Err(ErroIdade::Vazia);
    }

    match texto.parse::<u32>() {
        Ok(cov) => Ok(cov),
        Err(_) => Err(ErroIdade::NaoEhNumero),
    }
}

/// Some dois textos numéricos usando o operador `?`.
/// Dica: faça trim e parse::<u32>() em cada um, use `?` e depois Ok(a + b).
fn somar_textos(a: &str, b: &str) -> Result<u32, std::num::ParseIntError> {
    let a = a.trim().parse::<u32>()?;
    let b = b.trim().parse::<u32>()?;
    Ok(a + b)
}

/// Busque a nota de um aluno pelo nome.
/// - Se existir, retorne Ok(nota).
/// - Se não existir, retorne Err("aluno não encontrado").
fn buscar_nota(alunos: &HashMap<String, f64>, nome: &str) -> Result<f64, String> {
    match alunos.get(nome) {
        Some(alu) => Ok(*alu),
        None => Err("aluno não encontrado".to_string()),
    }
}

/// Valide uma nota que pode ou não existir:
/// - None -> Err("nota ausente")
/// - Some(n) com 0.0 <= n <= 10.0 -> Ok(n)
/// - Some(n) fora desse intervalo -> Err("nota fora do intervalo")
fn validar_nota(nota: Option<f64>) -> Result<f64, String> {
    match nota {
        None => Err("nota ausente".to_string()),
        Some(nt) if 0.0 <= nt && nt <= 10.0 => Ok(nt),
        Some(nt) => Err("nota fora do intervalo".to_string()),
    }
}

fn main() {
    println!("Rode: cargo test --bin revisao_05_result_erros");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divide_ou_retorna_erro() {
        assert_eq!(dividir(10.0, 2.0), Ok(5.0));
        assert_eq!(dividir(10.0, 0.0), Err(String::from("divisão por zero")));
    }

    #[test]
    fn faz_parse_com_erro_customizado() {
        assert_eq!(parse_idade(" 20 "), Ok(20));
        assert_eq!(parse_idade(""), Err(ErroIdade::Vazia));
        assert_eq!(parse_idade("   "), Err(ErroIdade::Vazia));
        assert_eq!(parse_idade("abc"), Err(ErroIdade::NaoEhNumero));
        assert_eq!(parse_idade("-1"), Err(ErroIdade::NaoEhNumero));
    }

    #[test]
    fn soma_textos_com_operador_interrogacao() {
        assert_eq!(somar_textos(" 10 ", "20"), Ok(30));
        assert!(somar_textos("10", "abc").is_err());
        assert!(somar_textos("", "2").is_err());
    }

    #[test]
    fn busca_nota_ou_retorna_erro() {
        let mut alunos = HashMap::new();
        alunos.insert(String::from("Natan"), 8.5);

        assert_eq!(buscar_nota(&alunos, "Natan"), Ok(8.5));
        assert_eq!(
            buscar_nota(&alunos, "Maria"),
            Err(String::from("aluno não encontrado"))
        );
    }

    #[test]
    fn valida_nota_com_option_e_result() {
        assert_eq!(validar_nota(Some(8.5)), Ok(8.5));
        assert_eq!(validar_nota(Some(0.0)), Ok(0.0));
        assert_eq!(validar_nota(Some(10.0)), Ok(10.0));
        assert_eq!(
            validar_nota(Some(-1.0)),
            Err(String::from("nota fora do intervalo"))
        );
        assert_eq!(
            validar_nota(Some(11.0)),
            Err(String::from("nota fora do intervalo"))
        );
        assert_eq!(validar_nota(None), Err(String::from("nota ausente")));
    }
}
