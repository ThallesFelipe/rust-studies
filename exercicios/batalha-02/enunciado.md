## Exercício: batalha por turnos

Criem um jogo de terminal em que um herói enfrenta um monstro (`cargo new batalha`).

**Regras**

- O herói começa com 100 de vida e 3 poções. O monstro começa com 150 de vida.
- Antes da luta, mostrem uma contagem regressiva: `3... 2... 1... Lutem!`
- A cada turno o jogador escolhe: `1` atacar, `2` usar poção ou `3` fugir.
- O dano do herói vem do array `[15, 22, 18, 30]`, na ordem dos turnos, voltando ao início quando acabar.
- A poção recupera 30 de vida, sem passar de 100.
- O monstro contra-ataca com 12 de dano. A cada 3º turno, o dano é dobrado. Se ele morrer, não contra-ataca.
- Opção inválida ou poção esgotada não gasta o turno.
- A luta acaba quando alguém chegar a 0 ou o jogador fugir.
- No fim, mostrem o resultado (`Vitória`, `Derrota` ou `Fuga`) e o total de turnos.

**Obrigatório usar**

- Constantes para as vidas iniciais e o valor da cura.
- Pelo menos 3 funções, uma para ler a opção, outra para o dano do herói e outra para o dano do monstro.
- Um `loop` que devolva o resultado com `break valor`.
- Um `for` com `.rev()` na contagem.
- Um `if` usado como expressão, em um `let` ou no retorno de uma função.
- Um comentário explicando cada função.

**Dicas**

- `turno % 4` ajuda no array e `turno % 3` no golpe dobrado. Cuidado se o turno começar em 1.
- Com `u32`, a vida não pode ficar negativa. Pesquisem `saturating_sub`.
- Para entrada inválida, relembrem o `match` com `continue` do jogo de adivinhação.

**Desafio extra:** guardem o dano de cada turno num array `[u32; 20]` e mostrem o histórico no final. Se chegar a 20 turnos, a luta termina empatada.
