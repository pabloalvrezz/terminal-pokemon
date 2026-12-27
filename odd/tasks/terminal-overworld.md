# Terminal overworld

Bootstrap for a graphical, keyboard-driven terminal mini-adventure in Rust.
Forecast: a coherent low-hundreds-of-lines implementation slice, with automated Rust tests and PTY coverage.

## Specs

- S1: “quiero aqui dentro hacer un fangame de pokemon para terminal, pero hecho todo con rust”
- S2: “Miniaventura con captura” / “Un pueblo, una ruta, encuentros salvajes y un equipo que puedes ampliar capturando criaturas.”
- S3: “quiero que sea algo grafico no por comandos”

## Tasks

| ID | Task | Specs | Owner | Commit |
| --- | --- | --- | --- | --- |
| T1 | Playable terminal UI (blocked: independent verification only) | S1, S2, S3 | writer | pending |

## Log

- T1 validation: parent ran `cargo fmt --check && cargo test --offline && timeout 15s python3 /tmp/terminal-pokemon-pty-proof.py` (exit 0): four tests passed; PTY covered movement → Attack → Throw Ball → capture → party, resizing 80×24 → 30×12 → 80×24, and terminal restoration. PNG text reconstructions lack terminal colors. Independent verification remains blocked: initial setup was missing and one corrected setup failed; zero tests ran because there is no Git HEAD. No further automatic attempts. Native assessment was unavailable due to untracked files. No commits; no remaining task beyond blocked validation.

- T1 handoff: implement the chosen terminal reference as a Rust/crossterm keyboard interface, keeping game rules separate from terminal lifecycle. Preserve capture, retaliation, finite balls and recovery; verify with Rust and real PTY interaction before parent review.

- L1: “quiero que sea algo grafico no por comandos”
- Design reference: `design/terminal-overworld/design.json` and `design/terminal-overworld/01-overworld.html` present exploration and battle as alternate 80×24 terminal states; this is a reference, not a second application.
- Implementation assumptions, not new specs: use arrow keys to move or select, Enter to interact or confirm, Esc to exit, and a discoverable party view. Preserve the existing adventure's capture, health, balls, and recovery loop where practical. Cover state transitions with automated Rust tests and terminal interaction with a PTY; restore terminal state on exit. Git `main` is unborn and existing game files are untracked; do not stage or commit during bootstrap.
- Risk 5 — dependency: terminal input/rendering may need a Rust terminal library; assess availability and terminal restoration before choosing one, without installing anything during bootstrap.
