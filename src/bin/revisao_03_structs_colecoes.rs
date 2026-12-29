//! Exercícios rápidos: structs, métodos e coleções
//!
//! Rode com:
//! `cargo test --bin revisao_03_structs_colecoes`
//!
//! Implemente as funções marcadas com `todo!()`. Os testes no fim do arquivo
//! mostram o comportamento esperado.

#![allow(dead_code, unused_variables)]

use std::collections::HashMap;

#[derive(Debug)]
struct Produto {
    nome: String,
    preco: f64,
    quantidade: u32,
}

impl Produto {
    /// Crie um Produto. Converta `nome` para String.
    fn new(nome: &str, preco: f64, quantidade: u32) -> Self {
        Self {
            nome: nome.to_string(),
            preco,
            quantidade,
        }
    }

    /// Preço total em estoque: preco * quantidade.
    fn valor_total(&self) -> f64 {
        self.preco * self.quantidade as f64
    }

    /// true se ainda houver quantidade em estoque.
    fn is_disponivel(&self) -> bool {
        self.quantidade > 0
    }

    /// Atualize a quantidade em estoque.
    fn atualizar_quantidade(&mut self, nova_quantidade: u32) {
        self.quantidade = nova_quantidade;
    }
}

/// Média das notas. Se o slice estiver vazio, retorne 0.0.
fn media_notas(notas: &[f64]) -> f64 {
    if notas.is_empty() {
        return 0.0;
    }

    let mut soma = 0.0;
    for nota in notas {
        soma += *nota;
    }

    soma / notas.len() as f64
}

/// Conte quantas vezes cada palavra aparece no texto (palavras separadas por
/// espaços, ignorando espaços extras).
/// Retorne um HashMap palavra -> contador.
fn contar_frequencia(texto: &str) -> HashMap<String, usize> {
    let mut contagem: HashMap<String, usize> = HashMap::new();

    for palavra in texto.split_whitespace() {
        *contagem.entry(palavra.to_string()).or_insert(0) += 1;
    }

    contagem
}

/// Some o valor_total de todos os produtos, sem consumir o Vec.
fn valor_estoque(produtos: &[Produto]) -> f64 {
    let mut total = 0.0;

    for produto in produtos {
        total += produto.valor_total();
    }

    total
}

fn main() {
    println!("Rode: cargo test --bin revisao_03_structs_colecoes");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn produto_exemplo() -> Produto {
        Produto::new("Teclado", 100.0, 2)
    }

    #[test]
    fn cria_produto_com_new() {
        let p = produto_exemplo();
        assert_eq!(p.nome, "Teclado");
        assert_eq!(p.preco, 100.0);
        assert_eq!(p.quantidade, 2);
    }

    #[test]
    fn calcula_valor_total_e_disponibilidade() {
        let p = produto_exemplo();
        assert_eq!(p.valor_total(), 200.0);
        assert!(p.is_disponivel());

        let sem_estoque = Produto::new("Mouse", 50.0, 0);
        assert_eq!(sem_estoque.valor_total(), 0.0);
        assert!(!sem_estoque.is_disponivel());
    }

    #[test]
    fn atualiza_quantidade_com_borrow_mutavel() {
        let mut p = Produto::new("Mouse", 50.0, 0);

        assert!(!p.is_disponivel());
        p.atualizar_quantidade(7);
        assert_eq!(p.quantidade, 7);
        assert!(p.is_disponivel());
    }

    #[test]
    fn calcula_media_das_notas() {
        assert_eq!(media_notas(&[8.0, 7.0, 9.0]), 8.0);
        assert_eq!(media_notas(&[5.0]), 5.0);
        assert_eq!(media_notas(&[]), 0.0);
    }

    #[test]
    fn conta_frequencia_de_palavras() {
        let mut esperado = HashMap::new();
        esperado.insert(String::from("a"), 2);
        esperado.insert(String::from("b"), 1);

        assert_eq!(contar_frequencia("a b a"), esperado);
        assert!(contar_frequencia("   ").is_empty());
    }

    #[test]
    fn soma_valor_do_estoque_sem_consumir() {
        let produtos = vec![
            Produto::new("Teclado", 100.0, 2),
            Produto::new("Mouse", 50.0, 3),
        ];

        assert_eq!(valor_estoque(&produtos), 350.0);
        assert_eq!(produtos.len(), 2);

        let vazio: Vec<Produto> = vec![];
        assert_eq!(valor_estoque(&vazio), 0.0);
    }
}
