//! Exercícios rápidos: enums, Option e pattern matching
//!
//! Rode com:
//! `cargo test --bin revisao_04_option_match`
//!
//! Implemente as funções marcadas com `todo!()`. Os testes no fim do arquivo
//! mostram o comportamento esperado.

#![allow(dead_code, unused_variables)]

use std::collections::HashMap;

use crate::Situacao::{Aprovado, Recuperacao, Reprovado, SemNota};

#[derive(Debug, PartialEq, Eq)]
enum Situacao {
    Aprovado,
    Recuperacao,
    Reprovado,
    SemNota,
}

/// Busque a nota de um aluno pelo nome.
/// Retorne Some(nota) se existir e None se não existir.
/// Dica: HashMap::get devolve Option<&f64>; use `.copied()`.
fn buscar_nota(alunos: &HashMap<String, f64>, nome: &str) -> Option<f64> {
    alunos.get(nome).copied()
}

/// Retorne o primeiro número par do slice, se existir.
fn primeiro_par(valores: &[i32]) -> Option<i32> {
    for val in valores {
        if *val % 2 == 0 {
            return Some(*val);
        }
    }
    None
}

/// Retorne Some(a / b) se `b` não for zero; caso contrário, None.
fn dividir_seguro(a: f64, b: f64) -> Option<f64> {
    if b != 0.0 { Some(a / b) } else { None }
}

/// Classifique a nota usando `match` em Option, com guardas:
/// - None -> SemNota
/// - Some(n) com n >= 7.0 -> Aprovado
/// - Some(n) com n >= 5.0 -> Recuperacao
/// - qualquer outro Some -> Reprovado
fn situacao(nota: Option<f64>) -> Situacao {
    match nota {
        Some(n) if n >= 7.0 => Aprovado,
        Some(n) if n >= 5.0 => Recuperacao,
        Some(_) => Reprovado,
        None => SemNota,
    }
}

#[derive(Debug, PartialEq)]
enum Forma {
    Circulo(f64),
    Retangulo { largura: f64, altura: f64 },
}

/// Calcule a área da forma usando `match`.
/// Círculo: PI * raio * raio (use std::f64::consts::PI)
/// Retângulo: largura * altura
fn area(forma: &Forma) -> f64 {
    match forma {
        Forma::Circulo(raio) => std::f64::consts::PI * raio * raio,
        Forma::Retangulo { largura, altura } => largura * altura,
    }
}

/// Retorne o valor dentro de Some, ou 0 se for None.
/// Resolva usando `if let`.
fn valor_ou_zero(valor: Option<i32>) -> i32 {
    if let Some(n) = valor { n } else { 0 }
}

fn main() {
    println!("Rode: cargo test --bin revisao_04_option_match");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busca_nota_existente_e_inexistente() {
        let mut alunos = HashMap::new();
        alunos.insert(String::from("Natan"), 8.5);

        assert_eq!(buscar_nota(&alunos, "Natan"), Some(8.5));
        assert_eq!(buscar_nota(&alunos, "Maria"), None);
    }

    #[test]
    fn encontra_primeiro_par() {
        assert_eq!(primeiro_par(&[1, 3, 4, 6]), Some(4));
        assert_eq!(primeiro_par(&[1, 3, 5]), None);
        assert_eq!(primeiro_par(&[]), None);
    }

    #[test]
    fn divide_com_seguranca() {
        assert_eq!(dividir_seguro(10.0, 2.0), Some(5.0));
        assert_eq!(dividir_seguro(10.0, 0.0), None);
    }

    #[test]
    fn classifica_situacao_com_match() {
        assert_eq!(situacao(Some(8.0)), Situacao::Aprovado);
        assert_eq!(situacao(Some(7.0)), Situacao::Aprovado);
        assert_eq!(situacao(Some(6.0)), Situacao::Recuperacao);
        assert_eq!(situacao(Some(5.0)), Situacao::Recuperacao);
        assert_eq!(situacao(Some(4.9)), Situacao::Reprovado);
        assert_eq!(situacao(None), Situacao::SemNota);
    }

    #[test]
    fn calcula_area_de_formas() {
        let circulo = Forma::Circulo(2.0);
        let retangulo = Forma::Retangulo {
            largura: 3.0,
            altura: 4.0,
        };

        assert!((area(&circulo) - std::f64::consts::PI * 4.0).abs() < 1e-9);
        assert_eq!(area(&retangulo), 12.0);
    }

    #[test]
    fn usa_if_let_para_valor_padrao() {
        assert_eq!(valor_ou_zero(Some(42)), 42);
        assert_eq!(valor_ou_zero(None), 0);
    }
}
