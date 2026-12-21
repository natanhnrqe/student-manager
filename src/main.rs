use std::collections::HashMap;
use std::io;

fn main() {

//     let mut nome = String::new();
//     let mut entrada_idade = String::new();
//     let mut entrada_media = String::new();
//
//     println!("Digite seu nome: ");
//
//     io::stdin().read_line(&mut nome).unwrap();
//
//     let nome_limpo = nome.trim();
//
//     println!("Digite sua idade: ");
//
//     io::stdin().read_line(&mut entrada_idade).unwrap();
//
//     let idade: u32 = entrada_idade.trim().parse().unwrap();
//
//     println!("Digite a sua Media: ");
//
//     io::stdin().read_line(&mut entrada_media).unwrap();
//
//     let media: f64 = entrada_media.trim().parse().unwrap();
//
//     let situacao = if media >= 7.0 {
//         "Aprovado"
//     } else if media >= 5.0 {
//         "Recuperacao"
//     } else {
//         "Reprovado"
//     };
//
//     println!("Seu nome: {nome_limpo}
// Sua Idade: {idade}
// Sua Media: {media:.2}
// Situacao: {situacao}");

//     loop {
//         println!("
// ===Student Manger===
//
// 1 - Cadastro de Alunos
// 2 - Sair"
//         );
//
//         let mut opcao = String::new();
//
//         io::stdin().read_line(&mut opcao).unwrap();
//
//         let opcao = opcao.trim();
//
//         if opcao == "1" { println!("Inciando Cadastro...") } else if opcao == "2" {
//             println!("Encerrando Programa...");
//             break
//         } else { println!("Opcao Invalida") }
//     }

         let mut notas = vec![8.0, 7.5, 9.0, 6.5];

        println!("{}", notas[0]);

        notas.push(9.0);
        notas.remove(1);

        println!("{notas:?}");

        let mut estoque: HashMap<String,u32> = HashMap::new();

        estoque.insert(String::from("Teclado"), 34);

        for (prod, quant) in &estoque {
            println!("{prod}: {quant}")
        }

}


