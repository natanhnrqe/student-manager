//! Exercícios rápidos: traits, generics e lifetimes
//!
//! Revisão com contexto diferente da aula (campeonato de jogos).
//! Rode com:
//! `cargo test --bin revisao_07_traits_generics`
//!
//! Implemente as funções marcadas com `todo!()`. Os testes no fim do arquivo
//! mostram o comportamento esperado.

#![allow(dead_code, unused_variables)]

trait Pontuavel {
    fn pontos(&self) -> u32;

    /// Método padrão: já vem implementado para quem implementar `pontos`.
    /// Retorna true se a pontuação for maior ou igual a 100.
    fn eh_destaque(&self) -> bool {
        self.pontos() >= 100
    }
}

#[derive(Debug)]
struct Jogador {
    nome: String,
    pontuacao: u32,
}

/// Implemente `Pontuavel` para `Jogador`.
/// Você só precisa implementar `pontos`; `eh_destaque` já vem da trait.
impl Pontuavel for Jogador {
    fn pontos(&self) -> u32 {
        todo!("retorne self.pontuacao")
    }
}

/// Retorne a maior pontuação entre os itens, ou None se a lista estiver vazia.
/// Use iterator + `max` (ou um laço, se preferir).
fn maior_pontuacao<T: Pontuavel>(itens: &[T]) -> Option<u32> {
    todo!("use iter, map e max")
}

/// Retorne o maior dos dois valores.
/// Funciona para qualquer tipo que possa ser comparado com `>=`.
fn maior_valor<T: PartialOrd>(a: T, b: T) -> T {
    todo!("use if a >= b")
}

/// Retorne a referência para o texto mais longo.
/// Em caso de empate, retorne `a`.
/// O retorno é emprestado de `a` ou `b` (não crie String nova).
fn apelido_mais_longo<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!("compare len e devolva a referência")
}

#[derive(Debug, PartialEq)]
struct Destaque<'a> {
    titulo: &'a str,
    pontos: u32,
}

/// Crie um `Destaque` usando o nome emprestado, sem criar String nova.
fn criar_destaque<'a>(nome: &'a str, pontos: u32) -> Destaque<'a> {
    todo!("construa Destaque com titulo: nome")
}

fn main() {
    println!("Rode: cargo test --bin revisao_07_traits_generics");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn implementa_trait_pontuavel() {
        let ana = Jogador {
            nome: String::from("Ana"),
            pontuacao: 120,
        };
        let bia = Jogador {
            nome: String::from("Bia"),
            pontuacao: 80,
        };

        assert_eq!(ana.pontos(), 120);
        assert!(ana.eh_destaque());
        assert_eq!(bia.pontos(), 80);
        assert!(!bia.eh_destaque());
    }

    #[test]
    fn calcula_maior_pontuacao_generica() {
        let jogadores = vec![
            Jogador {
                nome: String::from("Ana"),
                pontuacao: 80,
            },
            Jogador {
                nome: String::from("Bruno"),
                pontuacao: 120,
            },
            Jogador {
                nome: String::from("Carla"),
                pontuacao: 95,
            },
        ];
        assert_eq!(maior_pontuacao(&jogadores), Some(120));

        let vazio: Vec<Jogador> = vec![];
        assert_eq!(maior_pontuacao(&vazio), None);

        struct Equipe {
            total: u32,
        }

        impl Pontuavel for Equipe {
            fn pontos(&self) -> u32 {
                self.total
            }
        }

        let equipes = vec![Equipe { total: 200 }, Equipe { total: 350 }];
        assert_eq!(maior_pontuacao(&equipes), Some(350));
    }

    #[test]
    fn encontra_maior_valor_para_varios_tipos() {
        assert_eq!(maior_valor(10, 4), 10);
        assert_eq!(maior_valor(-3, -8), -3);
        assert_eq!(maior_valor(7, 7), 7);
        assert_eq!(maior_valor(2.5, 7.1), 7.1);
        assert_eq!(maior_valor("banana", "abacaxi"), "banana");
    }

    #[test]
    fn escolhe_apelido_mais_longo_sem_criar_string() {
        assert_eq!(apelido_mais_longo("ana", "bruno"), "bruno");
        assert_eq!(apelido_mais_longo("carla", "bia"), "carla");
        assert_eq!(apelido_mais_longo("", "x"), "x");
        assert_eq!(apelido_mais_longo("sol", "mar"), "sol");
        assert_eq!(apelido_mais_longo("", ""), "");
    }

    #[test]
    fn cria_destaque_emprestado() {
        let nome = String::from("Ana");
        let destaque = criar_destaque(&nome, 150);

        assert_eq!(
            destaque,
            Destaque {
                titulo: "Ana",
                pontos: 150
            }
        );
        assert_eq!(nome, "Ana");
    }
}
