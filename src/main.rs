use std::collections::HashMap;
use std::io;

struct Aluno {
    nome: String,
    idade: u32,
    media: f64,

}

impl Aluno {

    fn aprovado(&self) -> bool {
        self.media >= 7.0 && self.idade < 18

    }

    fn atualizar_media(&mut self, nova_media: f64) -> f64 {
        self.media = nova_media;
        nova_media
    }

    fn new(nome: String, idade: u32, media: f64) -> Self {
        Self {
            nome,
            idade,
            media,
        }
    }

}




fn main() {

    let aluno = Aluno{
        nome: String::from("Natan"),
        idade: 19,
        media: 8.5
    };

    println!("{}{}{}", aluno.nome, aluno.idade, aluno.media);
    println!("{}",aluno.aprovado())


}


