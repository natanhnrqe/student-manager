use std::collections::HashMap;
use std::io;

#[derive(Debug)]
struct Produto {
    nome: String,
    preco: f64,
    quantidade: u32,
}

impl Produto {
    fn new(nome: String, preco: f64, quantidade: u32) -> Self {
        Self {
            nome,
            preco,
            quantidade,
        }
    }

    fn valor_total(&self) -> f64 {
        self.preco * self.quantidade as f64
    }

    fn is_ready(&self) -> bool {
        self.quantidade > 0
    }

    fn update_quantity(&mut self, new_quantity: u32) {
        self.quantidade = new_quantity
    }
}






fn main() {

let mut produtos: Vec<Produto> = vec![];

    produtos.push(Produto::new(String::from("Cacetinho"), 12.00, 90));
    produtos.push(Produto::new(String::from("Cacete"), 19.00, 20));
    produtos.push(Produto::new(String::from("Cacetao"), 25.00, 1));

    for prod in produtos {
        println!("{:?}", prod);



    }


}


