# Willow Village: a terminal mini-adventure

Play an offline Pokémon-inspired adventure in a Linux terminal. Requires Rust, Cargo, a TTY, and `/usr/bin/stty`; no Cargo dependencies, network, or save file.

```sh
cargo run --offline
```

Use the arrow keys to explore and enter the tall grass (`"`) to encounter a wild Pidgey. In battle, use arrows to select Attack, Throw Ball, or Flee, and Enter to confirm. Press E to view your party, and Esc to quit. Visit the village healer (`H`) and press Enter next to them to restore Pikachu and replenish balls. Resize the terminal to at least 42 columns by 18 rows to play.

Pikachu attacks for 1 damage; a surviving Pidgey retaliates for 1 damage. Balls always catch weakened Pidgey and fail against healthy ones; either outcome consumes a ball. Caught Pidgey join your party, but Pikachu remains your battler. If Pikachu faints, you return to town with restored HP, but your balls remain spent.
