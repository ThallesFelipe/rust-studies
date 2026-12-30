use std::{cmp::min, io};
use std::{thread, time::Duration};

const VIDA_HEROI: i32 = 100;
const PORCAO: i32 = 30;
const VIDA_MONSTRO: i32 = 150;
const TURNOS: u8 = 20;
const ATACAR: u8 = 1;
const USAR_PORCAO: u8 = 2;
const FUGIR: u8 = 3;
const DANO_HEROI: [i32; 4] = [15, 22, 18, 30];
const DANO_MONSTRO: [i32; 3] = [12, 12, 24];

/// Função para fazer a contagem regressiva para a batalha começar.
fn contagem() {
    for contador in (1..4).rev() {
        println!("{contador}...");

        thread::sleep(Duration::from_secs(1));
    }

    println!("Lutem!");
}

/// Mostra as opções do jogador: [1] ataca e [2] usa uma porção para recuperar a vida e [3] foge da batalha.
fn menu() {
    println!("Escolha: [1] atacar, [2] usar porção ou [3] fugir.");
}

/// Lê o que o jogador quer fazer.
fn opcao_jogador() -> u8 {
    let mut opcao = String::new();

    io::stdin()
        .read_line(&mut opcao)
        .expect("Falha ao ler a opção do jogador");

    match opcao.trim().parse() {
        Ok(numero) => numero,
        Err(_) => 0,
    }
}

/// Retorna o valor do ataque do herói naquele turno.
fn heroi_ataca(turno: u8) -> i32 {
    let dano = turno % 4;

    DANO_HEROI[dano as usize]
}

/// Retorna o valor do ataque do monstro naquele turno.
fn monstro_ataca(turno: u8) -> i32 {
    let dano = turno % 3;

    DANO_MONSTRO[dano as usize]
}

fn main() {
    let mut vida_heroi: i32 = VIDA_HEROI;
    let mut vida_monstro: i32 = VIDA_MONSTRO;
    let mut porcoes: u8 = 3;
    let mut heroi_venceu: bool = false;

    contagem();
    let mut turno: u8 = 0;

    while turno < TURNOS && !heroi_venceu {
        println!(
            "{}º TURNO:\nHERÓI: {vida_heroi}HP\nMONSTRO: {vida_monstro}HP",
            turno + 1
        );
        println!("Porções: {porcoes}");

        menu();

        let opcao = opcao_jogador();

        if opcao == ATACAR {
            vida_monstro -= heroi_ataca(turno);
            println!("Monstro: -{} -> {vida_monstro}", heroi_ataca(turno));

            if vida_monstro <= 0 {
                heroi_venceu = true;
                turno += 1;
                break;
            }

            vida_heroi -= monstro_ataca(turno);
            println!("Herói: -{} -> {vida_heroi}", monstro_ataca(turno));

            turno += 1;

            if vida_heroi <= 0 {
                break;
            }
        } else if opcao == USAR_PORCAO {
            if porcoes > 0 {
                vida_heroi = min(vida_heroi + PORCAO, VIDA_HEROI);
                porcoes -= 1;
                turno += 1;
            } else {
                println!("Não tem mais porções!");
                continue;
            }
        } else if opcao == FUGIR {
            break;
        } else {
            println!("Opção inválida!");
            continue;
        }
    }

    if heroi_venceu {
        println!("O héroi venceu! PARABÉNS!");
    } else if vida_heroi > 0 {
        println!("O héroi fugiu da batalha... :(");
    } else {
        println!("Você perdeu. :( ")
    }

    println!("Foram {turno} turnos.");
}
