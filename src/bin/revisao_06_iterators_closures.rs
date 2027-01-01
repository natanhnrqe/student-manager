//! Exercícios rápidos: iterators, closures e combinators
//!
//! Revisão com contexto diferente da aula (cafeteria/pedidos).
//! Rode com:
//! `cargo test --bin revisao_06_iterators_closures`
//!
//! Implemente as funções marcadas com `todo!()`. Os testes no fim do arquivo
//! mostram o comportamento esperado.

#![allow(dead_code, unused_variables)]

#[derive(Debug)]
struct Pedido {
    cliente: String,
    valor: f64,
    entregue: bool,
}

/// Retorne os nomes dos clientes na ordem dos pedidos.
/// Use `iter`, `map` e `collect` (precisa clonar o nome para criar String dona).
fn nomes_dos_clientes(pedidos: &[Pedido]) -> Vec<String> {
    let clientes = pedidos.iter().map(|n| n.cliente.clone()).collect();
    clientes
}

/// Conte quantos pedidos têm valor estritamente maior que `minimo`.
fn contar_acima_de(pedidos: &[Pedido], minimo: f64) -> usize {
    let ui: usize = pedidos.iter().filter(|c| c.valor > minimo).count();
    ui
}

/// Some o valor somente dos pedidos já entregues.
/// Se não houver pedidos entregues, retorne 0.0.
fn total_entregues(pedidos: &[Pedido]) -> f64 {
    pedidos.iter().filter(|e| e.entregue).map(|p| p.valor).sum()
}

/// Retorne o nome do primeiro cliente com pedido ainda não entregue.
/// Se todos estiverem entregues (ou a lista estiver vazia), retorne None.
fn primeiro_cliente_pendente(pedidos: &[Pedido]) -> Option<String> {
    let a = pedidos
        .iter()
        .find(|&p| !p.entregue)
        .map(|c| c.cliente.clone());
    a
}

/// Retorne `(quantidade_de_pedidos, valor_total)` usando `fold`.
/// Para lista vazia, retorne `(0, 0.0)`.
fn total_e_quantidade(pedidos: &[Pedido]) -> (usize, f64) {
    pedidos
        .iter()
        .fold((0usize, 0.0), |(quantidade, total), pedido| {
            (quantidade + 1, total + pedido.valor)
        })
}

/// Faça trim, converta para i32 e dobre o valor.
/// Use `.parse::<i32>()` e `.map(...)`; não use unwrap.
fn parse_e_dobrar(texto: &str) -> Result<i32, std::num::ParseIntError> {
    let limpo = texto.trim();
    limpo.parse::<i32>().map(|n| n * 2)
}

fn main() {
    println!("Rode: cargo test --bin revisao_06_iterators_closures");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pedidos_exemplo() -> Vec<Pedido> {
        vec![
            Pedido {
                cliente: String::from("Ana"),
                valor: 30.0,
                entregue: true,
            },
            Pedido {
                cliente: String::from("Bruno"),
                valor: 80.0,
                entregue: false,
            },
            Pedido {
                cliente: String::from("Carla"),
                valor: 50.0,
                entregue: true,
            },
        ]
    }

    #[test]
    fn lista_nomes_dos_clientes() {
        let pedidos = pedidos_exemplo();
        assert_eq!(
            nomes_dos_clientes(&pedidos),
            vec![
                String::from("Ana"),
                String::from("Bruno"),
                String::from("Carla")
            ]
        );
        assert!(nomes_dos_clientes(&[]).is_empty());
    }

    #[test]
    fn conta_pedidos_acima_do_minimo() {
        let pedidos = pedidos_exemplo();
        assert_eq!(contar_acima_de(&pedidos, 40.0), 2);
        assert_eq!(contar_acima_de(&pedidos, 80.0), 0);
        assert_eq!(contar_acima_de(&pedidos, 100.0), 0);
    }

    #[test]
    fn soma_somente_entregues() {
        let pedidos = pedidos_exemplo();
        assert_eq!(total_entregues(&pedidos), 80.0);
        assert_eq!(total_entregues(&[]), 0.0);
    }

    #[test]
    fn encontra_primeiro_cliente_pendente() {
        let pedidos = pedidos_exemplo();
        assert_eq!(
            primeiro_cliente_pendente(&pedidos),
            Some(String::from("Bruno"))
        );

        let todos_entregues = vec![Pedido {
            cliente: String::from("Ana"),
            valor: 30.0,
            entregue: true,
        }];
        assert_eq!(primeiro_cliente_pendente(&todos_entregues), None);
        assert_eq!(primeiro_cliente_pendente(&[]), None);
    }

    #[test]
    fn calcula_total_e_quantidade_com_fold() {
        let pedidos = pedidos_exemplo();
        assert_eq!(total_e_quantidade(&pedidos), (3, 160.0));
        assert_eq!(total_e_quantidade(&[]), (0, 0.0));
    }

    #[test]
    fn faz_parse_e_dobra_com_map() {
        assert_eq!(parse_e_dobrar(" 21 "), Ok(42));
        assert_eq!(parse_e_dobrar("-4"), Ok(-8));
        assert!(parse_e_dobrar("abc").is_err());
        assert!(parse_e_dobrar("").is_err());
    }
}
