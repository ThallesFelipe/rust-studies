use std::io;

fn main() {
    let mut numero = String::new();

    io::stdin()
        .read_line(&mut numero)
        .expect("Falha ao ler o número");

    let numero: u8 = numero.trim().parse().expect("Espera-se um número.");

    if numero < 5 {
        println!("É verdade, {numero} é menor que 5");
    } else if numero > 5 {
        println!("Não, o número {numero} não é menor que 5");
    } else {
        println!("O número é 5!");
    }

    let condicao = true;
    let numero = if condicao { 5 } else { 6 }; // Isso é tipo um retorno? Não, não é, é uma atribuição.

    // Espera printar 5
    println!("O valor do número é: {numero}");

    let mut contador = 0;

    let resultado = loop {
        contador += 1;
        if contador == 10 {
            break contador * 2;
        }
    };

    println!("{resultado}");

    let a = [10, 20, 30, 40, 50];
    let mut index = 0;

    println!("Num while: ");

    while index < 5 {
        println!("O valor do vetor a[{index}] é {}", a[index]);

        index += 1;
    }

    println!("Num for");

    for elemento in a {
        println!("O valor é: {elemento}");
    }

    for numero in (1..4).rev() {
        println!("{numero}!");
    }
}
