use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
    println!("Adivinhe o número");

    let numero_secreto = rand::rng().random_range(1..=100);

    let mut contador_chutes: u16 = 0;

    loop {
        println!("Por favor, insira seu chute: ");

        let mut chute = String::new();

        io::stdin()
            .read_line(&mut chute)
            .expect("Falha em ler a linha");

        let chute: u8 = match chute.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("Você chutou: {chute}");
        contador_chutes += 1;

        match chute.cmp(&numero_secreto) {
            Ordering::Less => println!("É muito pequeno!"),
            Ordering::Greater => println!("É muito grande!"),
            Ordering::Equal => {
                println!("Você acertou!");
                println!("Chutes: {contador_chutes}");
                break;
            }
        }
    }
}
