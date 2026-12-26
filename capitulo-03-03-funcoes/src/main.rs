fn main() {
    let y = {
        let x: i32 = tres();
        ao_quadrado(x)
    };

    let x_tupla = somar_tupla;
    let u = somar;

    let resultado_tupla = x_tupla((2, 2));
    let resultado = u(1, 1);

    println!("Somando uma tupla: {resultado_tupla}\nSomando normal, dois valores: {resultado}");

    print!("{y}");
}

fn tres() -> i32 {
    3
}

fn ao_quadrado(x: i32) -> i32 {
    x.pow(2)
}

fn somar_tupla((a, b): (i32, i32)) -> i32 {
    a + b
}

fn somar(a: i32, b: i32) -> i32 {
    a + b
}
