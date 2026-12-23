fn main() {
    let chute: u8 = "42".parse().expect("Não é um número;");

    let verdade: bool = "true".parse().expect("Não é um booleano");

    println!("{}", chute);
    println!("{}", std::any::type_name_of_val(&chute));

    println!("{}", verdade);
    println!("{}", std::any::type_name_of_val(&verdade));

    let num = 2.0;
    println!("{}", std::any::type_name_of_val(&num));

    let another_num: f32 = 3.0;
    println!("{}", std::any::type_name_of_val(&another_num));

    // Operações matemáticas: as mesmas que quase toda linguagem de programação

    let _soma = 2 + 2;
    let _subtracao = 2 - 2;
    let _multiplicacao = 2 * 2;
    let _divisao = 2 / 2; // Valor inteiro
    let _divisao_com_casas_decimais = 2.0 / 2.0;
    let _resto = 2 % 2;

    let _c = 't';
    let _t: char = 'T';
    let _zebra = '🦓';

    let tupla: (bool, f32, u8) = (true, 3.14, 23);

    let (x, _y, _z) = tupla;

    println!("O valor de x é: {x}");

    println!("{tupla:?}");

    let primeiro_valor_t = tupla.0;

    println!("{primeiro_valor_t}");

    let a: [u8; 5] = [1, 2, 3, 4, 5];

    println!("{a:?}");

    let conjunto_3 = [3; 5];

    println!("{conjunto_3:?}");
}
