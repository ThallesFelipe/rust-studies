fn main() {
    let y = {
        let x: i32 = tres();
        ao_quadrado(x)
    };

    print!("{y}");
}

fn tres() -> i32 {
    3
}

fn ao_quadrado(x: i32) -> i32 {
    x.pow(2)
}
