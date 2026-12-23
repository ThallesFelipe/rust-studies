use std::io;

fn main() {
    const MEDIA_MINIMA: f32 = 6.0;

    let mut inicial_aluno: String = String::new();

    println!("Insira a inicial do aluno: ");
    io::stdin()
        .read_line(&mut inicial_aluno)
        .expect("Falha ao ler a linha da inicial do aluno");

    let inicial_aluno: char = inicial_aluno
        .trim()
        .parse()
        .expect("Tem que ser só um carácter!");

    let mut idade: String = String::new();

    println!("Insira a idade do aluno: ");
    io::stdin()
        .read_line(&mut idade)
        .expect("Falha ao ler a linha da idade do aluno");

    let idade: u8 = idade
        .trim()
        .parse()
        .expect("Tem que ser só um número inteiro positivo!");

    let mut periodo: String = String::new();

    println!("Insira o período do aluno: ");
    io::stdin()
        .read_line(&mut periodo)
        .expect("Falha ao ler a linha do período do aluno");

    let periodo: u8 = periodo
        .trim()
        .parse()
        .expect("Tem que ser só um número inteiro positivo!");

    let aluno: (char, u8, u8) = (inicial_aluno, idade, periodo);

    let mut notas: [f32; 4] = [0.0; 4];

    let mut soma_notas: f32 = 0.0;

    for i in 1..5 {
        println!("Insira a {i}ª nota: ");
        let mut nota: String = String::new();
        io::stdin()
            .read_line(&mut nota)
            .expect("Falha ao ler a nota do aluno");

        let nota: f32 = nota
            .trim()
            .parse()
            .expect("Tem que ser só um número inteiro ou decimal!");

        notas[i - 1] = nota;

        soma_notas += notas[i - 1];
    }

    let media_notas: f32 = soma_notas / 4.0;

    let mut faltas: u8 = 3;
    faltas += 2;

    let carga: &str = "60";

    let carga: u8 = carga
        .trim()
        .parse()
        .expect("A carga deve ser um número inteiro!");

    let frequencia: f32 = 100.0 - ((faltas as f32 / carga as f32) * 100.0);

    let aprovado: bool = frequencia >= 75.0 && media_notas >= MEDIA_MINIMA;

    println!(
        "Aluno: {} | Idade: {} | Período: {}",
        aluno.0, aluno.1, aluno.2
    );
    println!("Média: {media_notas:.1}");
    println!("Faltas: {faltas} de {carga}");
    println!("Frequência: {frequencia:.1}%");
    println!("Aprovado: {aprovado}");
}
