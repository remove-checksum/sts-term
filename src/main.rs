mod game;
mod deck;

use std::{
    error::Error,
    fmt,
    io::{self, Read, Stdout, Write},
    process::Stdio,
    thread::sleep,
    time::Duration,
};

use termion::{
    clear,
    cursor::{self},
    event::Key,
    input::TermRead,
    raw::{IntoRawMode, RawTerminal},
    screen::{AlternateScreen, IntoAlternateScreen},
    terminal_size,
};

use crate::{deck::*, game::Game};

fn sleeps(secs: u64) {
    sleep(Duration::from_secs(secs))
}

fn clear_screen(out: &mut AlternateScreen<RawTerminal<Stdout>>, (termcols, termlines): (u16, u16)) {
    let exit_msg = " Press `Q` to exit ";
    let pad_left = 4;
    let pad_right = usize::from(termcols) - pad_left - exit_msg.len();
    let msg_row = [
        "*".repeat(pad_left),
        exit_msg.to_string(),
        "*".repeat(pad_right),
    ]
    .concat();

    write!(
        out,
        "{}{}{}{}",
        clear::All,
        cursor::Goto(1, 1),
        &msg_row,
        "*".repeat(usize::from(termcols))
    )
    .unwrap();

    write!(
        out,
        "{}{}",
        cursor::Goto(1, termlines - 1),
        "*".repeat(usize::from(termcols) * 2)
    )
    .unwrap();
    out.flush().unwrap();
}

fn draw_hand(
    out: &mut AlternateScreen<RawTerminal<Stdout>>,
    hand: &Vec<Card>,
    (termcols, termlines): (u16, u16),
) {
    let pad_left = 4u16;

    for (idx, card) in hand.iter().enumerate() {
        let y = termlines / 2 + u16::try_from(idx).unwrap();
        write!(out, "{}{}. {}", cursor::Goto(pad_left, y), idx + 1, card).unwrap();
    }

    out.flush().unwrap();
}

fn draw_characters(
    out: &mut AlternateScreen<RawTerminal<Stdout>>,
    game: &Game,
    (termcols, termlines): (u16, u16),
) {
    let pad_left = 48usize;
    let pad_right = 48usize;
    let character_figure = vec![r"<---- ", r"|** \>", r"\ ***/"];
    let enemy_figure = vec![" @@@@@ ", "@*****@", "@@@@@@@"];
    let enemy_figure_width = enemy_figure[0].len();
    let enemy_count = game.enemies.len();

    for (idx, line) in character_figure.iter().enumerate() {
        let y = termlines / 2 + idx as u16;
        write!(out, "{}{}", cursor::Goto(pad_left as u16, y), &line).unwrap();
    }

    for i in 0..enemy_count {
        for (idx, line) in enemy_figure.iter().enumerate() {
            let x = termcols - pad_right as u16 - enemy_figure_width as u16;
            let y = u16::try_from((usize::from(termlines) / enemy_count) + (i * enemy_count) + idx)
                .unwrap();
            write!(out, "{}{}", cursor::Goto(x, y), &line).unwrap();
        }
    }

    out.flush().unwrap();
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut stdout = std::io::stdout().into_raw_mode()?.into_alternate_screen()?;
    let mut stdin = std::io::stdin();

    let Ok(termsize @ (termcols, termlines)) = terminal_size() else {
        return Err("termsize fail".into());
    };

    if termcols < 180 || termlines < 40 {
        eprintln!(
            "{}",
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("minimum termsize is 180x40, got {}x{}", termcols, termlines)
            )
        );
        stdout.flush()?;
        std::process::exit(1);
    }

    let mut game = game::Game::new();

    clear_screen(&mut stdout, termsize);
    // stdout.flush();

    game.deck.draw(5);

    draw_hand(&mut stdout, &game.deck.hand, termsize);
    draw_characters(&mut stdout, &game, termsize);

    let mut keys = stdin.keys();

    loop {
        match keys.next().unwrap().unwrap() {
            Key::Char('q') => break,
            Key::Char('o') => {
                write!(
                    stdout,
                    "{}",
                    "_".repeat(usize::from(termcols) * usize::from(termlines))
                )
                .unwrap();
            }
            _ => {}
        }

        stdout.flush().unwrap();
    }

    Ok(())
}
