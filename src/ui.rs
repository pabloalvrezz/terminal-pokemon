use crate::game::Game;
use std::io::{self, IsTerminal, Read, Write};
use std::process::{Command, Stdio};

struct Terminal {
    saved: String,
}
impl Terminal {
    fn start() -> io::Result<Self> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err(io::Error::other(
                "a terminal is required for input and output",
            ));
        }
        let saved = Command::new("/usr/bin/stty")
            .arg("-g")
            .stdin(Stdio::inherit())
            .output()?;
        if !saved.status.success() {
            return Err(io::Error::other("stty could not read terminal settings"));
        }
        let saved = String::from_utf8(saved.stdout)
            .map_err(|_| io::Error::other("invalid stty settings"))?
            .trim()
            .to_owned();
        let terminal = Self { saved };
        let status = Command::new("/usr/bin/stty")
            .args(["raw", "-echo", "min", "0", "time", "1"])
            .stdin(Stdio::inherit())
            .status()?;
        if !status.success() {
            return Err(io::Error::other("stty could not set terminal mode"));
        }
        write!(io::stdout(), "\x1b[?1049h\x1b[?25l")?;
        io::stdout().flush()?;
        Ok(terminal)
    }
}
impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = write!(io::stdout(), "\x1b[0m\x1b[?25h\x1b[?1049l");
        let _ = io::stdout().flush();
        let _ = Command::new("/usr/bin/stty")
            .arg(&self.saved)
            .stdin(Stdio::inherit())
            .status();
    }
}

fn size() -> (usize, usize) {
    Command::new("/usr/bin/stty")
        .arg("size")
        .stdin(Stdio::inherit())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| {
            let mut n = s.split_whitespace().filter_map(|x| x.parse().ok());
            Some((n.next()?, n.next()?))
        })
        .unwrap_or((24, 80))
}

fn render(game: &Game, rows: usize, cols: usize) -> io::Result<()> {
    let mut out = io::stdout().lock();
    write!(out, "\x1b[H\x1b[2J")?;
    if rows < 18 || cols < 42 {
        write!(out, "Terminal too small. Resize to 42x18.\r\nEsc quits.")?;
    } else {
        write!(
            out,
            "\x1b[1;36m Willow Village / Route 1\x1b[0m    Balls: {}\r\n",
            game.balls
        )?;
        if game.party_open {
            write!(
                out,
                "\r\n Party: {}\r\n Pikachu HP: {}/5\r\n\r\n Enter or E to return",
                game.party.join(", "),
                game.hp
            )?;
        } else if game.wild_hp > 0 {
            write!(
                out,
                "\r\n \x1b[31mWild Pidgey\x1b[0m HP: {}/2\r\n\r\n Pikachu HP: {}/5\r\n\r\n",
                game.wild_hp, game.hp
            )?;
            for (i, label) in ["Attack", "Throw Ball", "Flee"].iter().enumerate() {
                if i == game.selection {
                    write!(out, " \x1b[1;33m> {label}\x1b[0m  ")?;
                } else {
                    write!(out, "   {label}  ")?;
                }
            }
            write!(out, "\r\n\r\n {}", game.message)?;
        } else {
            for y in 0..13 {
                write!(out, " ")?;
                for x in 0..40 {
                    let (color, ch) = if (x, y) == (game.x, game.y) {
                        ("1;33", '@')
                    } else if (x, y) == (12, 3) {
                        ("1;36", 'H')
                    } else if x == 0 || x == 39 || y == 0 || y == 12 {
                        ("90", '#')
                    } else if x >= 28 && (2..=5).contains(&y) {
                        ("32", '"')
                    } else if y == 7 || x == 12 {
                        ("37", '.')
                    } else {
                        ("90", ' ')
                    };
                    write!(out, "\x1b[{color}m{ch}")?;
                }
                write!(out, "\x1b[0m\r\n")?;
            }
            write!(
                out,
                " Pikachu HP: {}/5  |  H healer  \" grass\r\n {}",
                game.hp, game.message
            )?;
        }
        let hint = " Arrows move/select  Enter confirm  E party  Esc quit";
        write!(
            out,
            "\x1b[{};1H{}",
            rows,
            &hint[..hint.len().min(cols.saturating_sub(1))]
        )?;
    }
    out.flush()
}

pub fn run() -> io::Result<()> {
    let _terminal = Terminal::start()?;
    let mut game = Game::new();
    let mut input = io::stdin().lock();
    let mut previous_size = (0, 0);
    loop {
        let current_size = size();
        if current_size != previous_size {
            render(&game, current_size.0, current_size.1)?;
            previous_size = current_size;
        }
        let mut b = [0];
        if input.read(&mut b)? == 0 {
            continue;
        }
        match b[0] {
            27 => {
                if input.read(&mut b)? == 0 {
                    break;
                }
                if b[0] == b'[' || b[0] == b'O' {
                    if input.read(&mut b)? != 0 {
                        match b[0] {
                            b'A' => game.move_by(0, -1),
                            b'B' => game.move_by(0, 1),
                            b'C' => game.move_by(1, 0),
                            b'D' => game.move_by(-1, 0),
                            _ => {}
                        }
                    }
                }
            }
            b'\r' | b'\n' => game.enter(),
            b'e' | b'E' => game.toggle_party(),
            3 | 4 => break,
            _ => {}
        }
        render(&game, current_size.0, current_size.1)?;
    }
    Ok(())
}
