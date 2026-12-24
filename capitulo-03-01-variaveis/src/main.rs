fn main() {
    const _TEMPO_NESSE_CAPITULO: u32 = 60 * 60 * 3;

    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("O valor de x no escopo local é: {x}");
    }

    println!("O valor de x no escopo globa: {x}");

    let espaços = "    ";
    let espaços = espaços.len();

    println!("{espaços}");
}
