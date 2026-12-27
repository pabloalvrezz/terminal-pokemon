# Willow Village: prototipo de aventura en terminal

Un fangame no oficial, inspirado en Pokémon y escrito en Rust. Hoy es un prototipo pequeño y sin conexión: una aldea, una ruta y un bucle de encuentros y captura. La campaña de Valdalia, sus ocho gimnasios y la Liga son una propuesta narrativa, **no contenido jugable todavía**.

## Empezar

Necesitas Rust y Cargo, Linux y una terminal interactiva para entrada y salida con `/usr/bin/stty`. Amplía la ventana a **42 columnas por 18 filas** como mínimo. El proyecto no declara dependencias Cargo ni necesita red para ejecutarse:

```sh
cargo run --offline
```

La interfaz actual está en inglés. Mueve `@` con las flechas hacia la hierba alta (`"`); allí aparece un Pidgey salvaje. En combate, las flechas seleccionan **Attack**, **Throw Ball** o **Flee** y Enter confirma. Ataca una vez para debilitarlo y lanza una bola: con 1 PS la captura siempre funciona; sin debilitarlo falla. Ambos intentos consumen una bola. Cada ataque causa 1 de daño y, si Pidgey sobrevive, responde con 1 de daño. Los Pidgey capturados aparecen en el equipo, pero Pikachu sigue siendo el único combatiente.

Acércate al sanador `H` y pulsa Enter para recuperar los PS de Pikachu y reponer las tres bolas. Si Pikachu se debilita, vuelve al pueblo con sus PS restaurados, pero conserva las bolas gastadas. No hay guardado: al salir se pierde la partida.

| Tecla | Acción |
| --- | --- |
| Flechas | Moverse o elegir una opción de combate |
| Enter | Confirmar, hablar con el sanador cercano o cerrar el equipo |
| E | Abrir o cerrar el equipo |
| Esc | Salir; también funcionan Ctrl-C y Ctrl-D |

## Comprobaciones locales

Desde la raíz, sin conexión:

```sh
cargo check --offline
cargo test --offline
```

## Código y próximos pasos

- `src/main.rs`: entrada del programa.
- `src/game.rs`: estado, movimiento y reglas del prototipo.
- `src/ui.rs`: terminal, entrada y renderizado.
- `tests/`: pruebas del proyecto.
- [Guion de Valdalia](docs/guion-valdalia.md): historia completa propuesta.
- [Hoja de ruta](docs/roadmap.md): trabajo pendiente, dependencias y criterios de aceptación.
- [Issues de GitHub](https://github.com/pabloalvrezz/terminal-pokemon/issues): seguimiento del trabajo pendiente.

## Arte y derechos

«Assets reales» significa sprites, tiles, interfaz y efectos visuales terminados, con procedencia y licencia documentadas, no símbolos provisionales. No se distribuyen assets de terceros sin permiso; los assets oficiales requieren permiso explícito antes de redistribuirse. Una alternativa es crear arte original o usar recursos con licencia que permita ese uso y distribución, conservando sus créditos. No se reproducirá música protegida; cualquier audio futuro debe ser original o contar con derechos claros.
