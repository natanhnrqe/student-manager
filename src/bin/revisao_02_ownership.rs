//! Exercícios rápidos: ownership e borrowing
//!
//! Rode com:
//! `cargo test --bin revisao_02_ownership`
//!
//! Implemente as funções marcadas com `todo!()`. Os testes no fim do arquivo
//! mostram o comportamento esperado.

#![allow(dead_code, unused_variables)]

/// Retorne só o primeiro nome (antes do primeiro espaço) de `nome_completo`.
/// Se não houver espaço, retorne o texto inteiro.
/// Se estiver vazio ou só tiver espaços, retorne "".
/// A string devolvida é um pedaço emprestado de `nome_completo`.
fn primeiro_nome(nome_completo: &str) -> &str {
    match nome_completo.split_whitespace().next() {
        Some(nome) => nome,
        None => "",
    }
}

/// Acrescente um ponto final `.` ao texto, modificando a String no lugar.
fn acrescentar_ponto(texto: &mut String) {
    texto.push_str(".");
}

/// Multiplique cada valor por 2, modificando o vetor no lugar.
fn dobrar_todos(valores: &mut Vec<i32>) {
    for val in valores {
        *val *= 2;
    }
}

/// Some todos os valores do slice sem tomar posse dele.
/// O chamador deve continuar podendo usar o Vec depois da chamada.
fn soma_total(valores: &[i32]) -> i32 {
    let mut total: i32 = 0;
    for val in valores {
        total += *val;
    }
    total
}

/// Receba um texto emprestado e devolva duas Strings independentes com o
/// mesmo conteúdo. O texto original continua válido.
/// Modificar uma das cópias não pode afetar a outra.
fn duplicar_texto(texto: &str) -> (String, String) {
    let copia1 = String::from(texto);
    let copia2 = copia1.clone();
    (copia1, copia2)
}

fn main() {
    println!("Rode: cargo test --bin revisao_02_ownership");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extrai_primeiro_nome() {
        assert_eq!(primeiro_nome("Natan Silva"), "Natan");
        assert_eq!(primeiro_nome("Natan"), "Natan");
        assert_eq!(primeiro_nome("   "), "");
    }

    #[test]
    fn modifica_string_com_borrow_mutavel() {
        let mut texto = String::from("oi");
        acrescentar_ponto(&mut texto);
        assert_eq!(texto, "oi.");

        acrescentar_ponto(&mut texto);
        assert_eq!(texto, "oi..");
    }

    #[test]
    fn dobra_vetor_no_lugar() {
        let mut valores = vec![1, -2, 3];
        dobrar_todos(&mut valores);
        assert_eq!(valores, vec![2, -4, 6]);
    }

    #[test]
    fn soma_sem_tomar_posse() {
        let valores = vec![1, 2, 3, 4];
        assert_eq!(soma_total(&valores), 10);
        assert_eq!(valores, vec![1, 2, 3, 4]);

        let vazio: [i32; 0] = [];
        assert_eq!(soma_total(&vazio), 0);
    }

    #[test]
    fn duplica_texto_com_copias_independentes() {
        let original = String::from("rust");
        let (mut a, b) = duplicar_texto(&original);

        assert_eq!(a, "rust");
        assert_eq!(b, "rust");
        assert_eq!(original, "rust");

        a.push('!');
        assert_eq!(a, "rust!");
        assert_eq!(b, "rust");
    }
}
