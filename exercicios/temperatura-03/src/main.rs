use std::io;

const CELSIUS: char = 'C';
const FAHRENHEIT: char = 'F';

fn le_unidade() -> char {
    loop {
        let mut unidade = String::new();

        println!("Escolha a unidade que deseja converter: (C)elsius ou (F)ahrenheit:");

        io::stdin()
            .read_line(&mut unidade)
            .expect("Falha ao ler a unidade");

        match unidade.trim().to_uppercase().parse() {
            Ok('C') => return CELSIUS,
            Ok('F') => return FAHRENHEIT,
            _ => println!("Unidade inválida! Tente novamente."),
        }
    }
}

fn le_temperatura() -> f32 {
    loop {
        let mut temperatura = String::new();

        println!("Digite o valor a ser convertido:");

        io::stdin()
            .read_line(&mut temperatura)
            .expect("Falha ao ler a temperatura.");

        match temperatura.trim().parse() {
            Ok(temp) => return temp,
            Err(_) => println!("Não é um número! Tente novamente."),
        }
    }
}

fn conversor(temperatura: f32, unidade: char) -> f32 {
    match unidade {
        CELSIUS => temperatura * 1.8 + 32.0,
        FAHRENHEIT => (temperatura - 32.0) / 1.8,
        _ => panic!("Unidade inválida!"),
    }
}

fn main() {
    loop {
        println!("Conversor de temperatura.");

        let unidade = le_unidade();
        let temperatura = le_temperatura();
        if unidade == CELSIUS {
            println!(
                "Convertendo {temperatura}ºC em Fahrenheit dá {}ºF.",
                conversor(temperatura, unidade)
            )
        } else {
            println!(
                "Convertendo {temperatura}ºF em Celsius dá {}ºC.",
                conversor(temperatura, unidade)
            )
        }
    }
}
