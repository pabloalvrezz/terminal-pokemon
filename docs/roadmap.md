# Hoja de ruta de Valdalia

Los issues enlazados describen trabajo pendiente: el prototipo solo ofrece el bucle sencillo explicado en el [README](../README.md); el [guion](guion-valdalia.md) define la campaña propuesta. Las dependencias indican qué tareas deben completarse antes; no implican trabajo ya implementado.

## Hito 1 · Base visual y mundo

### VAL-01 · Derechos y pipeline de arte
[Issue #1](https://github.com/pabloalvrezz/terminal-pokemon/issues/1)
**Alcance:** definir «assets reales» como sprites, tiles, UI y FX terminados, con origen, licencia y créditos. La redistribución de assets oficiales exige permiso explícito; alternativamente, producir arte original o usar recursos autorizados. No reproducir música protegida.
**Depende de:** ninguna.
- [ ] Documentar procedencia, permisos, licencia y créditos de cada recurso distribuido.
- [ ] Definir formatos, importación y validación de sprites, tiles, UI y FX; rechazar recursos sin derechos claros.

### VAL-02 · Renderizado por tiles y sprites
[Issue #2](https://github.com/pabloalvrezz/terminal-pokemon/issues/2)
**Alcance:** sustituir el mapa de caracteres fijo por una TUI Rust cenital inspirada en los juegos de Pokémon, con capas y sprites terminados.
**Depende de:** VAL-01.
- [ ] Renderizar capas de suelo, obstáculos, personajes y efectos en el orden previsto.
- [ ] Mostrar sprites y tiles autorizados sin perder legibilidad de personajes y terreno.

### VAL-03 · Cámara, tamaño y accesibilidad
[Issue #3](https://github.com/pabloalvrezz/terminal-pokemon/issues/3)
**Alcance:** adaptar la vista a mapas y terminales de distintos tamaños.
**Depende de:** VAL-02.
- [ ] Desplazar y limitar la cámara alrededor del jugador y responder al redimensionado sin corromper la pantalla.
- [ ] Ofrecer glifos alternativos legibles y contraste suficiente; indicar tamaños no compatibles y cómo recuperarse.

### VAL-04 · HUD y navegación de teclado
[Issue #4](https://github.com/pabloalvrezz/terminal-pokemon/issues/4)
**Alcance:** construir ventanas de combate y menús coherentes con una interfaz de juego de terminal.
**Depende de:** VAL-02, VAL-03.
- [ ] Mostrar HUD de combate, mensajes y menús con selección y estado visibles.
- [ ] Permitir navegar, confirmar y cancelar por teclado, con controles y foco reconocibles.

### VAL-05 · Datos de mundo y colisiones
[Issue #5](https://github.com/pabloalvrezz/terminal-pokemon/issues/5)
**Alcance:** representar mapas, conexiones, objetos y terreno por datos.
**Depende de:** VAL-02.
- [ ] Cargar mapas multicapa y transiciones entre zonas, validando referencias.
- [ ] Impedir atravesar límites y obstáculos y permitir caminar por casillas transitables.

### VAL-06 · Diálogo, eventos y misiones
[Issue #6](https://github.com/pabloalvrezz/terminal-pokemon/issues/6)
**Alcance:** definir contenido dirigido por datos para personajes, condiciones y progreso.
**Depende de:** VAL-04, VAL-05.
- [ ] Ejecutar diálogos, elecciones y eventos condicionados sin bloquear la navegación.
- [ ] Registrar objetivos y recompensas de misión; verificar que los eventos no se repitan indebidamente.

## Hito 2 · Sistemas de aventura

### VAL-07 · Datos de especies, tipos y movimientos
[Issue #7](https://github.com/pabloalvrezz/terminal-pokemon/issues/7)
**Alcance:** modelar especies, estadísticas, tipos y movimientos necesarios para la campaña.
**Depende de:** ninguna.
- [ ] Cargar y validar datos y referencias de especies, tipos y movimientos.
- [ ] Cubrir afinidades de tipos y datos de movimientos con pruebas deterministas.

### VAL-08 · Motor de combate y rivales
[Issue #8](https://github.com/pabloalvrezz/terminal-pokemon/issues/8)
**Alcance:** turnos, selección de movimientos y decisiones de oponentes.
**Depende de:** VAL-04, VAL-07.
- [ ] Resolver orden de turnos, daño, derrota y victoria con resultados visibles en el HUD.
- [ ] Permitir que rivales elijan acciones válidas y comprobar combates deterministas.

### VAL-09 · Estados y cambios de estadísticas
[Issue #9](https://github.com/pabloalvrezz/terminal-pokemon/issues/9)
**Alcance:** efectos persistentes y temporales durante el combate.
**Depende de:** VAL-08.
- [ ] Aplicar y mostrar estados y cambios de estadísticas con sus límites y duración.
- [ ] Probar aplicación, efecto por turno y eliminación al terminar según las reglas definidas.

### VAL-10 · Encuentros y captura
[Issue #10](https://github.com/pabloalvrezz/terminal-pokemon/issues/10)
**Alcance:** reemplazar el encuentro fijo por tablas de zona y captura integrada en el combate.
**Depende de:** VAL-05, VAL-08, VAL-12.
- [ ] Configurar encuentros por zona y probar su selección con azar controlado.
- [ ] Consumir recursos al intentar capturar y transferir el capturado al equipo o almacenamiento disponible.

### VAL-11 · Experiencia y evolución
[Issue #11](https://github.com/pabloalvrezz/terminal-pokemon/issues/11)
**Alcance:** progresión de criaturas tras los combates.
**Depende de:** VAL-07, VAL-08.
- [ ] Otorgar experiencia y subir niveles con actualización visible de estadísticas.
- [ ] Ejecutar y probar evoluciones y aprendizaje de movimientos según condiciones definidas.

### VAL-12 · Equipo, cambios, almacenamiento y Pokédex
[Issue #12](https://github.com/pabloalvrezz/terminal-pokemon/issues/12)
**Alcance:** administrar criaturas dentro y fuera del combate y registrar descubrimientos.
**Depende de:** VAL-07, VAL-08.
- [ ] Cambiar criaturas válidas en combate y gestionar equipo y almacenamiento con límites claros.
- [ ] Registrar especies vistas y capturadas y consultarlas en la Pokédex.

### VAL-13 · Bolsa, comercio y curación
[Issue #13](https://github.com/pabloalvrezz/terminal-pokemon/issues/13)
**Alcance:** objetos, economía y servicios de aventura.
**Depende de:** VAL-04, VAL-12.
- [ ] Usar objetos válidos y conservar cantidades correctas en la bolsa.
- [ ] Comprar y vender con saldo comprobado y curar equipo en servicios accesibles.

### VAL-14 · Guardado, ranuras y migración
[Issue #14](https://github.com/pabloalvrezz/terminal-pokemon/issues/14)
**Alcance:** persistir progreso y hacer evolucionar su formato sin pérdida silenciosa.
**Depende de:** VAL-06, VAL-11, VAL-12, VAL-13.
- [ ] Guardar y cargar ranuras separadas con mundo, misiones, equipo e inventario coherentes.
- [ ] Versionar el formato, probar migraciones soportadas y comunicar archivos incompatibles o dañados sin sobrescribirlos.

## Hito 3 · Campaña jugable

### VAL-15 · Apertura y primeros cuatro gimnasios
[Issue #15](https://github.com/pabloalvrezz/terminal-pokemon/issues/15)
**Alcance:** llevar a juego el prólogo y Villaraíz, Puerto Junco, Cantera Ámbar y Ciudad Relé.
**Depende de:** VAL-06, VAL-09, VAL-10, VAL-11, VAL-12, VAL-13, VAL-14.
- [ ] Implementar mapas, pruebas, diálogos y equipos de líderes acordes con el guion para los cuatro gimnasios.
- [ ] Verificar el recorrido desde el inicio hasta la cuarta medalla, incluidos requisitos y recompensas.

### VAL-16 · Meridiano y gimnasios cinco a ocho
[Issue #16](https://github.com/pabloalvrezz/terminal-pokemon/issues/16)
**Alcance:** desarrollar el conflicto de Meridiano y Villa Umbral, Cumbre Aliso, Fragua Sur y Ciudad Origen.
**Depende de:** VAL-15.
- [ ] Implementar escenas intermedias, mapas y pruebas de los cuatro gimnasios con equipos de líderes y medallas.
- [ ] Comprobar continuidad del conflicto, bloqueos de progreso y recorrido hasta la octava medalla.

### VAL-17 · Clímax de la apertura escalonada
[Issue #17](https://github.com/pabloalvrezz/terminal-pokemon/issues/17)
**Alcance:** convertir el enfrentamiento con Nadir y la resolución regional en secuencias jugables.
**Depende de:** VAL-16.
- [ ] Implementar entrada, combate y fases de resolución conforme al guion.
- [ ] Comprobar consecuencias, transiciones y acceso posterior a la Liga.

### VAL-18 · Paso del Alba y Liga
[Issue #18](https://github.com/pabloalvrezz/terminal-pokemon/issues/18)
**Alcance:** Victory Road, Alto Mando y Campeón.
**Depende de:** VAL-17.
- [ ] Implementar ruta, desafíos y equipos de los cuatro miembros del Alto Mando y del Campeón.
- [ ] Comprobar requisitos de entrada, cadena de combates, derrota, victoria y epílogo.

### VAL-19 · Postgame de Valdalia
[Issue #19](https://github.com/pabloalvrezz/terminal-pokemon/issues/19)
**Alcance:** migración de Dragonite, archivos de Meridiano y defensa y revancha.
**Depende de:** VAL-18.
- [ ] Desbloquear y completar las tres líneas posteriores a la Liga con sus diálogos y recompensas.
- [ ] Verificar que sus avances persisten entre sesiones y no alteran indebidamente la campaña terminada.

## Hito 4 · Calidad y distribución

### VAL-20 · Pruebas, experiencia y empaquetado
[Issue #20](https://github.com/pabloalvrezz/terminal-pokemon/issues/20)
**Alcance:** asegurar una entrega local reproducible y mejorar la experiencia de juego.
**Depende de:** VAL-03, VAL-04, VAL-14, VAL-19.
- [ ] Cubrir recorridos principales, guardado y accesibilidad con pruebas automatizadas y una lista de comprobación manual de terminal.
- [ ] Documentar controles, requisitos, compilación y empaquetado offline, e incluir créditos y licencias verificadas en la distribución.
