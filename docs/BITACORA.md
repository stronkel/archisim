# Bitácora de ArchiSim

Registro de sesiones de trabajo, de la más reciente a la más antigua. Cada conversación nueva lo lee para saber dónde estamos, y añade su entrada al terminar.

Formato de cada entrada: fecha · bloque · qué se hizo · qué quedó pendiente · qué debe probar Antonio.

---

## 2026-12-02 (210) · v0.123: steel frame, fase 4 (primera parte: lo de cada muro)

Rama `bloque/steelframe-4`. Formato versión 128 (`frame_edits`).

- **Hecho**:
  - `FrameEdits` por muro (`Model::frame_edits`, `set_frame_edits` —ordena, quita repetidos y lo que cae fuera del muro, y vacío lo borra—, `all_frame_edits`, `copy_frame_edits` con simetría): montantes añadidos, montantes del tipo quitados (el más cercano a menos de 5 cm), cortes de panel (no dentro de un hueco; lo que siga siendo más largo que `PANEL_MAX` se corta solo) y filas de travesaños a alturas propias. Se aplican en `wall_members`, así que valen para el 3D, el despiece, la lista de corte, el IFC y el predimensionado.
  - Propiedades del muro → «Entramado de este muro» (`framing_ui::wall_frame_group`): cuatro listas de medidas separadas por «;», «Copiar a iguales», «… en simetría» y «Como el tipo»; con varios muros elegidos, a todos.
  - Pruebas `a_wall_takes_its_own_modifiers`, `lists_read_with_decimal_commas` y la ida y vuelta del fichero.
- **Pendiente**: al dividir, reflejar o copiar un muro, sus cambios no se mueven con él (se quedan en el original, y lo que cae fuera se ignora); modificadores de perfil, refuerzo y placa sueltos; cortar paneles en horizontal; extender, recortar y esquina de entramados; muro entre dos; tabla de edición de muchos elementos; escaleras de steel frame (fase 3); fases 5 y 6.
- **Qué debe probar Antonio**: `cargo run -p archisim-cli -- entramado out/` y abre `out/entramado.archisim`. Elige un muro de fachada de la casa de acero; en Propiedades, «Entramado de este muro», escribe en Montantes añadidos `1,5; 3,2`, en Cortes de panel `4` y en Filas de refuerzo `0,9; 1,5`. Con «Entramado a la vista» en el 3D, mira los montantes nuevos, la junta de panel y las dos filas; en el despiece, que el muro tiene un panel más. Prueba «Copiar a iguales» y «Como el tipo».

## 2026-12-01 (209) · v0.122: steel frame, fase 3 (segunda parte: pilares, vigas y pórticos)

Sobre la primera parte (PR #250). Rama `bloque/steelframe-3b`. Formato versión 127 (sin publicar: `LayoutOf::knees`; los tipos de pilar y viga ya pueden guardarse en `framings`).

- **Hecho**:
  - Los tipos de pilar y viga pueden tener entramado (`Model::framable`). **Pilar** (`column_members`, `Role::Post`): uno, dos espalda con espalda, cajón o tres montantes, según `FrameLayout::ends`, con el canto a lo largo de la `x` de la sección. **Viga** (`beam_members`, `Role::BeamMember`): una pieza, cajón o celosía tan alta como la sección del tipo (`floor_truss` con su canto), colgada de su cara de arriba.
  - **Pórticos ligeros**: con `FrameLayout::knees`, una tornapunta (`Role::Knee`) bajo cada extremo de la viga que llega a un pilar de entramado de la misma planta, de hasta 60 cm.
  - En 3D con «Entramado a la vista» (`is_framed` para pilares y vigas), en la lista de corte y en el IFC (agregados a su `IfcColumn`/`IfcBeam`). Propiedades del tipo de pilar o viga → grupo «Entramado ligero» (`framing_ui::member_framing_group`). `archisim entramado` pone un pórtico delante de la casa de acero.
  - Prueba `framed_columns_and_beams_make_a_light_portal`.
- **Pendiente**: escaleras de steel frame; el cálculo sigue comprobando pilares y vigas por la sección del tipo, no por sus perfiles; fases 4 a 6.
- **Qué debe probar Antonio**: dibuja dos pilares y una viga entre ellos; en las propiedades del tipo de pilar activa «Entramado ligero» con Composición «Cajón», y en el de la viga «En celosía» y Tornapuntas. Con «Entramado a la vista» en el 3D, mira el pórtico. También en `out/entramado.archisim` tras `cargo run -p archisim-cli -- entramado out/`.

## 2026-12-01 (208) · v0.121: steel frame, fase 3 (primera parte: cerchas y viguetas)

Sobre la fase 2 (PR #249). Rama `bloque/steelframe-3`. Formato versión 127 (sin publicar: `LayoutOf` gana `truss` y `joists` con valores por defecto).

- **Hecho**:
  - **Cerchas de cubierta** (`FrameLayout::truss`, `TrussKind`; `truss_webs` en `archisim-geom::framing`): sobre cada par de cabios con su tirante, pendolón, Howe, Pratt, Fink, Warren o habitable (montantes en los cuartos y puente horizontal, `Role::Collar`, a 2,5 m como mucho). Los montantes y diagonales (`Role::Web`) van de la cara de arriba del tirante a la de abajo de los cabios; nudos a 1,2 m como mucho.
  - **Viguetas de forjado** (`FrameLayout::joists`, `JoistKind`): vigas en cajón (dos C pestaña con pestaña) o cerchas de forjado (`floor_truss`: cordones planos de canal `Role::Chord`, montante en cada apoyo y diagonales tan largas como el canto).
  - En Tipos y materiales → Entramado ligero de los tipos de forjado y cubierta, filas Viguetas y Cerchas. IFC: `MEMBER`, `COLLAR` y `CHORD`. `archisim entramado` pone cerchas Howe en las cubiertas y cerchas de forjado en el forjado de acero.
  - Prueba `roofs_are_trussed_and_floors_take_their_joists`.
- **Pendiente**: el cálculo sigue comprobando las viguetas y cabios como piezas sencillas (las cerchas no se calculan como celosía); aleros con su cercha, pilares sueltos, pórticos ligeros y escaleras de steel frame (segunda parte de la fase 3); fases 4 a 6.
- **Qué debe probar Antonio**: en un tipo de cubierta con entramado, cambia Cerchas a «Fink (en W)» y a «Habitable»; con una cubierta a dos aguas y «Entramado a la vista» en el 3D, mira las cerchas. En un tipo de forjado de acero, Viguetas «Cerchas de forjado» y mira el forjado en 3D y la lista de corte (cordones y diagonales).

## 2026-12-01 (207) · v0.120: steel frame, fase 2 (arriostramiento y huecos)

Segunda de las seis fases de `ENTRAMADOS.md` §4, sobre la primera (PR #248). Rama `bloque/steelframe-2`. Formato versión 127 (sin publicar aún, así que no sube: `LayoutOf` gana campos con valores por defecto).

- **Hecho**:
  - **Bloqueo** (`FrameLayout::rows`, `block_rows`, `BlockKind`): de una a cuatro filas a la misma distancia; travesaños en línea o alternos, fleje de 50 mm por las dos caras (`Role::Strap`, cortado en los huecos) o los dos.
  - **Cruces de San Andrés** (`Bracing`): fleje de 60 mm de esquina a esquina de cada panel sin huecos, por una cara o por las dos, con cartelas de 200 mm (`Role::Brace`, `Role::Gusset`). Flejes y cartelas son chapa plana (`FrameSection::plate`, `is_flat`), dibujada como una placa.
  - **Huecos**: dintel en cajón, espalda con espalda o en celosía (`HeaderKind`; cordones de canal y montantes y diagonales `Role::HeaderWeb`), montantes de apoyo de 0 a 3 y de refuerzo de 1 a 3 por lado (`jacks`, `kings`) y holgura (`gap`).
  - En Tipos y materiales → Entramado ligero, filas Filas de travesaños, Bloqueo, Arriostramiento, Dintel, Montantes de apoyo, Montantes de refuerzo y Holgura del hueco. Colores nuevos en los alzados de los paneles; IFC `BRACE` para las cruces y `PLATE` para las cartelas. `archisim entramado` pone dos filas alternas, cruz por una cara y 10 mm de holgura en las fachadas.
  - Pruebas `walls_are_braced_and_blocked_as_the_frame_says` y `openings_take_the_header_and_studs_of_the_frame`.
- **Pendiente**: pasatubos y taladros de anclaje (con las operaciones de máquina, fase 5); el peso de la cruz en el cálculo de los muros arriostrados (hoy cuentan los tableros); fases 3 a 6.
- **Qué debe probar Antonio**: en un tipo de muro de steel frame, pon Filas de travesaños «Dos», Bloqueo «Bloqueos alternos», Arriostramiento «Cruz de San Andrés por las dos caras» y Dintel «Celosía»; con «Entramado a la vista» en el 3D, mira las cruces en los paneles ciegos y los dinteles; en Archivo → Exportar → despiece, mira los alzados de los paneles (las cruces en azul) y que la lista de corte trae los flejes y las cartelas.

## 2026-12-01 (206) · v0.119: steel frame, fase 1 (perfiles y montantes)

Antonio pasó el plugin Sketchframer 1.8.1 de SketchUp y pidió que ArchiSim llegue a sus herramientas sin copiar su código (viene cifrado: solo se miraron los nombres de las herramientas y los textos de sus ventanas). El estudio trabaja con perfiles de SFsystem (Ingeperfil, Castellbisbal) y una perfiladora Pinnacle. Plan en seis fases en `ENTRAMADOS.md` §4. Antes se unieron #246 (W9) y #247 (W6) a `main`; el nombre del programa sigue siendo ArchiSim, con el logo de la Flecha A. Rama `bloque/steelframe`. Formato versión 127.

- **Hecho**:
  - **Cómo se montan los montantes** (`Framing::layout`, `FrameLayout`): canales U o C (`TrackFamily`, `Framing::track_section`), montantes sencillos o dobles espalda con espalda (`StudMode`), extremos del muro y encuentros en T (`PostKind`: uno, dos, tres o cajón; `post_studs`, `tee_studs`, `tees_into` en `archisim-geom::framing`), volteados (`open` de cada pieza; las jambas y montantes de apoyo abren hacia fuera del hueco) y replanteo en la rejilla del proyecto (`on_grid`). Por defecto, lo de antes.
  - En Tipos y materiales → Entramado ligero, filas Canales (solo acero), Montantes, Extremos del muro, Encuentros en T, Volteados y En la rejilla del proyecto (`framing_ui::layout_rows`).
  - Fichero: `layout` en `FramingOf` (`LayoutOf`), versión 127. `archisim entramado` pone cajones en los extremos, montantes a los lados de los tabiques y la rejilla en las fachadas.
  - Pruebas `studs_follow_the_layout_of_the_frame` y `studs_on_the_grid_stand_on_its_lines`.
- **Pendiente**: fases 2 a 6 (`ENTRAMADOS.md` §4). Para la fase 5 hace falta un fichero de ejemplo de la Pinnacle, su modelo y su lista de herramientas. Los ajustes son del tipo; por muro, en la fase 4 (modificadores).
- **Qué debe probar Antonio**: abre un proyecto con un tipo de muro de steel frame (o `cargo run -p archisim-cli -- entramado out/` y abre `out/entramado.archisim`). En Tipos y materiales → Entramado ligero, cambia Montantes a «Dobles espalda con espalda», Extremos a «Cajón» y Encuentros en T a «Dos montantes»; activa «Entramado a la vista» en el 3D y mira cómo cambian los montantes, sobre todo donde un tabique llega a una fachada. Con «En la rejilla del proyecto», mira que los montantes de la planta alta caen sobre los de la baja.

## 2026-11-28 (205) · v0.118: W6, identidad y arranque

Rama `bloque/w6-arranque`, sobre la de W9 (PR #246). Sin cambios de formato ni de IFC.

- **Hecho**:
  - **Logo nuevo** (`scripts/make_icon.py`, `assets/icon.png` e `icon.ico`; el mismo dibujo en `app/logo.rs` —`outline`, `paint_mark`, `paint`— para la barra superior y la pantalla de inicio): la «Flecha A», una flecha de norte con los brazos bajados hasta los pies, que se lee como una A que apunta al norte, en papel (#f4f2ec) sobre un cuadrado de tinta (#121212). Por debajo de 48 px la marca ocupa el 80 % del cuadrado en lugar del 68 %, para que no se pierda la punta (también en los tamaños pequeños del `.ico`). Antonio descartó la casa en sección y unas cuarenta propuestas más (hojas en `out/logos*.png`, no se suben). El nombre: se buscaron alternativas a ArchiSim (Anta choca con la marca deportiva ANTA, Alzen con una app española del mismo nombre…) y de momento se queda ArchiSim; D4 sigue abierta.
  - **Pantalla de inicio en su propia ventana** (`start_page` en lugar de la caja encima del programa): ocupa toda la ventana con una columna de secciones (`StartSection`): Inicio (cinco formas de empezar en tarjetas y los recientes con su planta), Plantillas (la de ArchiSim, las de la carpeta «Plantillas» de la biblioteca —donde «Guardar como plantilla…» guarda ahora por defecto— y cualquier otra), Aprender (las misiones y una tarjeta animada por herramienta), Familias (qué son las recetas y la Biblioteca), Preguntas frecuentes (`QUESTIONS`) y Novedades (las cuatro últimas versiones de `NOVEDADES.md`, con buscar versiones nuevas al abrir o ahora). El aviso de una versión nueva sale en la columna, delante; los avisos y la ventana de actualizar ya no quedan detrás.
  - **Herramientas con más vida** (`app/guides.rs`: `GUIDES`, `Motion`, `card`, `animate`): Muro, Forjado, Puerta, Ventana, Cubierta, Escalera, Local, Cota, Pilar y Objeto llevan qué hace, qué sale y una animación corta que lo dibuja; salen al dejar el ratón sobre su ficha y en Aprender.
- **Pendiente**: vídeos de verdad en lugar de animaciones dibujadas; la suscripción (no hay a qué suscribirse todavía: Novedades lleva el aviso de versiones); un editor de recetas de familia dentro del programa.
- **Qué debe probar Antonio**: abre ArchiSim sin fichero: la pantalla de inicio llena la ventana; recorre sus seis secciones; en Aprender, mira las animaciones; dentro del programa, deja el ratón sobre la ficha Muro o Puerta; mira el icono nuevo en el escritorio y en la barra de tareas tras instalar.

## 2026-11-28 (204) · v0.117: W9, varios proyectos a la vez

Antonio pidió unir la cola a `main` (hecho: #241–#245 y #240, v0.116) y seguir el orden de la tanda. Rama `bloque/w9-proyectos`. Sin cambios de formato ni de IFC.

- **Hecho**:
  - **Proyectos en pestañas** (`app/projects.rs`): abrir, empezar, importar o traer una plantilla ya no cierra el proyecto que se ve si vale la pena guardarlo (tiene cambios, fichero o viene de uno; `project_worth_keeping`); queda aparcado (`Parked`: editor, pestañas de vistas, vista, escala y corte) y la barra superior enseña una pestaña por proyecto, con un punto si tiene cambios y su × (`project_tabs`). `replace_editor` es ahora `show_new_project` sobre `install_editor`. Cerrar pregunta solo si hay cambios (`Pending::CloseProject`, Archivo → «Cerrar proyecto»); al salir, pregunta por cada proyecto con cambios (`next_unsaved_project`). Soltar varios proyectos en la ventana o darlos en la línea de órdenes los abre todos.
  - **Copiar y pegar entre proyectos**: el portapapeles recuerda de qué proyecto es (`Clipboard::project`); pegar en otro hace `Model::clip_of` (un proyecto con solo lo elegido, las puertas y ventanas de sus muros, las plantas entre la más baja y la más alta, y sus tipos y materiales sin los que no se usan) y `Model::paste_clip` (lo coloca como una copia de módulo y la deshace al momento: tipos por `GlobalId` o nombre, `GlobalId` nuevos, sobre la planta que se ve; `model/transfer.rs`). Ctrl+V lo deja en el mismo sitio; el clic derecho → Pegar, donde se pinche.
  - El buscador de la barra superior se encoge hasta su lupa si las pestañas no le dejan sitio.
- **Pendiente**: el dibujo 2D, las cotas, las instalaciones y lo urbano no se llevan aún de un proyecto a otro (se avisa); un proyecto compartido en equipo deja de estarlo si se cambia a otro.
- **Qué debe probar Antonio**:
  1. Abre un proyecto y después otro (Archivo → Abrir): arriba deben verse dos pestañas; cambia entre ellas y comprueba que cada uno conserva sus vistas abiertas.
  2. En uno, elige unos muros con sus puertas y un mueble, Ctrl+C; cambia al otro y Ctrl+V: aparecen en el mismo sitio con sus tipos (mira «Tipos y materiales»).
  3. Cierra con × el que tiene cambios: debe preguntar.

## 2026-11-27 (203) · v0.116: detalles numerados y deslizadores

Misma rama `bloque/w10-paneles` (PR #245). Sin cambios de formato ni de IFC.

- **Hecho**:
  - **Detalles numerados, como ArchKit**: a 1:20 y más fino (`section::LEGEND_SCALE`), una sección es un detalle: cada material cortado lleva su número en un círculo junto a su pieza más grande, con su directriz, y una leyenda con los nombres en un recuadro blanco (`callouts`, `draw_callouts`). En una vista de detalle de un plano solo se numera lo que se ve en su marco (`clip_to_box`) y la leyenda va a la esquina con menos números. Prueba `details_number_their_materials` (con `ARCHISIM_DETALLE_OUT`, la sección A a 1:10 y el alero).
  - **Deslizadores como los de Synaps** en toda la aplicación: carril fino relleno del color de acento hasta un botón redondo, con su casilla (`theme::apply`).
- **Pendiente** de W10: barra superior más limpia, si Antonio la quiere distinta.
- **Qué debe probar Antonio**: Sección A → «Vista de detalle de una zona» sobre un alero o un encuentro, a 1:10: los materiales numerados y su leyenda; y mira los deslizadores (escala y giro de una trama, Estilos de presentación).

## 2026-11-27 (202) · v0.116: muebles con más vida, como ArchKit

Misma rama `bloque/w10-paneles` (PR #245). Formato 126 (el de la 201); sin cambios de IFC.

- **Hecho**:
  - **Conjunto de dormitorio** (familia nueva `conjunto_dormitorio.asfam`, generador `props:fine_bedroom_set`, `bedroom_set` en `archisim_props::fine`): la cama de la colección con sus dos mesitas (lámpara y libros) y la alfombra con flecos bajo los pies; en la biblioteca «Dormitorio de matrimonio 160», «… 150» e «Dormitorio individual 90» (con una mesita).
  - **Sofá**: los cojines sueltos se ven también en planta, contra el respaldo, y la opción «Capitoné» pone los botones del respaldo (familia versión 7).
  - **Alfombras con flecos** en los extremos cortos, en planta y en la planta presentada, con el ribete de dentro (familia versión 3).
  - **La sombra editorial pieza a pieza**: ahora cada pieza rellena del dibujo del mueble arroja su sombra (`shadow_of`), no la caja entera; así los conjuntos no llevan un bloque gris debajo.
- **Pendiente** de ArchKit: la leyenda numerada de la sección 1:10; isla con taburetes (los taburetes se ponen aparte, para que el 3D y las mediciones los cuenten).
- **Qué debe probar Antonio**: en un proyecto con el estilo «Editorial», coloca «Dormitorio de matrimonio 160», un «Sofá de 3 plazas» con «Capitoné» y dos cojines sueltos, y una «Alfombra 200×140»; míralos en planta y en 3D.

## 2026-11-27 (201) · v0.116: la sombra editorial bajo los muebles

Misma rama `bloque/w10-paneles` (PR #245). Formato versión 126; sin cambios de IFC.

- **Hecho**: los estilos de presentación pueden llevar una sombra suave bajo los muebles de la planta, un poco abajo y a la derecha, como los planos editoriales de ArchKit (`PresentationStyle::object_shadows`; en `archisim-plan`, `OBJECT_SHADOWS`, `OBJECT_SHADOW_MM`, `OBJECT_SHADOW_OPACITY`, clase `object-shadow`; no bajo alfombras ni plantas). La llevan los cinco estilos de ArchKit; en cualquier estilo, Estilos de presentación → «Sombra bajo los muebles». Prueba `editorial_plans_shadow_the_furniture` (con `ARCHISIM_EDITORIAL_OUT`, la planta en «Editorial»).
- **Pendiente** de ArchKit: bloques de muebles con más vida y la leyenda numerada de la sección 1:10.
- **Qué debe probar Antonio**: pon a la planta el estilo «Editorial» y mira la sombra bajo sofá, mesa, camas y cocina; apágala o enciéndela en otro estilo desde Estilos de presentación.

## 2026-11-27 (200) · v0.116: W10, pestañas de texto, Capas, «Varios» y mini barra

Misma rama `bloque/w10-paneles` (PR #245). Sin cambios de formato ni de IFC. Antonio pidió seguir con W10 entero antes de juzgar las piezas por separado.

- **Hecho**:
  - **Pestañas de texto** (`widgets::text_tabs`): nombres en gris, el elegido en tinta con una línea del color de acento debajo, sobre una línea fina. En el navegador, «Modelo · Proyecto» con la flecha de plegar en la misma línea (sin el título «Navegador»); bajo las herramientas, «Propiedades · Capas» (`SideTab`).
  - **Capas en la columna** (`layers_list`): las capas del dibujo 2D con su color, su número de elementos, ojo y candado; un clic hace actual la capa; «Todas las capas…» abre el panel completo de siempre.
  - **Título de Propiedades más callado** (`props::title`): un punto del color de la disciplina y lo que se ve, sin la banda de color.
  - **«Varios»** cuando varios elementos tienen valores distintos: la altura de varios muros sale vacía con «Varios» en gris (`length_field_mixed`), y el tipo, «Varios». Escribir un valor lo pone en todos.
  - **Mini barra a la derecha del dibujo** (`app/mini_bar.rs`), en plantas, secciones, planos y vistas de dibujo: Cinta y Cota (en planta), Texto, Acercar, Alejar y Ajustar, en botones redondos.
- **Pendiente** de W10: deslizador con casilla en más valores numéricos, barra superior más limpia. De ArchKit: bloques de muebles con más vida, sombra editorial bajo los muebles, leyenda numerada de la sección 1:10.
- **Qué debe probar Antonio**:
  1. Navegador: las pestañas «Modelo · Proyecto» y plegar con ›.
  2. Bajo las herramientas, «Capas»: haz actual otra capa, ocúltala con el ojo y bloquéala; «Todas las capas…».
  3. Elige dos muros de distinta altura: la altura dice «Varios»; escribe 2700 y Enter.
  4. La mini barra de la derecha: Cinta, Cota, Texto, + y − y Ajustar.

## 2026-11-27 (199) · v0.116: W10, la ventana de una pieza

Misma rama `bloque/w10-paneles` (PR #245). Sin cambios de formato ni de IFC. A Antonio no le convencieron los paneles flotantes (198): la estructura se ve débil y el sitio que se gana en las esquinas, detrás de los menús, no sirve. Quiere fijas la columna izquierda, la cinta y la barra superior, y eligió «una sola pieza».

- **Hecho**:
  - Los paneles flotantes quedan apagados por defecto (Vista → «Paneles flotantes» los enciende).
  - **La ventana de una pieza** (`technical_frame`): barra superior, disciplinas, herramientas con Propiedades, pestañas con la cinta y su barra de opciones, navegador y barra inferior van de borde a borde, rectos y del mismo color, separados solo por líneas finas; ya no son islas con huecos y sombras. El dibujo es la única tarjeta redondeada, metida en un fondo un tono más oscuro; la línea de órdenes, cuando está fija, va dentro de ella.
- **Pendiente** de W10: pestañas de texto en cada panel, «Varios» con varios elementos, barra superior más limpia; los de ArchKit de la 197.
- **Qué debe probar Antonio**: abrir un proyecto y mirar la ventana: una sola estructura, con la cinta pegada a la barra superior y a la columna izquierda, y el dibujo como un recuadro redondeado. Plegar herramientas y navegador con ‹ y ›, y arrastrar el borde de la columna de herramientas para ensancharla.

## 2026-11-26 (198) · v0.116: W10, segunda tanda: el dibujo a toda la ventana

Misma rama `bloque/w10-paneles` (PR #245). Sin cambios de formato ni de IFC. Además, la versión del programa sube por fin a 0.116.0 (la entrada anterior la anunciaba y faltaba en `Cargo.toml`).

- **Hecho**:
  - **Paneles flotantes** (`app/floating.rs`, `ArchiSimApp::floating_frame`): la planta, las secciones, el 3D, los planos y las vistas de dibujo ocupan toda la ventana, sobre la cuadrícula del papel, y encima flotan tarjetas de esquinas muy redondeadas con sombra suave y aire alrededor: la barra superior, la de disciplinas (estrecha y solo tan alta como sus botones), herramientas con Propiedades, el navegador, las pestañas con la cinta y su barra de opciones, la línea de órdenes cuando está fija, y la barra inferior. Las tablas y las mediciones se leen donde nada las tapa.
  - Al ajustar la vista (Inicio, doble clic con la rueda, al abrir), el dibujo se encuadra en lo que dejan libre las tarjetas (`ArchiSimApp::free_area`, `fit_area`, `View::shift_to`), igual en plantas, secciones, planos y vistas de dibujo; el cubo de vistas, la barra de aspectos y los avisos del 3D, la pastilla de plantilla de la planta y la barra de calles también van ahí.
  - Un clic en una tarjeta no la pone por encima de los diálogos abiertos (`keep_dialogs_above`).
  - Vista → «Paneles flotantes» (preferencia `paneles_flotantes`; **apagada por defecto desde el 27/11**: a Antonio no le convenció, la estructura se ve más débil y el sitio ganado en las esquinas no sirve; quiere fijas la columna izquierda, la cinta y la barra superior) vuelve a la ventana de antes, con los paneles a los lados del dibujo. Las pruebas usan la de antes; `floating_panels_leave_the_drawing_whole` prueba la nueva.
- **Pendiente** de W10: el ancho de la columna de herramientas no se arrastra con los paneles flotantes (vale el de antes); el 3D se centra en la ventana entera, no en lo libre. Pestañas de texto en cada panel, «Varios» con varios elementos, barra de herramientas estrecha y barra superior mínima. De ArchKit, lo mismo que en la 197.
- **Qué debe probar Antonio**:
  1. Abre un proyecto: el dibujo debe llegar a los bordes de la ventana y los paneles flotar encima con sombra. Pulsa Inicio: la planta se encuadra entre los paneles.
  2. Dibuja muros cerca de un panel y pasa el ratón por encima de él: el panel manda (no se dibuja debajo).
  3. Abre una sección, el 3D (el cubo y la barra de aspectos deben verse) y una tabla (debe quedar libre entre los paneles).
  4. Pliega herramientas y navegador con ‹ y ›: el dibujo queda casi limpio.
  5. Vista → apaga «Paneles flotantes» y vuelve a encenderla.

## 2026-11-26 (197) · v0.116: W10, primera tanda: tramas de ArchKit y paletas más limpias

Rama `bloque/w10-paneles`, sobre `bloque/w3-bonito` (PR #244, sin unir). Antonio mandó su ArchKit Studio v2.2 (una biblioteca de tramas y bloques en HTML que hizo él) para adoptar sus tramas, estilos e interfaz, y pidió hacer W10 (`docs/WORKFEEL.md` §6, punto 19). Formato versión 125 (solo para que las anteriores avisen); sin cambios de IFC.

- **Hecho**:
  - **Piezas teñidas en las tramas** (como las piedras, tablas y baldosas «de acento» de ArchKit): `archisim_draft::hatch::hatch_lines_and_tints` da, además de las líneas, las piezas enteras dentro del sombreado que van un tono más oscuras (`Canvas::tint`, `tint_box`, `blob_tints`); la planta las pinta con el color de la trama al 16 % (`TINT_OPACITY` en `drafting::draw_hatch_paths`) y las tarjetas del selector también. Las llevan las tablas (una de cada cinco), espiga (una diagonal de cada tres), damero, piedras, sillería, caliza, guijarros, terrazo (sus lascas grandes), adoquín de hormigón, baldosa hexagonal, hidráulica (su círculo), gres, ladrillo, tierra y cubierta vegetal.
  - **Nueve tramas de ArchKit** dibujadas a nuestra manera (pieza a pieza, a tamaño real): escama, octógono y taco (tacos teñidos), baldosa con puntos, ladrillo flamenco (tizones teñidos), ladrillo vertical, hormigón en sección (árido, motas y diagonales), tapial (tongadas con juntas a trazos, una de cada dos teñida), aislante en serpentina (la línea de bucles de siempre) y celosía de rombos; familia nueva «Diagramática». 50 texturas en total.
  - **Cinco estilos de ArchKit** como estilos de presentación (`standards::EDITORIAL_LOOKS`, `editorial_looks`): Editorial, Sol marengo, Terracota maximalista, Botánico y salvia y Cobalto y rosa: papel, tinta, color de acento y muros cortados de cada uno, con aguadas. Vienen con los proyectos nuevos y en «Estilos de partida».
  - **W10, paneles más limpios**:
    - Los grupos de Propiedades con el título en versalitas grises espaciadas sobre una línea fina y la flecha a la derecha, sin la barra de color (`props::group`).
    - Las columnas se pliegan: «‹» junto al nombre de la disciplina pliega herramientas y propiedades a una tira con «›»; «›» junto a «Navegador» lo pliega a una tira con «‹» (`fold_button`, `ArchiSimApp::tools_folded`, `FOLDED_WIDTH`).
    - Deslizador con su casilla para la escala y el giro de las tramas de los locales y de los sombreados (`props::slider_value`).
    - El selector de tramas con buscador y una píldora por familia, tarjetas con borde al pasar y títulos de familia en versalitas (`hatch_ui::pattern_grid`, `pill`).
- **Pendiente** de W10: el dibujo a toda la ventana con los paneles flotando encima, pestañas de texto en lo alto de cada panel (Propiedades · Capas · Biblioteca), «Varios» cuando hay más de un elemento elegido, la barra de herramientas vertical estrecha y la barra superior mínima. De ArchKit: los bloques con más vida (cama con mesillas y lámparas, sofá capitoné con alfombra de flecos, isla con taburetes, armario con perchas…), la sombra editorial bajo los muebles y la leyenda numerada de la sección 1:10.
- **Qué debe probar Antonio**:
  1. Elige un local, abre su trama en Propiedades y mira el selector: buscador arriba, píldoras por familia, tarjetas con piezas teñidas. Prueba «Escama», «Octógono y taco», «Ladrillo flamenco» y «Tapial».
  2. Mueve los deslizadores de escala y giro de esa trama.
  3. Pliega las herramientas con «‹» y el navegador con «›»: el dibujo debe ganar el sitio; vuelve a abrirlos.
  4. Pon a una planta el estilo «Editorial», «Terracota maximalista» o «Cobalto y rosa» (en un proyecto anterior, Gráficos → Estilos de presentación → «Estilos de partida»).

## 2026-11-25 (196) · v0.115: W3 ampliado, primera tanda: la planta bonita por defecto

Rama `bloque/w3-bonito`, sobre `bloque/w2b-sin-friccion` (PR #243, sin unir). Puntos 5, 6 y parte del 8 de `docs/WORKFEEL.md` §6. Formato versiones 122 (las aguadas de los estilos de presentación), 123 (el inicio de la trama del pavimento) y 124 (trece tramas nuevas, la trama de cada material en las secciones y los estilos con tramas en los cortes); sin cambios de IFC. Los proyectos nuevos traen un estilo y una plantilla distintos; los existentes no cambian.

- **Hecho**:
  - **Estilo «Lápiz»** (`archisim_library::standards::working_look`, `WORKING_LOOK`), al estilo de las plantas de Synaps: papel blanco, líneas gris medio a 0,6 del grosor, rellenos muy claros y muros y pilares cortados macizos en gris oscuro. `set_working_look` lo pone en la plantilla «Arquitectura» de los proyectos nuevos, así que la planta de trabajo sale ya presentada.
  - **F7 y el botón «Presentada»** de la barra inferior cambian, solo en esta sesión, entre la planta presentada y la técnica (`ArchiSimApp::technical_look`, `screen_style`, `toggle_technical_look`); la vista y su plantilla no cambian.
  - **Remates de los extremos de muro**: los tipos de muro de varias capas de la plantilla envuelven sus capas exteriores alrededor de los extremos libres (`Wrap::Both` en `add_library`), en lugar de enseñar todas las capas.
  - **Pavimento por el nombre del local** (`archisim_library::floor_fill_for`, `editor::with_auto_floor`): al crear un local o cambiar su nombre o su uso, toma tarima en dormitorios, estar, comedor, pasillos y despachos; baldosa en cocinas, baños y aseos; losas en terrazas; hormigón en garajes y trasteros. Uno elegido a mano se respeta. Se ve en las plantas presentadas.
  - **Sofás y butacas limpios en alzado y sección** (aviso de Antonio: «salen con decenas de líneas»): las partes acolchadas (cojines, asientos, almohadas, mantas y las partes blandas de los modelos del taller; `Model::object_upholstery_materials`) solo dibujan su contorno y los pliegues de más de 60° (`SOFT_CREASE_COS`), no las facetas de sus caras redondeadas. Prueba `sofas_are_drawn_with_few_lines` (con `ARCHISIM_SOFAS_OUT`, el alzado de doce sofás y butacas).
  - **Símbolos de planta, primera tanda** (`families/muebles.asfam`, piezas comunes nuevas `soft_box`, `soft_pad`, `soft_oval`, `soft_oval_thin`: esquinas redondeadas y relleno blanco que tapa el pavimento): sofá, sofá rinconera, butaca, cama, cama infantil, mesita, silla, mesa con sus sillas (metidas un poco bajo el tablero), mesa de centro, escritorio, armario (con perchas), cómoda, inodoro, bidé, lavabo, plato de ducha, bañera, frigorífico, lavadora y fregadero del módulo bajo. Cada familia sube su versión. Hoja de símbolos con `ARCHISIM_SIMBOLOS_OUT` (y `ARCHISIM_SIMBOLOS_FAMILIAS` para elegir familias) en `symbol_sheet_tests`.
  - **Símbolos de planta, segunda tanda**: columna, isla y altos de cocina, planta de interior y macetón (hojas blancas con su nervio, `leaf`, también en presentación en lugar de la mancha de color), aparador, mueble de TV con su televisor, estantería con lomos de libros, mesa auxiliar, puf, piano de pared y de cola, silla de oficina con su pie de cinco radios, mesa de reuniones, tumbona, sofá, silla y mesa de terraza (con sus sillas alrededor, `table_chair`). Piezas comunes nuevas `table_chair` y `leaf` en `muebles.asfam`.
  - **Símbolos de planta, tercera tanda**: oficina (puestos de trabajo con sus sillas y pantallas, recepción, armario de oficina), bares (barra, mesa alta, silla y taburete), tiendas (estantería con género, mostrador con caja, mesa expositora, probador con cortina, burro con perchas) y calle (banco de listones, papelera).
  - **Árboles y camas con más vida** (Antonio: «replantear la forma de los árboles con este estilo cuidado»; las camas «demasiado esquemáticas»). Árbol: copa nueva «hojas» (por defecto, y en el árbol grande, en flor, otoñal y el olivo de la plantilla): borde de lóbulos, matas de hojas dentro y trazos de hojas sueltos, en aguada clara; arbusto: corona de hojas puntiagudas (`leaf`). Camas: almohadas mullidas (`pillow`, de lados abombados con sus pliegues), edredón con bordes que ondulan, embozo doblado, una esquina vuelta y pliegues suaves, y una manta a los pies.
  - **Los árboles de «Vegetación» también** (los de la demo y los que trae el entorno): estilo de presentación nuevo «dibujada» (`PlanStyle::Drawn` en `archisim-flora`: borde en nube, las matas de hojas de la copa dentro y trazos de hojas sueltos; por debajo de 1 cm en el papel, la nube sola). Es el estilo por defecto de la familia Vegetación (versión +1) y el de los 24 árboles de hoja de la biblioteca que iban en nube, follaje, hojas o dentado; coníferas, palmeras y arbustos no cambian.
  - **Tramas del pavimento colocadas a mano, como en Synaps** (formato versión 123): `FloorFill::origin` (`start()`), el punto donde empieza la trama y sobre el que gira y crece; la planta la dibuja desde allí (`rooms::draw_floor_fills`, un `<g transform="translate">`). Con el local elegido, en planta salen tres tiradores (`drag::Grip::FillStart`/`FillTurn`/`FillScale`, `fill_handles`, `dragged_fill`): un círculo con cruz para moverla (se fuerza a las esquinas como todo), el punto naranja en su anillo para girarla (se engancha a las direcciones de los muros del local y cada 15°, a menos de 3°; si no, grados enteros) y la flecha de su brazo para cambiar su tamaño (centésimas); mientras se arrastra, el giro o la escala junto al cursor (`draw_fill_handle`). Los pavimentos automáticos y el de «Dibujar el suelo» empiezan en la esquina de abajo a la izquierda del local (`fill_corner`); en Propiedades, «Inicio: En la esquina / En el centro». Al mover, girar o copiar un local, su trama va con él (`xform::room`). Prueba `floor_patterns_are_laid_by_hand`.
  - **Tramas «como las de Synaps», segunda vuelta** (formato versión 124). Trece texturas nuevas dibujadas pieza a pieza con trazo a mano (`archisim_draft::textures`), con dos familias nuevas en el selector:
    - Madera: tarima en espiga (`herringbone`, tablas de 7 × 50 cm a 45°, con vetas propias, `board_grain`, en ejes girados con `turned`) y parqué en damero (`basket`).
    - Cerámica: baldosa hexagonal, baldosa hidráulica (círculo, cuartos en las esquinas y pétalos), gres gran formato (60 × 120 a tercios, con alguna veta) y azulejo metro.
    - Jardín: arena (granos más densos en ondulaciones, algunas ondas), césped dibujado mata a mata y cubierta vegetal (hojitas con su nervio).
    - Para los cortes: ladrillo en hiladas (tendeles y llagas dobles), enlucido, lana mineral (fibras rizadas) y tierra con piedras.
    - Las tarjetas del selector son algo más grandes (112 × 72) y ya no aplastan la muestra (`paint_swatch` mantiene la proporción).
    - Pavimentos por nombre: cocinas y lavaderos con gres gran formato, jardines con césped dibujado.
  - **Cada material con su trama en las secciones** (`Material::texture`, `Model::set_material_texture`): la plantilla se la da por nombre y categoría con palabras enteras (`archisim_library::material_texture`, `add_material_textures`): ladrillo, lana y XPS, enlucidos y morteros, hormigón, tierra, grava, madera, piedra; telas, vidrio y metal no llevan. En Tipos y materiales, la fila «Trama en las secciones» (interruptor y selector).
  - **Estilo «Lápiz con tramas»** (`standards::textured_look`, `PresentationStyle::cut_textures`): como «Lápiz», pero cada capa cortada lleva la trama de su material sobre una aguada clara en lugar del macizo gris (`fill_cut`, que sirve a planta y sección; `TEXTURED` en `presentation::begin`). Está en todo proyecto nuevo y en «Cargar estilos de la plantilla»; en un proyecto anterior, al activar «Tramas en los cortes» en cualquier estilo, los materiales reciben su trama si ninguno tenía. En el diálogo de estilos, los interruptores «Aguadas» y «Tramas en los cortes». Prueba `sections_cut_with_textures`.
  - **Más árboles a mano**: pinos, coníferas (ciprés, abeto, cedro, araucaria, sabina) y arbustos (romero, lentisco, adelfa, mirto, coscoja, pitosporo, boj, taray) con el estilo «dibujada»; las palmeras, con una docena de foliolos por lado inclinados hacia la punta y ninguno junto al tronco, donde se cruzaban todas las hojas (`frond_mark`).
  - **Comedores ya montados**: familia «Mesa redonda» (`mesa_redonda.asfam`, sillas en corro con `ring_chair` de `muebles.asfam`; en 3D `props:fine_round_table`, el tablero redondo sobre su pie en cualquiera de las ocho colecciones, `round` en `tables::dining` y `chairs_around`) y tipos de catálogo «Comedor de 4 · 140×80», «de 6 · 180×90», «de 8 · 240×100», «Mesa redonda Ø120 · 4 sillas» y «Ø150 · 6 sillas».
  - **Tramas también en los alzados**: en un estilo con «Tramas en los cortes», las caras vistas de frente de muros, forjados, cubiertas, pilares y vigas llevan la trama de su material sobre su color (`section::Face::texture`, dibujada tras cada cara y bajo lo que tiene delante); las caras que se ven de canto (más de 60°) no.
  - **Conjunto de salón** (`conjunto_salon.asfam`, `props:fine_living_set`): sofá contra la espalda, alfombra, mesa de centro y hasta dos butacas enfrentadas, cada pieza el modelo de su colección; sus partes se hacen por separado y se juntan con `Builder::merge`, que renombra los papeles de la alfombra (`rug`, `rug2`, `rug3`, `rug_fringe`, `rug_weave`) para que no tomen la tapicería del sofá. Tipos «Conjunto de salón con dos butacas» y «… con una butaca».
  - **Cantos de forjado rematados: hoja exterior pasante** (decidido por Antonio el 26/11). En la plantilla, el revoco («Mortero monocapa»), el aislante («Lana mineral») y la hoja exterior de la fachada, ahora un material propio «Ladrillo perforado (hoja exterior)», llevan prioridad de intersección 950 (`PASSING_PRIORITY`), por encima de la estructura de los forjados (900). Así un muro de fachada que sube hasta la cara superior del forjado, o baja hasta la inferior de la solera, pasa por delante de su canto, y la hoja interior y el yeso se paran en el forjado. Los muros de carga de «Ladrillo perforado» siguen recibiendo los forjados. En la demo, los muros de fachada arrancan del fondo de la solera (`base_offset` = −espesor). Lo ven igual la planta, las secciones, el 3D y el IFC, que valida.
  - **Las aguadas solo en los rellenos** (`PresentationStyle::line_tone`, `dim::map_colours_by`): las líneas de color conservan su tono por luminosidad, así que en «Lápiz» se ven las tablas de la tarima y las curvas de nivel, que antes quedaban casi blancas.
  - **Aguadas** (`PresentationStyle::washes`, formato versión 122): en un estilo con aguadas, lo que tiene color propio (hojas de los árboles, materiales, locales de color) pasa a los tonos claros de la paleta, como un dibujo a lápiz, y solo los grises van por su claridad. «Lápiz» las lleva: los árboles, arbustos, setos y plantas salen blancos con sus líneas, como en Synaps, en lugar de manchas grises.
  - Los objetos se dibujan en planta de más bajo a más alto (`draw_objects`, por `object_type_box_3d`): las alfombras quedan debajo de los muebles.
  - «Lápiz» con líneas al 85 % (antes 60 %) y grises algo más oscuros: los muebles se leían demasiado claros.
  - La prueba de los 10 minutos escribe también la planta tal como se ve (`diez-minutos-planta.svg`). Pruebas: `a_new_plan_is_presented_and_f7_shows_it_technical`, `floors_by_the_name_of_the_room`.
- **Pendiente**: de W3 ampliado, los símbolos que quedan (deporte, parque y el resto del mobiliario urbano), los conjuntos ya montados y los alzados propios de los muebles (punto 7), las tramas con carácter y el selector en tarjetas con escala, giro, trazo y opacidad (resto del 8), y los cantos de forjado. Después, W10.
- **Qué debe probar Antonio**:
  1. Archivo → Nuevo: dibuja unos muros. La planta debe verse con los muros macizos en gris oscuro y líneas finas grises, sin tener que elegir nada.
  2. F7 (o el botón «Presentada» abajo): cambia a la planta técnica con sus capas; F7 otra vez, vuelve.
  3. Termina un muro de fachada suelto y mira el extremo en la planta técnica a 1:20: el enlucido y el revestimiento deben doblar la esquina y cerrar el muro.
  4. Haz locales y llámalos «Dormitorio», «Baño», «Terraza»: cada uno con su suelo (tarima, baldosa, losas).
  6. Coloca sofá, cama, mesa con sillas, inodoro y lavabo: en planta deben verse con esquinas redondeadas, cojines y almohadas, tapando el suelo de madera o baldosa, y la alfombra debajo del sofá.
  5. Un alzado o sección con sofás y butacas: deben verse por su contorno y sus cojines, sin el rayado de decenas de líneas.

## 2026-11-25 (195) · v0.114: W2b, dibujar y tocar sin fricción

Rama `bloque/w2b-sin-friccion`, sobre `bloque/w0-diez-minutos` (PR #242, sin unir). Primer bloque de la lista de Antonio del 25/11 (`docs/WORKFEEL.md` §6, puntos 1–4 y el forzado de 16 bis). Sin cambios de formato ni de IFC.

- **Hecho**:
  - **Espacio invierte el muro al dibujarlo** (`WallSettings::flipped`, `oriented`; `flip_wall_tool`): el muro en curso y los siguientes van al revés, con la cara exterior al otro lado de la línea pinchada, que sigue siendo su línea de referencia. Con la flecha, Espacio ya invertía los muros seleccionados.
  - **La puerta se coge por su hoja**: `pick_all` toma una puerta o ventana también dentro de la envolvente de su símbolo de planta (hoja y arco de apertura, `archisim_plan::opening_symbol_points`, `pick::convex_hull`), con prioridad sobre el muro, el local y el forjado. Solo se calcula cerca del hueco.
  - **Tiradores más grandes**: se cogen desde 16 px (`GRIP_REACH`; elegir sigue en 10 px), cuadrados de 9 px (12 px bajo el cursor), rombos y círculos de 6 px, flechas y anillos de los objetos un 25 % más grandes.
  - **Ver antes de colocar**: el ascensor, los aparatos y las escaleras hechas (antes del primer clic) se ven bajo el cursor en planta y en 3D (`Would::Elevator`, `Device`, `Stair`; `elevator_spec`, `device_spec`, `preset_stair_spec`). En planta, lo que aún no está lleva encima un velo azul transparente con su borde (`PlanGhost::made`), para todo lo que se coloca o dibuja.
  - **Encajar el entorno con forzados**: los clics de Mover, Girar y Dos puntos cogen esquinas, bordes y puntos medios del proyecto y del entorno, con rastreo desde el último punto y su rótulo; los volúmenes y edificios del entorno ya son puntos de forzado para todas las herramientas (`snap_filtered`). Junto al cursor sale el ángulo que gira o lo que se mueve.
  - El boceto del muro en curso (capas y «ext.») sigue también el giro de Espacio; antes se veía el muro anterior y el nuevo a la vez (aviso de Antonio).
  - Empujar, Desfasar y Deformar no se pegan a los contornos de los volúmenes (miden desde su propia cara), y un extremo de una cota temporal sigue ganando a un tirador que no esté justo debajo (a 10 px).
  - Pruebas: `space_flips_the_walls_being_drawn`, `handles_are_taken_from_farther`, `what_is_placed_is_seen_before_the_click`, `fitting_the_surroundings_snaps_its_points`, `pick::a_door_is_taken_by_its_leaf`.
- **Pendiente**: el dial de Synaps y «este borde recto» para girar el entorno (W8); W3 ampliado y W10.
- **Qué debe probar Antonio**:
  1. Muro: pincha el primer punto, pulsa Espacio y sigue dibujando: las capas exteriores deben pasar al otro lado de la línea; Espacio otra vez las devuelve.
  2. Una puerta en una planta: pincha en su hoja o en su arco, dentro de la habitación: se elige la puerta, no el muro ni el local.
  3. Elige un muro o una puerta: los cuadraditos son más grandes y se cogen sin afinar tanto.
  4. Ascensor, Aparato y Escalera recta: antes de hacer clic se ve dónde va a quedar, con un velo azul.
  5. Archivo → Traer el entorno, y luego Encajar → Girar: los tres clics se pegan a las esquinas y bordes de los edificios y calles, y junto al cursor sale el ángulo.

## 2026-11-25 (194) · v0.113: W0, la prueba de los 10 minutos

Rama `bloque/w0-diez-minutos`, sobre `bloque/w2a-punteria` (PR #241, sin unir). Sin cambios de formato ni de IFC.

- **Hecho**: la prueba `ten_minute_house` (`app/tests.rs`) dibuja con clics y teclas simulados la vivienda de `docs/WORKFEEL.md` §4 (10 × 9 m: fachadas en cadena cerrada, tres tabiques, una puerta de entrada, tres de paso, cuatro ventanas, el forjado, cuatro locales con nombre) y saca la lámina A3 de presentación en PDF. Cuenta clics en el dibujo, teclas y clics en paneles por paso, escribe `diez-minutos.txt` (y el PDF) en `ARCHISIM_TEST_OUT` y falla si el total pasa del último apuntado (`LAST`, hoy 90).
- **Lo que dicen los números (v0.113)**: Fachadas 5 clics + 1 tecla; Tabiques 6 + 4 teclas + 2 en paneles (elegir el tipo); Puertas y ventanas 8 + 2; Forjado 5 + 2; Locales 4 clics + 42 teclas + 4 en paneles; Lámina A3 en PDF 1 tecla + 4 en paneles. **Total 90**. Lo que más cuesta es nombrar los locales (casi la mitad de las teclas) y el forjado, que repite el contorno que los muros ya cerraron: es justo lo que ataca W2 («¿Hacer estancia?» al cerrar el recinto, con un nombre propuesto por su tamaño). En la lámina, las puertas de paso abren hacia el salón y el título del cuadro de superficies roza el texto «Planta baja».
- **Pendiente**: la parte de Antonio (§4: la misma vivienda a mano, con tiempo y atascos, y en ArchiCAD como referencia); después, W2.
- **Qué debe probar Antonio**: la prueba de §4 a mano en esta versión, cronometrada, apuntando cada duda o cosa hecha dos veces. Con eso y estos números se decide W2.

## 2026-11-24 (193) · v0.112: W2a, puntería y muros sencillos

Rama `bloque/w2a-punteria`, desde `main` (0.110; el PR #240 de la SUMO, con la 0.111, sigue sin unir). Primer bloque de `docs/WORKFEEL.md`, que se sube al repositorio en esta rama. Sin cambios de formato ni de IFC.

- **Hecho**:
  - Alcance del forzado de las herramientas de dibujo a 18 px (`SNAP_REACH`; el de pinchar elementos sigue en 10 px).
  - Histéresis: `snap::hold` guarda el punto cogido mientras el cursor está a menos de 1,5 alcances; otro punto solo lo sustituye si el cursor queda a menos de la mitad de distancia de él. Se olvida al cambiar el modelo, la planta o la herramienta.
  - Rótulo junto al cursor (`snap_caption`): el nombre del punto, y con el Muro «Extremo · continúa el muro», «Sobre la cara · encuentro en T» o «Cerrar». «Sobre arista» pasa a «Sobre la cara».
  - Cierre de la cadena de muros desde 1,5 alcances del primer punto, con dos muros dibujados, por encima del rastreo.
  - La cadena por defecto, doble clic o Esc para terminar y la longitud tecleada ya estaban; quedan cubiertos por las pruebas `points_are_taken_from_afar_and_kept` y `chained_walls_close_by_their_first_point`.
- **Pendiente**: W0 (la prueba de los 10 minutos) y W2 según `docs/WORKFEEL.md` §3. El rótulo no sale aún en las vistas de dibujo ni en 3D.
- **Qué debe probar Antonio**: herramienta Muro en una planta vacía.
  1. Dibuja tres muros seguidos y acerca el cursor al primer punto sin acertar: debe poner «Cerrar»; un clic cierra el recinto y termina la cadena.
  2. Acerca el cursor a la esquina de un muro desde un poco lejos: debe cogerla y decir «Esquina» o «Extremo»; mueve un poco la mano y el punto no debe saltar.
  3. Con un muro empezado, teclea 4500 sin pinchar en nada y pulsa Intro: un muro de 4,50 m hacia donde apunta el ratón.
  4. Pasa el cursor por la cara de un muro: «Sobre la cara · encuentro en T».

## 2026-11-23 (192) · v0.111: la nave SUMO como gemelo digital

Rama `bloque/sumo-gemelo`. Antonio pidió unir la 0.110 a `main` (hecho, #239) y rehacer la SUMO «mucho más precisa» desde seis láminas nuevas (plantas baja, primera y cubierta, sección transversal, alzado delantero desplegado y alzado trasero del aparcamiento), corrigiendo los tropiezos del primer modelo. Sin cambios de formato.

- **Hecho**:
  - `scripts/montar_dxf/por_plantas.py`: aplana cada planta (bloques dentro de bloques) y la lleva a las coordenadas de la baja (primera: +0,7505, −7,3625; cubierta: +17,2735, +2,0425, comprobado con pilares, ascensores y parcela). Guarda cada bloque con su caja (centro, largo y ancho en sus ejes).
  - `scripts/montar_dxf/gemelo.py`: la descripción del gemelo. Muros de las dos líneas de corte; contorno de cada planta cerrando lo dibujado (y la proyección de la baja en la lámina de la primera); lo que queda del contorno sin muro ni vidrio es cristalera en la fachada delantera y muro de fachada en la trasera y la norte; locales por los huecos que cierran muros, vidrios y puertas cerradas, con nombre por su contenido; escaleras leídas de las huellas de PROYECCIÓN; ascensores, placas, lamas, pilares, jardineras y objetos de los bloques; vacíos por los rectángulos tachados.
  - Alturas de la sección (suelos terminados ±0,00, +4,55, +8,50, castillete +12,03; falsos techos 3,35 y 2,80; puertas interiores 2,08, la sección acota 2,03 de hoja) y de los alzados (cristalera de la baja hasta +3,45 con puertas de 2,40; ventanas de la primera 0,65–3,35 delante y 1,15–3,35 / 0,85–3,35 detrás; castillete 1,20–2,95).
  - `archisim montar`: WALLTYPE, SLABTYPE, CURTAINTYPE y CURTAIN con módulos y puertas, STAIR, LIFT, PV, OBJECT, CEILING, desfase de coronación y `libre` en WALL, cota en SLAB. Prueba `types_glazing_stairs_lifts_and_more_build`.
  - IFC: `IfcStair` `USERDEFINED` con su `ObjectType` («Escalera de N tramos»). `validate_ifc.py` con pila grande: las cadenas de diferencias de un forjado con muchos muros desbordaban la recursión de las reglas EXPRESS.
  - Para que el volumen cuadre en IFC: los muros de la primera paran bajo la cubierta (que apoya en ellos) y los petos son muros propios sobre la cubierta; nunca dos forjados sobre el mismo suelo de una planta.
- **Segunda vuelta (lo que vio Antonio al abrirla)**: muros cortina hasta la cara inferior del forjado (campo de desfase en CURTAIN); puertas automáticas correderas por sus hojas (rectángulos de 1,5 cm en CARPINTERÍA, de dos en dos) dentro de su hueco, con montante a +2,45 (`CURTAINTYPE` con travesaño fijo); en los bordes de fachada sin muro leído, muro si SECCIÓN dibuja su cara interior y vidrio si la carpintería lo dibuja; pavimento de aglomerado en la parcela (PARCELA) fuera del edificio; mobiliario por familias con sus medidas (`OBJFAM`): equipos del obrador y del aula de pastelería por los bloques con nombre, góndolas por los rectángulos de MOBILIARIO de la tienda, cajas junto a las sillas de cajero, despachos y oficinas por los rectángulos de MOBILIARIO y MOB OFICINA. La cubierta salía con media superficie abierta: el recorte de orejas (`solid::triangulate`) se quedaba atascado con contornos de muchos huecos y dejaba el resto sin triangular; ahora, si se atasca, recorta la esquina convexa con menos vértices dentro.
- **Tropiezos del primer modelo**: 1 alturas supuestas → medidas en sección y alzados; 2 muros de una hoja → tipos con capas; 3 fachada sur ciega → cristalera; 4 sin escaleras ni ascensores → 7 tramos y 2 ascensores; 6 lamas supuestas → ancho del plano y alto de la sección; 7 sin placas → 164. El 5 (vestíbulo de 99,17 m²) no se puede comprobar: estas láminas no traen nombres ni superficies de locales, los nombres se deducen.
- **Pendiente**: los nombres de los locales (son deducidos: «Despacho», «Oficina», «Sala»…); los huecos de la fachada trasera del aparcamiento por su posición en el alzado (ahora salen de la planta); las plazas de aparcamiento como superficie con plazas; el equipamiento del obrador (solo van mesas); la terraza de la cafetería no viene dibujada en estas láminas.
- **Qué debe probar Antonio**: abre `nave-sumo-gemelo.archisim` (te lo paso). Mira en la sección transversal las cotas de suelo y los falsos techos; en 3D la cristalera de la tienda y su curva, los accesos con sus puertas, el castillete de madera con su cubierta, las placas y las lamas; en planta, que los locales caen donde tus recintos y dime los nombres reales de los que salen como «Sala», «Despacho» u «Oficina».

## 2026-11-21 (191) · v0.110: el resto de los remates del territorio

Misma rama `bloque/territorio-remates` (PR #239). Antonio pidió «haz la lista que falta»: todo lo que quedaba de `docs/TERRITORIO.md` §7, en tres tandas. Antes, un arreglo de la integración continua: en Windows una junta de espiga que pasaba justo por las esquinas de un alcorque quedaba dentro por redondeo; ahora se quita lo que cae en un hueco. Formato: sigue en la versión 121 (aún no está en `main`), con lo nuevo añadido.

- **Nudos (N1).** `NodeSettings::shift` (centro desplazado en los ejes del nudo: `cut` de cada brazo − desplazamiento·dirección, sin bajar de sus esquinas; `Junction::centre`), `ArmSettings::flatten` (el nudo sigue esos metros por el brazo y `Junction::top_under` baja de `top` a la cota de la calle; `Junction::flattened`), `NodeSettings::hammer` (`crossroads::hammerhead`: martillo de medio `end_radius`, bordillo y acera con `strip`). En la app, rombo del centro y esquinas de isleta como tiradores (`node_ui::Grab::Centre`, `IslandCorner`, `apply_node_grab`), y todo sobre la vista 3D (`node_grips_3d`, `draw_node_3d`, `node_grab_3d`).
- **Carriles (N3).** `crossroads::u_turn_arrow` para ↶; quitar la última conexión deja el carril sin salida (`turns` a `Turns::NONE`); tranvía: `Arm::trams_in`/`trams_out`, `Junction::trams` con `tram_connections`.
- **Tramos y sustituir (N4).** `LifeOptions::stretch` y `tree_type`/`lamp_type`/`bench_type`/`bin_type`; «Amueblar el tramo» en «Por tramos» (`skin_furniture`). «Sustituir todos»: `replace_ui::AreaPick` (rectángulo, contorno, parcela o manzana), `area` es un polígono, dibujado en planta.
- **Superficies (N5).** `Bays::accessible`, `numbered`, `side`; `UrbanSurface::bays_placed` (`PlacedBay`), `bay_lines` desde ellas, `accessible_paint` (azul y blanco, `ACCESSIBLE_BAY` 3,70 m, `TRANSFER_AREA`), `bay_numbers`; pinturas vial azul y blanca al editar.
- **Ocultar y soltar (N6).** Las flechas, líneas de detención e isletas de los nudos son piezas (`Junction::arrows` con `NodeArrow`; `arm_paint` y `marks` sin las ocultas); `Model::detach_arrow` y `detach_sign` (tipo «Stop/Ceda el paso/Semáforo (señal suelta)» de «Señal de tráfico»); la ficha pasa a «Soltar piezas»; clics de piezas en 3D.
- **Manzanas (N7).** «Pincel de zona» (`BlocksState::brush`, `zone_brush_at`, `zone_brush_done`).
- **Área grande (N8).** `CartoOptions::turn`, `outline`, `terrain_points` (`TERRAIN_POINTS`), `polygonal`, `reach` (las descargas la usan); `GroundIndex` para el terreno fino; contorno dibujado en planta (`carto_outline_pick`, `start_carto_outline`); `Road::toward` (archivo e IFC `ArchiSim_Road.Toward`), `Model::name_outside_ends`, `compass_of`, rotulado en planta y mapa, «Hacia» en Propiedades.
- **Tráfico (N9).** `traffic::Vehicle` (coche, autobús, tranvía de tres módulos), tramos por vía de tranvía y caminos por `Junction::trams`, `gap_between`, `traffic_solids_near` con los modelos de `props` para los `NEAR_MODELS` más cercanos a la cámara.
- **Trazado (N2).** `street_bar::draw_trace_dims` (arco del giro y radio con su centro) y `draw_grade_pick`.

Pendiente: el término municipal como contorno (no hay fuente gratuita a mano), el mobiliario guardado en el tramo (hoy es una orden), soltar las líneas entre carriles, modelos en el render, y lo que ya estaba (despiece del encintado, prioridad a la derecha, ciclo de semáforos, capas del mapa, parcelación del Catastro, peatones en plazas).

Qué debe probar Antonio (`cargo run --release -p archisim-app`, o `archisim nudos out/` y abrir `out/nudos.archisim`):
1. En `nudos`, la Calle Alta acaba en **martillo**; el cruce Mayor–Pino tiene el **centro 3 m al este** (arrastra el rombo con la herramienta Nudo); el Olmo llega **aplanado** a la Calle Real. Cambia a la vista 3D con el nudo elegido: se ven sus conexiones y sus tiradores, y se arrastran.
2. En un cruce, Conectar carriles a mano y quita las tres conexiones de un carril: se queda sin salida. Pon a un carril «Cambio de sentido» y mira su flecha.
3. Una calle con «Plataforma de tranvía»: en el cruce, las vías siguen de frente (morado); con «Tráfico», pasan tranvías y, en un carril bus, autobuses.
4. Un aparcamiento con 2 plazas de **movilidad reducida**, **numeradas**, y cambia «Siguen el lado».
5. «Soltar piezas» sobre una flecha o una señal de un cruce; luego muévela.
6. Manzanas → **Pincel de zona** sobre varias parcelas; luego «Rehacer».
7. «Sustituir todos» → **Contorno** o **Parcela o manzana**. En una calle con tramos, «Amueblar el tramo» con una farola elegida.
8. Traer el entorno con **Recuadro girado 30°** o **Contorno en planta** y «Detalle del terreno: fino»; las calles que salen dicen «hacia…».
9. Trazar una calle que sale de otra girando: se dibuja el ángulo y, en curva, el radio. Elige una pendiente uniforme con el ratón y mira el tramo naranja entre los dos clics.

## 2026-11-20 (190) · v0.110: remates del territorio, dos tandas

Rama `bloque/territorio-remates`. Antonio pidió seguir con los remates del territorio (`docs/TERRITORIO.md` §7) mientras prueba la 0.109. Sin cambios de formato.

- **Qué se hizo:**
  - Las manzanas siguen a las calles (`archisim_geom::blocks::follow_streets` con `Streets`, `Followed`, `streets_matter`; llamada desde `Editor::transact`, aviso por `Editor::street_note`). Al cambiar las calles, las manzanas que cambian de forma se vuelven a parcelar con la zona que tenían, sin tocar las parcelas bloqueadas ni las dibujadas a mano, y se vuelven a edificar si lo estaban. Los edificios del entorno sobre los que pasa ahora una calle se quitan.
  - Edificios de esquina con dos fachadas: la parcela de esquina (dos lados a la calle, `blocks::street_sides`) se edifica entera con `Model::add_world_building_on`, salvo en la zona de casas con jardín.
  - Tiradores en las esquinas de parcelas y superficies urbanas (`drag::Grip::OutlineCorner`).
  - Pruebas: `plots_and_buildings_follow_a_moved_street`, `a_street_laid_over_buildings_takes_them_away`, `corner_plots_get_a_building_with_two_facades`, `plots_follow_a_street_moved_in_the_editor` y `a_plot_corner_is_dragged`. Fotos de `archisim manzanas` en 3D: la manzana de pisos cierra ya sus cuatro esquinas.
- **Segunda tanda (21/11, Antonio: «haz los remates de la lista»)** (formato 121):
  - plazas con huecos y bordes curvos por «Editar contorno» (`SketchTarget::Surface`, `UrbanSurface::holes`/`hole_edges`) y superficies hundidas que recortan el terreno;
  - aparejos del pavimento (`JointPattern`);
  - tramos teñidos en planta y con tiradores (`Grip::RoadSkinEnd`);
  - frentes mezclados en el casco y en las casas (`block_lots_mixed`, `zone_mix`);
  - flechas repetidas (`ARROW_REPEAT`);
  - ocultar piezas por ventana (`pieces_in`), con las ocultas en gris para devolverlas una a una (`Model::show_piece`, `Road::hidden_shapes`);
  - tarjeta «Tráfico» en la Maqueta (`CatalogAct::Traffic`);
  - peatones que cruzan por los pasos (`Walker::crossing`);
  - calles ya existentes recortadas al área (`Model::clip_roads_to_surroundings`).
  - En `archisim manzanas`, una placita con alcorque en espiga y un jardín hundido en el patio de los pisos.
  - Pruebas: `holes_and_patterns_go_with_the_surface` (con `ARCHISIM_APAREJOS_OUT` dibuja los aparejos), `an_old_town_mixes_its_frontages`, `streets_already_there_are_cut_to_a_new_area`, `people_cross_by_the_zebra_crossings`, la ventana en `hide_pieces_and_let_a_zebra_go` y la plaza con hueco en la prueba de bocetos.
- **Pendiente** (§7): nudos (desplazar el centro, aplanar un brazo, martillo, tiradores en 3D), carriles (cambio de sentido, «sin salida», conexiones en 3D, esquinas de isletas, tranvía), mobiliario por tramo y zona libre de Sustituir, plazas de movilidad reducida, encintado, ocultar en 3D, Catastro, pincel de zonas, recuadro girable, terreno por teselas, destinos de las conexiones, modelos de coches y personas, autobuses y tranvía, marcas de pendiente y cotas al trazar.
- **Qué debe probar Antonio** (`archisim manzanas out/` y abre `out/manzanas.archisim`):
  1. Selecciona la calle norte–sur del medio y arrástrala unos metros. Las dos manzanas parceladas se vuelven a parcelar y edificar, y abajo sale el aviso «2 manzanas vueltas a parcelar…». Ctrl+Z lo deshace todo junto.
  2. Traza una calle nueva que cruce la manzana de casco antiguo: las parcelas se rehacen a los dos lados y no queda ningún edificio sobre la calle.
  3. Mira en 3D las esquinas de la manzana de pisos: cada una es un edificio con fachada a las dos calles.
  4. Selecciona una parcela o una plaza y arrastra una de sus esquinas.
  5. En el patio de los pisos: la placita con su alcorque (selecciónala, «Editar contorno» enseña el hueco, y prueba los aparejos en «Juntas del pavimento») y el jardín hundido en 3D.
  6. Selecciona una calle con un tramo (grupo «Tramos») y arrastra sus extremos; el tramo se ve teñido en planta.
  7. Con «Ocultar piezas», arrastra una ventana sobre las marcas de un carril.

## 2026-11-19 (189) · v0.109: calles plásticas, segunda vuelta

Rama `bloque/calles-plasticas-2`, sobre la de la 0.108 (#237, todavía sin unir). Antonio pidió la segunda vuelta con lo que quedó pendiente en la primera. Sin cambios de formato: los ensanches son cambios de sección (U2).

- **Qué se hizo** (`docs/TERRITORIO.md` §2.15):
  - tiradores de las calles en la Vista 3D (`app/road_grips3d`);
  - tiradores al pasar el ratón en planta (`hover_road`, `grip_here`);
  - extremos sueltos que se pegan a otra calle y, en línea con otra igual, se unen en una (`archisim_geom::road_shaping`: `pull_end`, `join_ends`);
  - cruces pegados que se juntan, al trazar y al moldear (`fuse_crowded`);
  - ensanchar un tramo por su bordillo con transiciones (`Road::widened`, `widen_stretch`, `Grip::RoadWidth`).
  - Pruebas `streets_meet_join_and_widen_by_their_handles`, `a_stretch_widened_by_hand_eases_in_and_out` y las cuatro de `road_shaping`; `tracing_is_pulled_to_crossings_and_warns_when_crowded` ahora comprueba que el cruce se junta en lugar de avisar.
  - el 20/11, lo que quedaba: el extremo suelto que entra en una glorieta por su bordillo y dos calles de tipos distintos que se unen con una transición de hasta 12 m (`JOIN_TRANSITION`); pruebas `a_loose_end_is_pulled_onto_a_roundabout` y `streets_of_two_types_join_with_a_transition`. Unido a `main` con la 0.108 (#237) a petición de Antonio.
- **Pendiente:** nada de esta tanda; lo siguiente, lo que diga Antonio al probarla.
- **Qué debe probar Antonio**: abre un proyecto con calles (por ejemplo, el de `archisim calles out/`).
  1. En planta, con la flecha y nada seleccionado, pasa el ratón por una calle: salen sus tiradores. Coge el redondo de un tramo y cúrvalo.
  2. Traza una calle corta que acabe en el aire. Arrastra su extremo y suéltalo cerca de otra calle: se pega a ella y hace el cruce. Suéltalo en el extremo de otra calle que siga en línea: las dos pasan a ser una (selecciónala para verlo); si eran de tipos distintos, mira la transición en la junta. Suéltalo junto a una glorieta: entra en ella.
  3. Traza una calle que cruce otra a pocos metros de un cruce: en lugar de quedar en rojo, se curva para pasar por ese cruce.
  4. Selecciona una calle y tira hacia fuera de una flecha de su bordillo: ese tramo se ensancha, con transiciones suaves, y el otro bordillo no se mueve.
  5. En la Vista 3D, selecciona una calle y repite 1 y 4 desde allí.

## 2026-11-19 (188) · v0.108: calles plásticas, primera vuelta

Rama `bloque/calles-plasticas`. Antonio, tras la 0.107: «no tiene nada de plasticidad, no se parece en absoluto a Cities: Skylines 2 y no sé cómo escribírtelo». Le propuse cuatro faltas y marcó las cuatro:
- ver la calle real al trazar;
- moldear arrastrando;
- encuentros suaves;
- curvas continuas.

Abrí la aplicación en una pantalla virtual y la manejé con clics para ver lo que él ve: una banda azul tapaba la calle real al trazar, el 3D solo enseñaba triángulos translúcidos sin cruces, y una calle seleccionada tenía un tirador por vértice que hacía picos. Sin cambios de formato.

- **Qué se hizo** (`docs/TERRITORIO.md` §2.14):
  - la vista previa real en planta y en 3D (`road_overlay_3d`, `road_with_met`);
  - los nudos y los tiradores de curvatura (`Grip::RoadNode`/`RoadBend`, `bend_road`, `archisim_core::shape_axis`);
  - el trazo que se pega a los cruces y el aviso en rojo (`NODE_PULL`, `crowded`, `road_crowded`);
  - los quiebros redondeados de OpenStreetMap (`round_bends`).
  - Pruebas `streets_bend_and_their_nodes_move_by_dragging`, `tracing_is_pulled_to_crossings_and_warns_when_crowded`, `pulling_the_middle_bends_it_and_keeps_its_ends`, `pulling_an_end_eases_back_to_the_line` y `bends_are_rounded_but_not_crossings`.
- **Pendiente** (segunda vuelta):
  - tiradores en 3D;
  - enseñar los tiradores al pasar el ratón sin seleccionar;
  - un nudo arrastrado que se une a otra calle;
  - juntar un cruce pegado a otro en lugar de solo avisar;
  - transiciones de ancho.
- **Qué debe probar Antonio**: abre un proyecto con calles (por ejemplo, el de `archisim calles out/`).
  1. Con la herramienta Calle, traza una calle que cruce otra y mira que, antes del clic, ya se ve con sus aceras y su cruce, en planta y en la Vista 3D.
  2. Llévala junto a un cruce: el clic se pega a su centro; si cruzas pegado a otro cruce, la etiqueta se pone roja.
  3. Con la flecha, selecciona una calle: tira del círculo de en medio de un tramo y mira que se curva suave; luego arrastra el cuadrado de un cruce y mira que las calles que llegan se van con él.

## 2026-11-19 (187) · v0.107: las calles de OpenStreetMap como una red

Rama `bloque/calles-osm`. Antonio trajo el entorno de una glorieta de Huelva cruzada por el medio (37°15'46.7"N 6°57'43.4"W) y las calles salieron rotas en trozos que se pisaban, nada que ver con lo fluido de Cities: Skylines 2. Causa: cada vía de OpenStreetMap se traía como una calle suelta. El anillo de la glorieta salía como calles curvas, y cada calzada de las avenidas de dos calzadas como una avenida entera de 30 m. Sin cambios de formato.

- **Qué se hizo** (`docs/ENTORNO.md`, «Las calles como una red»):
  - `archisim_library::osm_streets` (`network`, `OsmStreet`, `Street`, `Ring`): anillos de glorieta con un círculo ajustado (`circle_of`, `sweep`), trozos unidos (`join`) y calzadas emparejadas en avenidas (`pair`).
  - En `carto`: `avenue_section`, que ajusta la mediana al hueco real; las glorietas, con `CartoReport::roundabouts`.
  - En `street_life`: nada de la vida de la calle dentro de las glorietas.
  - Pruebas `a_roundabout_with_a_road_through_and_an_avenue`, `streets_that_turn_or_branch_stay_apart`, `a_road_bent_like_an_arc_is_not_a_roundabout` y `a_roundabout_crossed_by_its_road_comes_in_as_one`. Esta última usa un fichero `.osm` inventado como el de la glorieta; `ARCHISIM_GLORIETA_OUT=carpeta` lo deja escrito.
- **Pendiente**:
  - no se ha probado con los datos reales de esa glorieta: desde aquí no se llega a OpenStreetMap;
  - la calle que cruza por el medio queda cortada por la isleta (la glorieta aún no tiene paso por el centro);
  - los ramales de enlace no se traen.
- **Qué debe probar Antonio**: en un proyecto nuevo, Archivo → Traer el entorno en esa glorieta de Huelva. Mira que sale una glorieta con su isleta ajardinada, que la avenida de dos calzadas llega como una sola avenida con mediana y que las calles ya no se pisan. Si algo sigue roto, guarda el proyecto y mándamelo.

## 2026-11-18 (186) · v0.106: la barra de calles (N10)

Rama `bloque/calles-cs2` sobre `bloque/encajar-entorno` (#234). Pedido de Antonio: una forma de trazar y editar calles como en Cities: Skylines 2, ágil, minimalista y con control de todo. Sin cambios de formato.

- **Qué se hizo** (`docs/TERRITORIO.md` §2.13): `app/street_bar`, la barra flotante de la herramienta Calle en planta, 3D y Maqueta (tipo con tarjetas, modos de trazado, Cuadrícula, Paralela, Mejorar, Terreno, Anarquía y altura con RePág/AvPág) y las medidas junto al cursor (longitud, rumbo, radio y pendiente). Pruebas `a_grid_fits_its_spacing`, `three_points_give_their_radius` y `the_street_bar_lays_grids_parallels_and_upgrades`.
- **Pendiente**: tiradores en 3D para la curva mientras se traza; arrastrar la altura de un tramo ya hecho con la rueda; el resto de §7.
- **Qué debe probar Antonio**: Urbanismo → Calle. Mira la barra abajo. Pulsa «Cuadrícula», haz clic en una esquina, en el final del primer lado y en el fondo: deben salir las calles con sus cruces; Ctrl+Z las quita todas de una vez. Luego «Paralela» y clic al lado de una calle; luego elige otro tipo en el nombre de la barra, «Mejorar» y clic en una calle. Traza un tramo con «Continua» y mira la etiqueta azul junto al cursor; pulsa RePág dos veces y traza otro: debe ir en viaducto a +2 m.

## 2026-11-18 (185) · v0.105: encajar el entorno

Rama `bloque/encajar-entorno`. Pedido de Antonio a raíz de la nave SUMO: el entorno traído se solapaba con el proyecto y no había forma cómoda de moverlo sin saber las coordenadas y el ángulo. Sin cambios de formato.

- **Qué se hizo** (`docs/ENTORNO.md`, «Encajar el entorno»): `archisim-app::context_fit` (`Parts`, `Fit` con `by_two_points`, `fit_context`, que mueve con `xform::transform` lo elegido, la ortofoto y el área, sube con `raise` y corrige georreferencia y norte con `follow_on_the_map`; `buildings_on_the_project`, `preview_lines`) y el panel `app/context_fit_ui` (modos Dos puntos, Mover, Girar y Cota con vista previa en naranja; tecleado; ocultar o quitar lo que pisa el proyecto; ocultar el entorno). Se abre solo al traer el entorno. Mover o girar un terreno lleva ya su borde, explanaciones, levantamiento y zonas pintadas (`xform`), y las plazas giran sus juntas.
- **Pendiente**: tiradores para arrastrar y girar el entorno a mano alzada (hoy, dos clics con vista previa); el entorno marcado como tal en el fichero (hoy se reconoce por su clase: terreno, edificios vestidos, calles, parcelas y lo de Urbanismo).
- **Qué debe probar Antonio**: abre la nave SUMO con su entorno, Urbanismo → Territorio → Encajar el entorno → «Dos puntos»: clic en una esquina de la nave del Catastro, clic en la misma esquina de tu nave, clic en otra esquina del Catastro y clic en la de tu nave. Mira que todo el entorno se mueve junto y la nave no; luego «Quitarlos» en «Lo que pisa el proyecto» y exporta el IFC para ver que sigue en su sitio en el visor.

## 2026-11-18 (184) · v0.104 en `main`: territorio N0–N9 unido

Pedido de Antonio («únelos»). La cadena #220, #222–#231 y #233 (fluidez del territorio, nudos, trazado, carriles, tramos, superficies, ocultar, manzanas, área grande, tráfico y la cuarta vuelta de fluidez) se une a `main` encima de #221 (dibujo aparte, 0.92.1) y #232 (la nave SUMO desde el DXF, 0.93.0). Conflictos solo en documentación, versión y pruebas de la app: se juntan las dos partes. En `NOVEDADES.md` la 0.93.0 lleva lo del territorio y lo de la nave SUMO. Formato `.archisim` versión 120.

- **Qué debe probar Antonio**: actualizar desde Ayuda → «Buscar actualizaciones…» a la 0.104.0 y abrir la nave SUMO (`archisim montar`) y `out/territorio.archisim` para ver que siguen bien.

## 2026-11-18 (183) · v0.104: cuarta vuelta de fluidez del territorio y repaso de §7

Rama `bloque/fluidez-4` sobre `bloque/trafico` (#231). Versión 0.104.0. Sin cambios de formato.

- **Qué se hizo** (`docs/TERRITORIO.md` §4.4 y §7):
  - **Medido** lo de N1–N9 en el sitio de 1 km² (`archisim territorio-grande` y la prueba `territory_scene`). Lo único que pasaba del presupuesto: un nudo, un tramo o una pieza oculta rehacían toda la calle y lo que hay a 30 m de ella. Ahora solo lo de alrededor (`scene_build::local_road_change`): elevar un cruce, de 512 a 95 ms; un tramo, de 430 a 170 ms. Comprobado en `a_kept_scene_is_the_whole_one`.
  - **Tráfico**: los coches no entran en un camino que cruza otro ocupado, y con ceda el paso o stop esperan a quien llega por una calle sin señal (`Way::conflicts`, `waits_to_cross`). Las luces de los semáforos encendidas (`Traffic::lamps`, `lamp_solids`) en la vista 3D, el render y la planta de `archisim trafico`.
  - **Manzanas**: volver a parcelar una manzana ya parcelada sin tocar las bloqueadas (`blocks::replot_block`).
  - **Mapa**: leyenda y «Guardar el mapa…» en PNG o SVG.
  - **Soltar una cebra**: la calle oculta sus barras y conserva los rebajes.
  - Arreglado el fallo de la versión web de #231 (faltaba `traffic` en el render de la web).
- **Pendiente**: lo que sigue sin tachar en §7 de `TERRITORIO.md` (tiradores en 3D, cotas mientras se traza, plazas de movilidad reducida, casas de esquina, capas del mapa, prioridad a la derecha, flechas repetidas…). Medir la vista 3D en el PC de Antonio.
- **Qué debe probar Antonio** (con la 0.104):
  1. Abre `out/territorio.archisim` (de `archisim territorio-grande out/`) en 3D, elige la herramienta Nudo y cambia un cruce a elevado: debe verse casi al momento.
  2. `archisim trafico out/`, abre `out/nudos.archisim`, pon semáforos en un cruce y enciende Tráfico: mira en 3D cómo cambian de color y que los coches que giran no atraviesan a los que van rectos.
  3. En `out/manzanas.archisim`, bloquea una parcela, abre Manzanas, elige «Viviendas aisladas» y haz clic dentro de esa manzana: se parcela de nuevo y la bloqueada sigue.
  4. Mapa → «Guardar el mapa…» y mira la leyenda.

## 2026-11-18 (182) · v0.103: territorio N9, tráfico de ilustración

Rama `bloque/trafico` sobre `bloque/area-grande` (#230). Versión 0.103.0. Sin cambios de formato.

- **Qué se hizo** (`docs/TERRITORIO.md` §2.12):
  - **Geometría** (`archisim-geom::traffic`): tramos por carril entre cruces, caminos por las conexiones de carril, semáforos en dos fases, stop, distancia al de delante, personas por las aceras; repetible por semilla; cajas de colores con `SolidOwner::Traffic`.
  - **Vista 3D**: `set_traffic`/`step_traffic`, `Scene::of_traffic` y `Renderer::set_traffic`, encima de la escena y sin rehacerla.
  - **Render**: `Options::traffic`.
  - **App**: ficha «Tráfico» en Urbanismo.
  - **Línea de órdenes**: `archisim trafico` y `archisim render --trafico`.
  - Pruebas en la geometría, la línea de órdenes y la aplicación.
- **Pendiente**: §7 de `TERRITORIO.md`. Con esto se acaban las tandas N1–N9; sigue la cuarta vuelta de fluidez sobre todo lo de N1–N9 y el repaso de §7.
- **Qué debe probar Antonio** (con la 0.103):
  1. `archisim trafico out/` y mira `out/trafico.png` y `out/trafico-planta.svg`.
  2. Abre `out/nudos.archisim`, pon un semáforo en un cruce con la herramienta Nudo, pulsa Urbanismo → Territorio → **Tráfico** y mira el cruce en 3D: los coches paran en rojo.
  3. Con el tráfico en marcha, haz un render.

## 2026-11-18 (181) · v0.102: territorio N8, área grande y vista de mapa

Rama `bloque/area-grande` sobre `bloque/manzanas` (#229). Versión 0.102.0. Formato `.archisim` versión 120.

- **Qué se hizo** (`docs/TERRITORIO.md` §2.11):
  - **Modelo**: `archisim-core::model::surroundings` (área guardada, `square_area`, `circle_area`, `clip_line_to_area`, `outside_ends`).
  - **Traer el entorno**: `CartoOptions::square` (recuadro); guarda el área.
  - **Planta**: borde del área y flechas de las conexiones con fuera.
  - **Mapa**: `archisim-plan::map`.
  - **Fichero** (versión 120) e **IFC** (`ArchiSim_Surroundings`).
  - **App**: ventana «Mapa» (`app/map_ui`) y planta que se aleja hasta 0,2 puntos por metro.
  - **Línea de órdenes**: `archisim area-grande` y `archisim mapa`.
  - Pruebas en el núcleo, en traer el entorno, en la planta, en la línea de órdenes (fichero e IFC) y en la aplicación.
- **Pendiente**: §7 de `TERRITORIO.md`. Siguiente, N9.
- **Qué debe probar Antonio** (con la 0.102):
  1. `archisim area-grande out/`: mira `out/area-grande-mapa.png` y abre `out/area-grande.archisim`.
  2. Urbanismo → Territorio → **Mapa**: pincha en una esquina del mapa y mira que la planta va allí; luego «Ver toda el área».
  3. Al traer un entorno real, pide un recuadro de radio 1 000 m y mira que las calles acaban en el borde con su flecha.

## 2026-11-18 (180) · v0.101: territorio N7, manzanas, parcelas y llenado

Rama `bloque/manzanas` sobre `bloque/ocultar` (#228). Versión 0.101.0. Formato `.archisim` versión 119.

- **Qué se hizo** (`docs/TERRITORIO.md` §2.10):
  - **Modelo**: `BlockZone` (casco antiguo, bloques, viviendas aisladas, comercio, equipamiento; `label`, `code`, `rgb`) y `Plot::zone`, `Plot::locked`.
  - **Geometría** (`archisim-geom::blocks`): `city_blocks` (huecos de la unión de calles, cruces y glorietas), `block_lots` (parcelas en escuadra, una de esquina por lado, patio si cabe), `add_block_plots`, `fill_plot`/`fill_plots` (un edificio del mundo por parcela, encajado en ella), `clear_plots` (respeta las bloqueadas).
  - **Planta**: parcelas teñidas por zona, rótulos solo si caben y «bloqueada».
  - **Fichero** (versión 119) e **IFC** (`ArchiSim_Plot.Zone`, `Locked`).
  - **App**: panel «Manzanas» (`app/blocks_ui`: zona, frente y fondo, parcelar una o todas, llenar, rehacer, vaciar) y grupo «Zona y llenado» en la parcela.
  - Ejemplo `archisim manzanas out/`; pruebas en la geometría, la línea de órdenes (fichero e IFC) y la aplicación.
- **Pendiente**: §7 de `TERRITORIO.md`. Siguiente, N8.
- **Qué debe probar Antonio** (con la 0.101):
  1. `archisim manzanas out/` y abre `out/manzanas.archisim`: cuatro manzanas de colores, cada una con sus edificios; la casa bloqueada del casco antiguo lo dice en sus propiedades.
  2. En un proyecto nuevo, traza cuatro calles en cuadro; Urbanismo → Territorio → **Manzanas**, elige «Viviendas aisladas», «Parcelar una manzana» y pincha dentro; luego «Llenar las vacías».
  3. Bloquea una parcela, cambia la zona de otra y pulsa «Rehacer»: la bloqueada no cambia.

## 2026-11-18 (179) · v0.100: territorio N6, ocultar y soltar piezas

Rama `bloque/ocultar` sobre `bloque/superficies` (#227). Versión 0.100.0. Formato `.archisim` versión 118.

- **Qué se hizo** (`docs/TERRITORIO.md` §2.9):
  - **Modelo** (`archisim-core::model::hidden_pieces`): `Road::hidden` (`HiddenPiece` con `PieceKind` marca, alcorque, señal o bolardo, a lo largo y al lado de la calle), `place_of`, `hides`, `visible_markings`, `visible_tree_pits`, `encode_hidden`/`decode_hidden`, `middle_of`; `Model::hide_piece`, `show_pieces`, `detach_crossing` (la cebra pasa a `Marking` `Zebra`).
  - La planta y el 3D usan `visible_markings`/`visible_tree_pits`; `crossroads::assemble` deja fuera las señales y bolardos ocultos de cualquiera de sus calles.
  - **Fichero** (`hidden` en cada calle, versión 118) e **IFC** (`ArchiSim_Road.Hidden`).
  - **App**: `app/pieces_ui` (`PiecePick`, `piece_at`, `piece_click`), fichas «Ocultar piezas» y «Soltar paso de peatones» (`Action::HidePieces`, `Action::DetachCrossing`), y «Mostrar las piezas ocultas» en el grupo «Por tramos» de la calle.
  - Ejemplo en `archisim nudos out/`; pruebas en el núcleo, la línea de órdenes (fichero e IFC) y la aplicación con clics.
- **Pendiente**: §7 de `TERRITORIO.md`. Siguiente, N7.
- **Qué debe probar Antonio** (con la 0.100):
  1. `archisim nudos out/` y abre `out/nudos.archisim`: a la plataforma única le falta un bolardo y al cruce del Olmo con la Mayor, la señal del sur.
  2. Urbanismo → Calle → **Ocultar piezas**: pincha rayas de un carril y una plaza pintada; mueve la calle y mira que siguen ocultas; en la calle, **Mostrar las piezas ocultas**.
  3. **Soltar paso de peatones** sobre una cebra y muévela con las flechas del teclado.

## 2026-11-18 (178) · v0.99: territorio N5, superficies por contorno

Rama `bloque/superficies` sobre `bloque/tramos` (#226). Versión 0.99.0. Formato `.archisim` versión 117.

- **Qué se hizo** (`docs/TERRITORIO.md` §2.8):
  - **Modelo** (`archisim-core::model::urban_surfaces`): `UrbanSurface` con `SurfaceKind` (plaza, isleta, mediana, aparcamiento, jardín; `usual`), `SurfaceEdge`, `Bays`, `inner`, `bay_lines`/`bay_count`, `joint_lines`, `encode`/`decode_into`; `Model::add_surface`, `edit_surface`, `copy_surface`, `remove_surface`, `surfaces_on_level`, `next_surface_name`; `SurfaceId`; en `changes`, en el fichero (`surfaces`, versión 117) y al borrar una planta.
  - **3D** en `archisim-geom::urban_surfaces::surface_solids` (dueño `SolidOwner::Surface`, sobre `Model::surface_at`); **planta** en `archisim-plan::urban`; **IFC** proxy con `ArchiSim_UrbanSurface` e `import_surfaces`.
  - **App**: `Element::Surface` (elegir, mover, copiar, transformar, borrar, cambiar de planta), `app/surface_ui` (`build_surface`, `surface_tool_properties`, `surface_properties`), la herramienta Parcela en modo superficie (`ArchiSimApp::surface_draw`, `Action::Surface`), forzados a bordillos, líneas de parcela y superficies en `snap::snap_filtered`; en la escena, `Class::Surface` se rehace con las calles y el terreno.
  - Ejemplo en `archisim nudos out/`; pruebas en el núcleo, la línea de órdenes (fichero e IFC) y la aplicación con clics.
- **Pendiente**: §7 de `TERRITORIO.md`. Siguiente, N6.
- **Qué debe probar Antonio** (con la 0.99):
  1. `archisim nudos out/` y abre `out/nudos.archisim`: en la manzana de la casa, un aparcamiento con sus plazas y un jardín; al lado, una plaza de adoquín; al final de la Avenida de los Carriles, una mediana. Míralo en planta a 1:100 (juntas) y en 3D.
  2. Urbanismo → Calle → **Aparcamiento**: dibuja uno junto a una acera (se pega al bordillo); en Propiedades cambia el ángulo a 45° y mira cuántas plazas salen.
  3. **Isleta** dibujada sobre un cruce: queda sobre la calzada con su bordillo.

## 2026-11-18 (177) · v0.98: territorio N4, cambios por tramo y «Sustituir todos»

Rama `bloque/tramos` sobre `bloque/carriles` (#225). Versión 0.98.0. Formato `.archisim` versión 116.

- **Qué se hizo** (`docs/TERRITORIO.md` §2.7):
  - **Modelo** (`archisim-core::model::road_skins`): `Road::skins` (`RoadSkin`: desde, hasta y materiales opcionales), `skin_at`, `skin_cuts`, `materials_at` (que usa `cut_pieces` para el material de cada pieza), `encode_skins`/`decode_skins`; `Model::set_road_skins`; `ReplaceScope` (proyecto, planta, zona, tramo de calle), `objects_in`, `replace_object_type`, `replace_road_material` (en zona o tramo crea tramos propios, `stretches_inside`).
  - **Fichero** `skins` en cada calle (versión 116); **IFC** `ArchiSim_Road.Skins` con los materiales por nombre.
  - **App**: grupo «Por tramos» de la calle (`urban_ui::road_skins_group`) y la ventana «Sustituir todos» (`app/replace_ui`: `ReplaceState`, `ReplaceWhat`, `ReplaceWhere`, zona con dos clics `replace_area_click`), ficha en Urbanismo → Calle (`Action::Replace`).
  - Ejemplo en `archisim nudos out/` (Calle Real con adoquín); pruebas en el núcleo, la línea de órdenes (fichero e IFC) y la aplicación.
- **Pendiente**: §7 de `TERRITORIO.md`. Siguiente, N5.
- **Qué debe probar Antonio** (con la 0.98):
  1. `archisim nudos out/` y abre `out/nudos.archisim`: en 3D, la Calle Real entre la del Olmo y la del Pino es de adoquín con bordillo de piedra.
  2. Elige una calle → **Por tramos** → **Nuevo tramo**: cambia desde y hasta y el material de la acera; míralo en 3D.
  3. Trae el entorno con vida de la calle (o pon unas farolas) y abre **Urbanismo → Calle → Sustituir todos**: cambia las farolas de un tipo por otro en una zona elegida con dos clics.

## 2026-11-18 (176) · v0.97: territorio N3, carriles y marcas del nudo

Rama `bloque/carriles` sobre `bloque/trazado-2` (#224). Versión 0.97.0. Formato `.archisim` versión 115 (más datos en el texto de cada nudo).

- **Qué se hizo** (`docs/TERRITORIO.md` §2.6):
  - **Modelo** (`archisim-core::model::nodes`): `ArmSettings::turns` (`Turns`, giros por carril desde el bordillo) y `stop_back`; `NodeSettings::links` (`LaneLink`) e `islands` (`PaintedIsland` con `IslandPaint`, en los ejes del nudo). `markings::paint_shapes` saca la pintura de una marca sin ser una marca.
  - **Geometría** (`archisim-geom::crossroads`): `Arm::lanes_in`/`lanes_out`; `lane_connections` (`LaneConnection`, `Turn`, `turn_of`, `arm_turns`, `lane_end`), `lane_paint` (flechas y líneas entre carriles en `Junction::arm_paint`, pintadas a la cota de su calle en `solid` y en la planta), `node_frame` e `island_paint`.
  - **App** (`app/node_ui`): `NodeMode` (elegir, conectar carriles, dibujar isleta), `node_link_click`, `node_finish` (Intro, doble clic, clic derecho), `node_escape`; grupos «Carriles» e «Isletas pintadas»; conexiones dibujadas en azul (calculadas) y naranja (a mano).
  - Ejemplo en `archisim nudos out/` (Avenida de los Carriles); pruebas en el núcleo, la geometría, la línea de órdenes (fichero e IFC) y la aplicación con clics.
- **Pendiente**: lo de §7 de `TERRITORIO.md`. Siguiente, N4.
- **Qué debe probar Antonio** (con la 0.97):
  1. `archisim nudos out/` y abre `out/nudos.archisim`. Ve al cruce de la Avenida de los Carriles con la Calle de la Isleta (al este): flechas en la avenida, un triángulo cebreado y otro relleno sobre el cruce.
  2. Herramienta Nudo en ese cruce: líneas azules y naranjas de las conexiones; en **Carriles**, cambia los giros de un carril y mira cómo cambian las flechas.
  3. **Conectar carriles a mano**: pincha un punto verde y luego uno blanco; repítelo para quitarla.
  4. **Dibujar isleta pintada** en otro cruce; luego mueve una de sus calles: la isleta va con el cruce.

## 2026-11-18 (175) · v0.96: territorio N2, remates

Rama `bloque/trazado-2` sobre `bloque/trazado` (#223). Versión 0.96.0. Sin cambios de formato.

- **Qué se hizo** (`docs/TERRITORIO.md` §2.5):
  - **Pendiente uniforme con el ratón**: `ArchiSimApp::road_grade_pick` y `road_grade_click` (dos clics sobre la calle, con `Road::station_of`), que rellenan el formulario «Trazado» (`LayoutForm`) con las cotas actuales; aviso en la barra de opciones (`hint_text`), Esc lo deja.
  - **Radio y giro en la barra de opciones**: `road_arc_fields` (R y Giro) y `lay_typed_arc`, que usa también «Poner la curva».
  - Lista de lo que queda por pulir del territorio en `docs/TERRITORIO.md` §7, que irá creciendo con cada tanda.
- **Pendiente**: N3 (carriles y marcas del nudo).
- **Qué debe probar Antonio** (con la 0.96):
  1. `archisim nudos out/` y abre `out/nudos.archisim`. Elige la Calle Real; en **Trazado**, pulsa **Elegir los dos puntos en planta** y pincha dos puntos de la calle: desde, hasta y las cotas se rellenan; aplica la pendiente.
  2. Herramienta Calle por tramos: tras el primer tramo, en la barra de opciones escribe 30 en **R** y 60 en **Giro** e Intro: sale la curva.

## 2026-11-17 (174) · v0.95: territorio N2, trazado sin reglas y con precisión

Rama `bloque/trazado` sobre `bloque/nudos` (#222). Versión 0.95.0. Formato `.archisim` versión 114.

- **Qué se hizo** (`docs/TERRITORIO.md` §2.5):
  - **Anarquía**: `Road::free` (`Model::set_road_free`), que `crossroads::meeting_points` deja fuera de los cruces y `road_ground::Shaper` del terreno; IFC `ArchiSim_Road.Free`; en la app, `RoadSettings::anarchy` (sin forzar al eje de otras calles, sin cebras ni seguir el terreno) y el interruptor del grupo «Trazado».
  - **Pendiente uniforme** (`Model::road_uniform_grade`) y **paralela** (`Model::parallel_road`), en el grupo «Trazado» de la calle (`road_layout_group`).
  - **Precisión al trazar**: `arc_stretch`, `arc_through`; en la herramienta, `road_precision_group` con la lectura hasta el cursor y «Poner la curva» (`road_typed_arc`).
  - **Hacer glorieta** desde la herramienta Nudo (`roundabout_at_node`).
  - Ejemplo en `archisim nudos out/`; pruebas en el núcleo, la línea de órdenes (fichero e IFC) y la aplicación.
- **Pendiente**: elegir con el ratón los dos puntos de la pendiente uniforme; giro y radio en la barra de opciones. Después, N3.
- **Qué debe probar Antonio** (con la 0.95):
  1. `archisim nudos out/` y abre `out/nudos.archisim`: el Carril libre pisa las calles del Olmo y del Pino sin cruces; la Calle Alta del Parque sube al 2,5 %; la Calle Estrecha acaba en una curva de 25 m.
  2. Herramienta Calle por tramos: activa **Anarquía** y traza una calle que pise otra; no debe hacer cruce ni tocar el terreno.
  3. Trazando, mira en Propiedades la longitud, el giro y el radio hasta el cursor; pon 30 m de radio y 45° y pulsa **Poner la curva**.
  4. Elige una calle: en **Trazado**, pon una pendiente uniforme entre dos distancias y crea una **paralela** a 20 m.
  5. Herramienta Nudo en un cruce de cuatro calles: **Hacer glorieta aquí**.

## 2026-11-17 (173) · v0.94: territorio N1, segunda vuelta de los nudos

Rama `bloque/nudos`, pull request #222 (sobre `bloque/territorio`, #220). Versión 0.94.0. Formato 113, sin cambios de estructura (los ajustes nuevos van en el texto de cada nudo).

- **Qué se hizo** (`docs/TERRITORIO.md` §2.4):
  - **Tipos nuevos**: Continuo, Doblez y Fin con círculo de giro (`NodeKind::Continuous`, `Bend`, `DeadEnd`, `fits`); los finales libres y las calles que acaban una donde empieza la otra se eligen y guardan como nudos (`crossroads::loose_ends`, `dead_ends`, `joints`, `node_key_at`, `node_arms`), pero solo hacen cruce si se cambian a mano.
  - **Nudo entero**: plano, calle principal y sin marcas (`NodeSettings::flat`, `main`, `hide_marks`; `Junction::flat`, `main`, `quiet`, `marking_gaps`).
  - **Por brazo**: señal con su línea (`ArmSign`, `Junction::marks`, `signs`; `Arm::lanes_left`), paso de peatones sobre la calle (`arm_crossing`, `set_arm_crossing`).
  - **Por esquina**: oreja (`CornerSettings::bump`, `Junction::bump_kerbs`).
  - **Chaflán estándar** por lugar (`standard_chamfer`), en un nudo o en toda la planta.
  - **App**: tarjetas dibujadas de los tipos, tiradores en planta para retranqueo y radio (`NodeGrab`, `corner_frame`, `corner_middle`, `corner_radius_at`), con la medida al arrastrar.
  - Planta (marcas, señales y bordillos de oreja por encima de las calles), 3D (marcas con la pintura de la calle, postes y placas) e IFC (bordillos de oreja y postes).
  - Ejemplo `archisim nudos out/` con todo; pruebas de geometría, fichero, IFC y aplicación (con arrastre de tiradores).
- **Pendiente**: desplazar el centro, aplanar un brazo, fondo de saco en martillo y tiradores en 3D (explicado en §2.4). Después, N2–N9 y la cuarta vuelta de fluidez.
- **Qué debe probar Antonio** (con la 0.94):
  1. `archisim nudos out/` y abre `out/nudos.archisim`: el cruce de la Calle Mayor con la del Olmo con orejas y ceda el paso; la T con stop; el fondo de saco de la Calle del Sauce; la doblez del Río y la Avenida Ancha que se estrecha.
  2. Herramienta **Nudo** (NU): pincha un cruce y mira las tarjetas de tipo; arrastra el tirador naranja del extremo de una calle y el del centro de una esquina.
  3. Pon Calle principal y pulsa «Ceda el paso en las demás calles»; activa «Paso de peatones» en una calle; prueba «Sin marcas viales».
  4. Pincha el final libre de una calle y ponle Fin con 10 m de radio.
  5. Pulsa «Chaflán estándar en toda la planta» y mira la planta.

## 2026-11-17 (172) · v0.94: territorio N1, nudos al estilo Node Controller (primera vuelta)

Rama `bloque/nudos`, sobre `bloque/territorio` (#220). Versión 0.94.0. Formato `.archisim` versión 113.

- **Qué se hizo** (`docs/TERRITORIO.md` §2.3):
  - **Identidad de los nudos** (`archisim-core::model::nodes`: `NodeKey` por planta, calles y extremo; `NodeSettings` con tipo, brazos y esquinas; `Model::set_node`, `keep_nodes`). Se reconcilian en cada cambio (`Editor::transact`) y se pierden al borrar una calle.
  - **Cruces que leen los ajustes** (`crossroads::assemble`): radio y forma por esquina (arco, chaflán, en punta), retranqueo por brazo, acera de esquina, cruce elevado con meseta y rampas, plataforma única con bolardos, sin nudo.
  - Planta, 3D e IFC (pset `ArchiSim_Road`, propiedad `Nodes`, leída al importar).
  - **Herramienta Nudo** (`app/node_ui`, `Tool::Node`, tecla NU) con sus propiedades y Restablecer.
  - Ejemplo `archisim nudos out/` y pruebas de fichero, IFC y aplicación.
- **Pendiente** (N1, segunda vuelta): Continuo, Doblez, Fin; paso, rebaje, señales y aplanado por brazo; orejas; desplazar, plano/inclinado, calle principal, ocultar; tiradores, tarjetas dibujadas y vista previa; chaflán estándar por lugar. Luego N2–N9 y la cuarta vuelta de fluidez (planta, secciones, abrir, y todo lo nuevo).
- **Qué debe probar Antonio** (con la 0.94):
  1. `archisim nudos out/` y abre `out/nudos.archisim`: en planta y en 3D, un cruce de cada tipo, la T con chaflanes y la L en punta.
  2. En Urbanismo, herramienta **Nudo** (NU): pincha otro cruce, ponlo como cruce elevado o plataforma única y mira el 3D; cambia el radio y la forma de una esquina y el retranqueo de un brazo.
  3. Mueve una de sus calles: el nudo conserva lo cambiado. Borra una: sus ajustes desaparecen. Ctrl+Z deshace cada cambio.
  4. Exporta el IFC y ábrelo de nuevo en ArchiSim: los nudos vuelven igual.

## 2026-11-17 (171) · v0.93: territorio N0, tercera vuelta (escena que se conserva)

Rama `bloque/territorio`, pull request #220. Versión 0.93.0. Sin cambios de formato ni de IFC.

- **Qué se hizo** (tabla en `docs/TERRITORIO.md` §4.3):
  - **Qué cambió entre dos versiones del modelo** (`Model::changes_since`, que nombra cada campo del modelo: si se añade uno, no compila hasta decir si es de un elemento, general o no se ve en 3D).
  - **Escena 3D que se conserva** (`view3d::scene_build`, `SceneBuilder`): unidades por elemento, celdas de 64 m por capa, piezas grandes en celdas propias, modelos compartidos; lo que depende de lo cambiado por alcance; la selección se marca después. La aplicación la usa siempre que no se aísla una interferencia ni hay vínculos.
  - **Tarjeta gráfica**: `Renderer::set_scene` sube solo los trozos y modelos nuevos (`Chunk::key`, `Group::key`).
  - **Geometría**: sólidos de solo unos elementos (`model_solids_units`, `Only`, `Unit`), terreno en partes guardadas (`terrain_parts`: cuadrados de 50 m, bordes por cuadrado, paredes por hueco), tramos de calle y cruces guardados por lo que los hace, piscinas sin calcular los parámetros de cada objeto (`type_prop_is`), el medidor también en los hilos.
  - **Prueba** `a_kept_scene_is_the_whole_one`: la escena rehecha a trozos es igual, triángulo a triángulo, a la hecha entera, tras mover calles, árboles, muros y edificios, quitar cosas y seleccionar.
  - Resultado en la máquina de pruebas (2 núcleos): un árbol, un banco o un edificio, ~30 ms; una calle, ~120 ms (antes 40 s y luego 2 s).
- **Pendiente**: comprobar las calles en el PC de Antonio (aquí, 120 ms con 2 núcleos); abrir el sitio por primera vez sigue costando ~30 s; exportar con miles de árboles a todo detalle.
- **Qué debe probar Antonio** (con la 0.93):
  1. `archisim territorio-grande out/`, abre `out/territorio.archisim` y ve a la vista 3D (la primera vez tarda).
  2. Mueve un árbol, gira un banco, cambia la altura de un edificio y arrastra una calle: el cambio debe verse casi al instante y sin que el resto parpadee ni desaparezca.
  3. Selecciona cosas, deshaz (Ctrl+Z) y rehaz: lo que vuelve debe verse igual que antes.
  4. Si puedes, mándame `out/territorio-medidas.txt` y dime si arrastrar una calle se nota fluido.

## 2026-11-16 (170) · v0.93: territorio N0, fluidez (primera y segunda vuelta)

Rama `bloque/territorio`, pull request #220. Versión 0.93.0. Sin cambios de formato. El IFC es el mismo salvo el orden de los triángulos del terreno.

- **Decisiones de Antonio** sobre `docs/TERRITORIO.md` §5: N0 primero; tráfico solo dibujado y, como plus, circulación de ilustración al final (N9); los ajustes de un nudo cuya calle se borra se pierden; 2 × 2 km basta; chaflán estándar por lugar y luego a mano.
- **Qué se hizo** (tablas en `docs/TERRITORIO.md` §4.1 y §4.2):
  - **Sitio de referencia** `archisim territorio-grande [carpeta] [--sin-vida]` y prueba de la escena de la aplicación `territory_scene`.
  - **Cota del terreno guardada** (`Terrain::surface`), cruces guardados, cada calle guardada con lo que la hace.
  - **Terreno por cuadrados de 100 m**, guardados y hechos en todos los núcleos; índice de calles por celdas.
  - **Caché de plantas** sin vaciados enteros (antes los 4 662 árboles volvían a crecer en cada cambio).
  - **Vista 3D**: árboles convertidos una vez y colocados; edificios vestidos, árboles cercanos y piezas de terreno, calles y marcas guardados por huella.
  - **Planta**: objetos y piezas de calle fuera de la vista descartados antes de calcularlos.
  - Resultado: **la escena 3D tras mover una calle pasa de 40 s a 2,2 s** en esta máquina de 2 núcleos, con los mismos triángulos.
- **Pendiente** (N0, tercera vuelta, para bajar a menos de 50 ms): saber qué elementos cambian en cada paso; que la tarjeta gráfica conserve los trozos sin cambios; repetir el modelo de los árboles en glTF, render e IFC (hoy unos 5 GB con miles de árboles a todo detalle); piezas de calles largas en planta. Y la pequeña variación de triángulos de las plantas entre ejecuciones con todo el detalle.
- **Qué debe probar Antonio** (con la 0.93 publicada):
  1. Ejecuta `archisim territorio-grande out/` y ábrelo con ArchiSim: `out/territorio.archisim`. Mira el 3D, arrastra una calle y suéltala: cuenta cuánto tarda en verse el cambio. Mira también que los árboles, edificios, calles y terreno se vean igual que antes.
  2. Haz lo mismo con un proyecto tuyo con terreno y calles, o con «Traer el entorno» de Punta Umbría a 300 m.
  3. Mándame `out/territorio-medidas.txt`: son los tiempos en tu PC.
## 2026-11-18 (172) · v0.93: la SUMO como el render (lamas, vuelos, jardineras y acabados)

Rama `bloque/montar-dxf`, misma versión 0.93.0 (aún sin publicar). Sin cambios de formato.

- **Por qué.** Antonio mandó el render de la nave. Las piezas inclinadas de la planta primera que salían como muros son lamas de madera que giran con el sol. Faltaban las jardineras, los acabados y la cubierta.
- **Qué se hizo.**
  - **Familia nueva «Panel de lamas orientable»** (`families/objetos/panel_lamas.asfam`, categoría `facade`, Objetos → Fachada):
    - Lamas verticales entre dos travesaños, con un pivote abajo y otro arriba, sobre su eje en el centro.
    - Parámetros: ancho, alto, ancho y grueso de lama, separación y materiales.
    - IFC: `IfcShadingDevice` con su `IfcShadingDeviceType`, `USERDEFINED`, y `Pset_ShadingDeviceCommon` para la fase. El importador las lee de vuelta.
    - Prueba `louvre_panels_round_trip`; el catálogo trae «Panel de lamas de madera 120».
  - **IFC, arreglo**: las lamas de los muros cortina se escribían `.LOUVER.`, que no existe en IFC4 ni en IFC 4.3. Ahora van `USERDEFINED` con ObjectType «Lama».
  - **`archisim montar`** sabe hacer más cosas:
    - `COLUMN`: pilar circular.
    - `LOUVRE`: panel de lamas con su giro.
    - `PLANTER`: peto de hormigón blanco, tierra (forjado «Tierra vegetal de jardinera») y una plantación por área.
    - Forjados `volado` (hormigón blanco de 35 cm) y `grava` (cubierta invertida de 50 cm).
    - Muros por acabado: `blanco`, `madera`, `int` y `fence`, con el exterior a la izquierda de la línea.
    - Prueba `columns_louvres_and_planters_build`.
  - **Guiones** (`scripts/montar_dxf/`):
    - Las lamas se leen de los rectángulos cerrados de 0,80 × 0,07 de la capa SECCION, y los pilares de sus círculos.
    - El vuelo sale de la línea exterior de la planta de cubierta (capa PROYECCION).
    - Las jardineras son los recintos cerrados con plantas dibujadas dentro (capa JARDINERIA).
    - Los muros exteriores se orientan con el exterior a la izquierda.
    - El castillete sale con su contorno real.
    - `outlines.py` y `beds.py` son nuevos.
  - **La SUMO**:
    - 267 muros, 43 paneles de lamas, 57 pilares Ø20 y 8 jardineras con 143 plantas.
    - Forjado de la primera de 2.142 m² con el vuelo; cubierta de 1.911 m², abierta sobre los 5 patios y la terraza.
- **Comprobado.** fmt; clippy de core, geom, ifc, cli y library; pruebas de `archisim-core`, `archisim-ifc`, `archisim-library` y `montar`; la SUMO validada en IFC 4.3 e IFC4 y reimportada; vista desde la calle de día y de noche.
  - La tierra de una jardinera rozando su peto hacía que IfcOpenShell le quitara hasta el 40 % del volumen: ahora queda a 1 cm del peto.
  - La app solo cambia en la lista de categorías de la galería, y se ha comprobado que compila.
- **Pendiente / supuestos.**
  - Lamas de 3,50 m (del forjado a la cara inferior de la cubierta), con lamas de 4,5 cm cada 3 cm: es una suposición.
  - Peto de jardinera de 60 cm en cubierta y 50 cm en las plantas.
  - El mobiliario de la terraza del café y las placas fotovoltaicas no están.
  - Parte de la fachada sur de la planta baja sale como muro donde el render enseña vidrio: hay que revisarla en el DXF.
- **Qué debe probar Antonio.**
  1. Abre `nave-sumo.archisim`. En la planta primera, elige una lama y gírala (Propiedades → giro): debe pivotar sobre su eje.
  2. Galería de objetos → Fachada → «Panel de lamas orientable»: cambia el ancho y la separación de las lamas.
  3. Mira el 3D desde la calle y compáralo con el render: vuelos, lamas, jardineras y palmitos en cubierta.
  4. Abre el IFC en BIMvision: las lamas deben salir como protecciones solares.

## 2026-11-17 (171) · v0.93: la nave SUMO montada desde el DXF

Rama `bloque/montar-dxf`. Versión 0.93.0. Sin cambios de formato.

- **Qué se hizo.**
  - **La nave SUMO** (antiguo CEOSA, junto al Aqualon) montada desde `250819_PLANOS.dxf` con las referencias unidas (REF PB, P1, PCAST, CUBIERTA):
    - **Plantas** sacadas de las secciones: baja ±0,00 (solera de 45 cm), primera +4,45, cubierta +8,45 y cubierta del castillete +12,35.
    - **Muros** (302): de las dos líneas paralelas de la capa SECCION, con su espesor y sus esquinas. Se clasifican en exteriores o interiores según tengan locales a un lado o a los dos.
    - **Carpinterías** (99): las puertas, por el arco de su hoja, con mano y sentido de apertura; las ventanas, por los vidrios dentro del hueco; y los huecos de paso sin carpintería.
    - **Muros cortina** (62): las fachadas y mamparas de vidrio que no tienen muro.
    - **Forjados**: la solera, el forjado de la primera, la cubierta (con los patios abiertos) y la del castillete.
    - **Locales** (104): con el nombre de los textos del DXF.
    - **Aparcamiento**: su cerramiento, como muro de 2 m.
  - Nueva orden `archisim montar <descripción.txt> <proyecto.archisim> [nombre]` (`archisim-cli/src/montar.rs`): un formato de texto de una línea por elemento (LEVEL, WALL, OPEN, CURTAIN, SLAB, HOLE, ROOM). Lo que no cabe se omite y se avisa. Prueba `a_small_description_builds`.
  - Los guiones `scripts/montar_dxf/leer_dxf.py` (aplana las referencias unidas por capas, con los arcos de bloques en espejo en coordenadas reales) y `describir.py` (empareja las líneas en muros, clasifica los huecos y escribe la descripción). Las cotas de planta y los desfases de las hojas están puestos para la nave SUMO.
  - **IFC, arreglo**: el hueco que los muros dejan en un forjado se escribía por bandas como un contorno unido. Si los muros formaban un anillo, ese contorno se tocaba a sí mismo e IfcOpenShell quitaba de más (3 forjados de la SUMO no cuadraban). Ahora va un prisma por muro (`junctions::slab_wall_cutters`). La medición sigue saliendo de `slab_wall_voids`. El importador recorre sin límite de profundidad las cadenas de diferencias.
- **Comprobado.** fmt; clippy de geom, ifc y cli; pruebas de `archisim-ifc`, `archisim-geom` y `archisim-cli`; demo, muestrario, IFC 4.3 e IFC4 validados; ida y vuelta idéntica; la SUMO validada en IFC 4.3 e IFC4 y reimportada. Las pruebas de la app con tarjeta gráfica no se han pasado en este servidor.
- **Pendiente / supuestos.**
  - Alturas de carpintería supuestas: puertas de 2,10 m (2,40 m a partir de 1,60 de ancho); ventanas de 1,20 m sobre un antepecho de 1,00; acristalamientos de más de 2 m como fijos de 2,10 sobre 0,30.
  - Muros de una sola fábrica con guarnecido: falta poner los tipos reales de fachada.
  - Sin pilares, escaleras ni ascensores: el DXF casi no los tiene en capa propia.
  - Las lamas de fachada salen como muros sueltos de planta entera.
  - El castillete es la envolvente convexa de sus muros.
  - El VESTÍBULO de la primera tiene un contorno partido: sale con 82,80 m² en lugar de 99,17.
- **Qué debe probar Antonio.**
  1. Abre `nave-sumo.archisim`. Compara la planta baja y la primera con el DXF como calco (Propiedades de la planta → Calcos): los muros deben caer sobre las líneas.
  2. Mira el 3D: patios abiertos en la cubierta, castillete, fachada acristalada curva.
  3. Abre `nave-sumo.ifc` en otro programa (BIMvision, Solibri o Revit) y dime si algo sale mal.
  4. Dime qué alturas de carpintería y qué tipos de muro de fachada tiene el proyecto, para afinarlos.

## 2026-11-17 (170) · v0.92.1: la planta y las secciones no se quedan esperando

Rama `bloque/dibujo-aparte`. Versión 0.92.1. Sin cambios de formato.

- **Qué pasó.** Antonio, con la 0.92: la planta no dibuja nada (sí los contornos al pasar el ratón), las secciones y alzados se quedan en «Dibujando la sección…» para siempre y el 3D va bien. No lo he podido reproducir: con la demo, Florence Street y los proyectos de ejemplo (`every_project_draws_its_plan_and_sections`, ignorada, con `ARCHISIM_PROYECTOS`) todo se dibuja. Lo más probable es que el dibujo que se hace en otro hilo falle (un pánico) con sus proyectos o en su ordenador: ese hilo moría sin avisar y la ventana se quedaba esperando su resultado sin fin.
- **Qué se hizo.**
  - El trabajo aparte (`background::Pending`) recoge los fallos (`catch_unwind`, `failed`, `panic_text`) y lleva su hora de inicio.
  - Si un dibujo falla aparte, se intenta una vez más en el hilo de la ventana, protegido; si vuelve a fallar, la vista lo dice en rojo («No se pudo dibujar la planta: …») y queda en `errores.log`, en lugar de esperar para siempre (`Picture::error`, `picture::note`, `section_failed`). Mientras se dibuja más de 3 s, dice cuánto lleva. La escena 3D que falla aparte se hace en el hilo de la ventana.
  - Vista → «Dibujar aparte» (preferencia `dibujar_aparte`, o `ARCHISIM_SIN_HILOS=1`): apagado, todo se dibuja al momento, como antes de la 0.85.
- **Pendiente.** Encontrar la causa con el `errores.log` de Antonio.
- **Qué debe probar Antonio.**
  1. Actualiza y abre el mismo proyecto. Si la planta o la sección siguen sin verse, debe salir abajo en rojo «No se pudo dibujar…» con el motivo: mándame una captura.
  2. Prueba Vista → «Dibujar aparte» apagado: dime si así se dibujan.
  3. Mándame el fichero `errores.log` (en Windows, `%APPDATA%\ArchiSim\errores.log`; en Mac, `~/Library/Application Support/ArchiSim/errores.log`).

## 2026-11-16 (169) · v0.92: muros y pilares, juntas a medida y más fluidez

Rama `bloque/muro-pilar`, con pull request. Versión 0.92.0. Sin cambios de formato.

- **Qué se hizo.** Lo que pidió Antonio el 16/11:
  - **El muro cede al pilar**: donde un pilar está metido en un muro, las capas del muro que el pilar atraviesa desaparecen; las que pasan por delante (un trasdosado más grueso que el pilar, un revestimiento) siguen por encima. En 3D por celdas como los encuentros con forjados (`junctions::ColumnCut`, `wall_column_cuts`, `WallGeometry::columns`, `solid::wall_parts_plain` y `wall_parts_in`), en planta (`WallGeometry::layer_pieces` resta los pilares, también para el despiece en planta), y en el IFC el muro lleva restado el pilar (`wall_column_voids`, `IfcBooleanResult`). Prueba `a_column_takes_the_layers_it_cuts`; dibujo de prueba con `ARCHISIM_PILARES_OUT` (`members::wall_column_tests`).
  - **Despiece a mano, juntas a medida**: con una línea elegida salen sus extremos; arrastrando uno, la línea se alarga o acorta sin torcerse (Ctrl para moverlo libre; `along_dragged_line`). Su largo sale como cota azul, que se escribe (`Target::DraftLength`: se queda el extremo de abajo, o el de la izquierda si está tumbada). Con un modo de pintar activo, un clic sobre una línea la elige en vez de pintar, y arrastrar desde su extremo la estira. Pruebas `a_joint_is_made_shorter_from_its_top` y `a_joint_of_a_face_is_shortened_by_its_end`.
  - **Fluidez**: las vistas de dibujo (el alzado del despiece) se dibujan como la planta desde la 0.85 (con margen y aparte cuando tarda: `Picture<DraftingKey>`); elegir en alzados y secciones mira primero la caja de cada cara (`SectionDrawing::face_boxes`); el medidor (Ctrl+Alt+F) dice también lo que tarda pintar la ventana (`con pintar`), y en `big_project_frames` hay ya medidas de mover un muro y del despiece a mano.
- **Medido en Florence Street** (servidor de 2 núcleos): fotograma en planta 1–3 ms; mover un muro con las flechas, 15–20 ms el fotograma del cambio y ~110 ms hasta verlo dibujado; despiece a mano 2 ms por fotograma.
- **Pendiente.**
  - Un pilar cuya cara corta una capa por la mitad la quita entera o la deja entera (según por dónde pase el centro de la capa), no la parte.
  - Los muros curvos y los de sección variable no ceden aún a los pilares.
  - Si con el medidor ves que «con pintar» es mucho mayor que «fotograma», lo lento es dibujar en la tarjeta gráfica: mándame la captura.
- **Qué debe probar Antonio.**
  1. Dibuja un muro de fachada con trasdosado y mete un pilar en él (más estrecho que el muro): en planta, en 3D y en sección, la capa de fábrica debe desaparecer donde está el pilar y el trasdosado seguir por delante. Con un pilar más ancho que el muro, el muro debe quedar cortado.
  2. Exporta el IFC y ábrelo en otro programa: el muro no debe solaparse con el pilar.
  3. En el despiece a mano de un muro, haz clic en una junta vertical (aunque tengas «Pintar» activo): salen sus extremos y su largo en azul. Arrastra el extremo de arriba hasta una junta horizontal, o escribe el largo en la cota: la junta debe quedarse recta y parar ahí.
  4. Con Ctrl+Alt+F, mira el medidor mientras trabajas en tus proyectos y dime qué marca cuando lo notes lento.

## 2026-11-16 (168) · Taller del territorio: diseño

En `main`, solo documentación. Sin cambios de versión, de formato ni de IFC.

- **Qué se hizo.** Diseño del taller del territorio en `docs/TERRITORIO.md` (y §14 de `docs/HOJA_DE_RUTA.md`), a partir de la colección de mods de Cityburg (55 mods): qué hace cada uno, qué tiene ya ArchiSim y qué falta; los **nudos** al estilo Node Controller Renewal (identidad estable del cruce y ajustes guardados por brazo y esquina, que hoy no existen porque los cruces se calculan); ocho tandas N1–N8; y la tanda **N0 de fluidez** (escenario de 1 km² de Punta Umbría con objetivos medidos, teselas de 100 m, rehacer solo lo tocado, cruces con cache, cálculo en paralelo, detalle por distancia y ejemplares repetidos).
- **Pendiente.** Las cinco decisiones de `docs/TERRITORIO.md` §5; después, empezar por N0.
- **Qué debe probar Antonio.** Nada que ejecutar: leer `docs/TERRITORIO.md` y contestar las decisiones del §5.

## 2026-11-15 (167) · v0.91: iPad, remates (memoria, cálculos aparte, tamaño, exportar, interfaz, WebGL)

Rama `bloque/ipad-remates`, con pull request (#218) sobre la de T5 (#217). Versión 0.91.0. Sin cambios de formato ni de IFC.

- **Qué se hizo** (`docs/IPAD.md` §12), lo que Antonio pidió tras T5:
  - **Memoria del 3D**: Florence Street en 3D en el navegador, de 1,16 GB a 635 MB. La escena ya no se guarda copiada hasta el primer dibujo (`Writes` con la cola), se hace pieza a pieza (`model_solids_each`) y en la web lleva piezas redondas con menos lados y plantas en versión media. Prueba `scene_memory` con `ARCHISIM_COMO_WEB`.
  - **Cálculos aparte** (`calc_aside`): estructura y electricidad en otro hilo (escritorio) o en un worker (web), con el resultado como JSON.
  - **Tamaño**: LTO, sin símbolos, optimizado por tamaño y `wasm-opt`: 26 MB (9,3 MB comprimido).
  - **Exportar en la web** (`files`): todas las exportaciones del menú como ficheros entregados; la imagen del 3D leída de la tarjeta sin esperar (`Reading`).
  - **Interfaz**: cinta recogida y Navegador guardado al tocar la pantalla; teclado junto al punto (`keypad_place`); lupa en secciones; menú «Táctil ▾»; barra de abajo que se desliza.
  - **WebGL**: la hierba y la copia del dibujo para la ventana (`BLIT_SHADER`); el 3D se ve con WebGL en la integración continua.
- **Medido** (integración continua): render en borrador de la casa en 23–30 s (algo más lento por optimizar por tamaño); Florence Street, 54 MB en planta y 635 MB en 3D.
- **Pendiente.**
  - «Arreglar lo que no cumple» sigue en la página (para la ventana mientras busca).
  - En la foto del 3D con WebGL de la integración continua, el árbol de bola de la casa de ejemplo sale como una caja verde: hay que mirar si pasa en el iPad y por qué.
  - Los aparatos (cuadros, lámparas, aireadores) y las barandillas son lo que más ocupa ya en Florence Street; repetir el modelo de los aparatos iguales lo bajaría más.
  - T6, la aplicación nativa.
- **Qué debe probar Antonio** (con la 0.91 publicada; el `Caddyfile` es el de la 0.90):
  1. En el iPad, abre Florence Street y entra en 3D: ¿aguanta sin recargarse?
  2. Colaboración → Cálculo de la estructura: debe decir «Calculando la estructura aparte…» y dejarte mover la planta mientras.
  3. Archivo → Exportar → un plano en PDF y en DXF, el BC3 y la imagen del 3D: cada uno sale con «Guardar en Archivos» y «Descargar».
  4. Al tocar la pantalla por primera vez, la cinta debe recogerse; con la herramienta Muro, el teclado numérico debe salir junto al punto.
  5. Si tienes un iPad con Safari anterior al 26, la vista 3D debe verse (con WebGL).

## 2026-11-15 (166) · v0.90: iPad T5, lo pesado

Rama `bloque/ipad-t5`, con pull request (#217) sobre la de T4 (#216). Versión 0.90.0. Sin cambios de formato ni de IFC.

- **Qué se hizo.** T5 de `docs/IPAD.md` (§11).
  - Render en los hilos del navegador (*workers*): cada hilo carga el mismo programa y hace sus filas (`archisim_render::render_rows`, `web::render_aside`); juntas, la misma imagen que en el escritorio.
  - Puente del NAS (`scripts/nas/Caddyfile`): `/proxy/<servidor>/…` solo a los servicios de la lista, sin la contraseña. En la web, la descarga del entorno y la búsqueda de lugares van por él, la descarga dirección a dirección para que la ventana diga cómo va.
  - Memoria del programa en el medidor y en las pruebas.
  - `scripts/web_heavy.py` en la integración continua, con Caddy y el `Caddyfile` del NAS: sin contraseña no entra (401); el puente responde y CartoCiudad contesta por él; un servidor fuera de la lista no (403); el programa encuentra un lugar por el puente; render en borrador de la casa en 23 s en tres hilos; Florence Street abierto.
- **Medido.** Florence Street en el navegador: 54 MB en planta, **1,16 GB en 3D**. Es mucho para un iPad con poca memoria.
- **Pendiente.**
  - Que la escena 3D ocupe menos en el navegador (Florence Street).
  - Los cálculos («Arreglar», estructura, instalaciones) en hilos: siguen en la página.
  - Optimizar el tamaño del programa (51 MB, `wasm-opt`).
  - T6, la aplicación nativa.
- **Qué debe probar Antonio** (con la 0.90 publicada y el `Caddyfile` nuevo en el NAS):
  1. Copia `scripts/nas/Caddyfile` al NAS y reinicia el proyecto (`docker compose up -d`).
  2. En el iPad, desde la dirección del NAS: Archivo → Traer el entorno → descargar. Busca «Plaza Poetas Andaluces, Punta Umbría», elige el lugar y descarga con un radio de 150 m. La barra debe avanzar por servicios (Catastro, OpenStreetMap, alturas, ortofoto) y al final traer edificios, calles y terreno.
  3. Vista 3D → Renderizado → Borrador: la ventana debe seguir respondiendo mientras avanza. Dime cuánto tarda.
  4. Abre Florence Street (genéralo en el PC con `cargo run --release -p archisim-cli -- edificio out/` y pásalo a iCloud) y entra en 3D. Si Safari recarga la página, el iPad se ha quedado sin memoria: dime qué modelo de iPad es.
  5. Pulsa Ctrl+Alt+F con el teclado: abajo a la derecha sale la memoria que usa el programa.

## 2026-11-15 (165) · v0.89: iPad T4, tamaño táctil, teclado numérico y lupa

Rama `bloque/ipad-t4`, con pull request sobre la de T3 (#215). Versión 0.89.0. Sin cambios de formato ni de IFC.

- **Qué se hizo.** T4 de `docs/IPAD.md` (§2, §3 y §10).
  - Tamaño táctil (`Prefs::touch_size`, encendido al tocar la pantalla): botones y filas de 44 puntos, barras de desplazamiento fijas, y tiradores, forzados y selección al doble de distancia (`touch::reach`).
  - Teclado numérico (`app/keypad_ui`, `Prefs::keypad`): sus teclas entran como del teclado en el fotograma siguiente, así que valen para todas las herramientas y la línea de órdenes. Con pantalla táctil el punto de la planta se queda donde dibujó el dedo al tocar el teclado.
  - Lupa con «El dedo dibuja», con la imagen de la planta que ya hay en pantalla.
  - Pruebas: `the_keypad_types_a_length`; en la integración continua, la foto del teclado después de tocar la pantalla.
- **Pendiente.**
  - El teclado sale abajo a la derecha del dibujo, no junto al punto; si tapa lo que dibujas, dímelo y lo llevo junto a la cota.
  - Cinta recogida y paneles laterales que se esconden en el iPad (§3): no entran en T4; van con lo que digas al probar.
  - La lupa solo en planta y en vistas de dibujo, no en secciones ni en 3D.
  - T5 (lo pesado en segundo plano, memoria, entorno por el NAS) y T6 (la aplicación nativa).
- **Qué debe probar Antonio** (con la 0.89 publicada en el NAS, en Safari del iPad, sin teclado):
  1. Toca la pantalla: los botones de la cinta y las filas de Propiedades deben crecer. Apaga y enciende «Tamaño táctil» en la barra de abajo para comparar.
  2. Coge la herramienta Muro, pon el primer punto, apunta hacia la derecha y escribe 4000 en el teclado de la pantalla, luego Intro: un muro de 4 m. Prueba Tab para pasar de la longitud al ángulo y Espacio para girar una puerta al colocarla.
  3. Recoge el teclado con «▾» y ábrelo con «123».
  4. Con «El dedo dibuja» encendido, dibuja un muro con el dedo y mira la lupa: ¿se ve bien dónde se engancha el punto (esquina, cara del muro)?
  5. Coge los tiradores de un muro seleccionado con el dedo: ¿es fácil acertar?
  6. Dime si el teclado estorba donde está y qué botones te siguen pareciendo pequeños.

## 2026-11-15 (164) · v0.88: iPad T3, el Pencil y los dedos

Rama `bloque/ipad-t3`, con pull request (#215) sobre la de T2 (#214). Versión 0.88.0. Sin cambios de formato ni de IFC.

- **Qué se hizo.** T3 de `docs/IPAD.md` (§2 y §9).
  - `crate::touch`: los toques, antes de que los lea egui (`raw_input_hook`), se convierten en lo que la ventana ya entiende. El Pencil, el ratón; un dedo arrastrado, la rueda pulsada (desplazar) o, en 3D, el botón derecho (girar); dos dedos, desplazar y `Zoom`; toque, clic; pulsación larga, el menú; dos dedos tocados, Deshacer; tres, Rehacer. Solo sobre el dibujo (`touch_area`, que apuntan la planta, las secciones, los planos, las vistas de dibujo y el 3D) y no bajo un menú o un diálogo.
  - «El dedo dibuja» (`Prefs::finger_draws`, en la barra de abajo cuando se ha tocado la pantalla): encendido hasta que se ve un Pencil, que lo apaga y queda recordado.
  - En el navegador (`web_files.js`): qué toques son del Pencil, el Pencil sobre la pantalla sin tocar como cursor, y fuera la copia «puntero» de los toques (apretaba el botón izquierdo antes de saber que era un dedo).
  - Pruebas: seis de `touch::tests`, y en la integración continua dos dedos sobre la planta de la casa la desplazan y la acercan (del 19 % al 50 %).
- **Pendiente.**
  - T4: botones y pinzamientos más grandes con el dedo, teclado numérico para las cotas, la lupa con «El dedo dibuja».
  - El Pencil sobre la pantalla sin tocar solo se ha podido programar, no probar: necesita un iPad que lo detecte (Pro, o Air M2 o posterior).
  - En la Maqueta, mover un mueble arrastrándolo con el dedo: con «El dedo dibuja» apagado, el dedo gira la vista; se arrastra con el Pencil.
- **Qué debe probar Antonio** (con la 0.88 publicada en el NAS, en Safari del iPad):
  1. Con el Pencil: dibuja unos muros en planta y un forjado; selecciona y arrastra un muro.
  2. Con un dedo: desplaza la planta; en 3D (F3, o la vista 3D del Navegador), gira.
  3. Con dos dedos: pellizca para acercar y alejar, y arrastra.
  4. Mantén un dedo quieto sobre un muro: ¿sale el menú? Toca con dos dedos: ¿deshace?
  5. Apaga y enciende «El dedo dibuja» en la barra de abajo y prueba a dibujar con el dedo.
  6. Dime qué gesto te resulta raro o echas de menos (por ejemplo, para mover muebles en la Maqueta).

## 2026-11-15 (163) · v0.87: iPad T2, abrir y guardar en la web

Rama `bloque/ipad-t2`, con pull request (#214) sobre la de T1 (#212). Versión 0.87.0. Sin cambios de formato ni de IFC.

- **Qué se hizo.** T2 de `docs/IPAD.md` (§8).
  - **Abrir, importar y «Nuevo desde plantilla»** en la web: una tarjeta sobre el programa con «Elegir archivo…» (Safari solo abre el selector si se toca un botón de verdad). El selector no lleva tipos, para que el iPad no ponga en gris los `.archisim`. Abre `.archisim` e IFC, también soltados sobre la página (`ArchiSimApp::web_files`, `open_picked`; `Editor::import_bytes`).
  - **Guardar y exportar IFC**: tarjeta con «Guardar en Archivos…» (hoja de compartir del iPad, si el navegador la ofrece para ese fichero) y «Descargar» (`web::deliver`; `Editor::ifc_text`). Ctrl+S en la web guarda así (sin hilo aparte).
  - **Copia en el navegador** (IndexedDB, `web::keep`/`kept`): 30 s después de cada cambio y al guardar; al abrir la página se abre esa copia, con aviso de su hora, y si no la hay la casa de ejemplo. Al cerrar la página con cambios sin guardar, el navegador pregunta (`set_unsaved`).
  - **Preferencias** en `localStorage` (`prefs`): la bienvenida y las misiones ya no salen cada vez.
  - La parte del navegador está en `src/web_files.js` (tarjetas, selector, compartir, descarga, IndexedDB).
  - **Probado en la integración continua** (`scripts/web_smoke.py`, Chromium con WebGL): Ctrl+O abre la casa de ejemplo desde el selector, importa `demo.ifc` (con su informe de importación), Ctrl+S → «Descargar» baja un `.archisim` de 286 KB, y al recargar la página abre la copia del navegador.
- **Pendiente.**
  - Lo demás que se exporta (PDF de planos, DXF, BC3, glTF, imágenes, cálculos) aún no está en la web: dice «todavía no está en la versión web».
  - «Guardar en Archivos…» depende de que Safari deje compartir ese tipo de fichero; si no sale, «Descargar» deja el fichero en Archivos → Descargas.
  - Luego, T3: el Pencil y los gestos.
- **Qué debe probar Antonio** (con la 0.87 publicada y el NAS sirviéndola):
  1. En Safari del iPad, Archivo → Abrir: «Elegir archivo…», coge un proyecto `.archisim` de iCloud Drive. ¿Se abre?
  2. Cambia algo y Archivo → Guardar: prueba «Guardar en Archivos…» (elige una carpeta de iCloud Drive) y «Descargar». Ábrelo luego en el PC desde iCloud.
  3. Archivo → Importar IFC con un IFC de Revit o ArchiCAD.
  4. Cierra la pestaña y vuelve a abrir la dirección: debe abrir tu proyecto con el aviso de la copia del navegador.

## 2026-11-14 (162) · v0.86: iPad T1, ArchiSim en el navegador y en el NAS

Rama `bloque/ipad`, con pull request (#212). Versión 0.86.0. Sin cambios de formato ni de IFC.

- **Qué se hizo.** Antonio quiere modelar en serio en el iPad, con Pencil, teclado y dedos. Plan en `docs/IPAD.md` (T1–T6). Decisiones: web primero y app nativa después (D29), servida desde su NAS con usuario y contraseña (D30).
  - **El programa compila para el navegador** (`wasm32-unknown-unknown`, WebGPU con WebGL de reserva). Lo que solo existe en el escritorio va aparte: `file_dialog` (en la web, «cancelado» con aviso), `platform::spawn` (en la web, en el momento), `http_get` y la descarga del actualizador, `web_time` para el reloj (también en el IFC y el BCF), el bucle propio de `main.rs`, lo de macOS. El render usa un hilo en la web.
  - **`web.rs`** arranca en el lienzo de `crates/archisim-app/index.html` y abre `demo.archisim`; los avisos para la persona salen como mensajes (`web::note`). La página no hace zoom ni selecciona texto, y se puede añadir a la pantalla de inicio (`web/manifest.json`).
  - **`scripts/build_web.sh`** (trunk) hace `dist/archisim-web.zip`. La integración continua lo compila y lo abre en Chromium dos veces (`scripts/web_smoke.py`): con WebGPU (como Safari 26) arranca, abre la casa y pasa al 3D sin ningún error de la gráfica; con WebGL las fotos (en el registro del trabajo, entre `PNG-INICIO` y `PNG-FIN`) enseñan la ventana entera y la planta de la casa. `release.yml` lo adjunta a cada versión.
  - **3D en el navegador.** Los triángulos se suben con la cola al empezar cada imagen (`Renderer::writes`, `buffer_with`) en lugar de con búferes mapeados al crearlos: Chromium rechazaba los de unos megabytes. También en el escritorio (las pruebas de la vista 3D pasan igual). Los errores de la gráfica van a la consola del navegador.
  - En la web no sale la pantalla de inicio: abre directamente la casa de ejemplo.
  - **`scripts/nas/`**: `docker-compose.yml` con Caddy (usuario y contraseña cifrada en `.env`, compresión, la página sin caché y el programa con caché) y un actualizador que cada 10 minutos baja la última versión publicada; `README.md` con los pasos para UGOS Pro y Tailscale Funnel.
- **Pendiente.**
  - T2: abrir y guardar desde Archivos e iCloud. Después, T3 y T4: Pencil, gestos y tamaño táctil.
  - El programa pesa 51 MB (13 MB comprimido): afinarlo con wasm-opt en T5.
  - Con WebGL (navegadores sin WebGPU) la planta va bien pero el 3D se para: la hierba pide una mezcla de colores que WebGL no tiene. No afecta al iPad con iPadOS 26 (WebGPU); se arreglará si hace falta.
  - Las fotos del 3D con WebGPU salen en blanco en el navegador sin pantalla de la integración continua: la prueba de verdad del 3D es el iPad.
  - En esta sesión no se puede compilar para la web (no deja bajar esa parte de Rust): se compila y se prueba en la integración continua.
- **Qué debe probar Antonio** (cuando esté unida y publicada la 0.86):
  1. Instalarlo en el NAS siguiendo `scripts/nas/README.md` (pasos 1 a 5).
  2. En el PC, `http://<ip-del-nas>:4200`: pide usuario y contraseña y abre la casa de ejemplo. Mira la planta y pulsa F3 para el 3D.
  3. Publicarlo con `tailscale funnel --bg --https=8443 4200` y abrir la dirección `https://…:8443` en Safari del iPad.
  4. En el iPad: ¿arranca?, ¿se ve el 3D?, ¿cuánto tarda en cargar la primera vez y la segunda? Moverse con el dedo y el Pencil (todavía con el manejo de ratón: los gestos llegan en T3).
  5. Compartir → «Añadir a pantalla de inicio» y abrirlo desde el icono.
## 2026-11-14 (161) · v0.85: que todo responda al instante

Rama `bloque/fluidez`, con pull request. Versión 0.85.0. Sin cambios de formato.

- **Qué se hizo.** Lo que pidió Antonio («no se siente snappy», «tarda un segundo en cargar al hacer zoom», «en alzados no se ve qué se pilla»), medido sobre el edificio de Florence Street (`archisim edificio`) con la prueba nueva `big_project_frames`:
  - **La causa principal**: el navegador, en la pestaña Proyecto, rehacía **todas las tablas** del proyecto a cada fotograma solo para escribir «N filas», y en la pestaña Modelo contaba los elementos de cada tipo y de cada disciplina. En Florence Street eran **unos 200 ms por fotograma** en cualquier vista, con el ratón quieto; ahora **2–4 ms**. Se cuentan una vez por cambio del modelo (`nav_rows`, `discipline_counts`, `table_rows`), y lo mismo las tablas abiertas en pestaña y las mediciones (`tables_cache`, `measure_cache`). `Editor::is_modified` (que comparaba el modelo entero con el guardado dos veces por fotograma) se guarda por revisión.
  - **Planta y secciones con margen y en otro hilo** (`app/picture`): cada imagen cubre un 20 % más por cada lado, así que desplazarse dentro de ese margen no dibuja nada; la imagen nueva (zoom, cambio del modelo) se hace aparte mientras se ve la anterior movida y escalada; si no hay nada cercano a ese zoom, primero una a media resolución. Las imágenes que tardan poco (proyectos pequeños) siguen haciéndose al momento.
  - **El dibujo de las secciones y alzados** (2,5–4 s en Florence Street) y **la escena 3D** (5–13 s) se preparan en otro hilo: la ventana responde desde el primer fotograma, con «Dibujando la sección…» o «Preparando el 3D…», y tras un cambio se ve la versión anterior hasta que llega la nueva. Elegir algo en 3D ya no rehace la escena (`Scene::reselect`): de ~1 s a ~20 ms.
  - **Selección en alzados, secciones y 3D**: solo el contorno del elemento (`SectionDrawing::outline_of`), azul fino al pasar por encima y grueso al elegirlo, sin relleno; junto al cursor, qué se va a coger y, si hay varios, «2 de 4 · Tab». Tab (Mayúsculas+Tab atrás) y un segundo clic en el mismo sitio cogen lo de detrás (`pick_all`, `Scene::owners_in`). En planta, el nombre sale al pararse el cursor.
  - **Guardar en otro hilo** (Ctrl+S y el botón: `save_quick`; si falla, el proyecto vuelve a tener cambios sin guardar).
  - **Medidor de fotogramas**: Ctrl+Alt+F (o `ARCHISIM_MEDIDOR=1`) enseña arriba a la derecha cuánto tarda cada fotograma, la última planta y sección, y las partes que más tardan (`crate::profile`).
- **Medidas (servidor de 2 núcleos, Florence Street):** fotograma con el ratón quieto 190 → 2 ms; moviéndolo en planta 230 → 3 ms; en sección 260 → 11 ms; abrir una sección, primer fotograma 240 → 7 ms; abrir el 3D, primer fotograma 1,3–2 s → 11 ms; elegir un muro en 3D ~1 s → 22 ms.
- **Pendiente.**
  - Los planos (hojas) ya se dibujaban aparte, pero sin margen.
  - Los trabajos en otro hilo no se cancelan: si se cambia mucho seguido, el que va de camino termina antes de empezar el siguiente.
  - Las teselas por nivel de zoom y adelantar el dibujo de alrededor quedan para cuando haga falta: con el margen y el fotograma en 2 ms no se nota.
- **Qué debe probar Antonio.**
  1. Abre un proyecto grande (el edificio de Florence Street: `archisim edificio carpeta`, o uno del estudio) y pulsa **Ctrl+Alt+F**: arriba a la derecha sale el medidor. Con el ratón quieto debe marcar pocos milisegundos.
  2. Desplázate y haz zoom en la planta: no debe quedarse parada; el dibujo fino llega enseguida.
  3. Abre una sección o un alzado: la ventana responde desde el principio («Dibujando la sección…»). Cambia un muro y vuelve: se ve la anterior hasta que llega la nueva.
  4. En el alzado, pasa el ratón por encima de muros y ventanas: contorno azul y el nombre junto al cursor; donde haya varios, Tab o un segundo clic para el de detrás.
  5. En 3D, haz clic en varias cosas seguidas: debe elegir al momento. Tab coge lo de detrás.
  6. Guarda con Ctrl+S un proyecto grande: no debe parar la ventana.

## 2026-11-13 (160) · v0.84: calcos, flechas, guías, reflejar y copiar en fila

Rama `bloque/mover-calcos`, con pull request. Versión 0.84.0. Formato versión 112: `scale`, `locked` y `hidden` en cada calco; los ficheros anteriores se abren igual.

- **Qué se hizo.** Lo que pidió Antonio:
  - **Calcos con el ratón.** `app/underlay_ui`: `UnderlayPick` con `UnderlayMode` Mover, Encajar (con o sin escala) y Escalar por medida. Los puntos se enganchan al calco (`underlay_points`: líneas de la vista de dibujo, muros y forjados de la planta) y al modelo. En el núcleo, `Underlay::place`, `source_of`, `fitted` y `scaled_about`. Escala, candado y visible en las propiedades; la escala se dibuja en `draw_underlays`.
  - **Flechas del teclado.** `app/nudge` (`nudge_step` por el zoom; Mayúsculas ×10) en planta, vistas de dibujo y secciones (`section_ui::move_in_section`).
  - **Guías de alineación al mover y estirar en planta.** `nudge::align_points`, `key_points`, `points_around`, `object_guides`. La medida nueva al estirar va en `draw_drag_preview`.
  - **Reflejar sobre cualquier arista.** `revit::axis_near`: muros, forjados, cajas, techos, ejes, planos y líneas, también sin nada elegido. Vista previa del eje y de lo reflejado.
  - **Copiar en fila.** `modify::Row`, orden `FILA`/`CF`, en la cinta.
- **Pendiente.**
  - Las mismas guías de alineación en alzado y sección (ahí ya se engancha a las esquinas).
  - Enganche a las líneas de un calco que sea una sección.
- **Qué debe probar Antonio.**
  1. En una planta con un DXF como calco, ve a Propiedades → Calcos → «Mover…»: clic en una esquina del DXF y clic en la esquina de un muro.
  2. «Encajar y escalar…»: dos puntos del DXF y dónde van.
  3. «Escalar por medida…»: dos extremos de una cota del DXF y escribe su medida.
  4. Pon el candado y comprueba que ya no deja moverlo.
  5. Selecciona un muro o un mueble y muévelo con las flechas, de cerca y de lejos, y con Mayúsculas.
  6. Arrastra un mueble cerca de otro: deben salir las guías azules.
  7. Reflejar (MM) con clic en el canto de un forjado.
  8. «Copiar en fila» con 3 copias.

## 2026-11-13 (159) · v0.83: dibujar el despiece con precisión

Rama `bloque/despiece-4`, con pull request. Versión 0.83.0. Sin cambios de formato.

- **Qué se hizo.** Lo que pidió Antonio al probar la 0.82 y lo que propuse y aceptó:
  - **«Quitar»** en lugar de «Normal».
  - **Los huecos se dibujan como huecos** en el boceto (`live_holes`; no se pintan) y **la pieza bajo el cursor se resalta** con su medida.
  - **Vista de dibujo, forzados.** No dibujaba la marca del forzado ni el rastreo (`draw_overlays` estaba vacío); ahora lo hace (`draw_cursor`, `draw_tracking`). Arrastrar con la flecha se engancha (`drafting_snap`, `snap::snap_view_except`), enseña las líneas movidas y la distancia (`draw_drag_preview`), acepta una distancia tecleada (`keyboard_while_dragging`) y suelta con `finish_drag`. Las órdenes con punto base enseñan distancia y ángulo junto al cursor.
  - **Cotas azules en las líneas del dibujo** (`temp_dims::draft_dims`, `Target::DraftLine`, `Slot::DraftSide`), también en las vistas de dibujo.
  - **Línea de órdenes.** `0,2` es una distancia con coma decimal; las coordenadas, `x;y` (o `@x,y`, `#x,y`). Era el fallo de «desplazar 0,2».
  - **«Juntas cada…»** (`PieceMode::Step`, `step_joints`) y **Matriz** en el boceto.
  - **`JOINT_REACH`** pasa a 5 cm.
  - **Forjados y techos.** Empiezan con las juntas de su regla (`boards::plan_rule_joints`).
  - **Juntas de las capas de al lado** en azul discontinuo en el boceto (`neighbour_joints`, capa «Boceto · capa vecina»).
  - **Grupo «Despiece a mano» en la cinta** con «Capa N · material», y lo mismo en Propiedades.
- **Pendiente.** No he podido manejar la app con el ratón en el servidor (sin `xdotool`); lo de pantalla está cubierto por las pruebas, pero conviene mirarlo. Forjados y techos despiezados a mano en 3D y en los planos de despiece.
- **Qué debe probar Antonio.**
  1. Actualiza con Ayuda → «Buscar actualizaciones…».
  2. Elige un muro de fachada. En la cinta, «Despiece a mano» → «Capa 1 · …».
  3. Mira que las ventanas salen como huecos con su aspa y que la pieza bajo el cursor se resalta con su medida.
  4. Elige una junta: deben salir dos cotas azules. Haz clic en una, escribe 0,6 e Intro.
  5. Arrastra otra junta con la flecha: mira la marca verde de los forzados al pasar por una jamba y la distancia junto al cursor. Escribe 0,2 e Intro.
  6. Prueba «Juntas cada…» con 1,20 haciendo clic en una jamba.
  7. «Quitar» sobre una pieza pintada.
  8. En un suelo de caja, «Despiece a mano»: debe empezar con las juntas de su placa.

## 2026-11-12 (158) · v0.82: el despiece a mano, tercera vuelta (copiar, repartir, avisos, planos, forjados y techos)

Rama `bloque/despiece-3` (sobre `bloque/actualizar`), con pull request. Versión 0.82.0. Formato versión 111 (`board_plans`: forjados y techos despiezados a mano; los ficheros anteriores se abren igual).

- **Qué se hizo.** Lo que propuse a Antonio y aprobó: copiar el despiece a los muros iguales y en simetría (`Model::walls_like`, `copy_board_face`); marcar en obra de una vez las piezas de las juntas entre cajas (`boards::joint_end_pieces`); «Repartir» una pieza en N iguales; avisos de pieza demasiado grande o pequeña, junta junto a una jamba y junta sobre la de la capa vecina (`boards::face_warnings`, en el boceto y en la Comprobación CTE); planos de despiece A3 por cara (`archisim-plan::board_sheets`, `archisim despiece-planos`, Archivo → Exportar); y el despiece a mano en planta de forjados y falsos techos (`BoardPlan` con `PlanHost`, `SketchTarget::BoardPlan`, `boards::plan_pieces`/`plan_warnings`; lo siguen `slab_boards`/`ceiling_boards`, compra y pedidos). `archisim cajas` despieza a mano una fachada y un suelo de ejemplo y escribe `cajas-despiece.pdf`. Arreglado: las plantillas se llevaban los despieces a mano de muros que ya no estaban y no se abrían.
- **Pendiente.** Forjados y techos despiezados a mano en 3D y en los planos de despiece; empezar su boceto con las juntas de la regla.
- **Qué debe probar Antonio.** Actualiza desde Ayuda → «Buscar actualizaciones…» (debe ofrecer la 0.82 sin pasar por GitHub). En la L-160: en un muro de fachada ya despiezado, «Copiar a iguales» y «… en simetría»; abre «Dibujar…» y prueba «En obra en las juntas», «Repartir» (3 en columnas sobre una pieza ancha) y mira los avisos en rojo y ámbar (haz a propósito una pieza de 20 cm y una junta a 3 cm de una jamba). Archivo → Exportar → «Despiece a mano de las fachadas…» y mira el PDF. Selecciona un suelo de caja: «Despiece a mano» → «Dibujar…», traza dos juntas de lado a lado y deja una pieza en obra; luego Archivo → Exportar → lista de compra: debe salir en «En obra».

## 2026-11-12 (157) · v0.81: ArchiSim se actualiza desde el propio programa

Rama `bloque/actualizar` (lleva también la 156), con pull request. Versión 0.81.0 (sin cambios de formato salvo los de la 156).

- **Qué se hizo.** Antonio no quiere ir a GitHub a descargar cada versión. ArchiSim pregunta al abrirse por la última versión publicada y, si hay una nueva, avisa en una esquina; en Ayuda → «Buscar actualizaciones…» se ve qué cambia (de `docs/NOVEDADES.md`, nuevo), se descarga con una barra y se instala: se cierra, se pone la nueva (en Windows, el instalador sin preguntas; en Mac, la misma instalación que la línea de Terminal) y se vuelve a abrir con el mismo proyecto. Se puede desactivar y saltar una versión. Desde ahora, cada bloque que va a `main` sube la versión y escribe sus novedades (`docs/ACTUALIZAR.md`, y la rutina de cierre en `CLAUDE.md`), así que se publica solo.
- **Pendiente.** Comprobar en el Mac de Antonio que macOS no vuelve a pedir permiso para abrir la versión instalada así (no debería: no pasa por el navegador). Lo siguiente del despiece (avisos, copiar caras, en obra de las juntas, repartir, plano por fachada, forjados y techos) va en la 0.82, que ya le llegará por el actualizador.
- **Qué debe probar Antonio.** Instala la 0.81 a mano por última vez (la página de la versión en GitHub). Ábrela: Ayuda → «Buscar actualizaciones…» debe decir que es la última. Cuando publique la 0.82, al abrir ArchiSim saldrá el aviso: «Ver novedades y actualizar» → Descargar → Instalar y volver a abrir.

## 2026-11-12 (156) · M20 bis: junta por cara, la capa a la vista y pintar arrastrando

Rama `bloque/despiece-a-mano-2`, con pull request. Formato versión 110 (`joint` en cada cara despiezada; los ficheros anteriores se abren igual).

- **Qué se hizo.** Lo que pidió Antonio para rematar el despiece a mano: la junta se elige en cada cara («Junta (mm)» en la barra de opciones; si no se toca, la del material), la barra y el propio alzado dicen qué capa se está dividiendo (nombre, grueso y junta), y «Acento» pasa a «Pintar»: el material se elige en «Pintar con» con las tarjetas de materiales y se pinta con un clic o arrastrando sobre las piezas (cada pieza una vez por pasada; un clic en una ya pintada así la devuelve). «En obra» y «Normal» también se arrastran.
- **Pendiente.** Lo que propuse a Antonio (copiar caras, marcar en obra las de las juntas entre cajas de una vez, repartir un tramo en piezas iguales, avisos de piezas que no caben en la placa o demasiado pequeñas, plano acotado del despiece por fachada con la marca de cada pieza, despiece a mano en forjados y techos): espera a que elija.
- **Qué debe probar Antonio.** En un muro de fachada de la L-160, «Despiece a mano» → «Dibujar…» de la capa 1: mira el título de la barra y el rótulo sobre la cara; cambia la junta a 10 y acepta (en 3D se abre la junta); vuelve a entrar, elige otro material en «Pintar con» y arrastra el ratón por varias piezas; con «En obra», arrastra por la columna del extremo.

## 2026-11-11 (155) · M20: el despiece a mano, cara a cara

Rama `bloque/despiece-a-mano` (sobre la del chasis), con pull request. Formato versión 109 (`board_faces` y la junta del despiece; los ficheros anteriores se abren igual).

- **Qué se hizo.** Antonio quiere dibujar él la composición de cada fachada. En las propiedades del muro, «Despiece a mano»: por cada capa de placas (la cerámica, el Tabihaus, el yeso), «Dibujar el despiece…» abre el alzado de la cara visto desde fuera con las juntas de la regla como líneas para empezar; cada línea que se dibuja es una junta que corta las piezas de lado a lado, y se ven las piezas con su medida. En la cinta, «Acento», «En obra» y «Normal» marcan piezas con un clic (el material de acento se elige en la barra de opciones). La junta abierta es del material («Junta (mm)» en su despiece). Lo siguen las placas, la compra (las piezas en obra aparte, en su caja), `tableros.csv`, la fábrica, el 3D, los alzados y el render, y se copia con las cajas tipo.
- **Pendiente.** Copiar el despiece de una cara a otra; marcar en obra de una vez las piezas junto a las juntas entre cajas; el despiece a mano en forjados y techos.
- **Qué debe probar Antonio.** Abre `L-160-LOD400.archisim`, elige un muro de fachada (por ejemplo el de la fachada sur de MOD-01), Propiedades → «Despiece a mano» → capa 1 (placa cerámica) → «Dibujar el despiece…». Mueve o borra juntas, dibuja otras (Línea, Desfase), pulsa «Acento» y haz clic en dos piezas junto a una ventana, pulsa «En obra» y haz clic en la pieza del extremo junto a la otra caja, y Aceptar. Mira el muro en 3D y la compra (Archivo → Exportar → Lista de compra): las piezas en obra salen aparte. Luego lo mismo con la capa del Tabihaus.

## 2026-11-11 (154) · M19 bis: el chasis en el cálculo, «Equipar la vivienda» en la app y el despiece de los huecos

Rama `bloque/chasis-calculo` (sobre la de M19), con pull request. Sin cambios de formato.

- **Qué se hizo.** Estructura: el cálculo general ya sabe que el suelo y el techo de cada caja son su chasis (se comprueba como tal: los dos largueros con la mitad de la caja cada uno, apoyados en la obra previa, con su flecha, y el izado), en lugar de tomarlos por losas de hormigón; las vigas del porche que llegan al marco de la caja van articuladas a él (no en voladizo); la terraza sobre el terreno se apoya en él. `archisim equipar` pone seis puntos de izado y elige el tubo de los largueros por cálculo (en la L-160, 120×100×5 y 150×100×5 en vez de 250×150). Envolvente: los porches dan sombra a las ventanas en julio y la cubierta de las cajas se reconoce. Todo `equipar` pasa a su propio módulo y se puede lanzar desde la aplicación: Colaboración → «Equipar la vivienda…» (colección, U de las ventanas y n50; avisa si ya hay instalaciones; un solo paso de Deshacer). El despiece de los huecos (de la 153) queda como lo pidió Antonio: marcos de 30 cm, columnas de 1,20 desde cada jamba y piezas pequeñas en las esquinas, nunca de menos de 30 cm. La L-160 rehecha con Uw = 1,4.
- **Pendiente.** Lo que queda en la comprobación CTE de la L-160 es de proyecto: la puerta del aseo (11 mm más de holgura o una rejilla) y la ventana V-02 en un lado de junta. La Uw de 1,4 hay que confirmarla con el carpintero.
- **Qué debe probar Antonio.** En la app, abre una vivienda con locales con nombre y uso (por ejemplo el `cajas.archisim` de `archisim cajas out/` sin instalaciones, o su L-160 de Revit importada), Colaboración → «Equipar la vivienda…», elige colección y Uw y pulsa Equipar; mira el informe, las instalaciones en planta y 3D, y Ctrl+Z para quitarlo todo de una vez. Colaboración → Cálculo de la estructura: el apartado de las cajas («Chasis de la caja») y que el porche ya no sale como voladizo. Abre el `L-160-LOD400.archisim` que se le envía y `comprobacion-cte.txt`.

## 2026-11-11 (153) · M18 bis y M19: remates del despiece y `archisim equipar` (la L-160 a LOD 400)

Rama `bloque/equipar` (sobre la del despiece), con pull request. Formato versión 108 (añade `accent_side` al despiece; sin migración).

- **Qué se hizo.** Despiece: la madera en su formato (hasta 1,20 × 2,70); las columnas de 1,20 empiezan en cada jamba y en el marco de acento de 30 cm a cada lado de los huecos (ventanal de 3,00: 0,30 + 3 × 1,00 + 0,30; salida de 1,20: 0,30 + 1,20 + 0,30; baño de 0,60: una columna justa de 1,20); a las esquinas van las piezas pequeñas, nunca de menos de 30 cm. La banda alta (0,81) sale de cortar placas de 2,70 (tres por placa). `archisim equipar`: amuebla con una lista, aplica una colección y pone las instalaciones por el uso de cada local (REBT, HS 4, HS 5 con pluviales, HS 3), las une para que las calcule el programa y les pone los tamaños del cálculo; con las cajas, aplica las reglas del sistema a lo que viene de otro programa (entramado en la cámara de lana, suelos del sistema, un muro por junta, montantes dibujados como pilares fuera, capas al revés, clases de materiales), pone las cubiertas de las cajas, porches ligeros donde estaban los de hormigón y elige el espesor de los montantes por cálculo. Con todo ello se ha montado la L-160 a LOD 400 (no se sube: es un proyecto real).
- **Pendiente.** El porche ligero: el cálculo general aún no sabe que sus vueltas se cuelgan del chasis y las da como voladizo; los suelos de caja aparecen en el cálculo como losas sobre los pilares de la obra previa (el chasis no entra todavía en el cálculo general); la puerta del aseo pide 11 mm de holgura; quedan cuatro trozos de fachada sueltos del IFC (0,2–3 m²); el control solar de julio no ve los porches como alero.
- **Qué debe probar Antonio.** Abrir `L-160-LOD400.archisim` (se le envía) y mirar planta, 3D e instalaciones; `archisim cte L-160-LOD400.archisim`; los PDF de esquemas, memoria, unifilar, estructura, taller y fábrica que se le envían. En Tipos y materiales → placa cerámica → «Despiece en placas», el nuevo campo «Marco (m)».

## 2026-11-10 (152) · M18: el despiece del estudio (cremallera, líneas de junta y acentos)

Rama `bloque/despiece-placas` (sobre la del porche), con pull request. Formato versión 108 (`board_layouts`; los ficheros anteriores se abren sin despiece propio).

- **Qué se hizo.** Antonio preguntó si se tenía en cuenta su despiece de Revit. Leído su IFC del L-160: Tabihaus 1,20 × 3,00 en vertical en cremallera (cortada de 0,58 arriba y abajo por columnas), placa cerámica en columnas de 1,20 con juntas a ±0,00 y 2,50 y lamas de madera en las columnas de los huecos. Ahora cada material puede tener su despiece (formato, vertical, juntas a media placa, en cremallera o por líneas, y acento alrededor de huecos), que siguen las placas pieza a pieza, la compra, los pedidos y, en fachada, el 3D y los alzados con sus juntas. `archisim despiece` pone el habitual; `archisim cajas` ya lo trae.
- **Pendiente.** Piezas de esquina y remate de otro formato; la banda superior en otro formato; confirmar 2,50 frente a los 2,70 que comentó Antonio.
- **Qué debe probar Antonio.** `archisim despiece <su L-160 con cajas>.archisim out/l160-despiece.archisim` y `archisim compra out/l160-despiece.archisim out/l160`: en `tableros.csv`, el Tabihaus en 1200×3000 y 1200×580 alternos y la cerámica en 1200×2500 y 1200×810 con las lamas junto a los huecos. Abrir `out/l160-despiece.archisim` en la app y mirar la fachada en 3D. En Tipos y materiales, elegir la placa cerámica → «Despiece en placas», cambiar las líneas (por ejemplo «0; 2,70») y ver cómo cambia la fachada.

## 2026-11-10 (151) · M17: el porche como módulo ligero de acero

Rama `bloque/porche` (sobre la de M6, M15 y M16), con pull request. Sin cambios de formato.

- **Qué se hizo.** En las propiedades de una caja, «Porche»: elige el lado y el fondo y hace pilares de tubo, vigas alrededor (las vueltas atadas al marco de techo de la caja) y la cubierta de chapa a esa altura, con tipos propios, y dice el peso de acero del bastidor. Se puede rehacer en el mismo sitio. `archisim cajas` pone uno en el ejemplo.
- **Pendiente.** Placas de anclaje y apoyos del porche en la obra previa; la barandilla o las lamas si las lleva.
- **Qué debe probar Antonio.** `archisim cajas out/` y abre `out/cajas.archisim`: en 3D, el porche de 2,40 m en una caja de la planta baja. Selecciona otra caja, Propiedades → «Porche», elige el lado y el fondo y pulsa «Hacer el porche». Mira el `out/cajas.ifc` en su visor (pilares, vigas y la cubierta).

## 2026-11-10 (150) · M6, M15 y M16: instalaciones en el entramado, reglas del sistema, elecciones por cliente y fábrica

Rama `bloque/reglas-fabrica` (sobre la de M14), con pull request. Sin cambios de formato.

- **Qué se hizo.** Instalaciones: uniones en obra donde una tubería, conducto o cable cruza una junta entre cajas (o un montante pasa a la caja de encima), con su registro, y comprobación de los pasos por el alma de los montantes (40 % del canto, 25 cm del canal). Reglas del sistema como un apartado nuevo de la Comprobación CTE: avisos de cada caja, huecos junto a los pilares de esquina, huecos de más de 2,40 m, ventanas en lados que dan a otra caja, locales húmedos sobre una junta e instalaciones. Elecciones por cliente: las opciones de una caja tipo pueden ser acabados de muro y suelo, techos y equipamiento, además de puertas y ventanas. Fábrica: paneles acotados por caja (A3, 1:25), etiquetas con QR de cada pieza (A4), un pedido por caja y el fichero de la perfiladora (CSV abierto con operaciones en mm). Valores estándar en `docs/MODULAR.md`.
- **Pendiente.** El formato real de la perfiladora cuando se elija la máquina; la distribución como elección; el patinillo como elemento.
- **Qué debe probar Antonio.** `archisim cajas out/`: mira `out/cajas-paneles.pdf` (paneles de cada caja con sus cotas), `out/cajas-etiquetas.pdf` (lee un QR con el móvil: sale la pieza), `out/cajas-perfiladora.csv` y `out/cajas-pedido-MOD-01.csv`. En la app, abre `out/cajas.archisim`, Colaboración → Comprobación CTE, apartado «Sistema modular». Pon una ventana en el lado de una caja que da a otra y vuelve a comprobar: sale en rojo. Dibuja una tubería dentro de un muro de fachada de una caja y comprueba los pasos por montantes. En una caja tipo, añade una opción con un tipo de muro y elige otro en la copia de la vivienda.

## 2026-11-10 (149) · M14 y M5: placas por piezas, lista de compra y montantes en el HE 1

Rama `bloque/tableros` (sobre la de M13), con pull request. Sin cambios de formato.

- **Qué se hizo.** Cada capa de placa o tablero de muros, suelos, cubiertas y falsos techos se coloca pieza a pieza en su formato comercial (juntas a media placa entre capas y filas, recortes alrededor de puertas y ventanas; las juntas de fachada caen sobre las de las cajas porque cada muro acaba en su caja). De ahí, las placas que hay que comprar (las enteras más los recortes empaquetados) y la lista de compra por caja y total: placas, perfiles en barras de 6 m, lana en paquetes, láminas en rollos, junta y uniones de M13, chasis en kg, soldadura y tornillería. `archisim compra` y Archivo → Exportar → «Lista de compra de las cajas (CSV)». En el HE 1, la U de los muros, suelos y cubiertas con entramado ligero cuenta los montantes (UNE-EN ISO 6946, media de los dos límites). Formatos y cuentas estándar en `docs/MODULAR.md`, a confirmar.
- **Pendiente.** Confirmar formatos de placa con el proveedor; con todo el aislamiento entre montantes de acero la U casi se duplica, así que conviene mirar en la Envolvente si la fachada cumple; el valor del fabricante o un cálculo por elementos finitos sustituirá al método simplificado.
- **Qué debe probar Antonio.** `archisim cajas out/` y abrir `out/cajas-compra.csv` en Excel (separador «;»): una tabla por caja y al final las líneas TOTAL. `out/cajas-tableros.csv` trae cada placa con su marca (muro·capa·pieza), su corte y si va entera, cortada o recortada. Con su L-160: `archisim compra <l160 con cajas>.archisim out/l160`. En la app, Colaboración → Envolvente y cargas térmicas sobre `out/cajas.archisim`: la U de la fachada de las cajas es ahora mayor que antes.

## 2026-11-10 (148) · M13: la junta completa y las uniones de las cajas

Rama `bloque/juntas-uniones` (sobre la de M12), con pull request. Sin cambios de formato.

- **Qué se hizo.** Lo que cierra y une las juntas entre cajas, calculado desde las cajas (no se guarda): lana mineral en el hueco, banda impermeable en cubierta, membrana en los extremos de fachada, tapajuntas en suelo y techo si la junta es abierta; placas de unión atornilladas en el marco de suelo y de techo, orejetas de izado, placas de apoyo con pernos sobre los pilares de la obra previa; y las cuentas de tornillos de montante y metros de soldadura. Sale en 3D, en el IFC (4.3 e IFC4, valida con IfcOpenShell), en las mediciones (capítulo 17, una línea por caja) y en la hoja de taller de cada caja. `archisim cajas` escribe también `cajas-ifc4.ifc`. Valores estándar descritos en `docs/MODULAR.md` (M13), a confirmar.
- **Pendiente.** Elegir con el fabricante las medidas reales de placas, tornillería y bandas; dibujar las placas en planta de cimentación.
- **Qué debe probar Antonio.** `archisim cajas out/` y abrir `out/cajas.ifc` en su visor: dentro de cada caja (Caja modular) aparecen, además de los tubos, la lana, bandas, placas, orejetas y pernos. Abrir `out/cajas.archisim` en la app, mirar en 3D una junta de cerca y, en Mediciones, el capítulo 17. En `out/cajas-taller.pdf`, la tabla «Materiales» de cada caja trae las filas «Junta» y «Unión».

## 2026-11-10 (147) · M12: las cajas de una vivienda importada (el L-160)

Rama `bloque/cajas-importadas`, con pull request. Sin cambios de formato ni de IFC. Antes se unieron #196 (obra previa) y #197 (plantilla) a `main`, como pidió Antonio.

**Qué hace.**
- **Cajas sobre los suelos.** En las propiedades de la herramienta Caja hay un grupo nuevo, «Cajas sobre lo dibujado». También desde la línea de órdenes: `archisim cajas-sobre <proyecto> <salida> [--modulo 6.10x3.60] [--tipos carpeta --prefijo L160]`.
  - Pone una caja sobre cada suelo del tamaño de una caja que esté cerrado por muros.
  - La lleva al módulo si cabe sin pisar a la vecina.
  - Lee sus lados de los muros de las juntas: con muro (si el muro está de su lado), abierto o libre.
  - Con `--tipos`, guarda una caja tipo por caja, en diseño.
- **Locales desde una lista** (`archisim locales <proyecto> <locales.csv> <salida>`, con nombre; uso; x; y). Cada local se cierra con los muros que hay alrededor de su punto. Si dos puntos caen en el mismo espacio, se avisa en vez de repetirlo.
- **Locales de modelos de otros programas.** Los pilares cierran locales, como en Revit. Si no se cierra, se puentean los huecos de hasta 15 cm entre muros. Por eso el L-160 no cerraba: sus fachadas paran unos centímetros antes de cada junta.

**Con el L-160** (su IFC y el plano 01, que no se suben):
- **Cajas:** 8 de 6,10 × 3,60, en la misma disposición que el plano. Salón, comedor y cocina quedan con las juntas abiertas.
- **Locales:** 10, con **160,26 m² útiles**. El salón-comedor-cocina con el pasillo es un solo espacio de 75,67 m², porque entre ellos solo hay huecos de paso. El dormitorio suite con su vestidor es otro.
- **Avisos que vienen del modelo de Revit:** en cuatro juntas hay tabique de pladur en las dos cajas, uno al lado del otro. Debe llevarlo solo una.

**Qué debe probar Antonio.**
1. Importa tu IFC: `cargo run -p archisim-cli -- importar BIOKUBIK_VIVIENDA_L_160.ifc l160.archisim`.
2. Pon las cajas: `cargo run -p archisim-cli -- cajas-sobre l160.archisim l160-cajas.archisim --tipos "Cajas tipo" --prefijo L160`. Mira el informe de cada caja y sus avisos.
3. Pon los locales con el fichero `locales-L160.csv` que te paso: `cargo run -p archisim-cli -- locales l160-cajas.archisim locales-L160.csv l160-locales.archisim`.
4. Comprueba el CTE: `cargo run -p archisim-cli -- cte l160-locales.archisim`. Ahora salen los 160 m² y la ocupación.
5. En la aplicación, abre `l160.archisim`, elige la herramienta Caja y pulsa «Poner 8 cajas sobre los suelos».

---

## 2026-11-10 (146) · M11: plantilla del sistema y perfiles del fabricante

Rama `bloque/plantilla`, con pull request sobre #196. Sin cambios de formato ni de IFC. `docs/MODULAR.md` §3 ter, donde queda también el camino hasta el LOD 400 (M12 a M17).

**Qué hace.**
- **Guardar como plantilla** (Archivo): el proyecto sin nada dibujado. Guarda las plantas, los materiales, los tipos, las plantillas de vista, los cajetines, los planos, las tablas y los datos de cálculo.
- **Nuevo desde plantilla** (Archivo y pantalla de inicio): un proyecto nuevo, sin guardar, con lo que tiene la plantilla. Vale cualquier proyecto: se toma sin lo dibujado.
- **Perfiles del fabricante**: el catálogo de SFsystem como fichero de la biblioteca del estudio (`Perfiles SFsystem.csv`, carpeta «Perfiles de entramado»; el programa no lleva marcas). Con `archisim plantilla … --perfiles <csv> --entramado`, cada tipo de muro con aislamiento entre placas toma el montante C más profundo que cabe en esa capa, en su espesor más fino, y la U en la que entra. Esa capa pasa a ser la estructura del tipo.

**Con el L-160** (importado de su IFC, que no se sube):
- las dos fachadas de 197 mm y el tabique de 150 toman **SFC100 de 1,2 mm con SFU100 de 1,2 mm**;
- los tabiques de 100 mm (2 placas + 50 de lana + 2 placas) no tienen perfil en ese catálogo, que empieza en 90 mm. Son de tabiquería seca, con montantes de 48 de otro proveedor.

**Dudas del catálogo** (en el fichero):
- la serie SFM no dice si es C o U y repite cantos, así que no va;
- en el SFC200 de 2,0 mm la web pone 150 de alma; se ha puesto 200.

**Qué debe probar Antonio.**
1. Copia `Perfiles SFsystem.csv` a la carpeta «Perfiles de entramado» de tu biblioteca.
2. Importa tu IFC del L-160 con `cargo run -p archisim-cli -- importar BIOKUBIK_VIVIENDA_L_160.ifc l160.archisim` y haz la plantilla con `cargo run -p archisim-cli -- plantilla l160.archisim "Plantilla Biokubik.archisim" --perfiles "Perfiles SFsystem.csv" --entramado`. Mira qué perfil toma cada tipo.
3. En la aplicación, Archivo → «Nuevo desde plantilla…» → `Plantilla Biokubik.archisim`. Dibuja un muro de fachada y mira el entramado a la vista en 3D.

---

## 2026-11-10 (145) · M10: obra previa desde las cajas

Rama `bloque/obra-previa`, con pull request. Sin cambios de formato ni de IFC (son losas, pilares y muros de siempre). `docs/MODULAR.md` (M10).

**Qué hace.**
- **Apoyos de las cajas**, calculados desde las cajas que están sobre el terreno:
  - uno bajo cada esquina y otro en el medio de cada lado largo, en la línea de los pilares del chasis;
  - los de cajas juntas son uno solo, de 40 × 40, con su placa para todas (400 × 250, o 400 × 400 si son tres o cuatro);
  - numerados A1, A2… por filas.
- **Qué carga cada uno**: el peso de la caja terminada y de las que tiene encima, más el uso. Se comprueba el pilar y la presión en el terreno (con la losa y el zócalo) contra la tensión admisible de los datos de Estructura. Sale en el informe de las cajas («APOYOS (OBRA PREVIA)»).
- **Hacer la obra previa**: en Propiedades de cualquier caja, grupo «Obra previa», con sus medidas (alto de los apoyos 60 cm, pilar 25 o 40, losa de 45 cm con 30 cm de vuelo, zócalo de bloque de 20 cm), y el botón «Hacer la obra previa».
  - Lo hace en una planta nueva bajo las cajas, «Cimentación de las cajas», cuya planta se corta a 30 cm (por una plantilla suya) para ver los pilares y el zócalo.
  - La losa sigue el contorno de las cajas (en L en el ejemplo); el zócalo va a haces con las fachadas.
  - Volver a hacerla quita la anterior. Es un paso de Deshacer.
- **Replanteo**: última hoja de los planos de taller, con los apoyos en planta medidos desde la esquina de las cajas por sus ejes y la tabla de cada uno (X, Y, cota de la placa, pilar, placa, carga y cajas).

**En el ejemplo** (`archisim cajas`): 27 apoyos para las 8 cajas del suelo, todos cumplen; el terreno, a unos 20 kN/m² de 200.

**Pendiente.** Rejillas de ventilación en el zócalo, los pernos como piezas del IFC y el armado de la losa (se puede dibujar ya con Armado).

**Qué debe probar Antonio.**
1. `cargo run -p archisim-cli -- cajas out/cajas` y abre la última hoja de `out/cajas/cajas-taller.pdf` (M-11, replanteo) y `out/cajas/cajas-cimentacion.svg`.
2. Abre `out/cajas/cajas.archisim`, selecciona una caja de la planta baja y en «Obra previa» cambia el alto de los apoyos o el canto de la losa y pulsa «Volver a hacer la obra previa»: mira la planta «Cimentación de las cajas» y el 3D.
3. Con una vivienda tuya de cajas: el mismo botón, y Archivo → Exportar → Planos de taller de las cajas.

---

## 2026-11-10 (144) · v0.80: todo lo pendiente unido a `main` (formato 107)

Unidos a `main` los catorce pull requests que quedaban abiertos:
- **Instalaciones y terreno** (#183, #184, #186, #187, #189, #190, #192): puentes térmicos (HE 1), ventilación de las bajantes (HS 5), REBT trifásica, RITE y garajes, muros con talud y zarpa, movimiento de tierras en IFC 4.3 y volúmenes de SketchUp. Formatos 96 a 101, sin cambios.
- **Las cajas modulares** (#185, #188, #191, #193, #194, #195): M4, M7, M1, M8, M2, M3 y M9. Se hicieron como los formatos 96 a 100 en paralelo a los anteriores y aquí pasan a ser **102 a 106**. Los ficheros guardados desde la rama de las cajas se siguen abriendo: ningún paso entre esas versiones cambia lo que ya estaba escrito, solo añade campos.
- **Plantillas de vista con escala, corte y biblioteca** (#175): era la versión 92 y pasa a ser la **107**.

Las tres partes se tocaban en el fichero (`archisim-file`), el IFC (lo que el importador quita: el movimiento de tierras y los tubos del chasis), los muros con talud con los forjados que atraviesan (los dos recortes juntos en el IFC) y la documentación. Pasan fmt, clippy, todas las pruebas y la validación IFC.

**Qué debe probar Antonio**: abrir un proyecto suyo guardado antes (se abre igual) y `cargo run -p archisim-cli -- cajas out/cajas`.

---

## 2026-11-07 (143) · Plantillas de vista: escala, plano de corte y biblioteca

Rama `bloque/plantillas-biblioteca`, con pull request. **Formato `.archisim` versión 107** (la plantilla guarda su escala y su plano de corte; se hizo como la 92 y pasó a la 107 al unirla a `main` el 10/11/2026). Sin cambios de IFC. Antonio aprobó la propuesta: la plantilla manda en la escala (encendido por defecto) y en el plano de corte (apagado por defecto), cada uno con su interruptor.

**Hecho**
- **La plantilla manda en**: en la ventana Representación, bajo la plantilla, dos interruptores: **Escala** (con su escala) y **Plano de corte** (con su altura). Encendidos, las vistas que siguen la plantilla —plantas, vistas guardadas y vistas de los planos— toman su escala y su corte; apagados, cada vista conserva los suyos.
- Mientras la plantilla fija la escala o el corte, en Propiedades (de la planta y de la vista del plano) salen en gris con la nota «La fija la plantilla…», y la escala de la barra inferior no cambia (avisa).
- Una plantilla nueva creada desde una vista nace con la escala de esa vista encendida y el corte apagado. En la plantilla de inicio, «Albañilería» va a 1:50 y «Superficies» a 1:100; «Blanco y negro» no fija escala.
- **Biblioteca**: «Guardar en la biblioteca» guarda la plantilla que sigue la vista en la carpeta de la biblioteca («Plantillas de vista.asplantillas»), con su escala, su corte, las capas de dibujo que oculta (por su nombre) y su estilo de presentación entero. «De la biblioteca…» la carga en otro proyecto (si ya tiene una con su nombre, la sustituye y cambian las vistas que la siguen) y la vista pasa a seguirla.
- Pruebas: núcleo (las vistas toman la escala y el corte de su plantilla, editadas los conservan, apagado vuelven a ser suyos), fichero (de ida y vuelta por la biblioteca a otro proyecto) y aplicación (la planta a la escala de la plantilla, la barra no la cambia, el corte, la biblioteca).

**Pendiente**
- Nada de esta parte. Si algún día hace falta, una plantilla de sección o alzado con su propia escala.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim` (con la demo hecha de nuevo: `cargo run -p archisim-cli -- demo out/`).
2. En la Planta baja, Propiedades → **Representación… (VG)** → Plantilla «Superficies»: la pestaña pasa a 1:100. Debajo, «La plantilla manda en: Escala ☑ 1:100 · Plano de corte ☐».
3. Cambia la escala de la barra inferior: no cambia y avisa. En Propiedades, la escala sale en gris.
4. Enciende **Plano de corte** y ponlo a 1,50: la planta corta más alto.
5. **Guardar en la biblioteca**, abre otro proyecto (o uno nuevo) y en **De la biblioteca…** elige «Superficies»: llega con su escala y su aspecto.

---

## 2026-11-10 (142) · M9 taller de las cajas: estado, plan de grúa y planos de taller

Rama `bloque/taller-cajas`, con pull request sobre `bloque/juntas` (#194). **Formato versión 106.** `docs/MODULAR.md` (M9).

**Qué hace.**
- **Estado de fabricación de cada caja.** En Propiedades de la caja, grupo «Fabricación»:
  - estado: en diseño, aprobada, en fábrica (con el puesto), en camión, montada;
  - fecha, con el botón «Hoy».
  - En planta, el estado sale bajo la marca de la caja, en su color. Va también en el IFC y vuelve al importarlo.
- **Plan de grúa.** En Propiedades de la caja, grupo «Plan de grúa»:
  - dónde está la grúa: si no se coloca, se calcula con ella en el centro de las cajas, y «Colocarla ahí» la fija;
  - el peso del aparejo (balancín, eslingas y grilletes; 0,5 t por defecto);
  - para esa caja, la carga con el aparejo, el radio y qué parte usa de lo que admite la grúa a ese radio, con aviso si no la levanta.
  - La tabla de cargas es **orientativa** (grúa móvil de 50 t). Hay que poner la de la grúa que se contrate.
  - En el informe de las cajas (`cajas.txt`), todas las cajas en orden de montaje.
- **Planos de taller**, A3 en PDF, desde Archivo → Exportar → «Planos de taller de las cajas» o `archisim taller-cajas`:
  - **M-00, montaje:**
    - la planta con las cajas coloreadas por su estado y numeradas en el orden de montaje (las de la planta de arriba, a trazos);
    - la grúa con los círculos de su tabla;
    - la tabla de izados con la peor.
  - **M-01 en adelante, una hoja por caja** en el orden de montaje:
    - chasis de suelo y de techo con peto en planta, con los puntos de izado;
    - los cuatro alzados del chasis a 1:60;
    - despiece: lista de corte del chasis y totales del entramado;
    - materiales: m² de muros, suelos, cubierta y techos, y carpinterías;
    - peso, centro de gravedad e izado.

**En el ejemplo** (`archisim cajas`, la grúa a 6 m de la fachada sur):
- las cajas pesan entre 10 y 13 t;
- MOD-07 y MOD-08, las del fondo, quedan a 16,5 y 18,1 m y la grúa de la tabla no las levanta. Es lo esperado: hay que acercar la grúa o elegir una mayor.

**Pendiente.**
- Los paneles de entramado en alzado dentro de la hoja de cada caja. Están en el despiece de entramados de siempre.
- Los tubos de 60 × 60 de borde del suelo (¿dónde van?).

**Qué debe probar Antonio.**
1. Ejecuta `cargo run -p archisim-cli -- cajas out/cajas`.
2. Abre `out/cajas/cajas-taller.pdf`:
   - en M-00, mira la planta de montaje y la tabla de la grúa;
   - en cada hoja M-nn, el chasis, los alzados y las listas.
3. Abre `out/cajas/cajas.archisim` y selecciona una caja:
   - en «Fabricación», cámbiale el estado: la planta lo dice bajo la marca;
   - en «Plan de grúa», mueve la grúa (X, Y) y mira cómo cambia lo que usa.
4. Con tu propio proyecto: `cargo run -p archisim-cli -- taller-cajas <proyecto>.archisim <carpeta>`.

---

## 2026-11-10 (141) · El peto de las cajas como en el módulo B

Rama `bloque/juntas` (#194), sin cambio de versión del formato (la 99 todavía no está en `main`). Pedido de Antonio al ver el chasis: en su modelo el peto lleva una coronación arriba.

**Qué cambia**, comparado con el IFC del módulo B de 6,10 × 3,60 que mandó Antonio:
- **Peto en los lados libres.**
  - Montantes de 60 × 40 desde el marco de techo (2,99) hasta debajo de la coronación (3,19), a no más de 1,20 m.
  - Coronación de 120 × 100 arriba (3,19 a 3,31), entre los pilares de esquina.
- **Lados de junta.** No llevan peto: la cubierta sigue por encima de la junta. El pilar de esquina entre dos lados de junta acaba en el marco de techo.
- **Marco de techo de 60 × 40** en el plano del techo (2,93), con sus viguetas y su viga central, en dos vanos como en el suelo. Antes era de 120 × 100.
- **Viguetas del suelo** apoyadas abajo, enrasadas con la cara inferior del marco, como en el modelo.
- **La envolvente («Ponerle la envolvente»).**
  - Pone la cubierta 20 cm por debajo de la coronación.
  - Los muros de los lados libres llegan arriba, al peto.
  - Los de la junta acaban en la cubierta.
  - La caja vuelve a medir 3,58 m y, con el camión, se queda en 3,98 m: dentro de los 4 m, sin aviso de transporte especial por altura.
- **Propiedades de la caja, grupo «Chasis».** Ahora también se cambian el marco de techo, la coronación, los montantes del peto y su separación.
- **Planta.** Los montantes del peto salen como pilares cortados.
- **IFC.** Cada tubo, con su papel («Coronación del peto», «Montante del peto», «Viga central de techo»).

**Lo que no está.** Los tubos de 60 × 60 de borde del suelo del modelo de Revit (no está claro dónde van; dímelo y los añado).

**Qué debe probar Antonio.**
1. Ejecuta `cargo run -p archisim-cli -- cajas out/cajas`.
2. Abre `out/cajas/cajas.archisim` y mira en 3D una caja de la fila:
   - en los lados libres, montantes sobre el marco de techo y la coronación arriba;
   - en los de junta, nada por encima del marco de techo.
3. En `out/cajas/cajas.txt`, la lista de corte de cada caja debe incluir la coronación y los montantes.

---

## 2026-11-09 (140) · M2 juntas y M3 chasis, peso e izado

Rama `bloque/juntas`, con pull request, sobre la de la entrada 139 (`bloque/catalogo`, #193). **Formato versión 105**: el chasis de cada caja. `docs/MODULAR.md` (M2, M3).

**Qué hace.**
- **El chasis de la caja (M3).** Cada caja lleva su chasis de tubo soldado, como el módulo B de Revit (§5 bis):
  - marco de suelo y de techo de 120 × 100 × 4;
  - pilares de esquina de toda la altura, y uno intermedio en el medio de cada lado largo abierto;
  - viguetas de 60 × 40 × 3 cada 60 cm, en dos vanos sobre una viga central en el suelo;
  - el marco de techo con su cara de abajo en el plano del techo (2,93).
  - Los tubos, la separación, la viga central, la cota del marco de techo y el izado se cambian en Propiedades de la caja, grupo «Chasis».
  - No se dibujan a mano: salen de la caja y la siguen al moverla, girarla o cambiar su tamaño.
- **Dónde se ve el chasis.**
  - **3D:** se ve, se selecciona y forma parte de la caja.
  - **Planta:** los pilares van cortados y los puntos de izado con un círculo con cruz.
  - **IFC:** un `IfcMember` por tubo, con su perfil hueco, dentro del ensamblaje de la caja, y su peso. Vuelve igual al importarlo.
- **Peso y centro de gravedad.** Propiedades de la caja, grupo «Peso e izado», con el peso desglosado. Cuenta:
  - el chasis;
  - los muros, con su entramado, menos los huecos;
  - las carpinterías;
  - los forjados y los techos.
- **Izado.** Con balancín, de cuatro esquinas o de esquinas y medio:
  - lo que tira cada eslinga;
  - la flexión y la flecha del borde largo del chasis, con el peso mayorado por 1,35 y por 1,20 de dinámico.
  - Es del lado de la seguridad: el muro de encima no se cuenta como viga.
- **Orden de montaje.** Por plantas desde abajo. Empieza por una esquina y sigue por la caja que toca a más cajas ya puestas.
- **Despiece por caja.** Para cada caja, la lista de corte del chasis (pieza, tubo, cantidad, largo y kilos) y el resumen del entramado de sus muros, suelos y cubiertas.
- **Juntas (M2).**
  - **Muros de cajas distintas:** no se unen nunca; en las esquinas solo se tocan.
  - **Lado contra dos cajas:** un lado puede tocar dos cajas. Si está abierto, cada una de las otras lleva su tramo de muro.
  - **Avisos nuevos:**
    - lado abierto con parte al exterior (es un error: quedaría un hueco en la fachada);
    - muro de junta con parte al exterior;
    - caja de una planta alta que no apoya sobre ninguna de abajo;
    - caja desplazada de la retícula de la de abajo.
  - **Petos.** «Ponerle la envolvente» levanta 20 cm de peto en los lados libres. En los lados de junta, el muro acaba en la cubierta para que siga por encima de la junta. Bajo otra caja no hay peto.
  - **Altura en camión.** Con el peto, la caja pasa de 4 m sobre el camión. Ahora es un aviso de transporte especial, no un error.
- **Pesos de capa:** una capa cuyo material se llame «colaborante» pesa como forjado colaborante (unos 1,9 kN/m² en 12 cm), no como acero macizo.

**Lo que salen las cajas del ejemplo, y por qué.**
- **Peso: entre 9 y 12 t por caja** (entre 10 y 12,5 t con el peto de la entrada 141), más de las 5 a 8 t que estimamos.
  - **Suelo y cubierta (unas 6 t):** casi todo es el forjado colaborante H90 + 30.
  - **Muros (unas 4 t):** placa cerámica y dos placas de yeso.
  - **Chasis (1 t).**
- **Izado de cuatro esquinas:** el borde de 120 × 100 × 4 no llega, porque pide unas cuatro veces lo que da.
- **Izado de seis puntos** (esquinas y medio): llega justo, al 99 %.
- Es lo que ya apuntaba la §5 bis, ahora con números de cada caja.

**Pendiente.**
- **Contar el muro de fachada como viga** en el izado (necesita su cálculo).
- **Orejetas y uniones atornilladas** entre cajas.
- **Banda de lana de la junta y banda de impermeabilización** de la cubierta en 3D.
- **El taller (M9):** planos de cada caja y estados de fabricación.
- **Tu catálogo de perfiles**, para que los tubos salgan de tu lista.

**Qué debe probar Antonio.**
1. Ejecuta `cargo run -p archisim-cli -- cajas out/cajas` y abre `out/cajas/cajas.txt`. Tiene que haber 10 cajas, 2 de ellas en planta primera.
   - Al final verás, para cada caja, su peso y centro de gravedad, lo que tira cada punto, la comprobación del borde y la lista de corte del chasis.
   - Las dos de arriba se cuelgan de seis puntos.
   - **Mira si los pesos te cuadran** con lo que esperáis en fábrica. Si no, dime qué capa pesa de más.
2. Abre `out/cajas/cajas-planta.svg` y `cajas-planta-2.svg`. Deben verse:
   - los pilares en azul en las esquinas y en el medio de los lados abiertos;
   - los círculos de izado.
3. Abre `out/cajas/cajas.archisim` en la aplicación.
   - En 3D, con la caja de sección, mira el chasis: marcos, pilares y viguetas.
   - Selecciona una caja. En Propiedades:
     - grupo «Chasis»: cambia el izado a «Esquinas y medio» o el marco a 150 × 100 × 5;
     - grupo «Peso e izado»: mira cómo cambia la comprobación.
     - Debajo verás su orden de montaje.
4. **Juntas:** borra una de las cajas de una fila. En Comprobación, la de al lado debe avisar de que su lado abierto queda en parte al exterior.
5. **IFC:** valídalo con `python3 scripts/validate_ifc.py out/cajas/cajas.ifc`. Ábrelo en tu visor: cada caja es un ensamblaje con sus muros, forjados y los tubos del chasis.

---

## 2026-11-09 (139) · M8: el catálogo del sistema

Rama `bloque/catalogo`, con pull request, sobre la de la entrada 138 (`bloque/caja`, #191). **Formato versión 104**: lo que dice de sí misma una caja tipo, y lo que elige cada copia. `docs/MODULAR.md` (M8).

**Qué hace.**
- **La caja tipo.** Es un proyecto de ArchiSim con una caja y lo que lleva. Tiene:
  - código («CB-620-DD») y nombre;
  - estado: en diseño o aprobada;
  - revisión, fecha de aprobación y notas;
  - lo que puede elegir cada vivienda.
- **Hacer una caja tipo.**
  - Selecciona una caja (con sus muros, suelo, techo, huecos y muebles) y pulsa «Guardar como caja tipo…».
  - Se guarda en la carpeta «Cajas tipo» de la biblioteca, con el código que le des al fichero.
  - La caja queda en el origen, a lo largo de x y en una planta a ±0,00, aunque en el proyecto estuviera girada o en otra cota.
  - Lleva también los locales que tengan su rótulo dentro.
  - Si un proyecto tiene una sola caja, también puedes convertirlo en caja tipo desde Propiedades (sin nada seleccionado).
- **Aprobarla.**
  - Al abrir una caja tipo, Propiedades (sin nada seleccionado) enseña su página, con «Aprobar la revisión N».
  - Una vez aprobada, el programa no deja cambiar nada: avisa de que está aprobada.
  - Para mejorarla, «Abrir la revisión N+1», se cambia y se vuelve a aprobar.
- **Lo que elige cada vivienda.**
  - En la caja tipo se marca una puerta o ventana y las que la pueden sustituir. Por ejemplo, «Ventana del dormitorio»: la de dos hojas, o la de persiana o la de una hoja.
  - En la vivienda, cada copia elige en Propiedades.
- **Colocarlas en una vivienda.**
  - La herramienta Caja enseña las cajas tipo de la biblioteca con su código, revisión y si están aprobadas (✓). «Colocar» las trae.
  - Cada copia se pega a la caja de al lado con su junta, también girada.
  - Cada copia toma la marca siguiente (MOD-01, MOD-02…). Su tipo dice código y revisión («CB-620-DD rev. 1 · Caja 6,20 · dormitorio doble»), en planta y en el IFC.
  - Si la caja tipo cambia, la vivienda avisa y se actualiza como cualquier módulo.
  - Si se coloca una caja tipo sin aprobar, la copia lo avisa.
- **Arreglos de paso.** Las copias de los módulos ya llevan sus falsos techos (antes se quedaban fuera).
- **Ejemplo:** `archisim catalogo out/` hace tres cajas tipo aprobadas en `out/Cajas tipo/` y una vivienda con cuatro copias pegadas. Las cajas tipo son dormitorio doble con ventana a elegir, baño + cocina y estar abierta; en la vivienda, la última copia va girada y con la otra ventana.

**Pendiente.**
- **La primera caja tipo real del L-160:** la tienes que hacer tú con tu fichero. No subo tu IFC al repositorio.
- **Más opciones:** acabados (material de fachada, suelo) y distribución dentro de reglas.
- **Lista de lo que cambia** al actualizar una vivienda a una revisión nueva.
- **Obra previa:** el programa aún no sabe qué viviendas tienen ya cajas en fábrica.

**Qué debe probar Antonio.**
1. Ejecuta `cargo run -p archisim-cli -- catalogo out/catalogo` y abre `out/catalogo/catalogo-planta.svg`. Deben verse cuatro cajas MOD-01 a MOD-04 con su tipo y revisión, y en la de arriba la otra ventana.
2. En la aplicación, abre `out/catalogo/Cajas tipo/CB-620-DD.archisim`. Sin nada seleccionado, Propiedades debe enseñar «Caja tipo del catálogo · Aprobada · rev. 1». Intenta mover un muro: debe negarse. Pulsa «Abrir la revisión 2», mueve el muro y aprueba.
3. Con tu L-160 importado:
   - Dibuja una caja encima de un dormitorio, con «Ponerle la envolvente» desactivado para que coja los muros que ya hay.
   - Selecciónala y usa «Guardar como caja tipo…».
   - Ábrela: debe estar en el origen con sus muros, techo y huecos.
4. En un proyecto nuevo, herramienta Caja:
   - Copia la carpeta `out/catalogo/Cajas tipo` a tu biblioteca y pulsa «Volver a leer la carpeta».
   - «Colocar» una caja tipo y haz dos clics juntos: la segunda debe pegarse a la primera.
   - Selecciona la copia del dormitorio y cambia «Ventana del dormitorio».

---

## 2026-11-09 (138) · M1: la caja modular como elemento

Rama `bloque/caja`, con pull request, sobre la de la entrada 137 (`bloque/techos`, #188). **Formato versión 103**: las cajas. El IFC lleva cada caja como `IfcElementAssembly` montada en fábrica con sus piezas. `docs/MODULAR.md` (M1).

**Qué hace.**
- **La caja.** Un rectángulo en planta (6,20 × 3,60 m por defecto), con su alto (3,58), la base del chasis bajo el suelo terminado (−0,27), su marca («MOD-01», «MOD-02»…) y qué caja del sistema es (texto libre hasta el catálogo, M8).
- **Sus cuatro lados.** A y C son los largos (A sale del origen) y B y D, los testeros. Cada uno puede estar:
  - **libre:** fachada y pretil;
  - **unido, con el muro de la junta:** esta caja es la dueña de la junta;
  - **unido, abierto:** el muro lo lleva la otra caja, o no hay muro.
- **Lo que lleva.** Muros, puertas y ventanas, forjados, techos, pilares, vigas y muebles que están dentro de ella, o en un lado suyo que no está abierto. No es una lista que haya que mantener: si mueves un tabique de una caja a otra, pasa a la otra.
- **La herramienta Caja** (Estructura, la última ficha; teclas CM).
  - Un clic pone la caja con su centro en el cursor y Espacio la gira.
  - Cerca de otra caja se pega a ella, a 2 cm de junta y enrasada con uno de sus extremos. La que ya estaba lleva el muro de la junta y la nueva queda abierta por ese lado.
  - Puede ponerle al colocarla los muros (en los lados libres y en los que llevan la junta), el suelo, la cubierta y el falso techo, con los tipos que elijas en Propiedades.
- **Seleccionarla:** por su marca, en el centro, o por sus lados. En Propiedades salen marca, tipo, medidas, giro, el estado de cada lado (con «Ajustar a las cajas de al lado»), lo que lleva, «Ponerle la envolvente» si está vacía y la comprobación.
- **Moverla, copiarla, girarla o reflejarla** lleva todo lo que tiene. Las cajas de al lado no se tocan. Borrarla quita solo la caja: lo que llevaba se queda.
- **Comprobación.**
  - Si es más larga o ancha que lo que fabrica el sistema (9 × 3,60 m).
  - Si pasa de 2,55 m de ancho: aviso de transporte especial con autorización.
  - Si sobre el camión (plataforma de 40 cm) pasa de 4 m de alto.
  - Si una junta no tiene dueño, lleva dos muros o un lado unido no toca nada.
  - Los límites se guardan con el proyecto.
- **En planta:** el contorno en azul, de trazo y punto en los lados libres y discontinuo fino en los unidos; la marca y el tipo en una etiqueta en el centro, y la letra de cada lado con «muro» o «abierto». Categoría «Cajas modulares» en Representación.
- **IFC:** `IfcElementAssembly` «Caja modular», montada en fábrica (`.FACTORY.`), con su caja envolvente y `ArchiSim_Box`. Sus piezas salen de la planta y quedan dentro de la caja, como pide IFC. Al importar vuelve igual y con lo mismo dentro.
- **Ejemplo:** `archisim cajas out/` hace una vivienda en L de ocho cajas como la L-160, con su envolvente de steel frame (fachada de 197 mm), suelo sobre chasis, cubierta y techo, y la sala abierta entre MOD-03 y MOD-04. Escribe el proyecto, el IFC, la planta y `cajas.txt` con lo que lleva cada caja y sus avisos.

**Arreglo de paso.** Arrastrar un falso techo con el ratón no lo movía (sí con Mover y las órdenes); ahora sí.

**Pendiente.**
- **Pretiles** en los lados libres y **cubierta continua** en los unidos: el estado del lado ya está, falta que la cubierta lo dibuje (con M3, el chasis).
- **Juntas (M2):** los muros de cajas distintas aún se unen en las esquinas.
- **Lado que toca dos cajas:** cuenta solo con la que más comparte.
- **En 3D** la caja no se ve ni se elige (se ven sus muros y forjados).

**Qué debe probar Antonio.**
1. Ejecuta `cargo run -p archisim-cli -- cajas out/cajas` y abre `out/cajas/cajas-planta.svg`. Deben verse las ocho cajas con su marca, sus lados («A · muro», «C · abierto»…) y la sala abierta entre MOD-03 y MOD-04. Lee `out/cajas/cajas.txt`: cada caja con sus muros, forjados y techo, y el aviso de transporte especial.
2. Abre `out/cajas/cajas.ifc` en tu visor. Cada caja debe ser un conjunto «Caja modular» que agrupa sus muros, suelo, cubierta, techo y huecos, y no deben salir sueltos en la planta.
3. En la aplicación, proyecto nuevo, herramienta **Caja**:
   - Coloca una caja.
   - Coloca otra al lado: debe pegarse con su junta y la primera debe pasar a «muro» en ese lado.
   - Pulsa Espacio antes de colocar la tercera: debe girar.
4. Selecciona una caja por su marca:
   - Muévela: deben ir con ella sus muros, suelo, cubierta y techo, y la de al lado quedarse como estaba.
   - Mira el aviso en «Comprobación».
   - Cambia el largo a 9,50 m: debe avisar de que el sistema llega a 9 m.
5. Abre `out/cajas/cajas.archisim`, exporta el IFC e impórtalo: el informe debe decir «8 cajas modulares».

---

## 2026-11-09 (137) · M7: falsos techos

Rama `bloque/techos`, con pull request, sobre la de la entrada 136 (`bloque/m4-capas`, #185). **Formato versión 102**: los falsos techos. El IFC lleva `IfcCovering` de techo. `docs/MODULAR.md` (M7 y §5 bis) y `docs/FUNDACIONAL.md`, «Importación IFC».

**Qué hace.**
- **El elemento.** El falso techo existe como elemento: un contorno con sus huecos (registros, luminarias), su altura (la cara vista sobre la planta) y su tipo.
  - El tipo es un tipo de forjado con la función «Falso techo», con sus capas de arriba abajo: la placa, la última.
  - Se edita en Tipos y materiales → Forjados → «Falsos techos». La plantilla trae dos: «Falso techo continuo de placa 15 con lana» y «Falso techo registrable 60×60».
  - No es un forjado: no carga, no lo atraviesan los muros y no es el suelo de nada. Los forjados no aceptan sus tipos.
- **La herramienta Techo** (Arquitectura, junto a Abertura). Se dibuja por esquinas o con la varita dentro de un local, con la altura en Propiedades (2,50 por defecto). Si se dibuja en una planta normal, avisa de que se ve en la planta de techos.
- **Dónde se ve.**
  - **Planta de techos:** el techo con un tono claro, la retícula de 60 × 60 si es registrable, los huecos con su cruz y «FT +2,60». En la planta normal no sale, porque está por encima del corte.
  - **En 3D y en las secciones:** con sus capas.
  - **Al seleccionar:** solo en la planta de techos (o en 3D). En Propiedades salen el tipo, el espesor, la altura (editable) y la superficie.
  - **Al exportar:** `archisim exportar` escribe la planta de techos de cada planta que los tiene.
- **Mediciones:** capítulo 16 «Falsos techos», en m² por tipo.
- **IFC:** `IfcCovering .CEILING.` con su `IfcCoveringType`, sus capas, `Pset_CoveringCommon` y sus cantidades. Al importar entran los de cualquier programa.
  - Los del L-160 (7) entran ahora, en la planta P. Suelo, a 2,70.
  - Revit los cuelga de P. Techo con −0,23; ArchiSim los pone en la planta del local.
- **La demo** lleva un techo en cada local, a 2,60.

**También en esta entrada.**
- El plan acordado (componentes → cajas tipo → vivienda; techos, catálogo, taller y obra previa) en `docs/MODULAR.md`.
- El análisis del módulo B de estructura que mandó Antonio (§5 bis): chasis de tubo soldado, pretiles según el lado y el izado a comprobar.

**Pendiente.**
- **Cálculo de la estructura:** el peso de los techos aún no se suma al forjado del que cuelgan.
- **Altura libre:** los locales no toman todavía su altura del techo.
- **Perfilería:** el techo no la dibuja (maestras y montantes); puede ir como entramado de su tipo más adelante.

**Qué debe probar Antonio.**
1. Abre la demo (`archisim demo out/` y luego `out/demo.archisim`) y, en el Navegador, la vista «Planta baja — techos» (en otro proyecto: clic derecho en la planta → «Planta de techos»). Deben salir los cuatro techos con «FT +2,60».
2. Elige la herramienta **Techo** (Arquitectura), activa la varita y haz clic dentro de un local. Debe crearse el techo y avisar de que se ve en la planta de techos. Míralo en 3D y en una sección.
3. En la planta de techos, selecciona un techo y cambia su altura a 2,40 en Propiedades. Cambia su tipo a «registrable 60×60» y comprueba la retícula.
4. Importa `BIOKUBIK_VIVIENDA_L_160.ifc`. El informe debe decir «7 techos» y no «revestimientos» sin importar. Su planta de techos de P. Suelo debe enseñar los 7 a +2,70.
5. Exporta el IFC y ábrelo en otro visor: los techos deben ser `IfcCovering` de techo.

---

## 2026-11-09 (136) · M4: capas dibujadas como muros, juntadas al importar

Rama `bloque/m4-capas`, con pull request. Sin cambios de formato (sigue la versión 95). El IFC exportado solo cambia en un caso raro de las mediciones de muros (ver «Arreglos»). `docs/MODULAR.md` §3 (M4) y `docs/FUNDACIONAL.md`, «Importación IFC».

**Qué hace.** Al importar un IFC que no es de ArchiSim, los muros que son capas de un cerramiento dibujadas una a una (placa, membrana, aislamiento, trasdosado) se convierten en muros con su tipo multicapa:
- **Qué se junta:** muros paralelos, pegados cara con cara (3 mm de margen), que coinciden a lo largo y en altura, si al menos uno tiene 30 mm o menos. Dos muros de verdad pegados no se tocan.
- **A lo largo:** el muro se parte donde cambia la composición; por ejemplo, donde el revestimiento pasa de placa cerámica a lamas o donde el trasdosado se para.
- **En altura:** cada trozo va de la base más baja a la coronación más alta de sus capas.
- **Juntas entre capas:** las rendijas y solapes de un par de milímetros se cierran.
- **El tipo:** se llama por su espesor y por los tipos de sus capas de fuera adentro («197 mm · EXT-PLACA_CERÁMICA + AIS-Tabihaus + …»), y es de fachada.
- **El lado exterior:** se busca por la envolvente de cada planta (qué lado queda dentro del edificio), así que vale en plantas en L.
- **Puertas y ventanas:** se colocan antes que los huecos. Los huecos que cada capa tenía para la misma puerta o ventana no se duplican.
- **El informe** dice cuántos muros se han juntado en cuántos.

**Arreglos de paso.**
- **Ejes:** los repetidos en el fichero (Revit escribe la rejilla una vez por planta) entran una vez.
- **3D de los forjados:** el reparto de triángulos donde se encuentran capas distintas podía crecer sin límite y dejar sin memoria la exportación del glTF. Ahora tiene un tope.
- **Mediciones de muros en el IFC:** cuando una puerta o ventana entra en lo que quita un forjado (un muro que atraviesa el solado), ese trozo se descontaba dos veces del volumen neto. Ahora una.

**Con el L-160.**
- 411 muros del fichero pasan a 92 con tipo; el proyecto queda en 189 muros, frente a los 508 de antes.
- Un solo hueco sin carpintería, frente a 98.
- La fachada principal es un tipo: 22 muros de «197 mm · …» y 5 con lamas.
- Quedan sueltos los revestimientos sin nada detrás (frentes del porche y del acceso).
- El IFC reexportado valida; el único error es el de un solado del fichero original.

**Pendiente.**
- La comprobación de estructura sigue tomando los muros por fábrica hasta que se active el entramado en su tipo.
- Hay trozos cortos (5–30 cm) en las esquinas, donde las capas de dos fachadas se solapan en el modelo de Revit.
- Siete trozos de remate (tipos «72 mm · 00_EXT_MADERA + …» y «61 mm · BIOk-AIS-Tabihaus + …») salen todavía con el exterior hacia dentro: no tienen una envolvente clara a un lado. Se giran a mano con el giro del muro.

**Qué debe probar Antonio.**
1. Abre ArchiSim y en Archivo → Importar IFC elige `BIOKUBIK_VIVIENDA_L_160.ifc`.
   - El informe debe decir: «Capas dibujadas como muros sueltos: 411 muros del fichero juntados en 92 muros…».
2. Selecciona un muro de la fachada sur. En Propiedades, su tipo debe ser «197 mm · BIOk-EXT-PLACA_CERÁMICA + …».
   - La placa cerámica debe quedar fuera y la placa interior dentro.
   - Mira también la fachada del ala del L que da al porche: ahí el centro de la planta queda fuera del edificio, y aun así el exterior debe salir bien.
3. En Tipos y materiales, en ese tipo, activa «Entramado ligero» (steel frame, montante de 100, separación 600) y mira el 3D con «Entramado a la vista».
4. Las ventanas deben estar cada una en su sitio, una sola vez, sin huecos sueltos encima.
## 2026-11-09 (135) · Concepto: volúmenes de SketchUp como volúmenes editables

Rama `bloque/concepto-mallas`, con pull request. Va sobre la de la entrada 134 (#190, todavía sin unir). **Sin cambios de formato** (sigue la versión 101). Documento: `docs/FORMAS.md` §6.

- **Traer volúmenes**: Archivo → «Traer volúmenes (SketchUp, OBJ, STL)…», o soltar el fichero (DAE, OBJ, STL, glTF, FBX, 3DS, también dentro de un `.zip`) y elegir arriba del diálogo **Traer como: Volumen de Concepto** (junto a «Objeto», que sigue como antes). El diálogo pide nombre, **Colocar** («En sus coordenadas» o «Donde haga clic»: el contorno sigue al ratón y el clic pone el centro de su base; Esc los deja donde vinieron), unidades, eje vertical y «Reconocer los prismas». Todo en un paso de Deshacer (y el clic, otro).
- **Cada pieza cerrada, un volumen** en la planta activa: se juntan los puntos a menos de 1 mm, se quitan las caras exportadas por las dos caras (la opción de SketchUp), se orientan hacia fuera, se cierran los agujeros planos (la base que suele faltar) y los triángulos de una misma cara plana y un mismo material son una cara de Concepto (se pinta y se empuja entera).
- **Prismas reconocidos**: la pieza que es un contorno extruido (lados verticales, arriba y abajo horizontales, un contorno sin patios) es un volumen normal: Empujar, Editar contorno, masa por plantas y **Convertir** a edificio. Las demás (cubiertas a dos aguas, curvas) son mallas con sus caras.
- **Abiertas**: se traen igual, como superficie, y el aviso y el informe lo dicen. Una sola cara horizontal llega como cara de Concepto para empujarla.
- **Materiales**: cada material del modelo es un material del proyecto con su color (o el que ya se llama igual); el volumen toma el que más superficie cubre y las demás caras van pintadas. Las caras sin material, «Volumen de concepto».
- **Unidades**: las del DAE (SketchUp escribe pulgadas y `Z_UP`); OBJ y STL, metros hasta 2 000 unidades y milímetros por encima.
- **Orden** `archisim concepto-malla <fichero> [carpeta] [--edificios] [--unidades m|cm|mm|in]`: proyecto, IFC, planta en SVG e informe pieza a pieza.
- **Pruebas**: las piezas, las caras dobles, los agujeros, la orientación, el reconocimiento de prismas y el volumen exacto de la casa en L con los ficheros inventados de `scripts/make_concept_fixtures.py` (`volumenes.dae`: dos bloques —uno exportado a dos caras, otro sin base— y una casa en L con dos alas a dos aguas, en pulgadas; `volumenes.obj`: una cápsula curva y una caja abierta); la conversión con materiales y colocación; y la app con clics simulados (soltar el DAE, traer como volumen, colocar con un clic, empujar el prisma de 9 a 12 m, empujar un lado, pasarlo a edificio, IFC con muros, y deshacer todo). Se abrió la aplicación con Xvfb: el diálogo con «Traer como», los volúmenes en planta y en 3D (grava arriba del bloque, teja en la casa), Empujar un prisma reconocido y Convertir.

**Ejemplo (`concepto-malla … volumenes.dae --edificios`)**:

| Volumen | Es | Cerrado | Caras | Planta m² | Alto m | m³ |
|---|---|---|---|---|---|---|
| volumenes 1 (bloque, a dos caras) | prisma | sí | 6 | 120,00 | 9,00 | 1 080,00 |
| volumenes 2 (torre sin base) | prisma | sí (1 agujero cerrado) | 6 | 64,00 | 15,00 | 960,00 |
| volumenes 3 (casa en L a dos aguas) | malla | sí | 15 | 176,00 | 9,00 | 1 352,00 |

Los dos prismas pasan a edificio (3 y 5 plantas de 3 m) y el IFC valida con IfcOpenShell.

**Valores por defecto**: tolerancia de soldadura 1 mm; caras coplanarias a menos de 0,5°; agujero «plano» si sus puntos están a menos de 1 cm de su plano; colocar en sus coordenadas; reconocer prismas activado; masas sin altura de planta (con `--edificios`, 3 m); unidades de OBJ/STL por tamaño (m hasta 2 000, si no mm).

**Pendiente.**
- Prismas con patio (hoy, malla); dos grupos que comparten una cara entera; superficies curvas suaves como una sola cara; componentes repetidos como tales; leer el `.skp` directamente.
- La selección de una malla en planta se marca con su envolvente convexa (como las mallas de antes), no con su contorno exacto.
- Los volúmenes de Concepto siguen sin ir al IFC.

**Qué debe probar Antonio.**
1. `cargo run --release -p archisim-cli -- concepto-malla crates/archisim-mesh/tests/fixtures/volumenes.dae out/ --edificios` y mirar `out/concepto-malla-informe.txt` y `out/concepto-malla-planta.svg`; abrir `out/concepto-malla.ifc` en su visor.
2. Con un modelo suyo de SketchUp: exportar como DAE (Archivo → Exportar → Modelo 3D → COLLADA) y `cargo run --release -p archisim-cli -- concepto-malla su-modelo.dae out/suyo`; el informe dice qué piezas son prismas, cuáles malla y cuáles abiertas.
3. En la aplicación (`cargo run --release -p archisim-app`): Archivo → «Traer volúmenes (SketchUp, OBJ, STL)…», su DAE; probar «Donde haga clic». En 3D (F3): Concepto → Empujar sobre un prisma (arriba y un lado), Pintar una cara de la malla, Convertir un prisma a edificio; Propiedades → masa por plantas.
4. Soltar `crates/archisim-mesh/tests/fixtures/volumenes.obj` en la ventana y elegir «Volumen de Concepto»: la cúpula llega como malla y la caja abierta como superficie (lo dice el aviso).
5. Comprobar con un modelo real si las unidades supuestas de OBJ/STL (m hasta 2 000, si no mm) le sirven.

**Escrito de memoria (que lo compruebe Antonio).** Los nombres que SketchUp da a las caras sin material («FrontColor», «BackColor», «Material») que se toman por «sin material»; que SketchUp exporte por defecto en pulgadas y con `Z_UP` en el DAE; la regla de unidades de OBJ/STL.

---

## 2026-11-09 (134) · Terreno: movimiento de tierras en IFC 4.3 y explanaciones dibujadas a mano

Rama `bloque/tierras-ifc`, con pull request. Va sobre la de la entrada 133 (#189, todavía sin unir). **Formato versión 101**: las plataformas del terreno llevan nombre, clase y, las rampas, su inclinación; el terreno, si colorea el desmonte y el terraplén en planta. Documento nuevo `docs/TERRENO.md`.

- **Desmonte y terraplén como sólidos.** Cada plataforma tiene su desmonte y su terraplén: el terreno entre el levantamiento y el explanado, como un sólido cerrado de triángulos (rejilla de 50 cm), dado a la plataforma que lo ha hecho así. Las piscinas (construidas y de la biblioteca) se vacían desde el terreno explanado hasta el fondo de su vaso.
- **IFC 4.3**: `IfcEarthworksCut` (`CUT` en plataformas y rampas; `EXCAVATION` en vaciados de sótano y piscinas) e `IfcEarthworksFill` (`EMBANKMENT`), con su cuerpo, `Qto_EarthworksCutBaseQuantities` / `Qto_EarthworksFillBaseQuantities` (largo, ancho, profundidad, `UndisturbedVolume` / `CompactedVolume`) y el pset `ArchiSim_Earthworks`, que ArchiSim quita al importar. El terraplén está en el `IfcSite`; el desmonte **vacía el terreno** (`IfcRelVoidsElement`): en IFC 4.3 una sustracción no puede estar en el emplazamiento (lo prohíbe la norma, y la validación lo comprobó). **IFC4**: `IfcBuildingElementProxy` en el `IfcSite`. Valida con IfcOpenShell en los dos, con el volumen del sólido igual a sus cantidades (punto 15 nuevo de `scripts/validate_ifc.py`).
- **Plataformas y rampas a mano** (herramienta Terreno, modos **Plataforma** y **Rampa**): rectángulo o polígono; rampa por su eje y su ancho; cota escrita o la del terreno donde se hace clic; talud H:V. Con el terreno seleccionado: clic dentro elige la plataforma (Supr la quita), **pinzamientos** en sus esquinas, y en Propiedades → Explanaciones cada una con nombre, cota (en las rampas, arranque, llegada, pendiente y dirección), talud, desmonte, terraplén, «Editar contorno» (modo boceto) y Quitar; el total, la compensación y el **Informe de tierras**. «Explanar bajo el edificio» rehace solo las del edificio.
- **Planta**: la línea donde el talud encuentra el terreno y las rayas de talud (largas y cortas, de la cabeza al pie); nombre y cota fuera del lado más largo; en las rampas «de +a a +b · p %» y flecha hacia donde sube; con «Desmonte y terraplén» (Propiedades → En planta) las zonas coloreadas (rojo excava, verde rellena) y los volúmenes.
- **Mediciones** (capítulo 12): una línea por plataforma y piscina con su superficie; T01 desmonte, T02 terraplén, **T03 excavación en vaciado** (sótanos y piscinas, nueva).
- **Ejemplo**: `archisim tierras <carpeta>`.
- **Pruebas**: el sólido cerrado y su volumen (plataforma en ladera, rampa, dos plataformas, piscina), el fichero, el IFC de ida y vuelta en 4.3 y en IFC4 (las entidades no vuelven como objetos), la planta, el ejemplo, y la herramienta con clics simulados (rectángulo a la cota del terreno, rampa entre dos cotas escritas, elegir, arrastrar una esquina, Supr, boceto). Se abrió la aplicación con Xvfb: modos Plataforma y Rampa con su vista previa, la plataforma elegida con sus pinzamientos, las propiedades de la rampa y el informe.

**Ejemplo (`tierras`)**: ladera al 12 % hacia el norte.

| Elemento | Clase IFC | Planta m² | Prof. m | m³ |
|---|---|---|---|---|
| Plataforma de la vivienda (−0,35) | `IfcEarthworksCut` CUT | 75,9 | 2,47 | 77,25 |
| Garaje (−3,35) | `IfcEarthworksCut` EXCAVATION | 301,7 | 5,33 | 962,59 |
| Terraza (+0,60, talud 3:2), desmonte | `IfcEarthworksCut` CUT | 140,5 | 1,17 | 71,05 |
| Terraza, terraplén | `IfcEarthworksFill` EMBANKMENT | 68,9 | 0,62 | 19,11 |
| Rampa de acceso al garaje (−1,36 a −3,30, 11,8 %) | `IfcEarthworksCut` CUT | 121,2 | 3,98 | 182,51 |
| Plataforma de la piscina (+0,15) | `IfcEarthworksCut` CUT | 233,7 | 1,84 | 215,52 |
| Piscina 8 × 4 m | `IfcEarthworksCut` EXCAVATION | 38,2 | 2,37 | 90,65 |

Se excavan 1 600 m³ y se rellenan 19 m³: sobran 1 580 m³.

**Valores por defecto**: talud 1:1; rampa de 3,00 m de ancho; cota de la plataforma, la del terreno en la primera esquina (de la rampa, la del terreno en cada extremo); rectángulo.

**Pendiente.**
- Zanjas de instalaciones como `IfcEarthworksCut` `TRENCH` (siguen midiéndose sin sólido).
- Esponjamiento y compactación; capas del terreno (tierra vegetal, roca).
- Muros de contención en lugar del talud; taludes distintos por lado, bermas; plataformas con pendiente en dos direcciones.
- El vaciado del sótano no se recorta por los muros ni por las zapatas.
- Con muchos puntos de levantamiento, explanar al arrastrar una esquina es lento en la versión de depuración.

**Qué debe probar Antonio.**
1. `cargo run --release -p archisim-cli -- tierras out/` y mirar `out/tierras-planta.svg` y `out/tierras-informe.txt`.
2. Abrir `out/tierras.archisim` (`cargo run --release -p archisim-app -- out/tierras.archisim`): en la planta, los taludes, las zonas coloreadas, la rampa con su flecha.
3. Seleccionar el terreno, hacer clic dentro de la terraza: Propiedades → Explanaciones → «Terraza»; cambiar su cota a +0,30 y el talud a 2,00 y ver cómo cambian el desmonte, el terraplén y la planta. Arrastrar una esquina. Pulsar «Informe de tierras».
4. En la rampa: cambiar la pendiente a 10 % o la cota de llegada; «Editar contorno» para ensancharla en modo boceto.
5. Urbanismo → Terreno → modo **Plataforma**: dibujar un rectángulo en una zona libre (con «Cota escrita» apagado toma la del terreno) y otro como polígono; modo **Rampa**: dos clics. Supr con una plataforma elegida.
6. Abrir `out/tierras.ifc` en BIMvision o Revit: los desmontes y el terraplén como elementos de movimiento de tierras con su volumen; `out/tierras-ifc4.ifc` en un programa que no lea IFC 4.3.
7. Mediciones: capítulo 12 con T01, T02 y T03, una línea por plataforma.

**Escrito de memoria (que lo compruebe Antonio).** Los tipos predefinidos elegidos (CUT para plataformas y rampas, EXCAVATION para vaciados de sótano y piscina, EMBANKMENT para todos los terraplenes; la lista de IFC 4.3 no tiene «PIT»); que el desmonte vacíe el terreno en lugar de estar en el emplazamiento; la partida T03 aparte para los vaciados; los colores de la planta (rojo desmonte, verde terraplén); que las rayas de talud vayan de la cabeza al pie, alternas largas y cortas.

---

## 2026-11-09 (133) · Muros de sección variable: talud y zarpa

Rama `bloque/muros-talud`, con pull request. Va sobre la de la entrada 132 (#187, todavía sin unir). **Formato versión 100**: los tipos de muro y los muros llevan su sección (`section`). Documento nuevo `docs/MUROS.md`; `docs/ESTRUCTURA.md` §6 y §8.

- **Qué es.** Muros de contención y de mampostería con las caras en talud y la zarpa como parte del muro. Las capas del tipo dan el espesor en **coronación**; bajando, cada cara en talud sale lo que diga su talud y la capa que crece (la estructural, o la que se elija) se lleva la diferencia; las demás capas siguen su cara con su espesor. La **zarpa** va en la base, dentro de la altura del muro: su canto, y su vuelo por fuera y por dentro desde el pie de cada cara.
- **Del tipo o del muro.** En Tipos y materiales → el tipo de muro → «Sección variable: talud y zarpa» (con su sección dibujada para un muro de 3 m), o en Propiedades del muro → «Sección variable», que manda sobre la del tipo («Como el tipo» la quita). Forma: Constante, Talud, Zarpa, Talud y zarpa. El talud se escribe «1:10», «10 %» o «5,7°», o se da el **espesor en la base** y se calcula el talud. Solo muros rectos.
- **3D**: cada capa es un sólido de caras planas desde el pie de las caras hasta la coronación, y la zarpa un prisma. En las esquinas, cada vértice se desliza por la línea del encuentro: **dos muros en talud en L se encuentran a cualquier altura**, y sus zarpas también, a inglete. Con un muro normal en L o en T, el muro en talud se mete en él (se solapan, sin huecos). El perfil en alzado lo recorta; puertas y ventanas atraviesan el espesor que haya a su altura, y la zarpa si llegan a ella.
- **Planta**: el corte con el espesor a la altura del plano de corte, y en discontinua el pie de las caras en talud y el contorno de la zarpa.
- **Secciones y alzados**: la sección trapecial con su trama y la zarpa debajo (salen solas de los sólidos).
- **IFC**: `IfcWall` con un `IfcFacetedBrep` por capa y otro para la zarpa (exactos), el conjunto de capas del tipo y el pset `ArchiSim_WallSection` (taludes, capa, vuelos, canto y los espesores en coronación y en la base), que ArchiSim vuelve a leer; los huecos atraviesan también el talud y la zarpa; `Qto_WallBaseQuantities` con el volumen real. Valida con IfcOpenShell (volúmenes comparados).
- **Mediciones**: partida propia «<tipo> de sección variable» en **m³**, con el volumen real menos huecos.
- **Cálculo** (muro de contención en ménsula): con la zarpa del muro, vuelco, deslizamiento y presión en el borde con su peso real y su centro de gravedad, la zarpa descentrada (puntera dentro, talón del lado de las tierras), las tierras sobre el talón y sobre la cara en talud y la sobrecarga; las tierras desde lo alto de la zarpa; flexión y cortante con el espesor al pie del alzado.
- **Ejemplo**: `archisim muros-talud <carpeta>`: en el sótano un muro de contención HA de 30 cm en coronación, 3,50 m, talud 1:10 por las tierras, zarpa de 50 cm (talón 80, puntera 50), en L con otro igual y un muro de ladrillo en T sobre su zarpa; en planta baja un muro de mampostería de 45 cm entre enfoscados, en talud 1:20 por las dos caras, con puerta y ventana, en L con uno de ladrillo. Plantas y secciones a 1:50 en SVG, IFC y la comprobación.
- **Pruebas**: el modelo (tipo y muro, valores no válidos), el fichero, la geometría a cada altura, la zarpa y las líneas ocultas, el volumen del sólido igual a sección × longitud, dos muros en talud que se encuentran en la esquina a cualquier altura, el IFC de ida y vuelta, el cálculo (igual que la fórmula de siempre con caras a plomo, y más estable con talud), el ejemplo (puerta que atraviesa, comprobación con su zarpa, planta con lo oculto) y la lectura de los taludes en la app. Se abrió la aplicación con Xvfb: grupo del muro y del tipo, cambio de talud (la planta y el 3D lo siguen).

**Ejemplo (`muros-talud`).**

| Muro | Coronación | Base del alzado | Volumen |
|---|---|---|---|
| Contención, 10 m | 0,30 m | 0,60 m | 23,40 m³ |
| Contención (vuelta), 6 m | 0,30 m | 0,60 m | 14,20 m³ |
| Mampostería, 8 m (con puerta y ventana) | 0,49 m | 0,77 m | 11,85 m³ |

Contención: zarpa de 1,90 m, 57,5 kN/m; con 2,50 m de tierras sobre la zarpa, vuelco 2,89 (cumple), **deslizamiento 1,08 (no cumple 1,5: pide más talón o un tacón)**, presión en el borde 99 kN/m² de 250.

**Valores por defecto** (al elegir Talud o Zarpa): talud exterior 1:10; zarpa de 50 cm de canto, 60 cm de vuelo exterior y 40 cm de vuelo interior.

**Pendiente.**
- Muros curvos en talud; contrafuertes y tacón; zarpas escalonadas.
- Restar de los muros en talud los forjados, cubiertas y muros que acometen (hoy se solapan).
- Colocar y dibujar puertas y ventanas con el espesor de su altura (hoy, el de coronación).
- Las caras entre capas en los cortes del 3D; la fachada pieza a pieza y el entramado sobre caras en talud.
- Guardar la sección en la biblioteca de tipos (`.astipos`) y en el `IfcWallType`; el descenso de cargas con el peso real.

**Qué debe probar Antonio.**
1. `cargo run --release -p archisim-cli -- muros-talud out/` y abrir `out/muros-talud.archisim` (`cargo run --release -p archisim-app -- out/muros-talud.archisim`).
2. En la planta Sótano: el muro de contención cortado más grueso que en coronación, y en discontinua el pie del talud y la zarpa, con la esquina a inglete. En la Vista 3D (F3): el talud, la zarpa y la esquina.
3. Abrir las secciones «Contención» y «Mampostería» del navegador: el trapecio con su trama y la zarpa.
4. Seleccionar el muro de mampostería → Propiedades → «Sección variable»: cambiar el talud exterior a «1:10», el espesor en la base, o la forma a «Talud y zarpa»; ver cómo cambian la planta y el 3D. «Como el tipo» lo devuelve.
5. Tipos y materiales → «Muro de contención HA 30» → «Sección variable: talud y zarpa»: cambiar los vuelos de la zarpa y ver que los dos muros del tipo cambian.
6. Colaboración → Cálculo de la estructura: el vuelco, el deslizamiento y la presión del muro de contención con su zarpa.
7. Abrir `out/muros-talud.ifc` en otro programa (BIMvision, Revit, ArchiCAD) y ver los sólidos en talud y los huecos de la puerta y la ventana.

**Escrito de memoria (que lo compruebe Antonio).** Los valores por defecto (1:10; zarpa 50 × 60 / 40 cm); que la zarpa sea del material de la capa que crece; el peso del muro desde el peso por m² del tipo entre su espesor; que en el cálculo las tierras vayan contra la cara exterior y la puntera sea la interior.

---

## 2026-11-09 (132) · Ventilación, tercera vuelta: locales que no son viviendas (RITE) y garajes con ventilación natural

Rama `bloque/rite-garajes`, con pull request. Va sobre la de la entrada 131 (#186, todavía sin unir). **Formato versión 99**: cuatro datos nuevos en `ventilation` (cómo se ventilan los garajes, la calidad del aire exterior ODA, la velocidad de los conductos y la IDA puesta a mano en algunos locales). `docs/INSTALACIONES.md` §6 («Garajes con ventilación natural») y §6 bis.

- **Locales del RITE (IT 1.1.4.2).** En un edificio que no es de viviendas, todos sus locales; en uno de viviendas, los comercios, oficinas, bares, aulas, consultas… y los aseos que no son de ninguna vivienda. Antes, un edificio que no era de viviendas no se calculaba.
  - **IDA** por el uso o el nombre del local (IDA 1 hospitales y guarderías, IDA 2 oficinas y aulas, IDA 3 comercios y bares), y en la ventana se puede cambiar local a local.
  - **Aire exterior** por persona (20 / 12,5 / 8 / 5 l/s), con la misma ocupación del DB-SI 3 que la Comprobación CTE (la ocupación pasa al núcleo para que la use el cálculo); por superficie en almacenes, archivos y trastiendas (0,83 / 0,55 / 0,28 l/s·m²); 2,5 l/s·m² en piscinas.
  - **Aseos, vestuarios y cuartos de limpieza**: extracción de 2 l/s·m².
  - **Filtros** de la tabla 1.4.2.5 con la ODA del proyecto (ODA 2 por defecto), como dato.
  - **Recuperación de calor** obligatoria si los ventiladores echan fuera más de 0,28 m³/s; cumple si hay dibujado un equipo que se llama «recuperador» (eficiencia ≥ 73 %, como dato).
  - **Conductos por velocidad**: las redes de impulsión (difusores y rejillas del sistema Impulsión hasta su equipo; tramos «I1», «I2»…) y las de extracción de estos locales se dimensionan a 5 m/s en los principales y 3 m/s en los ramales a un solo terminal (la velocidad, en la ventana). Se da la velocidad de lo dibujado y la sección que basta.
- **Garajes con ventilación natural (HS 3, 3.1.4.1).** En la ventana, «Garajes»: según el dibujo (por defecto), natural o mecánica. Se leen las ventanas, huecos sin carpintería, puertas de tipo «rejilla» o «celosía», y las rejillas y aireadores del borde del garaje que dan fuera; se agrupan por fachada y se comprueba:
  - dos zonas opuestas, cada una con 8·qv cm² (con 10 plazas, 9 600 cm² en cada fachada);
  - ningún punto a más de 25 m de una abertura (en línea recta, por una rejilla de puntos cada 50 cm);
  - otra abertura a media distancia si las opuestas están a más de 30 m;
  - en los garajes de 5 plazas y 100 m² como mucho, admisión abajo y extracción arriba en un muro, a 1,5 m.
  Si no cumple: «con ventilación natural no cumple: necesita ventilación mecánica». Los garajes, trasteros y basuras se calculan ahora en cualquier edificio, no solo en los de viviendas.
- **Dónde sale**: el informe de la ventana y de `archisim ventilacion`, la memoria de instalaciones (capítulo nuevo «Calidad del aire interior (RITE IT 1.1.4.2)» y, en el del HS 3, la columna «Ventilación» de los garajes), la Comprobación CTE (sección «Ventilación (DB-HS 3 y RITE)», reglas «RITE IT 1.1.4.2.3», «…4.2.4», «…4.2.5», «RITE IT 1.2.4.5.2», «HS 3, 3.1.4.1») y las cargas térmicas (el aire exterior de los locales del RITE entra en su carga de ventilación).
- **Ejemplo nuevo**: `archisim ventilacion --ejemplo-terciario <carpeta>` hace una oficina de 12 × 8 m (oficina, sala de reuniones y aseo) con recuperador, tres difusores y dos bocas, sobre un garaje de 10 plazas con dos huecos.
- **Pruebas**: la oficina (IDA, personas, caudales, red de impulsión y de extracción por velocidad, garaje que cumple), la IDA a mano y la recuperación al llenar la oficina, el garaje abierto por un solo lado (pide mecánica) y mecánico sin bocas, un local comercial bajo un piso, el fichero que guarda los datos nuevos.

**Ejemplo (`--ejemplo-terciario`).**

| Comprobación | Resultado |
|---|---|
| Oficina, 64 m² | IDA 2, 7 personas × 12,5 = 87,5 l/s; dos difusores de 43,8 l/s |
| Sala de reuniones, 16 m² | IDA 2, 2 personas, 25 l/s |
| Aseo, 15,2 m² | 30,4 l/s de extracción |
| Conductos | Cumplen los 5 tramos (de 1,0 a 2,9 m/s; el ramal de retorno de la oficina, 292 de 300 cm² a 3 m/s) |
| Filtros (ODA 2) | IDA 2: F6 + F8 |
| Recuperación | 0,118 m³/s ≤ 0,28: no obligatoria |
| Garaje, 246,5 m², 10 plazas | Cumple natural: sur y norte 18 900 cm² cada una (≥ 9 600), punto más alejado a 13,2 m |

**Florence Street** (`archisim edificio`; edificio de viviendas). Las viviendas, garajes y campanas salen igual que antes (siguen sin cumplir solo los 12 pasos de puerta). Nuevos, en la planta baja:

| Local | Resultado |
|---|---|
| Café | IDA 3, 39 personas × 8 = 312 l/s; **sin impulsión dibujada** (aviso) |
| Café: trastienda | IDA 3, por superficie 18,9 m² × 0,55 = 10,4 l/s (antes salía como trastero del HS 3); sin impulsión (aviso) |
| Oficina de la cooperativa | IDA 2, 5 personas × 12,5 = 62,5 l/s; sin impulsión (aviso) |
| Aseo y aseo accesible | 10,4 y 11,6 l/s de extracción; sin boca (aviso) |
| Recuperación de calor | 0,385 m³/s > 0,28: **obligatoria**, a prever (no hay recuperador dibujado) |
| Garajes | No tiene (el de bicicletas no cuenta) |

**Pendiente.**
- Dibujar en Florence Street la impulsión y la extracción del café y la oficina, con su recuperador.
- Los métodos B, C y E del RITE, las categorías del aire de extracción (AE) y la recirculación, la pérdida de carga y la presión de los ventiladores, los difusores por su alcance.
- En los garajes naturales, la distancia por el recorrido libre (hoy en línea recta) y los trasteros y basuras con ventilación natural.

**Escrito de memoria (que lo compruebe Antonio).** Todo junto al principio de `crates/archisim-mep/src/rite.rs` y `crates/archisim-mep/src/garage.rs`, marcado «para revisar»:
- tabla 1.4.2.1 (20 / 12,5 / 8 / 5 l/s por persona) y tabla 1.4.2.4 (— / 0,83 / 0,55 / 0,28 l/s·m²) y qué usos van a cada IDA;
- 2 l/s·m² de extracción en los locales de servicio y 2,5 l/s·m² en las piscinas;
- el umbral de la recuperación: **0,28 m³/s** (el texto vigente tras la modificación de 2021; el encargo decía 0,5, que era el de antes) y la eficiencia del 73 % (68 % con batería de doble circuito) del reglamento de diseño ecológico; la tabla 2.4.5.1 por horas de funcionamiento queda hoy solo para las piscinas y no se aplica;
- los filtros de la tabla 1.4.2.5 en clases EN 779 (F5…F9; puede que el texto de 2021 los dé por ISO 16890);
- las aberturas mixtas de 8·qv en cada zona opuesta (nota de la tabla 4.1), 25 m, 30 m con el 5 %, el garaje pequeño de 5 plazas, 100 m² y 1,5 m, y 4·qv para la admisión y la extracción por separado;
- míos, no de la norma: 5 m/s y 3 m/s en los conductos, ODA 2 por defecto y las palabras que reconocen cada uso.

**Qué debe probar Antonio:**
1. `archisim ventilacion --ejemplo-terciario out/terciario`. Al final salen los tres locales del RITE con su IDA y su caudal, la red de impulsión I1–I3 y la de extracción con su velocidad, y el garaje con sus dos fachadas.
2. Abre `out/terciario/ventilacion-oficina.archisim` y entra en Colaboración → Cálculo de ventilación.
   - Despliega «Calidad del aire interior de los locales del RITE» y pon la Oficina en IDA 1: su aire sube a 140 l/s y salen cortos el ramal de retorno (V2) y el de los dos difusores (I3); «Poner los tamaños calculados (2)» los agranda.
   - Cambia «Velocidad en conductos» a 3 m/s: los tramos piden más sección.
   - Borra uno de los dos huecos del garaje (planta Sótano): sale «con ventilación natural no cumple: necesita ventilación mecánica». Cambia «Garajes» a «Mecánica»: no cumple por no tener bocas.
3. `archisim edificio out/florence` y `archisim ventilacion out/florence/edificio.archisim`: al final, el café, la trastienda, la oficina y los aseos de la planta baja, y el aviso de la recuperación de calor.
4. En Colaboración → Comprobación CTE, filtra por «Ventilación (DB-HS 3 y RITE)» y mira las reglas «RITE IT 1.1.4.2…».

---

## 2026-11-09 (131) · Electricidad, segunda vuelta: trifásica, previsión del edificio, cortocircuito y caída de tensión por tramos (REBT)

Rama `bloque/rebt-trifasica`, con pull request. Va sobre la de la entrada 130 (#184, todavía sin unir). **Formato versión 98**: siete datos nuevos de la instalación eléctrica en `electrical` (suministro, contadores repartidos, longitud de la línea general, cortocircuito en la acometida, longitud de la línea desde el transformador, poder de corte y curva). `docs/INSTALACIONES.md` §2 y §3.

- **Qué sirve cada cuadro.** Por su nombre («vivienda», «general»/«servicios», «local»/«oficina», «garaje») o por los locales que tiene alrededor. Uno que se llama «Contadores» marca la centralización.
  - Locales y oficinas: 100 W/m², 3 450 W como mínimo; garaje: 20 W/m², 3 450 W como mínimo; servicios generales: la suma de sus circuitos. Fuera de las viviendas solo salen los circuitos con puntos.
- **Suministro trifásico** (ITC-BT-10). En la ventana, «Según la potencia» (trifásico por encima de 14 490 W), monofásico o trifásico.
  - Los circuitos se reparten por fases (el más cargado primero en la fase más ligera); sale la carga de cada fase y el desequilibrio, con aviso por encima del 20 %.
  - I = P/(√3·400·cos φ) con cos φ = 0,9; ΔU = L·P/(γ·S·400²); IGA y diferenciales de 4 polos; derivación de 4×S+TT×S.
- **Previsión de cargas del edificio y línea general** (ITC-BT-10 y 14), cuando no es un solo usuario: media de las viviendas por el coeficiente de simultaneidad de su número, más servicios generales, locales y garaje. La línea general (su longitud en la ventana), trifásica por encima de 14 490 W, 10 mm² como mínimo, ΔU ≤ 0,5 % (≤ 1 % con los contadores repartidos). Las viviendas se reparten por las fases del edificio.
  - Las derivaciones individuales se miden ahora en el dibujo desde los contadores (el cuadro «Contadores» o, si no está, el de servicios generales). Su límite: 1,5 % un solo usuario, 1 % contadores en un lugar, 0,5 % repartidos.
- **Caída de tensión por tramos.** Los cables van del cuadro al punto más cercano y de punto en punto (el árbol más corto). Cada tramo lleva la potencia de los puntos que hay detrás; la caída se suma tramo a tramo hasta el punto que más cae, contra el 3 %. El informe enseña ese recorrido («3,9 m 225 W 0,05 % → 2,9 m 150 W 0,07 % → …»). Sale también la caída total desde la CGP (línea general + derivación + circuito).
- **Cortocircuito** (ITC-BT-22, método simplificado de la guía: Icc = 0,8·U/R, conductores de fase a 20 °C). El origen es la Icc que da la compañía en la acometida o, si no se da, 100 m (en la ventana) de línea de 150 mm² de aluminio desde el transformador.
  - En el cuadro, contra el poder de corte (4,5 / 6 / 10 / 15 / 25 kA en la ventana; 6 por defecto).
  - Al final de cada circuito, contra el disparo de la curva (B 5·In, C 10·In, D 20·In; C por defecto). Si no dispara, el circuito toma la sección que lo hace disparar (↑ con aviso).
- **Dónde sale**: el informe de la ventana y de `archisim electricidad`, la memoria de instalaciones (previsión, línea general, fases, Icc, caída total, y la fase y la Icc final de cada circuito; además se corrige que las caídas salían como fracción y no en %), el esquema unifilar (hoja nueva IE-01 de la línea general con la tabla de las derivaciones cuando hay contadores centralizados; en cada cuadro, la fase sobre cada PIA, la curva, 2P/4P, el poder de corte, la Icc en el cuadro y al final de cada circuito) y la Comprobación CTE (previsión, línea general, fases, poder de corte y disparo).
- **«Arreglar lo que no cumple»** sube el poder de corte al menor que corta el cortocircuito de todos los cuadros. Las secciones por caída de tensión y por disparo ya las da el cálculo.
- **Pruebas**: el recorrido de tres luces en fila (tramo a tramo), un piso en trifásica (fases, 4P, intensidad) y un local de 200 m² que pasa solo a trifásica, un edificio de tres viviendas con su cuadro general (previsión, línea general, derivaciones medidas, fases, Icc bajando de la CGP al cuadro), el poder de corte y el disparo con curva D, el arreglo del poder de corte en la Comprobación CTE, el fichero que guarda los datos nuevos, el esquema unifilar en trifásica y con la hoja de la línea general, y la ventana de la app.

**Florence Street.** El edificio lleva ahora sus contadores centralizados junto al cuadro general (en `archisim edificio`), con 12 m de línea general.

| Comprobación | Resultado |
|---|---|
| Previsión de cargas | 23 viviendas básicas y 1 elevada: 5 894 W de media × 16,8 = 99 015 W; servicios generales 3 866 W; total 102 880 W, trifásico |
| Línea general (12 m) | Cumple: 4×70+TT×70 mm², 165 A, ΔU 0,23 % ≤ 0,5 % |
| Reparto por fases | L1 49 450 W, L2 49 866 W, L3 46 000 W: desequilibrio 3 % |
| Cortocircuito | 9,66 kA en la CGP (100 m desde el transformador), 8,32 kA en los contadores, de 3,0 a 5,0 kA en los cuadros de las viviendas |
| Derivaciones individuales (de 1 a 25 m, medidas) | Cumplen las 25 con ΔU ≤ 1 %: 9 de 6 mm², 14 de 10, una de 16 y la elevada de 25 |
| Poder de corte (6 kA) | Cumplen las viviendas. **No cumple** el cuadro general, junto a los contadores: 7,34 kA. El arreglo lo sube a 10 kA |
| Disparo (curva C) | Cumplen todos los circuitos (Icc final de 0,7 a 2,6 kA) |
| Caída de tensión de los circuitos | Cumplen todos (la mayor, 1,92 %); el C4 de la vivienda de la planta 4 que recoge las 7 lavadoras de la cubierta sube a 16 mm² |
| Caída total desde la CGP | De 1,2 % a 3,0 % |
| Ib ≤ In (ya fallaba antes) | **No cumple** el C4 de 4 viviendas: 3 puntos dan 22,3 A con su PIA de 20 A, y el de la planta 4 con 7 puntos da 52 A |

**Pendiente.**
- Los circuitos trifásicos (ascensores, motores) y la protección de la derivación individual; la selectividad.
- El método de las impedancias completo (con la reactancia y el transformador); se usa el simplificado con la misma resistencia al principio y al final.
- Los cables dibujados: el recorrido es el árbol más corto, no el que se dibuje.
- En Florence Street, dar su propio cuadro a la lavandería de la cubierta (hoy sus lavadoras van al cuadro de vivienda más cercano) y repartir el C4 de 3 puntos en dos circuitos.

**Escrito de memoria (que lo compruebe Antonio).** Todo junto al principio de `crates/archisim-mep/src/electrical.rs`:
- 14 490 W para pasar a trifásico y cos φ = 0,9 en las líneas trifásicas (1 en las monofásicas);
- la tabla 1 de la ITC-BT-10 (1, 2, 3, 3,8, 4,6, 5,4, 6,2, 7, 7,8, 8,5, 9,2, 9,9, 10,6, 11,3, 11,9, 12,5, 13,1, 13,7, 14,3, 14,8, 15,3 y 0,5 más por vivienda por encima de 21);
- 100 W/m² y 3 450 W para locales y oficinas; 20 W/m² y 3 450 W para garajes (ventilación forzada; 10 W/m² con natural no se distingue);
- límites de caída: línea general 0,5 % / 1 %, derivación 1,5 % / 1 % / 0,5 %; secciones mínimas 10 mm² y 6 mm²;
- intensidades admisibles B1 con tres conductores cargados y de 70 a 120 mm² con dos;
- Icc = 0,8·U/R con U = 230 V y la resistencia de las fases a 20 °C (γ = 56; 35 en aluminio); 150 mm² de aluminio para la línea de la compañía;
- poderes de corte 4,5 / 6 / 10 / 15 / 25 kA; curvas B 5·In, C 10·In, D 20·In (el disparo magnético seguro suele ser el límite alto de cada curva, que es lo que se ha puesto);
- aviso por encima del 20 % de desequilibrio (este es mío).

**Qué debe probar Antonio:**
1. En la línea de órdenes, `archisim edificio out/florence` y luego `archisim electricidad out/florence/edificio.archisim out/florence/electricidad`. Arriba sale la previsión de cargas y la línea general; en cada cuadro, la derivación medida desde los contadores, el cortocircuito y, en los circuitos con varios puntos, «por tramos». Abre `out/florence/electricidad/edificio-unifilar.pdf`: la hoja IE-01 es la línea general con la tabla de las 25 derivaciones; el cuadro general (IE-26) sale en rojo por el poder de corte.
2. Abre `out/florence/edificio.archisim` y entra en Colaboración → Cálculo eléctrico.
   - Cambia «Suministro» a «Trifásico»: cada cuadro pasa a 4P y sus circuitos salen con L1, L2 o L3.
   - Escribe 15 kA en «Cortocircuito» (dato de la compañía): suben las Icc de los cuadros.
   - Cambia la curva a D: mira si algún circuito largo sube de sección («para que dispare»).
3. En Colaboración → Comprobación CTE, filtra por Electricidad y pulsa «Arreglar lo que no cumple…»: debe salir «Poder de corte 6,00 kA → 10,00 kA». Acéptalo y vuelve a comprobar: el cuadro general debe cumplir.

---

## 2026-11-09 (130) · Saneamiento, tercera vuelta: ventilación de las bajantes, sifones y derivaciones (DB-HS 5)

Rama `bloque/hs5-ventilacion`, con pull request. Va sobre la de la entrada 129 (#183, todavía sin unir). **Formato versión 97**: dos aparatos nuevos (válvula de aireación y bote sifónico) y dos datos del saneamiento en `water` (altura del cierre hidráulico y si las cubiertas son transitables). En el IFC, los aparatos nuevos salen como `IfcValve` (ANTIVACUUM) e `IfcWasteTerminal` (WASTETRAP). `docs/INSTALACIONES.md` §5, «Ventilación de la red, sifones y derivaciones».

- **Ventilación primaria** (3.3.3.1). Las bajantes que están una encima de otra en el mismo sitio forman una columna. Su cabeza debe salir por la cubierta que tiene encima: 1,30 m si no es transitable y 2,00 m si lo es. Con un aireador a menos de 6 m, más alta que él; con una ventana a menos de 6 m, 50 cm sobre su dintel. Una válvula de aireación en la cabeza la sustituye.
  - «Transitable», según el dibujo: un forjado de cubierta con locales o barandillas en su planta. En la ventana se puede fijar para todas.
  - Una bajante en un patinillo (un hueco de los forjados) se mide contra la cubierta igual.
- **Ventilación secundaria** (3.3.3.2): desde 7 plantas que desaguan en la columna, u 11 si está sobredimensionada. Pide una columna de ventilación junto a ella (otra bajante sin aparatos a menos de 1 m, que cubra sus plantas, de la mitad de su diámetro al menos) o una válvula en el ramal de cada planta.
- **Ventilación terciaria** (3.3.3.3): en los ramales de más de 5 m, o en todos por encima de 14 plantas. Vale una válvula sobre el ramal o una columna de ventilación junto a su final.
- **Cierres hidráulicos y botes sifónicos** (3.3.1.1). La altura del cierre se escribe en la ventana (50 mm por defecto) y se comprueba entre 50 y 100 mm. Cada bote sifónico dibujado sobre la tubería recoge los aparatos cuyo desagüe pasa por él. Se comprueba que no lleve inodoros ni aparatos de otro local, que sus derivaciones no pasen de 2,50 m y vayan al 2–4 %, y que esté a 2,00 m como mucho de la bajante.
- **Cada aparato hasta su bajante** (3.3.1.4), por las tuberías dibujadas: lavabos, bidés, fregaderos, lavavajillas y lavadoras a 4 m con su derivación al 2,5–5 %; bañeras y duchas a 4 m y hasta el 10 %; inodoros a 1 m. En la planta baja, hasta el primer colector.
- **Dónde sale**: al final del informe de la ventana de saneamiento y de `archisim saneamiento`, en la memoria de instalaciones («Ventilación y pequeña evacuación», con la tabla de las bajantes) y en la Comprobación CTE. **«Arreglar lo que no cumple»** prolonga cada bajante corta hasta la altura de su ventilación primaria, de 5 en 5 cm.
- **Aparatos nuevos**: «Válvula de aireación» y «Bote sifónico», en la ficha Montante de Instalaciones (en su «Tipo»), con su símbolo en planta (VA y BS, en el color del saneamiento) y su modelo 3D.
- **Pruebas.**
  - La casa de dos plantas de las pruebas del saneamiento: su bajante acaba en la planta 1, bajo la cubierta a 6 m. Se comprueba que pide 7,30 m de cabeza; con 7,40 m cumple; con la cubierta transitable pide 8,00 m; con una válvula en su cabeza cumple.
  - En la misma casa, las distancias de cada aparato a la bajante por las tuberías (inodoro 1,8 m, lavabo 3,3 m, ducha 4,8 m) y la pendiente del lavabo.
  - Un bote sifónico entre la ducha y el lavabo (recoge la ducha, a 3,25 m de la bajante), otro junto al inodoro (no vale) y uno suelto.
  - La columna de ventilación junto a una bajante alta.
  - En la Comprobación CTE, el arreglo que prolonga una bajante hasta 1,30 m sobre la cubierta.

**Florence Street.** Con lo dibujado (30 «no cumple» nuevos en la Comprobación CTE):

| Comprobación | Resultado |
|---|---|
| Primaria, bajantes bajo la terraza (2, 3, 8 y 9) | No cumple: acaban a 1,00 m y la terraza es transitable (2,00 m) |
| Primaria, bajantes bajo el pabellón (4, 5, 6, 11 y 12) | No cumple: acaban dentro del pabellón, 2,20 m por debajo de su forjado (faltan 3,50 m) |
| Primaria, bajantes 1, 7 y 10 | Aviso: están dibujadas 39 cm por detrás de la fachada trasera, fuera de los forjados |
| Secundaria | No hace falta: 4 o 5 plantas por bajante |
| Terciaria | No cumple en 2 ramales: el de la planta baja de la bajante 7 (7,40 m) y el de la lavadora de la cubierta en la 11 (5,25 m) |
| Cierres hidráulicos | Cumple: sifones individuales de 50 mm |
| Derivaciones de los aparatos | 111 de 130 cumplen. No cumplen 17 inodoros (1,10 a 1,89 m en las plantas tipo y 4,10 m en la baja) y 2 lavadoras de la cubierta (4,55 y 5,25 m) |

**Pendiente.**
- Las tablas 4.10 y 4.11 (diámetro de las columnas de ventilación por su longitud): se pide la mitad del diámetro de la bajante o del ramal.
- Que la columna de ventilación esté unida a la bajante en cada planta (se mira que esté junto a ella), los rebosaderos, los desagües enfrentados y el ángulo de las uniones.
- En Florence Street, llevar las bajantes 1, 7 y 10 dentro del edificio y acercar los inodoros a sus bajantes; no lo he cambiado para no mover los resultados de los bloques anteriores.

**Escrito de memoria (que lo compruebe Antonio).** Todo junto al principio de `crates/archisim-mep/src/drain_vent.rs`:
- 1,30 y 2,00 m sobre la cubierta, 6 m a tomas y ventanas y 0,50 m sobre las ventanas;
- 7 plantas, u 11 con la bajante sobredimensionada (el encargo decía 14; el texto que recuerdo dice 11);
- más de 5 m o más de 14 plantas para la terciaria;
- la mitad del diámetro para las columnas de ventilación (mínimo Ø32) y la válvula en cada ramal como sustituta de la secundaria;
- 50 a 100 mm de cierre (70 en uso discontinuo, que no se distingue);
- bote sifónico a 2,00 m de la bajante, derivaciones de 2,50 m al 2–4 %;
- 4 m al 2,5–5 % para lavabos, bidés, fregaderos, lavavajillas y lavadoras; 4 m y 10 % para bañeras y duchas (los 4 m son del encargo y el 2 % mínimo es mío); 1 m para el inodoro.

**Qué debe probar Antonio:**
1. En la línea de órdenes, `archisim edificio out/florence` y luego `archisim saneamiento out/florence/edificio.archisim`. Al final salen «Ventilación de la red», «Cierres hidráulicos» y «Derivaciones de los aparatos»: mira si lo que se pide a cada bajante cuadra con lo que harías tú en la terraza y en el pabellón.
2. Abre `out/florence/edificio.archisim` y entra en Colaboración → Comprobación CTE.
   - Filtra por «Agua y saneamiento»: deben salir las bajantes que no llegan (HS 5, 3.3.3.1).
   - Pulsa «Arreglar lo que no cumple…»: las nueve bajantes deben salir con su altura nueva («cabeza a … m»). Acéptalo y vuelve a comprobar: la ventilación primaria debe cumplir en todas (salvo el aviso de las tres de detrás).
3. En Colaboración → Cálculo de saneamiento, cambia «Cubiertas» a «No transitables»: las bajantes de la terraza deben pedir 1,30 m en lugar de 2,00 m (siguen sin cumplir por 30 cm). Cambia también «Cierre hidráulico» a 40 mm: debe salir «no cumple».
4. En un proyecto tuyo con un baño, pon un bote sifónico (Instalaciones → Montante; en Propiedades, Tipo «Bote sifónico») sobre la tubería entre la ducha y el lavabo. En el cálculo debe salir con sus aparatos y su distancia a la bajante. Muévelo junto al inodoro: debe salir «no cumple».
5. Pon una válvula de aireación (el mismo camino, Tipo «Válvula de aireación») en la cabeza de una bajante que no sale por la cubierta: la ventilación primaria debe pasar a «válvula».
6. Exporta el IFC y mira en otro visor que la válvula y el bote salen como válvula y como terminal de desagüe.
7. Revisa los valores de memoria de la lista de arriba contra el DB-HS 5.

---

## 2026-11-09 (129) · Vivienda modular por cajas: propuesta

Sin código. Antonio preguntó qué le falta a ArchiSim para proyectar las viviendas modulares de steel frame de un fabricante con el que trabaja (cajas completas de hasta 9 × 3,60 m, habitualmente 6,20 × 3,60 m) y mandó el IFC de Revit de uno de los modelos (no se sube).

- Importado con `archisim importar`: entra entero en menos de un segundo, pero cada capa del cerramiento es un muro, y la comprobación CTE las toma por fábrica que carga (204 «no cumple»). No hay locales ni agrupación por cajas. Los ejes llegan repetidos una vez por planta.
- Propuesta en `docs/MODULAR.md`:
  - M1 caja como elemento;
  - M2 juntas;
  - M3 chasis, peso e izado;
  - M4 juntar capas apiladas al importar;
  - M5 U con montantes de acero;
  - M6 instalaciones en juntas y perfiladora.

**Pendiente.**
- Que Antonio confirme el orden y mande el catálogo de perfiles, el chasis y la junta entre cajas (§5 de `docs/MODULAR.md`).
- Arreglo pequeño del importador: no repetir los ejes por planta.

**Qué debe probar Antonio:** nada que probar; leer `docs/MODULAR.md` y decidir.

**Después, el mismo día:** Antonio no tiene aún el chasis ni la junta desarrollados y pidió una propuesta. Está en `docs/MODULAR.md` §5:
- chasis soldado y galvanizado, dimensionado para el izado;
- cada junta con un dueño (muro en una caja, lado abierto en la otra);
- holgura de 20 mm rellena;
- apoyos compartidos más anchos;
- cierres en obra;
- el porche como módulo ligero en dos piezas de 7,20 m, colgado del chasis de cubierta y de los pilares, no de los montantes.

---

## 2026-11-08 (129) · Envolvente, segunda vuelta: puentes térmicos, terreno, control solar, permeabilidad y condensaciones (DB-HE 1)

Rama `bloque/he1-puentes`, con pull request. Va sobre la de la entrada 128 (#182, encima de #181, #180 y #179). **Formato versión 96**: los datos nuevos de la envolvente en `thermal`. Sin cambios de IFC. `docs/INSTALACIONES.md` §7.

- **Puentes térmicos lineales.** Se miden en el dibujo, local a local:
  - frente de forjado a lo largo de cada fachada, en el suelo de cada planta sobre otra;
  - pilares dentro de un muro de fachada (cada uno una vez, con la altura del local);
  - contorno de cada ventana y puerta exterior: jambas, dintel y alféizar;
  - esquinas salientes y entrantes de la fachada;
  - encuentro de la fachada con la cubierta y con la solera.
  
  Cada clase lleva un ψ según dónde está el aislamiento del muro, que se saca de sus capas: por fuera, por dentro, en cámara o sin aislar. Los ψ habituales están en una tabla al principio de `crates/archisim-mep/src/envelope.rs`. En la ventana, el grupo «Puentes térmicos» enseña cada clase que hay en el dibujo con su longitud, y su ψ se cambia por el del detalle del proyecto. Entran en K = (Σ U·A + Σ ψ·L) / Σ A y en la calefacción (y en la refrigeración, salvo el de la solera).
- **Terreno por la UNE-EN ISO 13370.**
  - La solera ya no se calcula solo con sus capas: lleva la U equivalente por B' = A/(0,5·P) de su planta. El perímetro P cuenta la fachada y los lados a locales sin acondicionar (portal, garaje); las medianeras no.
  - Se tienen en cuenta el espesor equivalente, la conductividad del terreno (2,0 W/mK por defecto) y, si se da, el aislamiento perimetral vertical u horizontal.
  - En las plantas por debajo del ±0,00, el suelo va con su profundidad y los muros enterrados son «muro contra el terreno» con su U.
- **Control solar, q sol;jul (3.1.2).**
  - Se usa la radiación de julio por orientación y zona de verano, el factor solar con la protección móvil echada (0,15 por defecto) y la fracción de marco (25 %).
  - La sombra de lo que vuela sobre cada ventana sale del dibujo: forjado o balcón de la planta de encima, o alero. Se busca hasta 3 m y se suma el retranqueo del marco.
  - El límite es 2,00 kWh/m²·mes en residencial privado y 4,00 en los demás usos.
- **Permeabilidad (3.1.3).**
  - Cada tipo de ventana va con su clase (la general o la suya), contra la tabla 3.1.3.a por zona de invierno.
  - La n50 sale por el anejo H (0,629·(Co·Ao + Σ Ch·Ah)/V) o se escribe la medida. Se compara con la tabla 3.1.3.b en viviendas de más de 120 m² útiles.
- **Condensaciones superficiales.** El fRsi = 1 − 0,25·U de cada tipo opaco y el fRsi de cada clase de puente se comparan con el fRsi,min por higrometría y zona.
- **Dónde sale:** la ventana, la Comprobación CTE, `archisim climatizacion` y la memoria de instalaciones (secciones nuevas: suelos sobre el terreno, puentes térmicos, control solar, permeabilidad y condensaciones).
- **La ventana** lleva los datos en una parte con barra de desplazamiento, para que el resultado siga a la vista.
- **Interfaz (commit aparte).** El selector de plantilla que flota sobre la planta («Arquitectura», «Estructura»…) ya no tapa los diálogos: ahora va en la capa de la planta. Los diálogos y ventanas, como Archivo → Descargar el entorno, pasan por encima. Su menú se sigue abriendo encima de todo.
- **Pruebas.**
  - Una caja hecha a mano de 10 × 6 m con una ventana al sur bajo un balcón de 1 m y un pilar en la fachada. Se comprueban las longitudes de cada puente (4 esquinas × 2,70; el contorno de la ventana; el pilar; cubierta y solera a lo largo de todo el perímetro), ΣψL, K, B' y la U de la solera, la sombra de la ventana, q sol;jul, la n50 y el fRsi.
  - La UNE-EN ISO 13370 contra números hechos a mano: 10 × 10 m sin aislar da U = 0,762; con R = 2, 0,287. También el muro de sótano, la sombra y el anejo H.
  - Un sótano, el ψ propio de una clase y la ventana de la aplicación.
- **Florence Street (A4).**
  - La solera pasa de 2,87 a 0,58 W/m²K (B' = 6,3 m).
  - Puentes térmicos: 90 W/K, sobre todo los frentes de forjado de los muros sin aislar.
  - K = 1,97 (antes 2,27).
  - q sol;jul = 1,88, cumple por poco: lo marca el muro cortina, al que no se calcula sombra.
  - n50 = 1,29: cumple.
  - Condensan el hormigón visto, los tabiques de los patios y la losa vista, que tampoco cumplen la U.
  - 34 kW de calefacción y 101 de refrigeración.

**Pendiente.**
- Las condensaciones intersticiales (Glaser con enero): harían falta los factores de resistencia al vapor de cada material. Quedan en «Lo que no hace».
- Los puentes de los muros cortina y las esquinas entre muro y muro cortina; el ψ que depende a la vez del muro y de la cubierta o la solera (se toma el del muro); las aletas laterales y las sombras del entorno; las orientaciones intermedias.

**Escrito de memoria (que lo compruebe Antonio).** Todas las tablas nuevas están juntas al principio de `crates/archisim-mep/src/envelope.rs`:
- los ψ y fRsi por defecto de los puentes;
- la radiación de julio por zona;
- los límites de q sol;jul (2,00 y 4,00);
- las permeabilidades por clase (50, 27, 9 y 3) y los límites de la tabla 3.1.3.a (27 hasta la zona B y 9 desde la C);
- el anejo H (0,629; Co 16 y 29) y la tabla 3.1.3.b (6 y 3 h⁻¹ entre V/A 2 y 4, más de 120 m²);
- los fRsi,min (0,50 a 0,64; 0,85 y 0,90).

**Qué debe probar Antonio:**
1. Abre un proyecto suyo con fachadas, forjados y cubierta, y entra en Colaboración → Envolvente y cargas térmicas.
   - En «Puentes térmicos» deben salir las clases con su longitud. Mira si las longitudes cuadran con el dibujo: frentes de forjado igual al perímetro de fachada por planta, esquinas igual a su número por la altura libre.
   - Cambia el ψ de una clase por el de un detalle suyo: K debe subir o bajar. «Habitual» lo devuelve.
   - Comprueba que el aislamiento del muro sale donde está: por fuera en un SATE, en cámara en una doble hoja.
2. En el mismo proyecto, en la tabla de elementos, el suelo sobre el terreno debe llevar la U equivalente (más baja que la de sus capas). Activa el aislamiento perimetral y mira cómo baja.
3. Dibuja un balcón (un forjado de la planta de encima que vuele sobre una ventana al sur): en el informe, esa ventana debe salir con sombra y bajar q sol;jul.
4. Pon una ventana de clase 1 en zona C: debe salir «no cumple» en la Comprobación CTE (tabla 3.1.3.a).
5. En la línea de órdenes: `archisim climatizacion out/florence/edificio.archisim` (tras `archisim edificio out/florence`). Revisa las secciones nuevas.
6. Archivo → Exportar → Memoria de instalaciones: el capítulo de la envolvente debe traer las tablas de puentes, terreno, control solar, permeabilidad y condensaciones.
7. Abre Archivo → Descargar el entorno con una planta abierta: el selector «Arquitectura» debe quedar debajo del diálogo, y seguir funcionando al cerrarlo.
8. Revisa los valores de memoria de la lista de arriba contra el DB-HE y sus documentos de apoyo.

---

## 2026-11-08 (128) · Traer el entorno por dirección

Rama `bloque/entorno-direccion`, con pull request. Va sobre la de la entrada 127 (#181, encima de #180 y #179). Sin cambios de formato (sigue la versión 95) ni de IFC. `docs/ENTORNO.md`, «Buscar el lugar por su dirección».

- **Qué hace.** En Archivo → Descargar el entorno hay un campo «Lugar». Ya no hace falta saber las coordenadas: se escribe el sitio y se pulsa Buscar.
  - **Una dirección, un sitio o un municipio** («Calle Ancha 12, Punta Umbría»): se busca en CartoCiudad, el callejero del IGN. Si no encuentra nada, en OpenStreetMap.
  - **Una referencia catastral** de parcela (14 caracteres) o de inmueble (20), con o sin espacios: se pregunta al Catastro.
  - **Unas coordenadas pegadas** («37,18, -6,93» o con puntos) valen sin buscar.
- **La lista.** Sale cada resultado con su dirección, su municipio, qué es (portal, calle, municipio, parcela…) y de dónde viene. Se elige con un clic.
- **Al elegir:**
  - Si el proyecto no tiene emplazamiento, se le pone con el origen en ese punto, en el huso UTM del sitio. Si se trae el terreno, el ±0,00 queda en la cota del terreno de ahí. Se deshace en un paso.
  - Si ya lo tiene, se elige entre traerlo alrededor del lugar (el proyecto no se mueve y el entorno queda en su sitio; la ventana dice a qué distancia) o alrededor del origen. A más de 20 km avisa.
  - Un mapa pequeño con la ortofoto del PNOA enseña el lugar, el origen del proyecto y el círculo del radio.
  - Después sigue la descarga de siempre.
- **Lo que falla se dice en una frase:** sin conexión, sin resultados, una referencia de 13 caracteres, una que el Catastro no conoce, o coordenadas UTM.
- **Línea de órdenes:** `archisim cartografia --lugar "Calle Ancha 12, Punta Umbría"`. Escribe lo encontrado y usa el primero; `--resultado 2` elige otro y `--en-el-origen` trae alrededor del origen. Con `--enlaces` escribe las direcciones de la descarga; con ficheros, los trae; sin más, guarda el proyecto georreferenciado.

**Pendiente.**
- Desde aquí no hay red: la búsqueda se ha probado con respuestas de ejemplo inventadas con la forma de las de CartoCiudad, Nominatim y el Catastro. La primera prueba de verdad es la de Antonio.
- Las letras de control de la referencia catastral no se comprueban: lo dice el Catastro al buscarla.

**Qué debe probar Antonio:**
1. Abre un proyecto **sin emplazamiento** (Archivo → Nuevo). En Archivo → Descargar el entorno, escribe «Calle Ancha 12, Punta Umbría» y pulsa Buscar. Debe salir la lista; elige la de Punta Umbría.
   - Debe decir que el proyecto se georreferencia ahí (EPSG:25829).
   - En el mapa pequeño, el punto rojo debe caer en la calle.
   - Pulsa Descargar: el entorno debe llegar alrededor del origen, con el ±0,00 en el terreno.
   - Deshacer dos veces: primero se quita el entorno y luego el emplazamiento.
2. Repite con la referencia catastral de una parcela que conozcas, con y sin espacios. Prueba también una con un carácter de menos: debe decir que tiene 13.
3. Con un proyecto **ya georreferenciado** (la demo, que está en Madrid), busca «Punta Umbría». Debe avisar de que está a unos 450 km y dejar elegir entre el lugar y el origen.
4. Desconecta el wifi y busca: debe decir que no hay conexión, sin romper nada.
5. En la línea de órdenes: `archisim cartografia --lugar "Calle Ancha 12, Punta Umbría" --enlaces --salida out/lugar.archisim`. Debe escribir lo encontrado y las direcciones de la descarga.

---

## 2026-11-08 (127) · Fracción solar por f-Chart (HE 4)

Rama `bloque/fraccion-solar`, con pull request. Va sobre las de las entradas 125 y 126 (#179 y #180). **Formato versión 95**: los datos de los captadores y el clima del lugar en `renewables`. Sin cambios de IFC. `docs/INSTALACIONES.md` §8.

- **Qué hace.** Con «Solar térmica» y captadores solares dibujados, la fracción solar del agua caliente ya no se escribe: se calcula mes a mes por **f-Chart**.
  - **Captadores.** Su área, inclinación y orientación salen del dibujo. η0 y a1 se toman de la ficha (0,75 y 3,5 W/m²K por defecto).
  - **Radiación.** Se pasa al plano de los captadores hora a hora, así que vale cualquier orientación.
  - **Pérdidas y acumulación.** La carga incluye las pérdidas de distribución, acumulación y recirculación. La acumulación cuenta por sus litros por m² de captador.
  - Sin captadores dibujados vale la fracción que se da, como antes.
- **El clima.** En la ventana, grupo «Captadores solares y clima (f-Chart)», hay tres maneras de darlo:
  - leído de un fichero mensual de PVGIS;
  - escrito a mano mes a mes;
  - estimado por la latitud y el agua fría. Con la estimación, la Comprobación CTE avisa.
- **Salidas.**
  - La memoria lleva la tabla mensual: H horizontal, H en captadores, aire, D1, D2, f y energía solar.
  - Se avisa de los meses con sobrecalentamiento.
  - `archisim renovables <proyecto> --pvgis fichero.csv` usa el clima de ese fichero sin tocar el proyecto.
- **Ejemplo de prueba.** 1.000 l/día en Huelva con 24 m² a 35° al sur: un 86 % solar. Hacia el este baja, y hacia el norte mucho más.

**Pendiente.**
- PVGIS no se puede descargar desde aquí: el fichero lo baja Antonio de su web.
- Los captadores de vacío o de curva de rendimiento con a2 se aproximan con un a1 equivalente.

**Qué debe probar Antonio:**
1. Abre la demo y pon dos o tres «Captadores solares» en la cubierta, orientados al sur.
2. En Colaboración → Energías renovables, elige «Solar térmica». Debe salir la tabla del f-Chart con la fracción calculada.
3. En PVGIS (re.jrc.ec.europa.eu, herramienta «Monthly radiation», con «Average temperature» marcada), descarga el CSV de tu municipio y léelo con «Leer de un fichero de PVGIS…». La radiación debe cambiar a la del lugar y el aviso de clima estimado desaparecer.
4. Gira los captadores hacia el norte: la fracción debe bajar mucho.

---

## 2026-11-07 (126) · Instalaciones en sección y alzado

Rama `bloque/instalaciones-seccion`, con pull request. Va sobre la de la entrada 125 (#179). Sin cambios de formato ni de IFC. `docs/INSTALACIONES.md` §1.

- **Tuberías y conductos vistos.** Se dibujan en sección y alzado por su eje, en el color de su sistema, como en planta.
  - Los gruesos y los conductos van como banda, con el color aclarado dentro.
  - Los montantes, bajantes y conductos verticales van como bandas de planta a planta.
  - Lo que hay delante los tapa.
- **Tuberías y conductos cortados.**
  - Una tubería, un círculo relleno de su color.
  - Un conducto, un rectángulo con sus diagonales.
  - A 1:50 o más, con su rótulo («Agua fría Ø 20 mm») sobre blanco, donde no pisa otra tubería ni otro rótulo.
- Antes se cortaban en negro como un sólido cualquiera, y las cotas de altura libre se paraban en la primera tubería (2,50 en los baños de Florence). Ahora llegan al techo.
- **Alzados:** no sale lo enterrado, lo que va por debajo de la planta más baja.
- **Orden nueva** `archisim secciones <proyecto> [carpeta]`: todas las secciones y alzados a 1:100 y a 1:50. `archisim exportar` saca también las de 1:50.

**Pendiente.**
- En la axonometría siguen como sólidos.
- Las tuberías vistas no llevan rótulo; solo las cortadas.

**Qué debe probar Antonio:**
1. Ejecuta `archisim secciones out/florence/edificio.archisim out/secciones`.
2. Abre `edificio-seccion-a-1a50.svg`. En los baños y cocinas deben verse el agua fría (azul) y la caliente (roja) bajo el techo, y los conductos de extracción cortados con su cruz y su rótulo.
3. Mira `edificio-alzado-sur.svg`: ya no deben salir los colectores enterrados bajo el terreno.

---

## 2026-11-07 (125) · Retorno de ACS como red propia

Rama `bloque/retorno-acs`, con pull request. **Formato versión 94** (las tuberías pueden ser del sistema `hot_return`). Sin cambios de IFC: el retorno sale como agua caliente sanitaria (`DOMESTICHOTWATER`). `docs/INSTALACIONES.md` §4 y §8.

- **Sistema nuevo «Retorno de ACS»** en la herramienta Tubería (en morado). Se engancha al montante, al acumulador, a las válvulas y a las bombas, y sale con la plantilla Instalaciones · Fontanería.
- **Comprobación (HS 4, 2.3 y tabla 4.4).**
  - Cuando el retorno hace falta (15 m o más del acumulador al grifo más lejano):
    - sin dibujar, sale como aviso, como antes;
    - dibujado, cumple si llega al acumulador (a menos de 45 cm) y ninguna de sus tuberías es más fina que la de la tabla 4.4;
    - las más finas salen una a una, con su tramo.
  - «Poner los diámetros calculados» les da la de la tabla.
  - Lo mismo en el informe de fontanería, en la memoria y en la nota del esquema FO-01.
- **Pérdidas del HE 4.** La recirculación usa ahora la ida hasta el grifo más lejano más el retorno dibujado. Si el retorno no está dibujado, se supone igual de largo que la ida. La memoria dice cuál de los dos casos se ha usado.
- **Florence Street.**
  - Lleva el retorno dibujado: del final de cada distribuidor de las plantas 1 a 4 al montante, y en la planta baja del montante al acumulador.
  - Son 57,7 m y cumplen.
  - La recirculación pasa de 6.867 a 8.174 kWh, y el agua caliente sigue siendo renovable al 67 %.

**Pendiente:** las instalaciones en sección y alzado (siguiente bloque) y el resto de la lista (fracción solar, puentes térmicos, ventilación de bajantes, trifásica y cortocircuito, RITE, muros de perfil complejo, IfcEarthworks, SketchUp).

**Qué debe probar Antonio:**
- Abre `out/florence/edificio.archisim`, ve a la planta 2 con la plantilla Instalaciones · Fontanería y mira el retorno morado junto al agua caliente.
- En Colaboración → Cálculo de fontanería, el retorno debe salir dibujado, de 57,7 m, y cumplir.
- Selecciona un tramo del retorno y ponle 16 mm: la comprobación debe decir que es más fino que la tabla. Después, «Poner los diámetros calculados» lo devuelve a 20 mm.

---

## 2026-11-07 (124) · Energías renovables: agua caliente (HE 4) y fotovoltaica (HE 5)

Rama `bloque/energia-renovable`, con pull request; lleva dentro las ramas de las entradas 122 y 123 (#176 y #177). **Formato versión 93** (`renewables` en el proyecto). Sin cambios de IFC. `docs/INSTALACIONES.md` §8, `docs/CTE.md`.

- **Ventana Colaboración → Energías renovables…**, con el visor de la entrada 123.
  - Arriba, los datos que el dibujo no da: si el edificio es nuevo, la provincia y la altura sobre su capital, la temperatura de acumulación, con qué es renovable el agua caliente y la potencia de las placas.
  - El agua caliente puede ser renovable con bomba de calor (SCOP), solar u otra (fracción), o con nada.
  - La demanda y la superficie construida pueden darse a mano.
- **HE 4.**
  - Demanda del Anejo F: viviendas del dibujo, personas por dormitorios, 28 l por persona y factor de centralización.
  - Energía de cada mes con el agua fría del Anejo G de las 52 capitales, corregida por la altura.
  - Exigido: 60 % o 70 % renovable, a partir de 100 l/día.
- **HE 5.** Potencia mínima por la superficie construida y la cubierta no transitable, contra las placas dibujadas.
- **HE 0** no se calcula: se dice que va con la herramienta oficial.
- **Florence Street.**
  - Sus 24 viviendas piden 1.000 l/día; con la bomba de calor de SCOP 3, el 67 % es renovable, y se exige el 60 %.
  - Con 2.006 m² construidos, el HE 5 pide 10 kWp. Las tres filas de cuatro placas daban 4,3 kWp, así que ahora son tres filas de diez sobre la cubierta del pabellón: 54 m², unos 11 kWp.
- Lo mismo en la Comprobación CTE (sección de energía), en la memoria de instalaciones (capítulo 6, cuando se aplica) y en `archisim renovables <proyecto>`.
- Antonio dio por buenos la bomba de calor (1 − 1/SCOP, umbral 2,5), la cubierta no transitable y los 0,2 kWp/m², y pidió las pérdidas.
- **Pérdidas del HE 4**, sacadas de la red de agua caliente dibujada:
  - recirculación del anillo de ida y vuelta, a 0,25 W/mK;
  - distribución: el agua que queda en la tubería sin retorno se enfría tres veces al día;
  - acumulación: la pérdida estática de un acumulador de clase C. Su volumen se da en la ventana o, si no se da, es la demanda de un día.
  
  En la ventana y la memoria salen las tres, y la tabla de meses separa el agua de las pérdidas. En Florence Street suman 11.400 kWh sobre los 18.800 de agua; la bomba de calor sigue cumpliendo.
- Pendiente: el cálculo de la fracción solar (se da a mano).
- **A comprobar por Antonio**: las cifras de las pérdidas (`docs/INSTALACIONES.md` §8).
- Probar:
  1. Abrir Florence Street: Colaboración → Energías renovables. Mirar la demanda (viviendas, personas, litros), las tres pérdidas y la tabla de los doce meses. Dar un acumulador de 1.500 l y ver cómo sube la de acumulación.
  2. Cambiar la fuente a «Solar térmica» con 50 %: el HE 4 pasa a no cumplir. Volver a bomba de calor.
  3. Mirar el HE 5: S, Sc y las placas dibujadas frente a la potencia mínima.
  4. Comprobación CTE: las dos filas nuevas en Ahorro de energía.

## 2026-11-07 (123) · Comprobaciones y cálculos que se leen de un vistazo

Rama `bloque/informes-visuales`, con pull request (independiente del #176). Sin cambios de formato ni de IFC. `docs/CTE.md` («Cómo se lee la ventana»).

Pedido de Antonio: las tablas de la Comprobación CTE y de los cálculos de estructura e instalaciones son duras de leer; deberían ser más agradables y visuales.

- **Visor común** (`app/report_view`) para todas las ventanas de cálculo: estructura, eléctrico, fontanería, saneamiento, ventilación y envolvente.
  - Pinta los mismos bloques que el anejo de cálculo y la memoria de instalaciones, así que la pantalla y el PDF dicen lo mismo.
  - Arriba, una tarjeta con el veredicto («Todo cumple», «N cosas no cumplen»), lo que cumple, lo que hay que revisar y lo que no, y una barra de colores.
  - Cada apartado en su tarjeta plegable con su recuento. Las tablas van a rayas, con los textos a la izquierda y las cifras a la derecha, y en rojo lo que no cumple o se queda corto.
  - Las comprobaciones llevan una etiqueta de color.
  - «Ver como texto» devuelve el texto de antes.
- **Comprobación CTE.**
  - Arriba, la misma tarjeta.
  - Una tarjeta por documento básico con sus cifras y su barra; al pulsarla se ve solo ese documento, abierto.
  - Las comprobaciones en filas: etiqueta, elemento, qué se comprueba, y el valor frente a lo exigido.
- Probar:
  1. Abrir Florence Street (o cualquier proyecto) y Colaboración → Comprobación CTE. Pulsar la tarjeta de Agua y saneamiento: solo ese documento, con sus filas.
  2. Colaboración → Cálculo de ventilación y Cálculo de la estructura: la tarjeta de arriba, los apartados plegables y las tablas. Probar «Ver como texto».
## 2026-11-07 (122) · Planos limpios: una plantilla por disciplina y por instalación

Rama `bloque/vistas-limpias`, con pull request. **Formato versión 92** (`systems` en el estilo de las vistas y `plan_template` en el proyecto). Sin cambios de IFC. `docs/GRAFICOS.md`, `docs/INTERFAZ.md` §13.5.

Pedido de Antonio al navegar Florence Street: con todo metido en la planta es casi imposible seleccionar; las tramas de los suelos y las instalaciones deberían ir en plantillas por especialidad, y una por cada instalación.

- **Plantas en Arquitectura.** Las plantas siguen por defecto la plantilla Arquitectura, sin instalaciones, ni circuitos ni puntos de luz. Vale para los proyectos nuevos y para Florence.
- **Una plantilla por instalación.** Electricidad, Fontanería, Saneamiento, Ventilación, Climatización, Contra incendios y Redes urbanas. Cada una enseña solo esa instalación, con la arquitectura en gris.
- **Pastilla de plantilla** arriba a la izquierda de la planta: un clic y se cambia. Desde ahí también se fija la de todas las plantas y, en proyectos de antes, se traen las plantillas que faltan.
- **Solo se selecciona lo que se ve.**
  - Lo que la vista deja fuera o pone en gris no se coge, ni con un clic ni con ventana.
  - El candado de Instalaciones del navegador bloquea ya tuberías y aparatos; antes no los veía.
- **Pavimentos.** La trama de los locales solo sale en vistas y planos con estilo de presentación.
- Pendiente:
  - la misma pastilla en secciones, alzados y 3D;
  - el filtro por instalación en la vista 3D.
- Probar:
  1. `cargo run --release -p archisim-cli -- edificio out/edificio` y abrir `out/edificio/edificio.archisim`. En la planta 1, «Arquitectura ▾» arriba a la izquierda: sin tuberías, circuitos ni tramas de suelo, y los muros y puertas se seleccionan sin coger otra cosa.
  2. En la pastilla, elegir Fontanería: solo las tuberías de agua, con la arquitectura en gris. Una tubería se selecciona; un muro, no. Probar Electricidad y Ventilación.
  3. Abrir un proyecto de antes, pulsar la pastilla y «Traer las plantillas de disciplina e instalaciones».

## 2026-11-07 (121) · Ventilación: salidas de los conductos, ventilación híbrida y garajes

Rama `bloque/ventilacion-salidas`, encima de `bloque/planos-instalaciones` (PR #173): su pull request lleva también los cambios de aquel. **Formato versión 91** (`ventilation`: sistema y zona). Sin cambios de IFC. `docs/INSTALACIONES.md` §6, `docs/CTE.md`, `docs/FORMATO_ARCHISIM.md`.

Las cifras están contrastadas esta vez con el texto del HS 3 (edición de 2022), no de memoria. En ese texto, la altura sobre la cubierta (1 m, 2 m si es transitable, 1,3 veces el obstáculo) solo se exige en ventilación híbrida (3.2.1.5); la distancia de 3 m a las entradas de aire, a todas las salidas (3.2.1.4). Lo que pendía como «3.2.4» es en realidad 3.2.1.

- **Salida de cada conducto** (3.2.1). La salida es el extractor, o el extremo libre más alto de un conducto sin extractor. Se comprueba:
  - siempre, la distancia en el espacio a la ventana, puerta exterior, aireador o terraza más cercana: 3 m al menos;
  - en híbrida, además, la altura sobre la cubierta (1 m, o 2 m si es transitable) y sobre los muros a 2–10 m (o 1,3 veces los de menos de 2 m), diciendo cuál manda.
  - Sale en el cálculo, en la Comprobación CTE («HS 3, 3.2.1») y en la memoria de instalaciones.
- **Sistema y zona** en la ventana del cálculo: mecánica o híbrida, y en híbrida la zona térmica de la tabla 4.4 (las 52 provincias, hasta 800 m o por encima).
  - Los conductos híbridos toman la sección de la tabla 4.2, por la clase de tiro de la tabla 4.3: las plantas que vierten al conducto con la zona.
  - Si la tabla pide dos o más conductos, se dice y no se agranda solo.
  - El extractor se llama entonces aspirador híbrido.
  - Los garajes y las campanas siguen siendo mecánicos.
- **Ventilación mecánica:** 1,5·q cm² en los conductos de la cubierta (fórmula 4.2); junto a los locales, los 2,5·q de siempre.
- **Garajes** (tabla 2.2 y 3.1.4). Los locales «garaje», «aparcamiento» o «parking» (no los de bicicletas o motos) piden 120 l/s por plaza: los coches dibujados dentro, o una plaza cada 25 m².
  - Con bocas dibujadas: una boca cada 100 m², a menos de 10 m entre ellas, dos redes por planta desde 15 plazas y la red solo para el garaje.
  - Avisos: la detección de CO (más de 5 plazas o de 100 m²) y el garaje sin nada dibujado (puede ser natural).
  - Los trasteros y cuartos de basuras con bocas dibujadas también entran en los conductos y se comprueban sus bocas.
- **Florence Street.**
  - Al comprobarlo, 8 de las 12 salidas estaban a menos de 3 m de aireadores de la planta 4, de una ventana o de la puerta del castillete.
  - Ahora cada extractor y cada salida de campana se lleva por la cubierta, sobre el forjado y no sobre los patios, al sitio más cercano a 3 m de todo; las 12 cumplen.
  - El aparcamiento de bicicletas ya no se toma por garaje de coches (pedía 360 l/s).
- Pendiente:
  - la ventilación natural de garajes y trasteros (aberturas mixtas en fachadas opuestas);
  - los dos tercios de bocas cerca del techo en los garajes;
  - los obstáculos que no son muros.
- Probar:
  1. `cargo run -p archisim-cli -- ventilacion --ejemplo out/` y abrir `out/ventilacion-ejemplo.archisim`. En Colaboración → Cálculo de ventilación, «Salida (Cubierta…): a … m de …».
  2. Poner un aireador en la cubierta junto al extractor: la salida pasa a «NO CUMPLE: a 3 m al menos».
  3. Cambiar el sistema a **Híbrida** y la zona «Por provincia…» a Madrid (hasta 800 m), zona X:
     - el conducto vertical pide 625 cm² (tiro T-3, una planta);
     - el extractor, a 0,55 m sobre la cubierta, no llega a 1 m.
  4. Dibujar un local «Garaje» en una planta de sótano: sale con sus plazas y 120 l/s cada una, el aviso del monóxido y, al poner bocas, sus comprobaciones.
  5. `cargo run --release -p archisim-cli -- edificio out/edificio`: mirar en la planta de cubierta dónde han quedado los extractores.

## 2026-11-07 (120) · Planos de instalaciones: campanas, esquemas de ventilación y memoria

Rama `bloque/planos-instalaciones` sobre `main` (0.79), con pull request. Sin cambios de formato ni de IFC. `docs/INSTALACIONES.md` §6 y §8, `docs/CTE.md`.

- **Campana de la cocina (HS 3, 3.1.1).** El cálculo de ventilación reconoce la campana (objeto «Campana extractora» dentro de la cocina) y sigue su conducto del sistema Extracción hasta la salida: 50 l/s por campana, 2,5·q cm² por tramo, conducto propio (colectivo solo de campanas, sin bocas). No cumple sin conducto o compartido con la ventilación general; aviso si la cocina no tiene campana. Tramos «VC…». En la Comprobación CTE, el texto del cálculo y «Poner los tamaños calculados». El piso de ejemplo lleva su campana con un conducto Ø150 a cubierta; Florence Street, un conducto colectivo de campanas por columna de viviendas (6, de Ø300), y las 24 cumplen.
- **Esquemas de ventilación** VE-01 (vertical: extracción general a la izquierda, campanas a trazos a la derecha) y VE-02… (red de cada planta hasta cada boca y campana), como los de fontanería y saneamiento. PDF y DXF desde la ventana del cálculo, Archivo → Exportar → Esquemas de ventilación y `archisim ventilacion <p> --esquemas carpeta`.
- **Memoria de instalaciones** en A4 (portada y un capítulo por instalación dibujada: REBT, HS 4, HS 5, HS 3 y HE 1, con sus tablas y comprobaciones), con el mismo formato que el anejo de cálculo de la estructura. Archivo → Exportar → Memoria de instalaciones y `archisim memoria-instalaciones <p> [carpeta]` (PDF y texto). Florence Street: 42 hojas.
- Pendiente: dónde sale cada conducto (altura sobre cubierta, distancia a ventanas, HS 3 3.2.4); la ventilación natural e híbrida; los garajes.
- Probar:
  1. `cargo run -p archisim-cli -- ventilacion --ejemplo out/` y abrir `out/ventilacion-ejemplo.archisim`: en Colaboración → Cálculo de ventilación, «Cocina: campana de 50 l/s por su conducto propio». Mover el conducto de la campana hasta la boca de la cocina: pasa a «NO CUMPLE».
  2. En la misma ventana, «Esquemas (PDF)…»; y Archivo → Exportar → Memoria de instalaciones.
  3. `cargo run --release -p archisim-cli -- edificio out/edificio` y `cargo run --release -p archisim-cli -- memoria-instalaciones out/edificio/edificio.archisim out/edificio`.

## 2026-11-07 (119) · Todo a `main`: versión 0.79

Antonio aprobó unir los PR abiertos: #169 a #172 (saneamiento, remates de fontanería, ventilación y envolvente), #164 (Elegir línea en el boceto), #166 y #168 (plantillas de vista).

- Hecho: las ramas unidas en una sola sobre `main`. Solo chocaban la bitácora, las pruebas de la aplicación y la versión del formato: las plantillas de vista usaban la versión 86, que ya era la del cálculo de fontanería, y pasan a la **versión 90** (89 → 90: el estilo de una vista puede seguir una plantilla). Los ficheros guardados con la rama de las plantillas (86) se siguen abriendo con su plantilla: el campo es el mismo y lo que falta del cálculo de fontanería toma lo de por defecto. Versión del programa 0.79.0, que publica los instaladores.
- Comprobado: fmt, clippy, todas las pruebas, la demo, IFC 4.3 e IFC4, la ida y vuelta y los DXF.
- Pendiente: el bloque siguiente, planos de instalaciones (esquemas de ventilación en A3, conducto de la campana y memoria de instalaciones).
- Probar: instalar la 0.79 desde la página de versiones cuando la integración continua la publique y abrir un proyecto de antes; mirar que las vistas con plantilla siguen su plantilla.

## 2026-11-07 (117 bis) · Ventilación: el estudio cuenta como dormitorio

Respuesta de Antonio a lo que quedó pendiente en la 117: las tablas del HS 5, HS 3 y HE 1 le parecen bien (sin contrastar del todo), la holgura de 1 cm bajo las puertas vale, y el estudio o despacho computa como dormitorio aunque el CTE no lo nombre así.

- Hecho: el estudio o despacho cuenta para el número de dormitorios de la vivienda (tabla 2.1), no solo para su caudal. Si no hay dormitorio, el estudio mayor es el principal. Prueba `a_study_counts_as_a_bedroom`. `docs/INSTALACIONES.md` §6 al día.
- Pendiente: nada nuevo; #169–#172 esperan el visto bueno.
- Probar: en el piso de `archisim ventilacion --ejemplo out/`, renombrar «Dormitorio 2» a «Estudio» y ver en Colaboración → Cálculo de ventilación que sigue siendo una vivienda de dos dormitorios (el estar con 8 l/s).
## 2026-11-07 (118) · Envolvente (DB-HE 1) y cargas térmicas

Rama `bloque/climatizacion`, encima de `bloque/ventilacion` (formato 89: datos térmicos del proyecto). `docs/INSTALACIONES.md` §7 y `docs/CTE.md`.

Qué se hizo:

1. **Datos del lugar**: zona climática (A4 por defecto), temperaturas de cálculo, U de ventanas y puertas, factor solar y conductividad de cada material (la habitual por su nombre, o la del producto).
2. **Envolvente de cada local** desde su contorno: muros de fachada con sus huecos, muros cortina, cubiertas, suelos al exterior y soleras. Sin medianeras ni muros a escaleras o patinillos.
3. **DB-HE 1**: U de cada tipo contra la tabla 3.1.1.a y K global contra la 3.1.1.b por compacidad.
4. **Cargas**: calefacción y refrigeración de cada local (transmisión, sol, personas, luz, aparatos y la ventilación del HS 3). Unidad interior por local, bomba de calor por vivienda, y comprobación de los radiadores dibujados.
5. Ventana Colaboración → Envolvente y cargas térmicas, sección nueva de la Comprobación CTE y `archisim climatizacion <proyecto>`.
6. **Florence Street**, en A4: cumplen fachada de ladrillo, muro cortina, ventanas y cubierta transitable. No cumplen el hormigón visto y los tabiques de los patios, la losa vista ni la solera sin aislar; K = 2,27 contra 0,80. Salen 35 kW de calefacción y 100 kW de refrigeración.

Pendiente:
- puentes térmicos y suelo por la ISO 13370;
- control solar, condensaciones y permeabilidad;
- HE 0, HE 4 y HE 5;
- conductos y tuberías de la climatización.

Qué debe probar Antonio:
- **El ejemplo.** `cargo run -p archisim-cli -- ventilacion --ejemplo out/` y abre `out/ventilacion-ejemplo.archisim`. En Colaboración → Envolvente y cargas térmicas:
  - cambia la zona de A a E y mira cómo la fachada deja de cumplir;
  - abre «Conductividad de los materiales» y baja la de la lana mineral: baja la U.
- **Florence Street.** `cargo run --release -p archisim-cli -- climatizacion out/edificio/edificio.archisim`. ¿Te cuadran las cargas de las viviendas y que las bombas de calor salgan de 3,5 kW?
- **Las tablas y valores**: límites del HE 1, conductividades habituales, radiación por orientación y cargas interiores. Están de memoria, al principio de `crates/archisim-mep/src/thermal.rs`.

---

## 2026-11-07 (117) · Ventilación de las viviendas (DB-HS 3)

Rama `bloque/ventilacion`, encima de `bloque/fontaneria-remates` (formato 88: cuatro clases de aparato nuevas). `docs/INSTALACIONES.md` §6 y `docs/CTE.md`.

Qué se hizo:

1. **Aparatos de ventilación**: aireador, boca de extracción, conducto vertical de extracción (sube de planta en planta como un montante; RePág y AvPág con los conductos de Extracción) y extractor. Tienen planta, 3D e IFC (`IfcAirTerminal`, `IfcDuctSegment`, `IfcFan`).
2. **Cálculo** (Colaboración → Cálculo de ventilación):
   - las viviendas por las puertas entre sus locales;
   - los caudales de la tabla 2.1 con el equilibrio entre lo que entra y lo que sale;
   - los aireadores y las bocas de cada local;
   - el paso del aire bajo cada puerta;
   - los conductos y conductos verticales hasta el extractor, con el caudal de cada tramo;
   - la nota de la campana de cocina;
   - los trasteros y cuartos de basuras.
3. **Comprobación CTE**: sección nueva «Ventilación (DB-HS 3)». «Arreglar lo que no cumple» y «Poner los tamaños calculados» agrandan aireadores, bocas y conductos.
4. **Línea de órdenes**: `archisim ventilacion <proyecto> [--tamanos salida]` y `archisim ventilacion --ejemplo <carpeta>`.
5. **Florence Street** lleva su ventilación: 24 viviendas y 6 redes con su extractor. Para eso se añadió el vestíbulo de la vivienda D, que faltaba. Solo no cumplen 12 pasos de puerta.

Pendiente:
- esquemas en planos;
- ventilación híbrida y natural;
- el conducto de la campana;
- garajes;
- climatización y DB-HE (lo siguiente).

Qué debe probar Antonio:
- **El ejemplo.** `cargo run -p archisim-cli -- ventilacion --ejemplo out/` y abre `out/ventilacion-ejemplo.archisim`. En Colaboración → Cálculo de ventilación mira:
  - el caudal de la vivienda (24 l/s: manda lo que piden los húmedos);
  - el aireador del dormitorio 2, que se queda corto: pulsa «Poner los tamaños calculados» y comprueba que se alarga;
  - los pasos de las puertas, con la holgura que piden.
- **Florence Street.** `cargo run --release -p archisim-cli -- ventilacion out/edificio/edificio.archisim`, después de `archisim edificio out/edificio`. Mira una vivienda D: dos dormitorios, el vestíbulo nuevo y sus pasos.
- **Las tablas.** Revisa 2.1, 2.2, 4.1 y 4.2 al principio de `crates/archisim-mep/src/ventilation.rs`: están de memoria.
- **Dos criterios a decidir:**
  - ¿se supone 1 cm de holgura bajo las puertas?
  - ¿el estudio o despacho cuenta como dormitorio?

---

## 2026-11-07 (116) · Fontanería: grupo de presión, aljibe, retorno y pérdidas

Rama `bloque/fontaneria-remates`, encima de `bloque/saneamiento` (formato 87, con dos campos más). `docs/INSTALACIONES.md` §4, «Grupo de presión, aljibe y retorno».

Qué se hizo:

1. **Pérdidas** en el contador con su filtro y en el calentador, como datos de la ventana del cálculo de fontanería (kPa del fabricante; 0 por defecto).
2. **Grupo de presión** (HS 4, 4.5.2): cuando la red no da la presión, o si hay uno dibujado, se dan el caudal, la presión mínima (la que deja el grifo peor en 100 kPa), la de parada (+200 kPa) y dos bombas. Si está dibujado, el cálculo cuenta con lo que da; si hace falta y no está, no cumple.
3. **Aljibe** (HS 4, 4.5.1): 15 minutos del caudal simultáneo.
4. **Retorno de ACS** (HS 4, 2.3 y tabla 4.4): cuando hay 15 m o más al grifo de caliente más lejano, el caudal (250 l/h por columna) y la tubería. En Florence Street hay 41,8 m: necesita retorno de 3/4".
5. Todo sale en la ventana, en la Comprobación CTE y en las notas de FO-01.

Pendiente:
- dibujar el retorno de ACS como red propia;
- el volumen del depósito de presión.

Qué debe probar Antonio:
- **Pérdidas.** En Florence Street, abre Colaboración → Cálculo de fontanería y pon 40 kPa de pérdida en el contador: baja la presión de todos los grifos.
- **Grupo de presión.** Baja la presión del contador a 150 kPa: tiene que salir «Grupo de presión: HACE FALTA» con su caudal y presiones, y el aljibe. Pon un aparato «Grupo de presión» (ficha Instalaciones → Tipo del aparato) y vuelve a mirar: todos los grifos llegan a 100 kPa.
- **¿Te valen los criterios?** Presión de parada = mínima + 200 kPa, dos bombas y 15 minutos de aljibe. ¿Es lo que ponéis en AD5?

---

## 2026-11-07 (115) · Saneamiento (DB-HS 5)

Unidos los esquemas de fontanería (#167) a `main`. Rama `bloque/saneamiento`, formato `.archisim` versión 87. `docs/INSTALACIONES.md` §5.

Qué se hizo:

1. **Pluviales como sistema propio.** Hay un sistema de tubería nuevo, «Pluviales» (aguas de lluvia del edificio), separado de «Saneamiento» (residuales). Las bajantes valen para los dos. El de la red urbana pasa a llamarse «Pluviales (red urbana)».
2. **Cálculo de saneamiento** (Colaboración → Cálculo de saneamiento; `archisim saneamiento`). Sigue cada red desde la acometida (su punto más bajo):
   - Residuales, por unidades de desagüe: derivaciones por la tabla 4.1 (uso privado o público), ramales por la 4.3, bajantes por la 4.4 (total, por planta y número de plantas) y colectores por la 4.5, con su pendiente. Nada disminuye aguas abajo.
   - Pluviales: reparte la lluvia de cada cubierta, terraza o balcón al aire entre sus sumideros; bajantes por la tabla 4.8 y colectores por la 4.9, con la intensidad de lluvia del lugar (dato de la ventana, por defecto 100 mm/h).
   - Número de sumideros por la tabla 4.6, canalones por la 4.7 y redes mixtas por 4.3 y la tabla 4.9.
3. **Comprobación CTE** con todos los tramos, sumideros y canalones. «Arreglar lo que no cumple» agranda tuberías y bajantes.
4. **«Poner los diámetros calculados»** en la ventana: agranda lo corto en un paso de Deshacer.
5. **Esquemas de saneamiento** en A3 (SA-01 vertical y una hoja por planta), PDF y DXF. Los de fontanería comparten ahora el mismo dibujo. Con muchas bajantes, cada una lleva su rótulo planta a planta.
6. **Florence Street** tiene su red de residuales (una bajante por núcleo húmedo, colectores enterrados a la acometida) y de pluviales (terraza de cubierta, pabellón y balcones).

Pendiente:
- ventilación de las bajantes, sifones, longitud de derivaciones y bombas de elevación;
- remates de fontanería (grupo de presión, aljibe, retorno de ACS);
- ventilación HS 3, y climatización y DB-HE.

Qué debe probar Antonio:
- **Las tablas.** Repasa los valores de las tablas del HS 5 al principio de `crates/archisim-mep/src/drain.rs`: los he escrito de memoria y no los he podido contrastar con el documento oficial.
- **Florence Street:**
  1. `archisim edificio out/edificio` y después `archisim saneamiento out/edificio/edificio.archisim --esquemas out/edificio`.
  2. En el informe, 28 tramos salen cortos (←), casi todos los ramales de las cocinas.
  3. Abre `out/edificio/edificio-saneamiento.pdf`. ¿Te sirve SA-01 así, con cada bajante y lo que le entra en cada planta?
- **En la aplicación:**
  1. Abre el edificio y ve a Colaboración → Cálculo de saneamiento.
  2. Cambia la intensidad de lluvia: mira cómo cambian las pluviales.
  3. Pulsa «Poner los diámetros calculados»: el contador de tramos cortos baja a cero.
- **Dibujar:** en tus proyectos, las pluviales se dibujan con la herramienta Tubería en el sistema «Pluviales». Un sumidero es el extremo alto de una tubería.

---

## 2026-11-06 (114) · Esquemas de fontanería

Unida la fontanería (#165) a `main`. Rama `bloque/esquemas-fontaneria`, sin cambios de formato. `docs/INSTALACIONES.md` §4, «Esquemas de fontanería».

Qué se hizo:

1. **Esquemas de fontanería** en hojas A3 (`archisim-plan::water_schematic`), con los diámetros calculados. En rojo lo dibujado menor («Ø20→26») y los grifos sin presión; la fría en continua y la caliente a trazos.
   - **FO-01, esquema vertical:**
     - las plantas con su cota y el contador y el acumulador con su presión;
     - los montantes con el tramo y el diámetro de cada trozo;
     - en cada planta, una caja por derivación (por vivienda, en Florence Street): qué aparatos alimenta, el diámetro con que arranca y la presión mínima de sus grifos.
   - **FO-02 en adelante, distribución:** una hoja por planta, con el árbol de cada derivación tramo a tramo hasta cada grifo y su presión.
2. **Cómo sacarlos:**
   - PDF desde Archivo → Exportar → Esquemas de fontanería, o desde la ventana del cálculo;
   - DXF desde la ventana (uno por hoja);
   - `archisim fontaneria <proyecto> --esquemas <carpeta>`.
3. El cálculo guarda de qué tramo cuelga cada uno (`Stretch::parent`).

Pendiente:
- grupo de presión y aljibe dimensionados;
- el retorno de ACS;
- saneamiento (HS 5: bajantes y colectores por unidades de desagüe), ventilación (HS 3) y clima / DB-HE.

Qué debe probar Antonio:
- **Florence Street:** ejecuta `archisim edificio out/edificio` y después `archisim fontaneria out/edificio/edificio.archisim --esquemas out/edificio`. Abre `out/edificio/edificio-fontaneria.pdf`:
  - FO-01: ¿se entiende como un esquema vertical de proyecto? ¿Echas en falta algo que pongáis siempre (llaves de corte, contadores divisionarios, válvulas de retención)?
  - FO-03: la distribución de la planta 1. ¿Es legible con tantas viviendas, o preferís una hoja por vivienda?
- **En la aplicación:** abre el edificio, Colaboración → Cálculo de fontanería → «Esquemas (PDF)…». Pulsa «Poner los diámetros calculados» y vuelve a exportar: los rojos tienen que desaparecer salvo los aparatos sin unir.

---

## 2026-11-06 (113) · Todo a `main` y cálculo de fontanería (DB-HS 4)

**Unido a `main`** todo lo pendiente: interfaz V5 y V6 (#158), normas por vista (#159), taller de edificios (#160), calles (#161), la cinta al estilo Revit (#162), estructura, entramados e instalaciones (#163). La cinta se hizo en paralelo desde `main`; al unirla solo chocaron añadidos de los dos lados (iconos, pruebas, documentos). La fila sobre el 3D de la Maqueta toma ahora su propia altura. Las entradas 89 a 91 de esta bitácora son las de la cinta.

Rama `bloque/fontaneria`, formato `.archisim` versión 86 (los datos del suministro; los proyectos de antes toman 300 kPa y multicapa). `docs/INSTALACIONES.md` §4.

Qué se hizo:

1. **Cálculo de fontanería** (Colaboración → Cálculo de fontanería…, crate `archisim-mep::water`):
   - **la red, leída del dibujo:** el agua fría desde el contador y la caliente desde el termo, por las tuberías, las tes y los montantes, hasta cada aparato;
   - **caudales:** los de la tabla 2.1 con la simultaneidad de la UNE 149201 para viviendas (Qt/√(n−1) en otros usos);
   - **diámetros:** el menor comercial que deja el agua por debajo de 2 m/s y respeta las tablas 4.2 y 4.3; si un grifo se queda sin presión, se agranda el tramo que más pierde en su camino;
   - **pérdidas de carga:** Darcy con Swamee–Jain, más un 30 % por piezas especiales;
   - **presiones:** en cada grifo (≥ 100 kPa), en el termo (≥ 150) y en el contador (≤ 500).
   - Cada tramo sale **como está dibujado y como se calcula**.
   - **«Poner los diámetros calculados»** los aplica en un paso de Deshacer.
   - **Tuberías:** multicapa, PE-X, PP-R o cobre, con sus medidas comerciales.
2. **En la Comprobación CTE**: presiones, diámetro de cada tramo, velocidad y aparatos sin unir. **«Arreglar lo que no cumple»** pone los diámetros calculados donde faltan.
3. **El edificio de Florence Street** lleva ahora la red de agua entera:
   - contador y acumulador junto al montante, y el montante hasta la cubierta;
   - distribuidor en cada rellano y derivación de cada vivienda;
   - los aparatos unidos con «Conectar los aparatos».

   Son 114 aparatos. Con 300 kPa, lo dibujado deja 95 grifos por debajo de 100 kPa; con lo calculado, el peor tiene 122 kPa.
4. `archisim fontaneria <proyecto> [--diametros salida.archisim]`.

Pendiente:
- el esquema vertical de fontanería en plano;
- grupo de presión y aljibe dimensionados;
- el retorno de ACS;
- saneamiento (HS 5: bajantes y colectores por unidades de desagüe), ventilación (HS 3) y clima / DB-HE.

Qué debe probar Antonio:
- **Edificio de referencia:** ejecuta `archisim edificio out/edificio` y abre `out/edificio/edificio.archisim`. Ve a Colaboración → Cálculo de fontanería.
  - Mira la tabla de tramos: los caudales con simultaneidad y los diámetros calculados (Ø50 en el arranque, Ø40 en el montante, Ø20–26 en las viviendas). ¿Te parecen razonables?
  - Pulsa «Poner los diámetros calculados». Abre la Comprobación CTE: ya no debe quedar ningún grifo sin presión.
- **Tu propia vivienda:** dibuja un contador, un termo y las tuberías con la herramienta Tubería, y usa «Conectar los aparatos de esta planta».
  - Cambia la presión del contador (por ejemplo, 200 kPa) y mira cómo cambia la presión de los grifos de arriba.
  - Cambia la tubería a cobre y mira cómo cambian los diámetros.

## 2026-11-06 (113) · Elegir línea como en Revit

Rama `bloque/elegir-linea`, con pull request. Sin cambios de formato ni de IFC. Antonio: «la herramienta de selección de línea no funciona del todo como quiero, tiene que ser más similar a Revit; cuando edito un contorno no selecciona bien». (También: la tarjeta compacta del tipo resolvió «lo de parecidos»; la propuesta de tres niveles de representación, aprobada: bloque siguiente.)

**Hecho** (`docs/INTERFAZ.md` §13.3 bis)
- En el boceto, la línea que tomaría el clic se **resalta en azul** antes de pulsar y la barra de opciones dice qué es y cuántas hay; **Tab** pasa a la siguiente.
- Los **muros dan su cara entera**, del lado del cursor; **Al núcleo** da la cara de la estructura.
- **Desfase** hacia el lado del cursor.
- **Esquinas solas**: la línea elegida y las del boceto con extremos cerca se recortan o alargan hasta encontrarse.
- No se elige lo oculto (el forjado que se edita) ni las propias líneas del boceto. La «Elegir línea» de las herramientas usa la misma búsqueda.
- Pruebas: dos caras de muro elegidas se encuentran en su esquina; cruce de rectas.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim`.
2. Elige un forjado → **Editar contorno** → **Elegir línea** (Dibujar).
3. Pasa el ratón por un muro: sale su cara en azul y, abajo, «Cara interior del muro · 1 de 2». Pulsa **Tab** para ir a la otra cara o a lo que haya debajo.
4. Elige las cuatro caras interiores de una habitación: el contorno se cierra solo en las esquinas.
5. Prueba **Al núcleo** con un muro de fachada y un **Desfase** de 0,10.

## 2026-11-06 (115) · Plantillas de vista en los planos

Rama `bloque/plantillas-planos`, sobre `bloque/representacion` (#166), con pull request. Sin cambios de formato (la versión 90 —86 en la rama— ya guardaba la plantilla de las vistas de los planos) ni de IFC.

**Hecho**
- Una vista colocada en un plano elige su **plantilla** en Propiedades → Representación, como una planta: la sigue, y lo que se cambie en su aspecto cambia la plantilla y todas las vistas que la siguen, en los planos o fuera de ellos.
- **Representación… (VG)** abierto desde las propiedades de una vista del plano edita esa vista (su título lo dice: «… (en el plano)»), no la planta de la pestaña.
- Una planta colocada en un plano toma el aspecto de su planta, plantilla incluida, así que la sigue desde el principio.
- Prueba `views_on_sheets_follow_a_template` (la plantilla, la planta y las dos vistas de dos planos cambian juntas).

**Pendiente**
- Plantillas en la biblioteca entre proyectos (y decidir si guardan escala y plano de corte).

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim` y abre el plano A-01 en el Navegador.
2. Pulsa la planta del plano: Propiedades → Representación → **Plantilla** → «Albañilería». El plano se redibuja con ese aspecto.
3. **Representación… (VG)**: el título acaba en «(en el plano)». Apaga «Barandillas»: desaparecen del plano y de la plantilla.
4. Pon la Planta baja (la pestaña) también en «Albañilería» y apaga ahí otra categoría: el plano A-01 cambia igual.

---

## 2026-11-06 (114) · Representación en tres niveles: proyecto, plantilla y vista

Rama `bloque/representacion`, con pull request. **Formato `.archisim` versión 86 en la rama, 90 al unirla a `main` tras las instalaciones** (el estilo de una vista guarda la plantilla que sigue). Sin cambios de IFC. Antonio aprobó la propuesta de `docs/INTERFAZ.md` §13.5.

**Hecho**
- Las vistas **siguen** su plantilla de vista, como en Revit: cambiar su aspecto cambia la plantilla y todas las que la siguen; «Ninguna» la deja con aspecto propio; borrar la plantilla deja a las vistas su aspecto.
- Ventana **Representación** (VG): plantilla arriba (cuál sigue, cuántas más, crear una con este aspecto, borrar) y tres páginas: Categorías del modelo, Capas de dibujo 2D, Vista y presentación (nivel de detalle, disciplina, estilo de presentación). Normas gráficas del proyecto, a un botón.
- Propiedades → Representación: **Plantilla** con la que sigue y cuántas vistas más; el botón «Representación… (VG)».
- Pruebas: núcleo (las vistas cambian con su plantilla, conservan lo de la sesión y al borrarla se quedan su aspecto), fichero (versión 90) y aplicación (seguir, cambiar el detalle desde una vista, las tres páginas, dejar de seguir).

**Pendiente**
- Elegir plantilla en las vistas de los planos; plantillas en la biblioteca entre proyectos.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim`.
2. Sin nada elegido: Propiedades → Representación → **Plantilla**: elige «Albañilería». Abre **Representación… (VG)**: arriba dice que la vista la sigue.
3. Abre otra vista guardada de la planta (Navegador) y ponle también «Albañilería». En una de ellas apaga «Objetos y mobiliario» o cambia el nivel de detalle: la otra cambia igual.
4. En una de ellas, Plantilla → **Ninguna** y cambia algo: la otra ya no cambia.
5. Página **Vista y presentación**: nivel de detalle, disciplina y estilo de presentación en un sitio.

---

## 2026-11-06 (112) · Ventanas que no saltan, entorno grande en 3D y «Arreglar lo que no cumple»

Rama `bloque/instalaciones-calculo` (PR #163), sin cambios de formato. Lo que pidió Antonio antes de seguir con instalaciones:

1. **Las ventanas Cálculo de la estructura y Comprobación CTE se movían solas al hacer clic.** Un diálogo se colocaba junto al último clic en cada fotograma, también con los clics dentro de él. Ahora el sitio se decide al abrirlo y se queda (`widgets::dialog`); prueba `a_dialog_does_not_jump_when_clicked`.
2. **Traer el entorno de un barrio grande (Poetas Andaluces) colgaba el programa al abrir el 3D.** Probado con un pueblo de ensayo de 920 edificios vestidos, 1 685 setos y la vida de la calle:
   - el 3D se quedaba sin memoria (más de 5 GB, el sistema lo cerraba): cada edificio cercano al origen —y con el entorno centrado en el proyecto lo eran casi todos— iba con todo su detalle, y la tabla de esquinas de cada modelo se guardaba hasta el final. Ahora van con todo su detalle solo los 40 más cercanos (`DETAIL_BUILDINGS`) y la tabla se suelta al terminar cada modelo: la escena pasa de 4,9 GB y 19 s a 0,8 GB y 9 s;
   - el césped de los jardines de la vida de la calle hacía la capa del terreno muy lenta (cada triángulo del terreno contra cada jardín). Ahora cada triángulo mira solo los jardines de su alrededor (rejilla de 2 m, `solid::Cells`): el terreno de 72 s a 2,5 s, el IFC de 74 s a 5 s, la axonometría de 80 s a 8 s. Prueba `many_regions_on_a_big_terrain`.
3. **«Arreglar lo que no cumple…»** en las dos ventanas (solo si algo no cumple). Busca lo más pequeño que hace cumplir sobre una copia del modelo, en otro hilo, y enseña una tabla elemento · qué cambia · antes · después, con cuántas no cumplen ahora y después y la lista de lo que hay que decidir a mano. «Aplicar los cambios» lo hace en un paso de Deshacer.
   - **Estructura** (`archisim_struct::fix`): vuelta a vuelta, primero el armado que pide el cálculo y, si no basta, el tamaño siguiente; luego se vuelve a calcular. El tamaño siguiente es:
     - pilar, 5 cm por lado;
     - viga, 5 cm de canto hasta 1,20 m y luego de ancho;
     - acero, el perfil siguiente de la serie entre los tipos del proyecto;
     - zapata, 10 cm por lado con canto rígido.

     Las secciones nuevas son tipos con su tamaño en el nombre («Pilar HA 40×40»).
   - **CTE** (`archisim_cte::fix`): la estructura igual. Además:
     - el diámetro de HS 4 o HS 5 en la tubería del aparato;
     - la pendiente permitida más cercana del saneamiento;
     - el ancho de las puertas, con un tipo de su familia de 5 en 5 cm («Puerta de paso 1 hoja 95×205»);
     - el sentido de apertura de las de evacuación.

     Lo que es decisión de proyecto (pasillos, rampas, giros, salidas, escaleras) se queda en la lista.

   En la demo: estructura de 3 comprobaciones que no cumplen a ninguna; CTE de 7 a 1 (queda la rampa del 10 %).

Pendiente:
- seguir con instalaciones: fontanería (HS 4), saneamiento (HS 5), ventilación (HS 3), clima (DB-HE);
- en «Arreglar» del CTE, ensanchar pasillos o rehacer rampas y escaleras: piden decidir dónde crecer;
- probar el entorno con los datos reales de Poetas Andaluces (aquí no se pueden descargar).

Qué debe probar Antonio:
- **Ventanas:** Colaboración → Cálculo de la estructura y Comprobación CTE. Haz clic en varios sitios dentro de cada ventana: no debe moverse.
- **Entorno:** Archivo → Traer el entorno de Poetas Andaluces, como lo hacías. Abre la Vista 3D (F3): debe salir en unos segundos. De cerca, los edificios del centro llevan todo su detalle y los demás su versión ligera.
- **Estructura:** en un proyecto con estructura que no cumpla, Cálculo de la estructura → «Arreglar lo que no cumple…». Mira la tabla y comprueba que las secciones y armados te parecen razonables. Clic en un elemento para verlo en planta. Pulsa «Aplicar los cambios» (debe decir «Todo cumple»), y luego Ctrl+Z para quitarlos de una vez.
- **CTE:** lo mismo en Comprobación CTE, con una puerta estrecha en un recorrido de evacuación o un lavabo con un desagüe pequeño.

---

## 2026-11-06 (111) · Instalaciones: meter tuberías, cálculo eléctrico y esquema unifilar

Rama `bloque/instalaciones-calculo`, sobre `bloque/calles` (#161). Formato `.archisim` versión 85: los datos del cálculo eléctrico (grado de electrificación, longitud de la derivación individual, un solo usuario) y los circuitos C6 a C10. Los proyectos de la 84 se abren igual.

Qué se hizo (puntos 1 y 2 de lo propuesto a Antonio; `docs/INSTALACIONES.md`):

1. **Meter tuberías**:
   - el clic se engancha a aparatos sanitarios, montantes, bajantes, termos, radiadores y otras tuberías del mismo sistema (con un aro que lo marca), y termina solo al llegar a un aparato;
   - la tubería toma la altura de la que sale;
   - el saneamiento lleva su pendiente automática (2,5 % derivaciones, 2 % colectores), baja hacia donde desagua aunque se dibuje al revés y llega a la otra tubería a su altura;
   - RePág y AvPág suben o bajan de planta poniendo un montante o una bajante;
   - «Conectar los aparatos de esta planta» dibuja las derivaciones de todos los aparatos hasta la tubería, el montante o la bajante más cercanos.
2. **Cálculo eléctrico (REBT)** en un crate nuevo, `archisim-mep`. Por cada cuadro:
   - el grado de electrificación (ITC-BT-10);
   - los circuitos C1 a C10, con potencia, intensidad, PIA, sección, tubo, longitud y caída de tensión (con la sección que hace falta si la de la tabla no basta);
   - la derivación individual, el IGA, los diferenciales de 30 mA (uno cada cinco circuitos) y el protector de sobretensiones.

   Va en Colaboración → Cálculo eléctrico, en la Comprobación CTE y en `archisim electricidad`.
3. **Esquema unifilar** en A3, en PDF y DXF, con el cuadro de circuitos debajo.

Pendiente:
- fontanería (HS 4: caudales, simultaneidad, pérdidas de carga, esquema vertical);
- saneamiento (HS 5: unidades de desagüe, bajantes y colectores, pluviales);
- ventilación (HS 3);
- climatización y DB-HE;
- en electricidad: trifásica, locales y cortocircuito;
- de estructura: ménsulas y la validación con un proyecto de AD5 calculado con Tricalc.

Qué debe probar Antonio:

- En la app, en una planta con baño y cocina con sus aparatos, coloca una **bajante** (ficha Montante de Instalaciones y, en su tipo, Bajante). Elige la herramienta Tubería con sistema Saneamiento y dibuja del inodoro a la bajante: el aro azul marca el enganche, la tubería termina sola al llegar y baja hacia la bajante. Prueba también a dibujarla al revés.
- Con la herramienta Tubería, pulsa **«Conectar los aparatos de esta planta»**, en sus propiedades: salen las derivaciones de todos los aparatos, seleccionadas para retocarlas. Repítelo con agua fría (con un montante) y con agua caliente.
- Empieza una tubería de agua fría y pulsa **RePág**: aparece un montante y sigues dibujando en la planta de arriba desde el mismo punto.
- Coloca un **Cuadro** y unos puntos de luz y tomas. Abre **Colaboración → Cálculo eléctrico…**: cambia la longitud de la derivación individual y el grado de electrificación. Exporta el **esquema unifilar** en PDF y en DXF y míralo como lo entregaría un instalador.
- Desde la línea de órdenes: `cargo run -p archisim-cli -- instalaciones out/` y `cargo run -p archisim-cli -- electricidad out/instalaciones.archisim out/el`. Abre `out/el/instalaciones-unifilar.pdf`.

---

## 2026-11-06 (110) · Estructura: lo que faltaba para dejar Tricalc

Rama `bloque/calles` (#161). Formato `.archisim` versión 84 (los proyectos de la 83 se abren igual: sus forjados son losas macizas, sus zapatas centradas y sin pilotes).

Qué se hizo, en el orden acordado:

1. **Forjados unidireccionales y reticulares** como propiedad del tipo de forjado (canto, capa de compresión, intereje, nervio, vigueta prefabricada o en obra, entrevigado). Plantilla: «Forjado unidireccional 25+5» y «Forjado reticular 25+5». Unidireccional por bandas como viga continua con alternancia de sobrecarga, negativos mínimos en los extremos, momento por vigueta para la ficha del fabricante, cortante del nervio y flecha fisurada. Reticular en el emparrillado con nervios en T, ábacos y zuncho de borde. La dirección de las viguetas se dibuja en planta (flechas) y se cambia en el grupo «Viguetas» del forjado.
2. **Zapatas de medianera y de esquina** (desplazadas de su pilar) con vigas centradoras, **zapatas combinadas** y **encepados de pilotes** (también en 3D, planta e IFC como `IfcPile`).
3. **Armado propuesto**: un botón aplica a vigas, pilares, zapatas y losas el armado que pide el cálculo.
4. **Planos de estructura** en A3 (PDF): cuadro de pilares y vigas, cimentación, plantas de forjado con viguetas, negativos y ábacos, despiece de vigas.
5. **Fisuración y flecha fisurada** de las vigas, **resistencia al fuego** (DB-SI anejo C).
6. **Losas de escalera, dinteles** y **vigas en T** (ala del forjado en positivos).
7. **Reforma**: lo que se derriba no carga ni se comprueba; el anejo lo dice.

Pendiente: ménsulas cortas; secciones en L o huecas; **validación contra un proyecto real de AD5 calculado con Tricalc** (hace falta que Antonio pase uno: el `.archisim` o IFC del edificio y el listado de Tricalc con armados, cimentación y flechas).

Qué debe probar Antonio:

- `cargo run -p archisim-cli -- demo out/` y `cargo run -p archisim-cli -- estructura out/demo.archisim out/calc`: abrir `out/calc/demo-planos-estructura.pdf` y `out/calc/demo-anejo-calculo.pdf`. Mirar si los cuadros de pilares y vigas, la cimentación y los forjados se leen como un plano de estructura de estudio.
- En la app, Tipos y materiales → un tipo de forjado → grupo «Forjado»: pasarlo a unidireccional, ver las flechas de viguetas en planta y girarlas en el grupo «Viguetas» del forjado. Probar luego reticular.
- Una zapata de medianera: seleccionarla, poner un desplazamiento en el grupo de la zapata y ver en Colaboración → Cálculo de la estructura la viga centradora. Probar también un encepado (grupo «Pilotes»).
- En esa ventana, «Aplicar el armado propuesto…»: marcar algunos elementos, aplicar y comprobar que el armado aparece en sus propiedades (Ctrl+Z lo quita).
- Interruptor «Edificio: vivienda unifamiliar» y la sección de fuego del anejo.
- Reforma: poner un pilar en fase «Demolido» y ver que desaparece del cálculo.

---

## 2026-11-06 (109) · Estructura: lo que aún no hacía

Rama `bloque/calles` (#161). Formato `.archisim` versión 83: los materiales del cálculo guardan si las uniones de acero son rígidas. Los proyectos de la 82 se abren con uniones articuladas, como antes.

**Hecho**
1. **Segundo orden calculado**: si el índice θ de una planta está entre 0,10 y 0,30, el viento y el sismo de esa dirección se amplifican por 1/(1 − θ) y el pórtico se vuelve a resolver. Todos los esfuerzos y comprobaciones llevan ya el segundo orden; el anejo dice qué caso se amplificó y cuánto.
2. **Armadura de punzonamiento**: cuando el hormigón solo no basta y no se pasa de 1,5 veces su resistencia, se propone (perímetros de cercos o pernos, ramas, diámetro y separación) y sale en ámbar. Si se pasa, no cumple.
3. **Muros de contención exentos**: empuje activo, vuelco (≥ 1,8), deslizamiento (≥ 1,5) y presión en el borde de su zapata corrida; sin zapata dibujada, el ancho que pide.
   - **Zapatas flexibles** (vuelo mayor de dos cantos): flexión en la cara y cortante a un canto de ella.
4. **Uniones**:
   - **Uniones de acero rígidas**: nuevo interruptor «Uniones de acero» en los materiales del cálculo. Con «rígidas», el pórtico de acero se calcula empotrado y cada viga lleva su chapa de testa (filas de tornillos 8.8, chapa extendida si hace falta) y la comprobación del alma del pilar.
   - **Uniones de madera**: vigas colgadas de una chapa embebida con pasadores, con la hienda de la viga.
   - **Pies de pilares de madera**: herraje con pasadores y cuatro pernos al hormigón.
5. **Pilares de hormigón circulares**: con las barras en corona (seis por lo menos), su esbeltez y su armado propuesto o comparado con el dibujado.
6. **Reglas de construcción sísmicas** (NCSE-02, capítulo 4), contra el armado dibujado:
   - vigas: 2Ø16 por cara, cuantía y cercos junto a los apoyos;
   - pilares: lado mínimo, barras por cara y su separación, cuantía y cercos de las zonas críticas;
   - atado de las zapatas aisladas en dos direcciones.

**Pendiente** (en `docs/ESTRUCTURA.md` §8)
- No se hace a propósito: la plasticidad (el cálculo es elástico, que es lo prudente).
- Muros de contención con zapata descentrada o contrafuertes.
- Uniones soldadas o con cartela calculada.
- Secciones de hormigón en T o huecas.
- Paneles de fábrica en zona sísmica.

**Qué debe probar Antonio**
1. Abre el proyecto de la prueba anterior (los pilares HEB 160 con vigas IPE 300) → Colaboración → **Cálculo de la estructura…** → Materiales: activa **«Uniones de acero: rígidas»**.
   - En el capítulo 7 del anejo, cada viga debe tener su «Unión rígida con chapa de testa» con las filas de tornillos y el panel del alma del pilar.
   - Los momentos de las vigas bajan en el centro y aparecen en los apoyos.
2. Pon el sismo a ab/g 0,23 (Granada).
   - Los pilares de hormigón de 4 barras deben salir en rojo en «Armado sísmico de pilares», con «menos de tres barras por cara».
   - Dibuja el armado de un pilar de 30×30 con 8Ø16, cercos Ø8 c/15 y 7 cm en 60 cm de cada extremo: debe cumplir.
   - Las zapatas aisladas piden vigas de atado en las dos direcciones; dibújalas (Estructura → Cimentación → Viga de atado) y mira que cumplen.
3. Coloca unos pilares «Pilar HA Ø30» con vigas y forjado encima. En el anejo debe salir «Compresión y flexión de pilar circular» con su armado en corona (p. ej. «6Ø16 en corona»).
4. Haz un muro de hormigón exento con tierras de 2,5 m contra él y sin forjado arriba.
   - Sin zapata: debe salir el ancho de zapata que pide.
   - Con una zapata corrida de ese ancho: vuelco, deslizamiento y presión deben cumplir.
5. Pon unos pilares «Pilar madera GL24h 20×20» sobre zapatas con vigas «Viga madera GL24h 16×32»: deben salir las uniones con pasadores (con la hienda) y el herraje del pie de cada pilar.

---

## 2026-11-05 (108) · Estructura: lo que faltaba del cálculo

Rama `bloque/calles` (#161). Formato `.archisim` versión 82: el emplazamiento de la estructura guarda también el terreno para los muros de sótano y los materiales. Los proyectos de la 81 se abren con los valores de antes.

**Hecho**
1. **Materiales del proyecto** (Colaboración → Cálculo de la estructura → Materiales):
   - hormigón HA-25 a HA-50 y acero B400S o B500S, que usan vigas, pilares, losas, zapatas y muros;
   - acero laminado S235, S275 o S355;
   - madera C18 a GL32h para vigas y pilares;
   - resistencia de la fábrica fk.
   - Los entramados ligeros siguen en C24 y S350GD.
2. **Pórtico de acero y madera**:
   - perfiles laminados y tubos con pandeo, flexión en los dos ejes, cortante y vuelco lateral de las vigas sin forjado encima;
   - vigas y pilares de madera con el kmod de cada combinación.
   - **Pilares de hormigón esbeltos**: se suma la excentricidad de segundo orden.
   - **Desplomes** con el viento (h/250 por planta, H/500 en total) y **segundo orden** con el índice θ de cada planta.
3. **Cimentación y losas**:
   - **punzonamiento** en cada pilar que apoya una losa (interior, de borde o de esquina);
   - **armado de las zapatas**;
   - **losas de cimentación** sobre muelles (presión en servicio, armado y punzonamiento);
   - **muros de sótano** con el empuje de las tierras.
   - Los muros y pilares de planta baja ya no descargan en la solera sino en su zapata, así que salen las zapatas corridas de los muros.
4. **Sismo modal espectral** del pórtico: modos, periodos, masa movilizada y fuerzas por planta. Comprobado contra el cálculo a mano de una planta.
5. **Uniones de acero**:
   - placas de anclaje de los pilares, con su espesor y sus pernos;
   - uniones atornilladas de las vigas, con cuántos tornillos y si caben en el alma.
- Todo sale en el anejo (capítulos 2, 3.5, 7 y 8) y en la Comprobación CTE.

**Pendiente**
- Armadura de punzonamiento (hoy solo avisa).
- Uniones rígidas de acero y uniones de madera.
- Vuelco y deslizamiento de muros de contención exentos.
- Secciones de hormigón que no sean rectangulares.
- Reglas de detalle sísmicas.

**Qué debe probar Antonio**
1. Abre `out/demo.archisim` → Colaboración → **Cálculo de la estructura…**:
   - cambia el hormigón a HA-30 y mira que cambia el armado que piden la viga y la losa;
   - cambia la fábrica a 6 N/mm² y mira la resistencia de los muros.
2. En el mismo proyecto, en Estructura → Pilar, dibuja cuatro pilares de acero «Pilar HEB 160». Encima, cuatro vigas «Viga IPE 300» y un forjado.
   - Pon sismo ab/g 0,12.
   - En el capítulo 7 del anejo mira: los pilares de acero con su pandeo, las vigas, las placas de anclaje y las uniones atornilladas, y el índice de estabilidad θ del edificio.
   - En el capítulo 3.5, los modos y sus periodos.
3. Haz un tipo de forjado «Losa de cimentación 60» (función: solera, 60 cm de hormigón) y ponlo bajo unos pilares en planta baja. Debe salir la presión de la losa sobre el terreno y el punzonamiento de cada pilar; las zapatas de esos pilares ya no se piden.
4. Con una planta de sótano (cota −3,00) y muros de hormigón alrededor, mira el apartado «Muro de sótano»: el armado de cada cara.

---

## 2026-11-05 (107) · Estructura: cálculo completo sobre el modelo dibujado

Rama `bloque/calles` (#161). Formato `.archisim` versión 81: guarda el emplazamiento de la estructura y las cargas puestas a mano. Los proyectos antiguos se abren igual. Crate nuevo `archisim-struct`; todo descrito en `docs/ESTRUCTURA.md`.

**Hecho** (los cinco pasos pedidos, en orden)
1. **Acciones y combinaciones** (DB-SE, DB-SE-AE):
   - sobrecargas por el uso de cada local;
   - pesos propios por las capas de cada tipo;
   - nieve por zona y altitud;
   - viento por zona, aspereza y altura;
   - combinaciones ELU, característica, frecuente, casi permanente y sísmica;
   - descenso de cargas planta a planta hasta el terreno, con su comprobación de equilibrio.
2. **Pórtico 3D** de pilares y vigas por el método de la rigidez: envolventes de esfuerzos, flechas (DB-SE 4.3.3) y reacciones.
3. **Entramados completos**:
   - steel frame (EN 1993-1-3: anchos eficaces, distorsión, pandeo lateral, abolladura del alma en apoyos, tornillos);
   - madera (EN 1995-1-1);
   - muros arriostrados con sus anclajes;
   - fuego DB-SI 6.
4. **Anejo de cálculo** en PDF A4 y en texto, con ocho capítulos.
5. Lo último:
   - **Sismo** por el método simplificado de NCSE-02. Va al pórtico (casos Sismo X e Y) y a los muros arriostrados, que toman el mayor entre sismo y viento.
   - **Vigas y pilares de hormigón** (Código Estructural): el armado que piden, o la comparación con el armado dibujado.
   - **Losas de hormigón como emparrillado**: armado por Wood–Armer y flecha a largo plazo.
   - **Muros de fábrica** a compresión (DB-SE-F).
   - **Cimentación**: tamaño de zapata por pilar y corrida por muro, o comprobación de las dibujadas contra la presión admisible, y si son rígidas.
- Todo sale también en la Comprobación CTE:
  - los entramados en su apartado;
  - el hormigón, la fábrica y la cimentación en «Estructura (Código Estructural, DB-SE-F, DB-SE-C)».
- Los PDF pesan menos: las curvas de las letras se trocean según su tamaño en el papel. El anejo del edificio de Florence Street ha pasado de 24 a 6,5 MB, y lo mismo vale para los planos.

**Pendiente**
- Punzonamiento de losas, uniones de acero y madera, anclajes al cimiento.
- Armado de zapatas, losas de cimentación, muros de sótano.
- Segundo orden.
- Sismo modal espectral y sus reglas de detalle.
- Otros hormigones y aceros; secciones que no son rectangulares.
- El fk de la fábrica es fijo (4 N/mm²). Si el estudio usa otra pieza, hay que poder elegirla.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- demo out/` y luego `cargo run --release -p archisim-cli -- estructura out/demo.archisim out/estructura`:
   - abre `out/estructura/demo-anejo-calculo.pdf`;
   - en el capítulo 7 mira las vigas, los pilares, la losa de cubierta, los muros de fábrica y las zapatas.
   - Los dos pilares de la demo no cumplen (1,06): les llega el momento de la viga empotrada. ¿Es lo que esperarías?
2. Abre `out/demo.archisim` en la app → Colaboración → **Cálculo de la estructura…**:
   - pon Sismo ab/g 0,16 (zona de Granada) y mira el apartado «Sismo»: fuerza por planta y periodo;
   - pulsa «Anejo de cálculo (PDF)…».
3. En la misma demo, selecciona la viga → Estructura → Armado y dibújale 3Ø12 abajo. Vuelve a calcular: debe decir que no cumple y proponer 5Ø16.
4. `cargo run --release -p archisim-cli -- entramado out/` y luego `cargo run --release -p archisim-cli -- estructura out/entramado.archisim out/estructura`: el capítulo 7 del anejo con los entramados, la cimentación y, si pones sismo, los muros arriostrados con «kN de sismo».
5. Revisa los coeficientes del capítulo 2 y las hipótesis del capítulo 8 del anejo: es lo que firmarías.

---

## 2026-11-05 (106) · Entramados: predimensionado, salida al cálculo y catálogos sin marcas

Rama `bloque/calles` (#161). Sin cambios de formato.

**Hecho**
- **Predimensionado** en la Comprobación CTE (apartado nuevo «Entramado ligero (predimensionado)»): montantes a compresión con pandeo y viento, dinteles, viguetas y cabios a flexión y flecha L/300, con las cargas del DB-SE-AE y los Eurocódigos 3 (chapa fina) y 5. Si no cumple, propone el perfil más ligero que cumpliría o dice que falta un apoyo. Los muros portantes cuentan como apoyo de las viguetas.
- **Dinteles** un poco más generosos: luz/8 en madera y luz/10 en acero.
- **Ejes del entramado (DXF 3D)** en Archivo → Exportar, para los programas de cálculo; en el IFC, cada pieza lleva su perfil (canto, ala, pestaña, espesor, calidad).
- **Catálogos sin marcas**: el programa solo trae perfiles genéricos; los de un fabricante van en la carpeta «Perfiles de entramado» de la biblioteca del estudio, como un CSV (ENTRAMADOS.md §3 ter), y salen en las listas de perfiles.
- La demo del entramado lleva un tabique portante por casa y escribe `entramado-ejes.dxf`.

**Pendiente**
- Ficheros para las perfiladoras y centros de corte, cuando se sepa qué máquina.
- El cálculo completo (uniones, arriostramiento, sismo, fuego) sigue en el programa de cálculo.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- entramado out/` y luego `cargo run --release -p archisim-cli -- cte out/entramado.archisim`: mira el apartado «Entramado ligero»; cada línea con su aprovechamiento.
2. Abre `out/entramado.archisim` en la app → Colaboración → Comprobación CTE. Pulsa una línea del entramado y mira que selecciona su muro o forjado. Borra el tabique portante de una casa y vuelve a comprobar: las viguetas de esa casa deben fallar y pedir un apoyo intermedio.
3. Abre `out/entramado-ejes.dxf` en AutoCAD: líneas 3D por capas de perfil y pieza.
4. Haz un CSV con tres perfiles de SFSystem (formato en ENTRAMADOS.md §3 ter), déjalo en la carpeta «Perfiles de entramado» de tu biblioteca y mira que salen en Tipos y materiales → Entramado ligero.

---

## 2026-11-05 (105) · Entramados, segunda vuelta: lo que faltaba

Rama `bloque/calles` (#161). Sin cambios de formato: todo sale de los tipos con entramado de la versión 80.

**Hecho**
- **Hastiales y muros con perfil**: los montantes suben hasta la cubierta a la que se recorta el muro (o hasta el borde de su perfil en alzado), y la carrera se parte en la cumbrera. Los tableros cuentan el triángulo del hastial.
- **Muros curvos**: montantes por el arco y canales en cuerdas de montante a montante.
- **Dinteles por luz**: el canto del dintel crece con la luz del hueco (luz/10 en madera, luz/12 en acero) hasta lo que cabe.
- **Cajones prefabricados** de forjado y de cubierta, de 2,4 m de ancho como mucho, con la vigueta doblada en cada junta. Salen en el PDF vistos desde arriba y en la hoja de paneles del Excel.
- **Cerchas**: en las cubiertas a dos aguas, un tirante al pie de cada pareja de cabios.
- **Planta a 1:25** (o más cerca): los montantes cortados, cada C o pieza de madera con su contorno. **Sección a 1:50**: montantes, viguetas, cabios y tirantes cortados.
- **IFC**: cada pieza es un `IfcMember` con su clase (montante, placa, cabio, cordón…), su material y sus datos (pieza, perfil, longitud y panel), dentro de su muro o forjado. El IFC de la demo valida, y al importarlo las piezas no entran como elementos sueltos.
- `archisim entramado out/` añade los hastiales, un muro curvo por casa, una puerta corredera ancha, la planta a 1:20 y la sección a 1:20.

**Pendiente**
- **Catálogo de un fabricante**: cuando el estudio diga cuál, hay que meter sus perfiles.
- **El entramado en el IFC de vuelta**: un IFC importado no recupera el entramado del tipo; hoy solo se escriben las piezas.
- **Dinteles**: salen de una proporción, no de un cálculo.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- entramado out/`:
   - abre `out/entramado.archisim` en 3D con «Entramado a la vista»: hastiales hasta la cubierta, tirantes de las cerchas y muros curvos delante;
   - en `out/entramado-despiece.png`, los cajones de forjado y de cubierta al final;
   - `out/entramado-planta-20.svg` y `out/entramado-seccion-20.svg`: las C y las piezas de madera cortadas.
2. Abre `out/entramado.ifc` en ArchiCAD o Revit: cada montante es un elemento («Montante C 150…», «Cabio…»), con el perfil y la longitud en sus propiedades.
3. En tu proyecto: un muro de entramado bajo una cubierta (Cubierta → recortar muros), un muro curvo y una ventana ancha; mira el 3D, la planta a 1:20 y el despiece.

---

## 2026-11-05 (104) · Calles, segunda vuelta; edificios del mundo que no cambiaban; entramados ligeros (steel frame y madera)

Rama `bloque/calles` (#161). Formato `.archisim` versiones 79 (lo que cambia un edificio del mundo de la manera de su lugar) y 80 (entramados de los tipos).

**Hecho**
- **Edificios del mundo que no cambiaban**: en una «Casa andaluza entre medianeras» (o cualquier edificio del mundo), «Bajo comercial» y la cubierta (plana, a dos aguas, a cuatro) no hacían nada. Ahora:
  - con «Edificio del mundo» activado, Propiedades enseña Cubierta, Pendiente y Bajo comercial;
  - cada uno cambia el modelo y «Como en su lugar» lo devuelve a lo de su lugar;
  - las opciones de los edificios con estilo que no aplican a estos ya no salen.
- **Calles más naturales** (`docs/CALLES_TALLER.md`):
  - el terreno se modela con la calle: baja o sube hasta ella con taludes suaves que se funden con el terreno, afinado a 2 m junto a la calle, sin escalones ni muros pegados;
  - solo el viaducto queda como pieza propia;
  - modo «Curva continua», el de por defecto: cada tramo sale tangente al anterior y se curva hacia el ratón;
  - marcas viales de serie: líneas de carril en cada calle nueva y pasos de peatones en los brazos de cada cruce con acera (se cambian o se quitan como cualquier marca);
  - tarjetas de los tipos de calle en 3D.
- **Entramados ligeros** (`docs/ENTRAMADOS.md`):
  - steel frame y madera C24, como propiedad del tipo de muro, de forjado o de cubierta: grupo «Entramado ligero» en Tipos y materiales, con perfiles genéricos, separación, travesaños y tablero;
  - muros en paneles prefabricados de hasta 6 m, con montantes, canales, refuerzos de hueco, dinteles en cajón, antepechos, montantes cortos y travesaños; encuentros en T y en L;
  - forjados con viguetas, zunchos y riostras; cubiertas con cabios y zunchos de faldón;
  - en 3D, «Entramado a la vista» enseña el esqueleto;
  - el despiece en Archivo → Exportar:
    - PDF en A3: lista de corte, compra de barras y tableros, fijaciones y cada panel a 1:50;
    - Excel: lista de corte, totales, paneles y piezas;
    - BC3: capítulo 15 «Entramados ligeros».
  - `archisim entramado out/`: dos casas de dos plantas, una de cada sistema, con todo su despiece.

**Pendiente**
- **Entramados**:
  - muros curvos y hastiales bajo cubierta (hoy se entraman como rectángulos);
  - el entramado en el IFC como `IfcMember`;
  - montantes en planta a 1:20 y en sección;
  - forjados en cajones prefabricados;
  - cerchas, y dinteles calculados por luz;
  - catálogos de fabricante.
- **Calles**:
  - estribos donde empieza el viaducto (hoy se ve el corte del terreno);
  - túneles, rampas y pasarelas;
  - tandas C3 a C5.
- Vegetación estilizada: la prueba de 6 especies.

**Qué debe probar Antonio**
1. **Entramados**:
   - `cargo run --release -p archisim-cli -- entramado out/`;
   - abre `out/entramado.archisim`, ve a 3D y activa «Entramado a la vista» en la barra de abajo;
   - abre `out/entramado-despiece.png` y `out/entramado.xlsx`.
2. **En tu proyecto**:
   - Tipos y materiales → un tipo de muro → «Entramado ligero»: actívalo y elige sistema, perfiles y separación;
   - dibuja muros de ese tipo con una puerta y una ventana y míralos en 3D con «Entramado a la vista»;
   - Archivo → Exportar → Despiece de entramados (PDF y Excel): ¿es el despiece que haríais en el estudio? ¿Falta alguna pieza o algún dato?
3. **Edificios del mundo**: una casa andaluza entre medianeras → «Bajo comercial» y Cubierta plana, a dos aguas o a cuatro: el modelo cambia.
4. **Calles**:
   - `archisim trazado out/`: el terreno se funde con las calles, sin escalones;
   - herramienta Vial en «Curva continua» sobre un terreno: los pasos de peatones salen en los cruces y las líneas de carril en cada calle.

---

## 2026-11-04 (103) · Taller de calles, tanda C1 y primera parte de C2: trazar por tramos y la calle con el terreno

Rama `bloque/calles` (pull request propio sobre `bloque/taller-edificios`). Sin cambios de formato: los tramos son viales de siempre, y los taludes, viaductos y muros se calculan, no se guardan. Plan completo en `docs/CALLES_TALLER.md`.

**Hecho**
- **Trazar calles por tramos**, como en Cities: Skylines:
  - la herramienta Vial dibuja ahora por tramos rectos o curvos;
  - cada clic pone ya el tramo con su sección, y el siguiente sigue de él;
  - empezar en el extremo de una calle la alarga; empezar o acabar sobre otra hace el cruce;
  - mientras se mueve el ratón se ve el tramo entero en planta y en 3D, con su longitud y la pendiente del terreno;
  - «Eje entero», o elegir un borde como referencia, dibuja como antes.
- **La rasante sigue el terreno**, suavizada y sin pasar de la pendiente máxima (8 % por defecto, en Propiedades).
- **La calle y el terreno**:
  - talud de terraplén donde va por encima;
  - viaducto con tablero, pilas y pretiles a más de 6 m;
  - muros de contención donde va metida;
  - el terreno solo se recorta donde la calle va en él;
  - dos calles que se cruzan a más de 3,5 m de altura de diferencia no hacen cruce: una pasa por encima.
- `archisim trazado out/`: una avenida casi llana que cruza un valle en viaducto, una calle que sube al 8 % con una curva y otra por el fondo del valle que pasa por debajo.

**Pendiente** (en `docs/CALLES_TALLER.md`)
- **C2**: túneles, puentes con estribos, rampas y enlaces, pasarelas.
- **C3**: el catálogo de vías y las de cada lugar.
- **C4**: el detalle de bordillos, imbornales, señales y semáforos.
- **C5**: calles y edificios que se adaptan, y manzanas.
- Después, la vegetación estilizada: primero una prueba con 6 especies.

**Qué debe probar Antonio**
1. Un proyecto con terreno, herramienta Vial (W). Clic, clic, clic: cada tramo aparece al momento y el siguiente sigue del último. Doble clic o Intro termina.
2. Empieza otro en el extremo de esa calle (la alarga) y otro en su costado (cruce en T).
3. En Propiedades, «Tramos curvos»: un clic tira de la curva y el siguiente la acaba.
4. `cargo run --release -p archisim-cli -- trazado out/` y abre `out/trazado.archisim`: mira el viaducto, los taludes y los muros, y la calle que pasa por debajo.

---

## 2026-11-04 (102) · Taller de edificios, tanda 16: colocar los edificios del mundo a mano, y lo técnico que quedaba abierto

Misma rama y mismo pull request (#160). Formato `.archisim` versión 78 (la fachada principal del edificio colocado a mano). Al unir #158 y #159 (versiones 72 a 74), las versiones de esta rama pasaron a ser 75 a 78: los ficheros guardados con la rama antes de la unión, con edificios del mundo, se deben volver a generar.

**Hecho**
- **Colocar edificios como en CityRT**, sin traer el entorno ni dibujar parcelas:
  - herramienta «Edificio del mundo» (disciplina Entorno, atajo EM) con su galería en Propiedades, y en la Maqueta, Exterior → «Edificios y calles»;
  - tarjetas con el edificio en 3D, por grupos, y el lugar elegible (por defecto, el del proyecto);
  - medidas habituales por tipología y programa, que se pueden cambiar antes de colocar (Fachada, Fondo, Plantas; «Medidas habituales» las devuelve) o después;
  - un clic: si hay una calle cerca (25 m), la fachada se pone en el borde de la acera mirando a la calle; si no, como esté girado (Espacio, 90°); con «Dos clics», la fachada se marca de un punto a otro;
  - mientras se mueve el ratón se ve el volumen que se va a poner.
- **Lo técnico que quedaba abierto**:
  - casas profundas entre medianeras (más de 12 m): faldón a la calle de 5 m y plano detrás, en lugar de toda plana;
  - la fachada principal: la del edificio colocado a mano manda; si no, la que da a la calle; si no, el lado libre más largo;
  - tejas de lejos: escalón cada dos hiladas en la versión ligera de los edificios con estilo, y bandas en los del mundo;
  - plaza de toros y corral un tercio más ligeros (pomos, flores y frutas con pocas caras, balaustres cuadrados);
  - ortofoto con su imagen de verdad en la vista 3D (con niveles de detalle, hasta 4096 píxeles de lado), en el glTF (su PNG como textura) y en el render;
  - MDS por recuadro: «Descargar el entorno» con Terreno pide también el modelo de superficies al WCS del IGN (`wcs-mds.idee.es`), con el nombre MDS05.asc para que se lea como superficie;
  - tarjetas 3D de piezas detalladas con líneas finas (antes los tejados salían negros).
- Lo de interfaz que estaba en la lista (Aristas, Líneas ocultas, tarjetas de tamaños, «Parecidos», panel del Sol, árboles de cerca) ya llegó con #158 y #159.

**Pendiente**
- El WCS del MDS no se ha podido probar desde aquí (no hay red hacia el IGN): si falla, sale en la lista de lo que no llegó, con su dirección.
- Pasar del taller a la biblioteca: cuando Antonio lo apruebe.

**Qué debe probar Antonio**
1. Abre un proyecto vacío, Entorno → «Edificio del mundo»: mira las tarjetas, elige «Entre medianeras» y haz clic en el terreno; gira con Espacio antes de otro clic.
2. Dibuja una calle (Entorno → Vial) y coloca edificios a su lado: deben ponerse con la fachada en la acera y mirando a la calle.
3. En la Maqueta (F4), Exterior → «Edificios y calles»: lo mismo desde el catálogo.
4. Con un proyecto georreferenciado, «Descargar el entorno» con Terreno y Ortofoto: mira que la ortofoto se ve nítida de cerca y que llega el MDS.
5. `cargo run --release -p archisim-cli -- entorno out/` y mira de lejos los tejados.

---

## 2026-11-04 (101) · Taller de edificios, tandas 13 a 15: plazas de cada lugar, parques, lo que remata un pueblo y la arquitectura popular

Misma rama y mismo pull request (#160). Sin cambios de formato: son programas nuevos del «Equipamiento del mundo» (ya son 38).

**Hecho**
- **La plaza de cada lugar** (antes era la misma en todos):
  - plaza mayor porticada en Castilla, La Mancha, Extremadura, Cuenca, Galicia y la montaña: cuatro filas de casas con soportales y balcones, y una estatua en el centro;
  - plaza de naranjos en Andalucía, Valencia, Baleares, Algarve y Levante: naranjos en alcorques, bancos de azulejo y fuente baja;
  - piazza en Italia, Grecia y Lisboa: enlosado con bandas que salen de la fuente, figuras y obelisco;
  - plaza del mercado en París, Reino Unido, Centroeuropa, Países Bajos, el norte y el Este: adoquín, columna sobre gradas y puestos;
  - plaza de armas en Latinoamérica, California y el trópico: céspedes en cruz, fuente y templete;
  - explanada de templo en China, Japón y Corea: grava, puerta, linternas de piedra, pila con su tejadillo, pinos y la sala al fondo;
  - green en Nueva York y Estados Unidos: césped con caminos en aspa, estatua, bandera y árboles;
  - plaza de la medina en el Magreb: palmeras y fuente de azulejo.
- **Parques y paseos**: parque de barrio con columpios, tobogán, balancín y arenero; paseo marítimo con barandilla, escalera a la playa, palmeras y farolas; alameda con dos filas de árboles y fuente; jardín con parterres de boj y rosas, estanque, pérgola e invernadero.
- **Lo que remata un pueblo**: cementerio con tapia, puerta de rejas, avenida de cipreses, nichos, tumbas y capilla; ermita con espadaña, porche y cruz; faro con sus bandas, linterna y la casa del farero; lonja y puerto con muelle, norays, la nave de la lonja y barcas; estación de tren con andén, marquesina, vías y un tren; estación de autobuses; hospital de cubierta plana con marquesina y la cruz; hotel con marquesina, banderas y rótulo; puente de piedra de cuatro arcos sobre el río; casa cuartel con su patio, su rótulo y la bandera.
- **Arquitectura popular**: hórreo gallego de piedra (pies, muelas, tablillas, cruz y pináculo) y asturiano de madera (pegollos, corredor y cubierta a cuatro aguas) en la montaña; palloza de muro redondo con cubierta de paja; casa de piedra de sierra con su cerca; casa-patio de una planta; bloque de VPO de ladrillo.
- Los edificios públicos nuevos (hospital, casa cuartel y estaciones) también salen encalados en los pueblos de madera.
- Al traer el entorno, también se reconocen hospitales, hoteles (por etiqueta o por uso del Catastro), ermitas, estaciones de tren y de autobuses, faros y cementerios.
- Arreglado de paso: los pomos de algunas puertas de madera quedaban despegados medio centímetro de la hoja.

**Pendiente**
- Pasar del taller a la biblioteca: cuando Antonio lo apruebe.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- equipamientos out/ castilla andalucia paris japon norte montana` y abre los proyectos: mira la plaza de cada lugar y la fila de lo nuevo (de «Parque» a «Bloque de VPO»).
2. En el catálogo, «Taller · Edificios del mundo» → «Equipamiento del mundo»: el «Programa» llega ya hasta el 37.
3. Mira sobre todo si la plaza mayor, la plaza de naranjos, el hórreo y la palloza se reconocen como tales.

---

## 2026-11-04 (100) · Taller de edificios, tanda 12: el entorno con sus equipamientos, y remates

Misma rama y mismo pull request (#160). **Formato `.archisim` versión 77** (el programa del edificio del mundo; numerado 74 antes de unir #158 y #159).

**Hecho**
- **Al traer el entorno**, los edificios que son equipamientos o comercios salen como tales:
  - por las etiquetas de OpenStreetMap: ayuntamiento, colegio, biblioteca, bomberos, comisaría, mercado, restaurante, bar, templo, polideportivo, gimnasio, estadio, quiosco y fábrica;
  - por el uso del Catastro: industrial a fábrica, y comercial según su tamaño (quiosco, tienda o centro comercial).
  - el informe dice cuántos se han hecho así.
- En las propiedades de un edificio del entorno, tipología nueva **«Equipamiento o comercio»** con su **«Programa»** (los diecinueve).
- **Remates:**
  - la pluma de la grúa de las obras es de celosía (cordones, diagonales, torreta y tirantes, y el carro del gancho);
  - el quiosco cambia con el lugar (ocho clases: de prensa español, lisboeta, parisino, oriental, americano, nórdico, magrebí y del trópico);
  - en Japón y Corea, el ayuntamiento, la biblioteca y los demás públicos van encalados con la madera oscura en carpintería y recercados;
  - el bloque «de hoy» de Andalucía, Algarve, Grecia, La Mancha, Extremadura y Baleares, blanco de cal con carpintería blanca o negra y recercados de madera u ocre, sin el gris.

**Pendiente**
- Pasar del taller a la biblioteca: cuando Antonio lo apruebe.

**Qué debe probar Antonio**
1. Archivo → Traer el entorno de un sitio con colegio, mercado o polideportivo (por ejemplo, el centro de un pueblo): mira en 3D que esos edificios salen como equipamientos y que el aviso final dice cuántos.
2. Selecciona uno de los edificios traídos y, en Propiedades, pon «Tipología: Equipamiento o comercio» y cambia el «Programa».
3. `cargo run --release -p archisim-cli -- equipamientos out/ andalucia paris japon nueva_york` y compara los quioscos; en Japón, el ayuntamiento y la biblioteca.
4. `cargo run --release -p archisim-cli -- mundo out/ andalucia` con la época «de hoy» en el bloque, y una obra con grúa.

---

## 2026-11-04 (99) · Taller de edificios, tandas 10 y 11: equipamientos y comercio de cada lugar

Misma rama y mismo pull request (#160). Sin cambios de formato.

**Hecho**
- Familia nueva **«Equipamiento del mundo»** con diecinueve programas, cada uno con la piel del lugar que se elija entre los 30, y de época tradicional o de hoy, en uso, abandonado o en obra:
  - ayuntamiento, colegio, biblioteca, parque de bomberos y comisaría;
  - polideportivo, gimnasio, estadio y fábrica;
  - quiosco, tienda, mercadillo, galería comercial y centro comercial;
  - chiringuito, restaurante, taberna y plaza;
  - el edificio emblemático de cada lugar: Giralda, campanarios, molinos, iglesias de dos torres, misión, cúpula con pórtico, torre del reloj, templo, pagoda, mezquita, iglesia de madera o rascacielos.
- `archisim equipamientos out/ [lugares…]` hace un proyecto por lugar con los diecinueve.
- Lo abandonado ya no quita macetas, árboles, aires ni farolas (dejaba piezas en el aire); quita flores, frutas, ropa, visillos, persianas y coches.
- Material nuevo en la paleta: arena de playa.

**Pendiente**
- Al traer el entorno, los edificios aún no toman un programa.
- Pasar del taller a la biblioteca: cuando Antonio lo apruebe.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- equipamientos out/ andalucia castilla mancha paris japon` y abre `out/equipamientos-andalucia.archisim` (y los demás).
2. Mira si cada equipamiento se reconoce y lleva el carácter de su lugar, sobre todo el ayuntamiento, la plaza y el edificio emblemático.
3. En el catálogo, «Taller · Edificios del mundo» → «Equipamiento del mundo»: cambia «Programa», «Lugar», «Época» y «Estado» y mira el 3D.

---

## 2026-11-04 (98) · Taller de edificios, tanda 9: época, estado y seis regiones más de España

Misma rama y mismo pull request (#160). **Formato `.archisim` versión 76** (la época y el estado del edificio del mundo; numerado 73 antes de unir #158 y #159).

**Hecho**
- **Época «de hoy»** para los 30 lugares: cubierta plana (inclinada de zinc en el norte, Japón y la montaña), huecos grandes con correderas, terrazas de losa, sin molduras ni rejas, con el color del sitio y la persiana enrollable en España.
- **Estado «abandonado»**: ventanas tapiadas o vacías, nada en balcones ni fachada, revoco envejecido, humedad en el zócalo, hierbas al pie.
- **Estado «en obra»**: estructura de hormigón con las esperas de la última planta, ladrillo en la mitad de abajo, andamio con red a la calle, valla y grúa torre desde tres plantas.
- **Seis lugares nuevos de España**: montaña cantábrica (solana), Valencia (la barraca como vivienda aislada), La Mancha, Cuenca (casas colgadas), Extremadura y Baleares (marés). Al traer el entorno salen por su zona, antes que los generales de España.
- Las torres de viviendas ya no llevan un arco sobre cada ventana (eran demasiados triángulos): bandas.
- En Propiedades → «Edificio del entorno» → «Edificio del mundo», dos listas nuevas: «Época» y «Estado». En las recetas del taller, los parámetros «Época» y «Estado».
- Taller: cada lugar tiene una tercera fila (`archisim mundo out/`): entre medianeras, bloque y aislada de hoy; entre medianeras y bloque abandonados; bloque en obra. Fotos en `NN-<lugar>-epoca.png`.

**Pendiente**
- Siguiente: equipamientos y comercio por región (fábricas, escuelas, bibliotecas, ayuntamientos, bomberos, policía, polideportivos, estadios, quioscos, tiendas, mercadillos, galerías y centros comerciales, gimnasios, chiringuitos, restaurantes, tabernas, plazas y edificios emblemáticos).
- Pasar del taller a la biblioteca: solo cuando Antonio lo apruebe.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- mundo out/ andalucia montana valencia mancha colgadas extremadura baleares` y abre `out/mundo.archisim`: la tercera fila de cada lugar son las versiones de hoy, abandonadas y en obra.
2. Mira si la casa montañesa, la barraca, la casa manchega, las colgadas, la extremeña y la balear te parecen de su sitio, y dime qué cambiarías de cada una.
3. Con un entorno traído, selecciona unos edificios, ponlos «En obra» o «Abandonado» en Propiedades y mira el 3D.

---

## 2026-11-04 (97) · Taller de edificios, tanda 8: torres, casas patio y casas en hilera

Misma rama y mismo pull request (#160). Sin cambios de formato: el `dress` de la versión 75 (antes 72) admite las tipologías nuevas. Los ficheros guardados con estas tipologías solo los abre esta versión o una posterior.

**Hecho**
- **Torre del mundo**, de tres maneras según el lugar:
  - viviendas apiladas con los balcones del sitio;
  - muro cortina de vidrio con su vestíbulo, su marquesina y la pantalla de lamas de las máquinas;
  - la de Nueva York y Chicago: basamento, fuste y corona retranqueados, aguja y depósito de agua.
- **Casa patio del mundo**: las crujías de delante y de detrás enteras y las laterales entre ellas. Lleva la piel de la vivienda del lugar (patio andaluz, riad, siheyuan, casona colonial) y el patio con pozo, macetas y naranjo. Sobre una planta cualquiera, una crujía por lado.
- **Casas en hilera del mundo**: cada casa de su color, con jardín delantero, camino y la valla, el seto o la verja del sitio.
- Al traer el entorno, la torre sale con diez plantas o más (u oficinas desde seis) y la casa patio con el estilo «casa patio».
- En el taller, cada lugar tiene ya ocho edificios: `archisim mundo out/`. Las fotos salen en una segunda hoja por lugar (`NN-<lugar>-mas.png`).

**Qué debe probar Antonio**
1. Ejecuta `cargo run --release -p archisim-cli -- mundo out/ nueva_york china andalucia magreb` y mira las torres, los patios y las hileras de cada lugar.
2. Dime si la torre de Andalucía (de viviendas, 12 plantas) te parece bien o si la quieres de otra manera, por ejemplo como las torres de la costa.

---

## 2026-11-04 (96) · Taller de edificios, tanda 7: los edificios del entorno, con la piel de su lugar

Misma rama `bloque/taller-edificios` y mismo pull request (#160). **Formato `.archisim` versión 75** (numerado 72 antes de unir #158 y #159). El IFC guarda el lugar en el pset del edificio del entorno.

**Hecho**
- Un edificio del entorno (U6) puede hacerse como uno de los del mundo: su planta tal cual, con sus medianeras ciegas y sus fachadas a la calle, en la tipología y la piel de su lugar. Se guarda en el `dress` (`world`: lugar, tipología y variante).
- **Al traer el entorno** (Catastro, OpenStreetMap, LiDAR), cada edificio vestido toma:
  - la tipología: entre medianeras si tiene medianeras, aislada si es chalet o pareada, bloque si es exento de más de dos plantas. Oficinas, naves y equipamientos siguen como estaban, hasta que tengan tipología propia;
  - la piel del lugar por la georreferencia del proyecto: el Catastro de Huelva o Sevilla da Andalucía, uno de París da París…;
  - la variante por su número, así que la calle no sale repetida.
- **A mano**, en Propiedades → «Edificio del entorno» → «Edificio del mundo»: el interruptor, «Lugar» (los 24), «Tipología» y «Variante». Con varios seleccionados, cada uno conserva su variante.
- **De lejos**, la versión ligera, con el mismo límite de siempre (más de 150 edificios: completos solo cerca).
- **Pruebas:**
  - una fila de casas de París sale con su mansarda de zinc, sin vidrio en las medianeras y más ligera de lejos;
  - el lugar sale de la latitud y la longitud en 31 ciudades;
  - el `dress` del mundo se guarda en el `.archisim` y en el texto del IFC.
- Probado con el pueblo de ensayo del Catastro: 64 edificios con la piel de Andalucía. El IFC valida y, al importarlo, los edificios conservan su lugar.

**Qué debe probar Antonio**
1. Archivo → Traer el entorno, con un sitio cualquiera. Los edificios deben salir con la piel del lugar, y el aviso dice cuántos y de dónde.
2. Selecciona uno y, en Propiedades, cambia «Lugar», «Tipología» y «Variante». Selecciona varios y cámbiales el lugar a la vez.

---

## 2026-11-04 (95) · Taller de edificios: plantas poligonales y versión ligera

Misma rama `bloque/taller-edificios` y mismo pull request (#160). Sin cambios de formato ni de IFC.

**Hecho**
- Los edificios del mundo se levantan sobre cualquier planta, no solo rectángulos (`world::plan`). Cada lado del polígono es:
  - la fachada a la calle;
  - una trasera vestida;
  - un lado libre con ventanas;
  - la trasera de una casa de calle;
  - o una medianera ciega.
- El núcleo rellena el polígono, y la cubierta es plana sobre todo él o inclinada sobre los rectángulos que lo forman: una L son dos cubiertas que se cruzan, como se construye. Contra una medianera larga, la cubierta es a un agua. Las tres tipologías de la tanda 6 ya van por este camino.
- La versión ligera, para verlos de lejos (`lod`):
  - es la misma silueta y los mismos colores;
  - las ventanas son vidrio sobre su marco, y las barandillas, una chapa;
  - las tejas son el faldón;
  - no lleva ménsulas, lamas, cuarterones ni lo que se cuelga.
  - Pesa entre la mitad y la cuarta parte.
- La familia «Muestra de planta del mundo» pone las tres tipologías sobre tres plantas: una L en esquina, una esquina achaflanada y un solar en ángulo, completas y ligeras. Las fotos salen con `world_plan_pictures`.
- Prueba nueva: las tres plantas en los 24 lugares y las tres tipologías, completas y ligeras, se construyen con todos sus materiales y nada en el aire, y la ligera pesa como mucho el 60 %.

**Qué debe probar Antonio**
- Coloca un objeto «Muestra de planta del mundo» y cambia «Planta», «Tipología», «Lugar» y «Versión».

---

## 2026-11-04 (94) · Taller de edificios, tanda 6: pieles por lugar

Misma rama `bloque/taller-edificios` y mismo pull request (#160). Sin cambios de formato ni de IFC.

**Hecho**
- Las pieles por lugar que pidió Antonio. Son tres tipologías que se visten con la piel de 24 lugares:
  - casa entre medianeras, bloque exento y vivienda aislada en su parcela;
  - lugares de España, la Península, Europa, América, Asia y otros, incluidos los cuatro que propuse: Grecia, Magreb, Europa del Este y trópico.
- Cada piel lleva:
  - sus colores y piedras;
  - sus ventanas y lo que las cierra;
  - sus balcones: galerías, miradores, escaleras de incendios, verandas, celosías, jaulas, terrazas acristaladas;
  - su planta baja: comercio, escalinata, soportales, garaje, celosía de machiya, pilotis;
  - su cornisa y su cubierta: mansarda con buhardillas, hastial escalonado o de campana, oriental, teja curva, pizarra, chapa;
  - lo que se cuelga en fachadas y azoteas.
  - Cada edificio elige sus colores por su variante, así que una calle no sale repetida.
- Los parámetros «Lugar» y «Variante» en las tres recetas (`edificio_mundo_*.asfam`). Esto es lo que usará la tanda 7 para asignar la piel por la georreferencia.
- Prueba nueva: las tres tipologías en los 24 lugares se construyen, con todos sus materiales y nada en el aire. `archisim mundo out/` las pone en filas; las fotos salen con `world_pictures`.
- Materiales nuevos en la paleta: estucos de colores, piedra parda, ladrillos pardo, gris y de Londres, tablas, madera de Falun, tejas plana, negra, gris y vidriada, tejuela asfáltica, chapa roja y lacados.

**Pendiente**
- La opinión de Antonio, lugar por lugar.
- Tanda 7: asignación automática por la georreferencia, el uso del Catastro y las etiquetas de OSM.
- El IFC de los 120 edificios juntos pesa 190 MB. Para la tanda 7 habrá que usar la versión ligera de lejos.

**Qué debe probar Antonio**
1. Ejecuta `cargo run --release -p archisim-cli -- mundo out/ andalucia paris reino_unido japon` y abre `out/mundo.archisim`: hay una fila por lugar.
2. En una de las casas, cambia «Lugar» y «Variante» en el tipo y mira que se viste de otro sitio.
3. Dime qué lugar no se reconoce y qué detalle le falta.

---

## 2026-11-03 (93) · Taller de edificios, tanda 5: ciudad y comercio

Misma rama `bloque/taller-edificios` y mismo pull request (#160). Sin cambios de formato ni de IFC.

**Hecho**
- Siete edificios más (diez en la calle, porque el comercio sale en sus cuatro clases):
  - **torre de oficinas**: muro cortina con montantes y antepechos opacos, planta baja retranqueada con pilares, marquesina, plaza con árboles y bancos, celosía de instalaciones en la cubierta;
  - **oficinas de los 70**: antepechos prefabricados, parasoles verticales, carpintería de bronce con cortinas, pilotis y planta baja de granito, núcleo de escalera sobre la cubierta;
  - **parque empresarial**: ventanas corridas con parasol, cuerpo de vidrio del vestíbulo, marquesina, aparcamiento con pérgolas y coches;
  - **cafetería de esquina**: toldos a rayas, terraza con mesas, sillas y sombrillas, viviendas encima con balcones;
  - **comercio con viviendas**: farmacia con su cruz, banco con cajero, panadería con toldo o tienda de moda; parámetro «Fachada» con ladrillo, almagra, crema o cal (por defecto, según el comercio);
  - **hotel urbano**: marquesina, banderas, aires acondicionados, terraza con pérgola en la azotea;
  - **supermercado**: panel sándwich, banda con rótulo, porche de entrada, carros, aparcamiento con árboles.
- Piezas comunes nuevas: coche (`offices::car`), terraza de café y muro cortina (`more.rs`).
- La calle del taller tiene ya 37 edificios.
- Acordado con Antonio el plan de las pieles por región (tanda 6) y su asignación automática al traer el entorno (tanda 7), en `docs/EDIFICIOS_TALLER.md` §3.

**Pendiente**
- La opinión de Antonio sobre la tanda 5.
- Tanda 6: pieles por región.

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- edificios out/` y abre `out/edificios.archisim`. Los nuevos son los diez últimos de la calle.
2. En el comercio, cambia «Comercio» y «Fachada» en el tipo y mira que cambian el bajo y el color.
3. Dime si las oficinas y el hotel se leen como de una ciudad española o si les falta algo.

---

## 2026-11-03 (92) · Taller de edificios, tanda 4: regiones de España

Misma rama `bloque/taller-edificios` y mismo pull request (#160). Sin cambios de formato ni de IFC. Antonio pidió la tanda 4 antes de integrar nada.

**Hecho**
- Seis edificios más, con sus recetas del taller:
  - **casa castellana con soportales**: columnas de piedra con zapatas y carrera, comercios detrás, balcón corrido de madera, revoco almagra, alero sobre canecillos;
  - **caserío vasco**: hastial a la fachada con entramado de madera, portalón en arco de piedra, balcón de madera, contraventanas, leña y manzano;
  - **casa con galería gallega**: granito abajo y en pilastras, galerías de madera blanca y cristales pequeños en todas las plantas;
  - **masía catalana basilical**: cuerpo central alto con hastial y laterales a un agua, portal de dovelas, las tres arcadas de la buhardilla, reloj de sol, era y cipreses;
  - **casa canaria**: cantería oscura, guillotinas con postigos, balcón canario con tejadillo, cuatro aguas, palmera y drago;
  - **casa payesa ibicenca**: cubos blancos, terrados de borde redondeado, porche de sabina con cañizo, escalera exterior, chimenea con sombrerete, piedra seca.
- Piezas comunes nuevas: balcón corrido de madera con balaustres torneados y entramado de madera (`more.rs`); las contraventanas del chalet, ahora compartidas.
- La calle del taller tiene ya 27 edificios.

**Pendiente**
- La opinión de Antonio sobre la tanda 4.
- La integración en U6/U7: elegir el modelo del taller por estilo, por región y por la planta de cada masa.
- Las regiones que faltan (§3 de `docs/EDIFICIOS_TALLER.md`).

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- edificios out/` y abre `out/edificios.archisim`. Los seis nuevos están al final de la calle.
2. Mira si cada uno se reconoce de su región y qué detalle le falta.

---

## 2026-11-03 (91) · Taller de edificios, tanda 3: usos singulares

Misma rama `bloque/taller-edificios` y mismo pull request (#160). Sin cambios de formato ni de IFC. Antonio vio la tanda 2 («maravilloso») y pidió la 3.

**Hecho**
- Seis edificios más, con sus recetas del taller:
  - **mercado de abastos** regionalista: ladrillo, arcos con abanicos, linterna de lamas, frontón escalonado con reloj y azulejos, puestos de fruta;
  - **iglesia parroquial**: nave con contrafuertes, ábside, portada con hornacina y óculo, torre con campanas y chapitel de azulejo, plaza con naranjos;
  - **plaza de toros**: fachada poligonal con pilastras de albero, ruedo con rayas, barrera, callejón, tendidos y galería cubierta, puerta grande con banderas;
  - **colegio público**: aulario de ladrillo, porche, gimnasio, patio con pista de baloncesto, columpio y tobogán (los del taller de parques), valla con cancela;
  - **centro de salud**: bandas de ventanas, lamas, vestíbulo de vidrio, marquesina con cruz verde, rampa, porche de ambulancias;
  - **gasolinera** sin marca: marquesina, surtidores, tienda, monolito de precios, lavado.
- Piezas comunes nuevas: mástil con bandera y campana (`more.rs`). Las piezas de un anillo de la plaza se hacen por sectores.
- La calle del taller tiene ya 21 edificios.

**Pendiente**
- La opinión de Antonio sobre la tanda 3.
- La plaza de toros (95.000 triángulos) y el corral (124.000) son los más pesados.
- Siguientes: regiones de España (tanda 4) e integración en U6/U7 de lo aprobado.

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- edificios out/` y abre `out/edificios.archisim` en 3D. Los seis nuevos están al final de la calle.
2. Mira:
   - las proporciones de la torre y del chapitel;
   - los tendidos y la galería de la plaza;
   - si el colegio y el centro de salud se reconocen como los de la Junta.

---

## 2026-11-03 (90) · Taller de edificios, tanda 2: corral, cortijo, colonización, chalet de los 80, pareadas y nave

Misma rama `bloque/taller-edificios` y mismo pull request (#160). Sin cambios de formato ni de IFC. Antonio vio la tanda 1 («un salto de calidad con creces») y pidió seguir.

**Hecho**
- Seis edificios más en `archisim_props::fine::buildings`, con sus recetas del taller (`edificio_corral`, `_cortijo`, `_colonizacion`, `_chalet80`, `_pareadas`, `_nave`):
  - **corral de vecinos**: patio, galería, zaguán con cancela, escalera, ropa tendida, naranjo y pila;
  - **cortijo**: casa al fondo, naves, torre de contrapeso, portada con espadaña y campana, pozo, abrevadero, olivos y palmera;
  - **viviendas de colonización**: piezas alta y baja con cubiertas a un agua opuestas, celosía, chimenea, corral con portón;
  - **chalet de los 80**: porche de arcos con terraza, mallorquinas, cuatro aguas, garaje, jardín con murete, palmera y piscina;
  - **pareadas**: cubierta común a cuatro aguas, porches, miradores, setos;
  - **nave de polígono**: bloque y panel, rótulo, seccional, muelle, oficinas, lucernarios, valla.
- Piezas nuevas para el taller (`more.rs`): cubiertas a un agua y a cuatro aguas con sus hiladas de teja, chapiteles, placas inclinadas, tapias con albardilla, palmeras, árboles frutales, pozo y abrevadero.
- La calle del taller tiene ya quince edificios; enfrente, los de hoy (casa patio, chalet, pareada, nave).
- La prueba del taller comprueba que cada pieza de cada modelo tiene su material en la receta.
- `ARCHISIM_EDIFICIOS_CAMARA` cambia el punto de vista de las fotos.
- Paleta: bloque de hormigón, panel sándwich gris, policarbonato.

**Pendiente**
- La opinión de Antonio sobre la tanda 2.
- El corral es el más pesado (unos 124.000 triángulos): si se usa mucho, habrá que aligerar sus puertas en la versión de lejos.
- Tanda 3: usos singulares (mercado, iglesia, plaza de toros, colegio, centro de salud, gasolinera).

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- edificios out/` y abre `out/edificios.archisim` en 3D.
2. Los nuevos están al final de la calle.
3. Fíjate en:
   - la escala del patio del corral y de su galería;
   - la torre y la espadaña del cortijo;
   - las alturas de las piezas de colonización;
   - si al chalet le falta algo típico de los 80.

---

## 2026-11-03 (89) · Taller de edificios, tanda 1: seis edificios españoles al nivel de los muebles

Rama `bloque/taller-edificios`, con pull request. Sin cambios de formato ni de IFC. Las piezas nuevas son recetas del taller (`archisim-library/taller/edificio_*.asfam`), así que no entran en la biblioteca hasta que Antonio las apruebe. Diseño y catálogo completo en `docs/EDIFICIOS_TALLER.md`.

**Hecho**
- Seis edificios nuevos, cada uno con sus tamaños, plantas y materiales por pieza:
  - casa de pueblo andaluza;
  - casa señorial del casco con torre mirador;
  - edificio de ensanche;
  - bloque de los 60–70;
  - torre de apartamentos de costa;
  - hilera de adosados de promotora.
- Están hechos como los muebles (`archisim_props::fine::buildings`), con las mismas líneas y la misma paleta:
  - muros perforados con los huecos en su mocheta;
  - la carpintería retranqueada;
  - persianas a distintas alturas, visillos, rejas voladas, cierros, balcones de forja con ménsulas, alicantinas, miradores;
  - toldos a rayas, aires acondicionados, ropa tendida, macetas, faroles;
  - cubiertas de teja canal a canal, azoteas con pretil, depósitos, antenas y placas.
- `archisim edificios out/`: una calle con los nuevos frente a los de hoy (U6) del mismo tipo.
- Fotos con `building_pictures` (`ARCHISIM_EDIFICIOS_OUT`).
- Paleta: once materiales nuevos (lacado verde carruaje, lonas, aluminios, interior en sombra, monocapa crema…).

**Pendiente**
- La opinión de Antonio sobre la tanda 1.
- Después, integrarlos en U6/U7: que una masa vestida use estos modelos a su tamaño.
- Siguientes tandas en `docs/EDIFICIOS_TALLER.md` §3.
- En las fotos del estudio, las sombras de los edificios largos se veían mal; las fotos del taller de edificios usan la sombra como la Maqueta (`building_picture`).
- El IFC de `edificios.ifc` valida sin errores salvo el aviso de «no hay muros», que es lo esperado en un proyecto solo de objetos.

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- edificios out/` y abre `out/edificios.archisim` en 3D (o mira las fotos que van en la conversación).
2. Calle abajo, compara cada edificio nuevo con el de hoy que tiene enfrente.
3. Fíjate en:
   - proporciones y alturas de planta;
   - colores por defecto;
   - lo que falta o sobra en cada tipo;
   - si el «aire español» se reconoce.
## 2026-11-03 (91) · Normas por vista, cajetines por plano, plano de carpinterías y borrar vistas

Rama `bloque/normas-por-vista` (sale de `bloque/interfaz-v5`), con pull request. Formato `.archisim` versión 74.

Antonio no encontraba las Normas gráficas y pidió:
- que las normas y sus colores se elijan **por vista**, como Bosque o Terracota, afectando a líneas, textos y muros;
- **cajetines por plano**, personalizables y propios;
- que un plano de Arquitectura **oculte las instalaciones**, con su esquema de color (grises, pasteles, acento rojo en líneas y textos como 30X40);
- que el **plano de carpinterías** lleve sus alzados;
- poder **borrar** planos de presentación, secciones y alzados.

**Hecho**
- **Esquemas por vista.**
  - Los estilos de presentación pueden llevar sus **grosores y textos** (del proyecto, Clásica, Hilo, Faro o retocados) y un **color de acento** con las categorías que resalta (cotas, etiquetas, locales, cotas de nivel, marcas, ejes).
  - Hilo y Faro son ahora estilos que se eligen por vista. Hay «Hilo · rayado», «· macizado negro», «· macizado blanco» y «· color», y «Faro», «Faro · gris claro» y «Faro · blanco y negro».
  - En Normas gráficas queda la norma por defecto del proyecto (la de las vistas sin estilo).
  - Normas gráficas, Cajetines y Estilos de presentación están ahora en el menú **Vista**.
- **Disciplina de la vista.** En Propiedades → Presentación, junto al Estilo:
  - Arquitectura deja fuera las instalaciones;
  - Estructura e Instalaciones dejan fuera la urbanización y lo demás en gris;
  - Urbanización deja fuera instalaciones y estructura.

  Hay plantillas de vista con esos nombres.
- **Secciones y alzados** guardan su estilo, su disciplina y su plantilla (antes solo lo tenía la pestaña). Al colocar una vista en un plano, toma el estilo de su planta o sección.
- **Planos.** Cada uno elige su **Cajetín**, su **Disciplina** (para sus vistas que no tienen) y «Estilo en sus vistas» (todas con el del plano).
- **Cajetines** (Vista → Cajetines…, o el lápiz junto al cajetín en el plano):
  - el proyecto guarda Clásico, Hilo, Faro y los propios;
  - de cada uno se cambia composición, ancho, color, estudio, **logotipo PNG**, monograma, sello y las **filas de datos** (rótulo y qué muestran, también textos propios);
  - se ve una vista previa de la esquina de un A3;
  - uno es el de por defecto.

  El PDF lleva ahora las imágenes PNG (antes se perdían).
- **Plano de carpinterías** (navegador → Planos → «+ Plano de carpinterías»):
  - planos A3 de verdad, con cada tipo de puerta y ventana como una vista: alzado desde fuera con ancho y alto, sección y datos (tipo, medidas, apertura, carpintería, antepecho, unidades, situación);
  - en dos columnas y a una escala por plano (1:50 si caben);
  - siguen al modelo, se mueven y se borran como las demás vistas;
  - la demo lo trae (C-01 y C-02).
- **Borrar y renombrar** secciones, alzados, vistas de dibujo y planos (también los de presentación) con el clic derecho en el navegador. Al borrar una sección o vista de dibujo, se va también de los planos.

**Pendiente**
- Arrastrar un tipo de puerta o ventana suelto del navegador a un plano.
- En secciones y alzados, el color de acento aún no resalta las cotas (sus anotaciones no van por categorías).

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- demo out/` y abrir `out/demo-planos.pdf`: los planos C-01 y C-02 de carpinterías.
2. Abrir `out/demo.archisim`. En una planta, Propiedades → Presentación:
   - Estilo «Faro»: grises con cotas y locales en rojo, corte más grueso;
   - «Hilo · color»: líneas finas y tonos pastel;
   - Disciplina «Arquitectura»: desaparecen las instalaciones.
3. Abrir un alzado y cambiarle el Estilo: se queda guardado al cerrar y abrir.
4. Abrir el plano A-01, Propiedades → Cajetín «Faro», y luego el lápiz:
   - hacer uno propio con «Nuevo a partir de este»;
   - cambiar el color, poner un logotipo PNG y una fila «COLEGIADO»;
   - exportar el PDF.
5. En el navegador, clic derecho sobre un alzado, una sección o un plano: Renombrar y Borrar.

---

## 2026-11-03 (90) · Maqueta más limpia, aspectos del 3D que se notan, normas gráficas Hilo y Faro, sin «AD5»

Misma rama `bloque/interfaz-v5` (pull request #158). Formato `.archisim` versión 73 (cajetín y color de acento de las normas gráficas).

Antonio pidió, con una captura y dos guías de plantillas de Revit:
- que la ficha del objeto de la Maqueta no tape el carril ni el catálogo;
- que el aviso negro de la cámara salga solo al cambiar de modo;
- entender los aspectos del 3D y tener un alámbrico, porque Sombreado, Texturas y Realista no cambiaban nada;
- adoptar el estilo de esas dos plantillas con otros nombres;
- quitar las referencias a AD5 que verá gente de fuera.

**Hecho**
- **Ficha del objeto** (Maqueta): va dentro de la vista 3D, abajo a la izquierda, y se ajusta a su ancho.
- **Aviso de la cámara**: sale al cambiar de modo de cámara, unos 6 segundos, y se desvanece.
- **Aspecto del 3D**: seis botones, cada uno con su explicación al pasar el ratón:
  - **Alámbrico**: solo las aristas de todo, se ve a través;
  - **Líneas ocultas**: blanco con aristas, lo de detrás queda tapado (lo que antes se llamaba así);
  - **Colores planos**: cada material en su color, sin luz ni texturas (lo que antes se llamaba «Aristas»);
  - **Sombreado**, **Texturas** y **Realista**.

  El fallo: los tres últimos cambiaban un ajuste que solo se leía al abrir el programa. Ahora cambian de verdad, y el aspecto elegido se guarda en las preferencias.
- **Normas gráficas del estudio.** En Normas gráficas, «Norma del estudio» con tres botones. La Clásica sigue siendo la de siempre y la de los proyectos nuevos.
  - **Hilo** (de la primera guía): líneas muy finas (corte 0,35, vista 0,13, cotas 0,09), letra de 2 mm.
    - Cajetín «Hilo»: una columna estrecha abajo a la derecha, con monograma, filas con rótulos grises y el número de plano grande.
    - Títulos de vista en mayúsculas con raya fina y escala en gris.
    - Estilos de presentación «Hilo · rayado», «Hilo · macizado negro», «Hilo · macizado blanco» y «Hilo · color» (tonos pastel), con sus cuatro plantillas de vista.
  - **Faro** (de la segunda guía): líneas más gruesas (corte 0,6), letra de 2,5 mm y un color de acento rojo.
    - Cajetín «Faro»: una franja a toda la altura del plano a la derecha, con el nombre del estudio de pie, datos del proyecto, tabla de revisiones, sello «NO VÁLIDO PARA OBRA» mientras la fase no sea de ejecución, y número grande.
    - Títulos de vista con número en un círculo.
    - Estilos «Faro» y «Faro · gris claro», y la plantilla «Faro · planta» con las cotas, etiquetas y locales en el color de acento.
  - El cajetín y el color de acento se pueden cambiar también por separado.
- **Sin «AD5»** en lo que ve el usuario:
  - el estilo y la plantilla «AD5» se llaman **«Blanco y negro»**;
  - los grupos de parámetros se llaman `Proyecto_Datos`, `Proyecto_Acabados` y `Proyecto_Mediciones`;
  - los cuatro dibujos de árbol se llaman «dibujo: círculos», «dibujo: racimos», «dibujo: estrella» y «dibujo: copa»;
  - la empresa del instalador y la organización del IFC se llaman «ArchiSim».

  Los proyectos antiguos se siguen abriendo con sus nombres de antes.

**Pendiente**
- Decidir si una de las normas nuevas debe ser la de los proyectos nuevos.
- En la demo, la tabla de superficies del plano cae sobre la franja del cajetín Faro (por dónde la coloca la demo, no por el cajetín).

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim`, F4 para la Maqueta, seleccionar un mueble: la ficha queda dentro del 3D. El aviso de la cámara se va solo.
2. En la vista 3D, los seis botones de Aspecto: Alámbrico deja ver a través; Sombreado, Texturas y Realista se distinguen.
3. Normas gráficas → Norma del estudio → Hilo (o Faro), y abrir un plano: cajetín, plumillas y títulos de vista. En una planta, plantilla de vista «Faro · planta» o «Hilo · planta …».
4. Comprobar que no queda «AD5» en estilos, plantillas, parámetros ni dibujos de árbol.

---

## 2026-11-03 (89) · Árboles de cerca, edificios del entorno, Maqueta con las mismas barras (V5) y Presentación completa (V6)

Rama `bloque/interfaz-v5`, con pull request. Formato `.archisim` versión 72 (cámaras guardadas).

Antonio aprobó V1 a V4 de la interfaz y pidió:
- mejorar los árboles vistos de cerca y los edificios del entorno;
- seguir con lo pendiente desde V5.

**Hecho**
- **Árboles de cerca.**
  - Antes, cada mata de hojas tenía un núcleo de 20 caras que se veía como un hexágono oscuro, con las hojas sueltas a su alrededor.
  - Ahora las matas se funden por celdas en unos pocos **cogollos redondos** (80 caras, sombreado suave), con las hojas pegadas a su superficie. La copa se lee como los árboles estilizados de la gama: abombada, con hojas que rompen el contorno.
  - Con muchas plantas en el proyecto, todas bajaban de detalle, también las de delante. Ahora **las 12 plantas más cercanas al origen** (a menos de 60 m) se dibujan con todas sus hojas de cerca, y con la versión del proyecto de lejos.
- **Edificios del entorno.** Los zócalos, impostas y cornisas de piedra ya no llevan la mampostería, que en una banda estrecha parecía un enlosado: llevan **sillería**. Las cubiertas planas llevan **grava**. Afecta a los edificios que se traen o se ponen a partir de ahora; los materiales que ya están en un proyecto no cambian.
- **V5 · Maqueta con las mismas barras.**
  - Arriba, la barra del proyecto con Entregar; abajo, Vista · Anotar · Ayudas, como en Técnica. Los muros recortados se eligen en la lista de abajo, con lo que muestran los cortes.
  - El **carril** son las estancias, cada una con su dibujo:
    - Construir (en el color de Arquitectura);
    - Salón, Comedor, Cocina, Baño, Dormitorio, Despacho, Decoración, Deporte, Hostelería y comercio, Diseño y Otros (en el de Presentación);
    - Exterior (en el de Urbanismo).
  - La **columna** es el catálogo de la estancia: colección, temas en pastillas (en Construir y Exterior), clases (Bajos, Altos…) y tarjetas de dos en dos.
  - Sobre el 3D, una fila con la planta (▼ ▲), Cuadrícula, Imagen, Luz y Encuadrar.
- **V4, segunda vuelta.**
  - Tarjetas de medidas también en:
    - pilares (ancho, fondo, altura);
    - vigas (longitud, canto, ancho);
    - cubiertas (espesor, alero, desfase);
    - escaleras (altura, ancho, huella);
    - barandillas (longitud, altura, desfase).
  - Bajo el tipo de cualquier elemento, **«Parecidos»**: cuatro tipos de su carpeta, o los de al lado en la lista, con su dibujo, para cambiar con un clic.
- **V6 · Presentación.**
  - **Cámara** guarda el punto de vista del 3D. Las cámaras salen en el navegador, en «Cámaras»: un clic vuelve a mirar desde ella; con clic derecho se renombra, se actualiza con la vista o se borra.
  - **Recorrido** pone los ojos a 1,60 m sobre la planta activa, donde miraba la vista:
    - W A S D andan a paso de persona y Mayús corre;
    - el botón derecho mira alrededor;
    - Cámara guarda el punto de vista;
    - Esc vuelve a la vista de antes.
  - **Sol** abre su panel:
    - el recorrido del sol en planta para verano, equinoccio e invierno, con el norte del proyecto;
    - el sol de ahora;
    - día y hora solar con deslizadores (se apunta al soltar);
    - botones para los tres días, la altura y el rumbo del sol, y la latitud.
  - **Aspecto** del 3D: además de Sombreado, Texturas y Realista, **Aristas** (caras en su color pálido y plano, todas las aristas en tinta) y **Líneas ocultas** (papel blanco y las aristas que se ven).
- Pruebas nuevas:
  - `maquette_has_the_same_bars_and_rooms_in_the_rail`;
  - `saved_cameras_and_the_walk`;
  - cámaras guardadas y leídas en `archisim-core` y `archisim-file`;
  - fotos de los aspectos con `ARCHISIM_VISTAS_ESTILO=aristas|ocultas` en `project_pictures`.

**Pendiente**
- Grabar el recorrido como vídeo y poner las cámaras en las láminas de presentación.
- Tarjetas de medidas de objetos, zapatas, muros cortina y terreno.
- Pasar los edificios del entorno ya traídos a la piedra y la grava nuevas (por ahora, solo los nuevos).

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- demo out/` y `cargo run --release -p archisim-app -- out/demo.archisim`.
2. **Árboles:**
   - En la vista 3D, acércate a los árboles de la demo: copas abombadas con hojas, sin hexágonos.
   - Con `archisim vivero out/` y `out/vivero.archisim`, mira de cerca el pino piñonero y el olivo, que están junto al origen.
3. **Entorno:** con `archisim entorno out/`, mira las cornisas y zócalos de piedra y las cubiertas planas.
4. **Maqueta (Técnica · Maqueta, arriba a la derecha):**
   - pasa por las estancias del carril y mira las tarjetas de la columna;
   - Entregar arriba, y Vista · Anotar · Ayudas abajo;
   - la fila de planta, cuadrícula, imagen y luz sobre el 3D.
5. **Presentación (carril, pantalla con gráfica):**
   - en la vista 3D pulsa Cámara: sale en el navegador, en «Cámaras»; gira la vista y pincha la cámara;
   - pulsa Recorrido y anda por la casa con W A S D y el botón derecho; Esc;
   - pulsa Sol y mueve día y hora: las sombras cambian al soltar.
6. **Aspecto** (arriba a la izquierda del 3D): Aristas y Líneas ocultas.
7. Selecciona un pilar, una viga, una cubierta y una escalera: las tarjetas de medidas y los «Parecidos» bajo el tipo.
## 2026-11-06 (91) · Modo boceto con velo, Elegir línea y Propiedades más cortas

Rama `bloque/cinta` (el mismo pull request #162). Pedido de Antonio tras probar la cinta: «Elegir línea como en Revit»; «al editar un contorno, todo lo demás en transparencia»; y Propiedades: visibilidad repetida, Planta abajo, usos de los locales ocupando mucho, el tipo ocupando la pantalla, desfase y cara superior del forjado repetidos.

**Hecho** (detalle en `docs/INTERFAZ.md` §13.3 y §13.4)
- **Velo** en modo boceto: lo demás detrás de un velo blanco; las líneas del boceto, encima y más gruesas.
- **Elegir línea** en el Dibujar del boceto: copia una línea del dibujo o una cara o borde de muro, forjado, cubierta, pilar, viga, zapata, eje o plano de referencia. La Elegir línea de las herramientas también coge ya esas caras y bordes.
- Propiedades de la vista: **Planta arriba**, sin la tarjeta repetida; **Representación** en una tarjeta (plantilla, presentación, detalle, atenuación, Visibilidad y gráficos, Normas gráficas); las categorías y las capas 2D, solo en Visibilidad y gráficos; **Usos de los locales** en la herramienta Local.
- Elementos: **tarjeta del tipo compacta** (dibujo pequeño, grande al pasar el ratón); sin repetir las medidas de las tarjetas (en el forjado, una sola **Cara superior**); grupos largos plegados; en el muro, Restricciones y Construcción primero.
- Pruebas: Elegir línea copia la cara de un muro al boceto y Esc la deja.

**Pendiente**
- **Propuesta para decidir** (§13.5): ordenar Visibilidad y gráficos, plantillas, estilos de presentación y normas gráficas en tres niveles (proyecto, plantilla, vista), con un solo diálogo «Representación».
- «Lo de aprecidos» se interpretó como la tarjeta grande del tipo; confirmar con Antonio.

**Qué debe probar Antonio**
1. Recompila y abre: `cargo run --release -p archisim-app -- out/demo.archisim`.
2. Sin nada elegido: Planta arriba; Representación con sus botones; ¿echas algo en falta?
3. Elige un muro, un forjado y una ventana: ¿se edita ya sin desplazar? En el forjado, una sola Cara superior.
4. Forjado → **Editar contorno**: el resto se ve velado. Pulsa **Elegir línea** (Dibujar) y clic en la cara de un muro: aparece como línea del boceto. Esc para dejar de elegir.
5. Herramienta Local: Usos de los locales al final, plegado.

---

## 2026-11-06 (90) · La cinta con color

Rama `bloque/cinta` (el mismo pull request #162). Pedido de Antonio al ver la cinta: «a veces no se distinguen bien los iconos; hasta Aceptar y Cancelar de Editar contorno parecen ocultos al estar todo en negro», y «la flecha de Modificar ya está en el carril de la izquierda».

**Hecho**
- Cada dibujo de la cinta lleva el color de su familia de órdenes, como los iconos de Revit (tabla en `docs/INTERFAZ.md` §13.1): mover y copiar en azul, caras y desfase en violeta, recortar y alargar en verde agua, borrar en rojo, portapapeles en ámbar, crear similar en verde… Los grupos de lo que hay en la mano, en el color de la disciplina.
- **Aceptar** en verde y **Cancelar** en rojo, cada uno sobre un fondo suave de su color.
- Lo que no vale ahora queda en gris: el color dice también qué se puede usar.
- En el tema oscuro, los mismos colores más claros.
- Fuera el botón grande **Modificar** de Seleccionar: la flecha ya está arriba del todo en el carril (Esc hace lo mismo). Seleccionar se queda con Los de su tipo y Todo.
- Pruebas: todos los botones tienen color; Aceptar y Cancelar, distintos; Modificar ya no está en la cinta.

**Qué debe probar Antonio**
1. Recompila y abre: `cargo run --release -p archisim-app -- out/demo.archisim`.
2. Con un muro elegido: ¿se distinguen ahora las órdenes de Modificar por familias? ¿Algún color chilla o se confunde con otro?
3. Elige un forjado → **Editar contorno**: ¿se ven ya bien ✓ y ✗?
4. Prueba también el tema oscuro (botón de media luna arriba).

---

## 2026-11-06 (89) · La cinta al estilo Revit

Rama `bloque/cinta`, con pull request. Sin cambios de formato ni de IFC. Pedido por Antonio con cinco capturas de la pestaña *Modificar* de Revit: «nuestra barra superior es inferior a la de Revit y, cuando hay demasiados elementos, los últimos son difíciles de ver». Diseño en `docs/INTERFAZ.md` §13.

**Hecho**
- **La cinta** sustituye a la barra contextual de una fila, en el mismo sitio bajo las pestañas.
  - Grupos con su nombre debajo: **Seleccionar · Portapapeles · Geometría · Modificar · Vista · Medir · Crear**, siempre los mismos y en el mismo orden.
  - Botones grandes para lo principal (Modificar, Pegar, Crear similar, Editar contorno, Aceptar y Cancelar) y pequeños apilados de tres en tres: las 17 órdenes de Modificar caben en seis columnas.
  - Detrás, en el color de la disciplina, los grupos de lo que hay en la mano: **Dibujar** (galería de formas), **Colocación** (puertas y ventanas), **Buhardillas**, las maneras de la cota, la cimentación y el pincel; el grupo de lo seleccionado (Editar contorno, **Editar perfil** del muro, dividir sus caras, agrupar el dibujo 2D); y el **modo boceto** con **Modo** (✓ Aceptar, ✗ Cancelar) y Dibujar, con las órdenes del boceto en el grupo Modificar. El cartel flotante del boceto sobre la planta desaparece.
  - **Cuando no cabe**, como en Revit: primero los grupos menos usados pierden los nombres de sus botones, después se pliegan en un botón con su nombre que los abre debajo. Los de lo que hay en la mano son los últimos. Nada se corta.
  - **Recoger la cinta** (flecha al final de la barra de opciones): una sola fila con el nombre de cada grupo. Se recuerda en `preferencias.json` (`cinta_recogida`).
  - Nuevos: **Crear similar** (también con **CS**): la herramienta del elemento elegido, con su tipo (muro, forjado, cubierta, puerta, ventana, pilar, viga, barandilla, muro cortina u objeto); **Los de su tipo**, **Todo**, **Pegar**, **Cortar**, **Copiar**, **Igualar propiedades**, **Ocultar**, **Aislar**, **Mostrar todo** y **Borrar** a la vista (antes solo en el clic derecho o con teclas).
- **La barra de opciones**, debajo de la cinta, como la de Revit: «**Modificar | Colocar Muro**» y sus ajustes.
  - Muro: **Altura** (desconectada, planta superior o hasta una planta) con su altura o su desfase, **línea de ubicación**, **Cadena** (sale de la galería y pasa aquí, como en Revit), longitud y ángulo.
  - Pilar: Altura. Vial: línea de ubicación. Puertas y ventanas: distancia o cuántas. Pincel: tamaño y fuerza.
  - Una orden en marcha: lo que pide, sus opciones y Terminar. Modo boceto: qué se edita y qué tienen que cerrar las líneas.
  - Al final, en gris, qué hace ahora un clic.
- Iconos nuevos: pegar, cortar, copiar, igualar, los de su tipo, todo, ocultar, aislar, mostrar todo, aceptar, cancelar, crear similar y borrar.
- Pruebas nuevas: `ribbon_panels_follow_what_is_in_hand` (los grupos con nada, con el muro, con una ventana y con un muro elegido; Cadena; Crear similar; Mover encendido mientras corre; la cinta recogida), `sketch_in_the_ribbon` y las de la colocación en columnas de tres y los nombres en dos líneas.
- Revisado en la ventana real (Xvfb, 1440 × 900, centro de unos 730 px): sin nada, con el muro, con un forjado elegido, en modo boceto y recogida con un grupo abierto.

**Pendiente**
- Las caras «de arriba» y «de abajo» de un forjado tienen el mismo dibujo; sin sitio para los nombres se distinguen solo por la nota.
- Desfase y Radio de la barra de opciones de Revit (dibujar paralelo a los clics y redondear las esquinas de la cadena) piden cambios en la herramienta Muro: para otro bloque si Antonio los quiere.
- La Maqueta sigue con sus barras (V5).

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim` (antes, `cargo run -p archisim-cli -- demo out/`).
2. Sin nada en la mano: ¿están los grupos y el orden que esperas? Pasa el ratón por los botones pequeños de Modificar: cada uno dice su nombre y su tecla.
3. Pulsa **Muro**: a la derecha sale **Dibujar** y abajo «Modificar | Colocar Muro» con **Altura**, la línea de ubicación y **Cadena**. Quita Cadena y dibuja: cada muro va suelto. Cambia la Altura a «Desconectada» y escribe 3,00.
4. Pulsa **Ventana**: grupo **Colocación**.
5. Elige un forjado: grupo **Forjado** con **Editar contorno**. Entra: **Modo** con ✓ y ✗, **Dibujar**, y en **Modificar** las órdenes del boceto. Cancela.
6. Elige un muro y pulsa **Crear similar** (o CS): la herramienta Muro con su tipo.
7. Estrecha la ventana: los grupos pierden los nombres y después se pliegan en un botón que los abre debajo. Con la flecha del final de la barra de opciones, **recoge la cinta** y vuelve a desplegarla.

---

## 2026-11-03 (88) · Interfaz, segunda versión: V1 a V4

Rama `bloque/interfaz-v2`, con pull request. Sin cambios de formato ni de IFC. Diseño en `docs/INTERFAZ.md` §12, decidido con Antonio sobre el prototipo «ArchiSim · interfaz por colores y barras».

**Hecho**
- **V1 · Colores y fichas.**
  - Cada disciplina tiene su color en el carril, la ficha activa, la cabecera de Propiedades y el navegador (tabla en §12.1).
  - Fichas agrupadas, doce como mucho y tres filas siempre. El triángulo de la esquina abre las variantes encima de Propiedades, sin mover nada.
  - Las agrupaciones: Empujar, Dividir y Volumen en Concepto; Escalera con Ascensor; Cimentación con Zapata y Losa; Aparato con Equipos de agua; Mecanismo con Enchufe e Interruptor; Calle, Redes, Entorno (con Traer y Descargar) y Vegetación (con Plantación, Rocas y Vivero) en Urbanismo.
  - Disciplina nueva, **Presentación**: Sol, Estilo, Render, Imagen y Pegatina; Cámara y Recorrido, apagadas hasta su bloque.
  - Análisis gana Presupuesto y Superficies. Documentación gana Vista de dibujo.
  - Cota, Cota de nivel y Texto salen de Documentación: están en Anotar, abajo. N ya no cambia de disciplina. El buscador los sigue encontrando («Barra inferior»).
- **V2 · Barras.**
  - Arriba, el botón **Entregar** sustituye a «Exportar IFC»: modelo (IFC 4.3, IFC4, glTF), planos y documentos (este plano, todos, carpinterías, memoria, superficies, armaduras, BC3) e imágenes (render, imagen 3D). Archivo sigue teniéndolo todo.
  - Abajo, los mismos tramos en todas las vistas: **Vista** · **Anotar** · **Ayudas** · coordenadas. Lo que no vale en una vista se ve apagado.
  - **Guía** nueva en Ayudas: plano de referencia (Q) y, en su flecha, la cinta.
- **V3 · Vista 3D.**
  - **Cubo de vistas** semitransparente, sin recuadro, que gira con la cámara (`app/view_cube`).
    - Sus caras van a la planta y a los alzados, mirados a nivel para que las verticales salgan rectas.
    - Sus esquinas de arriba van a las vistas de esquina.
    - Al pasar el ratón: girar 90° a cada lado e Inicio. N, S, E y O en el suelo.
  - **Aspecto** arriba a la izquierda: Sombreado, Texturas y Realista.
  - **Cámara libre** en Técnica:
    - el derecho gira alrededor de lo que hay bajo el cursor (punto naranja mientras gira);
    - con el derecho apretado, W A S D vuelan y el ratón mira desde donde estás;
    - al soltar, las letras vuelven a ser órdenes.
  - En la **Maqueta**, la cámara no baja de 30° ni sube de 70°.
  - **Navegación** (barra inferior del 3D y Vista → Navegación 3D, guardada en `preferencias.json`):
    - velocidad de paseo, de giro y de la rueda, del 1 al 10;
    - girar alrededor de lo que hay bajo el cursor;
    - no alejarse más allá del modelo (la vista no pasa de tres veces su tamaño);
    - invertir el ratón.
  - Los modos de muros recortados pasan a una lista en la barra, para que los tramos no se salgan.
- **V4 · Propiedades.**
  - La cabecera va en el color de la disciplina de lo seleccionado.
  - Las medidas principales salen como cifras grandes en tarjetas: muro (longitud y altura que se escriben, espesor), puerta y ventana (ancho, alto, antepecho que se escribe) y forjado (canto, desfase).
  - Los grupos de identidad, fases, disciplina y comprobaciones empiezan plegados.
- Pruebas nuevas:
  - `technical_3d_flies_with_the_right_button`: vuelo, letras como órdenes al soltar, la rueda no se aleja;
  - las vistas del cubo;
  - la navegación en las preferencias;
  - lo que está donde.

  Las 360 de la aplicación pasan.
- **Grosores de impresión** (pedido de Antonio, 03/11/2026). «Líneas finas» cambia de nombre y de sentido:
  - Encendido, cada línea sale con su grosor real a la escala de la vista, como se imprime. Vale para planta, sección, alzado, plano y vista de dibujo.
  - Por defecto está **apagado**: todas las líneas a un píxel, para trabajar. Está en la barra inferior, en Propiedades de la vista y en Vista; la tecla TL lo cambia.
  - Sale de la barra del 3D, que va siempre con líneas finas desde la gama estilizada (entrada 86).
  - Los botones − y + del zoom dejan sitio a los tramos: se acerca con la rueda, y la cifra del zoom se sigue viendo.

**Pendiente**
- **V5 · Maqueta con las mismas barras** (catálogo en la columna de fichas, estancias en el carril). Está esperando a que Antonio pruebe V1 a V4, por si cambia algo de las barras.
- **Cámaras guardadas** (ficha Cámara de Presentación) y **Recorrido**.
- Los modos de representación **Aristas** y **Líneas ocultas** necesitan su propio sombreado. De momento hay Sombreado, Texturas y Realista.
- Las tarjetas de medidas, en el resto de elementos (pilares, vigas, cubiertas, escaleras…). La galería de tipos parecidos en tarjetas (hoy es el desplegable con dibujo de siempre).
- La ficha Sol solo lleva a Propiedades › Proyecto.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim` (antes, `cargo run -p archisim-cli -- demo out/`).
2. Pasa por las disciplinas del carril:
   - ¿se distinguen los colores sin chillar, en claro y en oscuro?
   - En Urbanismo pulsa Calle, Redes, Entorno y Vegetación: las variantes salen debajo, encima de Propiedades.
3. Abajo, en planta:
   - Cota y su flecha (cota de nivel, angular…);
   - **Guía** → plano de referencia y, en la flecha, la cinta.
4. Arriba, **Entregar**: ¿falta alguna salida?
5. Vista 3D:
   - pasa el ratón por el cubo y pincha Sur, Este, Planta, una esquina, «‹ 90°» e Inicio;
   - mantén el derecho sobre una esquina de la casa y gira: debe girar alrededor de ella;
   - con el derecho apretado, pulsa W, A, S, D, Q y E; suéltalo y pulsa M: debe salir el muro;
   - en **Navegación**, baja el giro a 3 y la rueda a 3 y comprueba si se controla mejor.
6. Selecciona un muro, una ventana y un forjado: tarjetas de medidas arriba. Escribe una longitud o un antepecho.
7. Planta a 1:50: la vista se abre con líneas finas. Pulsa **Grosores de impresión** abajo y compara con el PDF del plano.

---

## 2026-11-03 (87) · Gama estilizada: roca en estratos continua, tierra arada, huerta y empedrado antiguo

Misma rama `bloque/gama-estilizada` y mismo pull request. Sin cambios de formato.

Antonio probó la gama en el programa y le gustó. Señaló cuatro materiales:
- la roca en estratos se corta en las esquinas y la unión no es continua;
- la tierra en surcos parece una huerta y sus puntitos verdes quedan por debajo del resto;
- la huerta se ve algo pobre;
- el verdín del empedrado antiguo es demasiado llamativo.

**Hecho**
- **Roca en estratos:** las capas van por la altura, y la línea a lo largo de ellas es la misma a los dos lados de una esquina y alrededor de una curva. Las capas siguen sin cortes al doblar la esquina de un bloque o de un acantilado. Por encima, la roca se ve lisa, sin capas. En el muestrario de `archisim gama` es ahora un bloque de 1,6 m para que se vea doblar las esquinas.
- **Tierra en surcos:** ahora es tierra arada, sin brotes:
  - caballones que ondulan un poco, iluminados arriba;
  - el fondo del surco más oscuro y húmedo;
  - terrones pequeños y redondos.
- **Huerta:** filas alternas de lechugas (verde claro, hoja rizada) y coles (verde azulado, hojas más anchas). Cada planta tiene su roseta con lóbulos, nervios, el cogollo más claro, su bulto en relieve y su sombra sobre la tierra.
- **Empedrado antiguo:**
  - juntas de tierra oscura, con un musgo verde oliva apagado solo a trechos;
  - piedras con un abombado más suave, sin las medias lunas oscuras en un lado.
- Las tres formas de dibujar (completas, ligeras y en imagen) y las imágenes del render y del glTF hacen lo mismo.

**Pendiente**
- Lo de la entrada 86: hierba en 3D con el material césped, relieve en los modos ligero y en imagen, y la gama para los edificios del entorno.
- IfcOpenShell no se pudo instalar en este servidor por la red. El IFC no cambia en este bloque y la integración continua lo valida.

**Qué debe probar Antonio**
1. Ejecuta `archisim gama out/` y abre `out/gama.archisim` en 3D.
2. Gira alrededor del bloque de roca en estratos (grupo Suelos) y del acantilado de la calle: las capas deben seguir sin cortes al doblar la esquina.
3. Mira de cerca la tierra en surcos, la huerta y el empedrado antiguo.

---

## 2026-11-02 (86) · Gama estilizada en la vista 3D: materiales, relieve, contorno fino y agua en movimiento

Rama `bloque/gama-estilizada`, con pull request. Formato `.archisim` versión 71: texturas nuevas en el aspecto de los materiales. Las versiones anteriores avisan de que no pueden abrir el fichero.

Antonio aprobó el estilo de la página de prueba (entrada 85) y lo quiere siempre en el 3D: los materiales, el contorno fino y la posibilidad de quitar el relieve. Pidió además alicatados y tierras, y que el adoquín en abanico no se cortara, además de:
- otra agua de mar: trazos que se mueven, no puntos;
- otro césped: briznas en 3D, matas y flores, como los pinceles de Urbanismo;
- más pavimentos;
- otra roca en estratos.

**Hecho**
- **Texturas en estilo «estilizado»** (vista 3D, en las tres formas de dibujar: completas, ligeras y en imagen):
  - Cada pieza toma uno de pocos tonos y tiene relieve: el bisel del ladrillo, el labio de las tablas, la teja, el adoquín. La luz del sol marca ese relieve.
  - De lejos, cada material se funde en su color medio, sin muaré.
  - En las cubiertas, las hiladas van paralelas al alero en cualquier pendiente.
- **Texturas existentes rehechas:** ladrillo, piedra (ahora mampostería), baldosa (losa), tablas (tarima), enfoscado (estuco), césped, grava y agua (de piscina, con las cáusticas moviéndose). Los proyectos que ya las usaban se ven con el estilo nuevo sin tocar nada.
- **Texturas nuevas:**
  - fachadas y cubiertas: sillería, tablas solapadas, tejuela, escamas, teja curva y chapa de junta alzada;
  - suelos: adoquín, asfalto, roca en estratos y agua de mar;
  - pavimentos: adoquín en diagonal, adoquín en abanico, empedrado, empedrado antiguo, opus romano, laja, laja en césped, losas de mármol y guijarros. El abanico se repite bien: cada abanico queda limitado por los arcos de los de abajo, sin cortes rectos;
  - alicatados: azulejo metro (blanco y verde), azulejo liso de 15 × 15, azulejo andaluz y baldosa hidráulica (dibujo en tres colores);
  - tierras: tierra de camino, albero, tierra en surcos (con brotes), huerta y tierra cuarteada.
- **Agua:**
  - la de piscina, clara y muy transparente;
  - la de mar, más opaca, con trazos de azul claro a blanco que avanzan y se deslizan.

  Las dos son casi opacas en rasante. Se mueven mientras están a la vista; el interruptor «Agua en movimiento» las deja quietas.
- **Luz:** el lado iluminado envuelve un poco más y su borde es más nítido, como una sombra pintada.
- **Contorno fino siempre en el 3D,** del color de la propia superficie oscurecido, no negro. El interruptor «Líneas finas» sigue valiendo para la planta y los alzados.
- **Interruptor «Relieve»** en las propiedades de la vista 3D y en el menú «Imagen» de la Maqueta, junto a «Agua en movimiento». Las dos opciones se guardan en las preferencias.
- **48 materiales de la gama** en la sección «Gama estilizada» de las tarjetas de materiales (fachadas, cubiertas, alicatados, suelos, pavimentos, tierras y pinturas). Se añaden al proyecto al elegirlos.
- La imagen realista y el `.glb` usan las mismas texturas, con el relieve pintado como luz desde arriba.
- `archisim gama out/` hace un proyecto con el muestrario y una calle con acantilado, mar y piscina.

**Pendiente**
- El césped de la gama es la textura. Las briznas, matas y flores en 3D ya existen con los pinceles de Exterior (cubiertas «Pradera», «Césped»…), pero no salen al pintar una cara con el material «Césped». Si Antonio lo quiere, se puede hacer que el material lleve su crecimiento.
- El relieve no se ve en las texturas «Ligeras» ni «En imagen» (en imagen va pintado como luz desde arriba).
- Los edificios del entorno siguen con sus materiales; se les puede dar la gama (teja curva, estuco…) en otra vuelta.

**Qué debe probar Antonio**
1. `archisim gama out/` y abrir `out/gama.archisim`. En la vista 3D y en la Maqueta (F4), mirar el muestrario de cerca y de lejos y pasear por la calle hasta el acantilado y el mar.
2. Propiedades de la vista 3D: apagar y encender «Relieve» y «Agua en movimiento».
3. Abrir un proyecto suyo y comprobar que los ladrillos, piedras, baldosas y tarimas se ven con el estilo nuevo.
4. Pintar una cara (Pintar) y elegir en las tarjetas un material de la sección «Gama estilizada».

---

## 2026-11-02 (85) · Gama de materiales estilizada: prototipo para decidir el aspecto

Rama `main`, sin cambios en la aplicación ni en el formato: solo la carpeta `prototipos/gama-estilizada/`.

Antonio pidió una gama de materiales entre realista y de dibujos animados, con colorido, al estilo de Paralives y CityRT, y verla antes de meterla en el programa.

**Hecho**
- Una página web con una calle de prueba y un muestrario. La calle tiene:
  - casa de ladrillo amarillo;
  - casa de tablas solapadas azules con buhardillas;
  - casa de sillería de tres plantas;
  - casa de estuco amarillo con mirador de madera;
  - torre de mampostería con cono de cobre;
  - casa andaluza encalada con teja curva.
- Un muestrario con los 30 materiales. Botones para comparar con los materiales actuales de ArchiSim, cambiar la luz (mañana, tarde) y quitar el relieve o los contornos.
- Mismo método que la vista 3D de ArchiSim: texturas calculadas desde la posición, sin imágenes. Lo nuevo:
  - relieve por pieza (bisel del ladrillo, labio de la tabla, teja curva) que marca la luz;
  - pocos tonos por pieza;
  - hiladas paralelas al alero en las cubiertas;
  - piezas que siguen la vuelta en torres y conos;
  - fundido al color medio de lejos (sin muaré);
  - luz de ilustración: sombra pintada, sombras frías y contornos de color.

  Explicado en `prototipos/gama-estilizada/README.md`, con lo que haría falta para pasarlo a `shaders.wgsl`.

**Pendiente**
- Que Antonio diga qué materiales, colores y cuánto relieve y contorno quiere. Después, llevarlo a ArchiSim: `TextureKind` o variante estilizada en el formato, el sombreador WGSL y sus versiones ligera y en imagen, el horneado del render y del glTF, y la luz de `shade()`.

**Qué debe probar Antonio**
- Abrir la página publicada (enlace en la conversación) y girar alrededor de la calle.
- Pasar de «Estilizados» a «Actuales» para ver la diferencia con lo que hay hoy.
- En «Muestrario», decir qué materiales sobran, cuáles faltan (p. ej. azulejo, celosía, chapa ondulada, piedra ostionera) y qué colores cambiaría.

---

## 2026-11-02 (84) · Vida en la calle, oficio en las casas y luz de ilustración

Rama `bloque/vida-calle`, con pull request. Sin cambios de formato.

Antonio vio el entorno «sin vida» al lado de CityRT. Se hizo lo propuesto, en su orden.

**Hecho**
- **Vestir la calle** (`archisim_library::street_life`, al traer el entorno; interruptor «Vida en la calle» en Traer y en Descargar el entorno):
  - árboles de alineación (plátano, naranjo, jacaranda; jóvenes, 8 m) cada 9 m en las aceras de 2 m o más, o uno por alcorque si la calle los tiene;
  - farolas cada 24 m, bancos cada 42 m, papeleras cada 33 m, alguna persona paseando;
  - coches aparcados en las bandas de aparcamiento, uno cada 5,6 m con huecos, de seis colores y tres modelos, en el sentido de la marcha;
  - nada a menos de 9 m de un cruce ni encima de lo que ya hay (los árboles de OpenStreetMap, lo colocado a mano);
  - jardín delantero en adosadas, pareadas, chalets y casas andaluzas con frente a la calle: césped en la parcela, seto de 0,9 m por el borde con un hueco de cancela, cubo de basura junto a ella y un arbusto;
  - todo son objetos normales de la biblioteca (se mueven, se cambian y se borran) y siempre sale lo mismo para las mismas calles;
  - `archisim vida-calle <proyecto> [salida]` lo hace en un proyecto ya traído; la muestra `archisim entorno` también lo lleva.
- **Oficio en las casas** (edificios del entorno con cubierta de teja, en su versión completa):
  - tejas por hiladas cada 34 cm, cada una con su pico;
  - ventanas de cubierta en las adosadas, pareadas y chalets (y alguna en el casco);
  - en las casas entre medianeras, las chimeneas van en la medianera junto a la cumbrera: dos vecinas hacen una pareja;
  - canalón bajo el alero y bajante por la esquina hasta el suelo;
  - tejadillo de teja sobre la puerta, con dos ménsulas;
  - carpintería blanca más frecuente y vidrio más claro («Vidrio claro del entorno»).
- **Luz de ilustración:**
  - vista 3D: sol más cálido y fuerte, sombra algo azulada, cielo azul, colores un 20 % más vivos y la penumbra de los rincones también en calidad Normal;
  - imagen realista: sol cálido, cielo azul también por debajo del horizonte (el modelo flota en el cielo, no sobre gris) y colores más vivos.
- Prueba nueva para ver cualquier proyecto como en la Maqueta: `ARCHISIM_VISTAS_OUT=carpeta ARCHISIM_VISTAS_PROYECTO=fichero ARCHISIM_VISTAS="nombre:x,y,z,inclinación,giro,distancia;…" cargo test --release -p archisim-app project_pictures`.

**Pendiente**
- Los árboles cercanos se ven como bolas lisas cuando hay muchos (el detalle de las plantas por cantidad); mejorar su versión media.
- Las hiladas de teja se ven por la luz, sin línea: de lejos se pierden (la versión ligera no las lleva).
- Los jardines solo salen donde hay parcela del Catastro delante de la casa.

**Qué debe probar Antonio**
1. Abrir un proyecto con el entorno ya traído y ejecutar `archisim vida-calle proyecto.archisim con-vida.archisim`; abrir `con-vida.archisim` y pasear en la Maqueta por una calle: árboles, farolas, coches aparcados, gente y jardines. Borrar unos cuantos coches y árboles: deben irse como cualquier objeto.
2. Archivo → Descargar el entorno de nuevo (con «Vida en la calle» encendido) en Poetas Andaluces y mirar las adosadas de cerca: tejas por hiladas, ventanas en el faldón, chimeneas pareadas en las medianeras, canalón y bajante, tejadillo sobre la puerta.
3. Mirar el color de la Maqueta (calidad Normal): sol cálido, sombras, rincones en penumbra y cielo azul al levantar la vista. Hacer una imagen realista (Archivo → Imagen realista) y comprobar que el fondo es azul y no gris.

---

## 2026-11-02 (83) · Edificios del entorno con detalle (al estilo de CityRT y Paralives)

Rama `bloque/entorno-detalle`, con pull request. Sin cambios de formato.

Antonio pidió edificios del entorno como los de CityRT, con su estilo y el de Paralives. Se ha tomado de ahí el estilo, no los modelos: todo lo hace nuestro generador.

**Hecho**
- **Colores variados:** cada estilo tiene una paleta de fachadas, cubiertas y carpinterías, y cada edificio saca la suya de ella según dónde está (o su número), siempre la misma.
  - Fachadas en almagra, amarillo albero, azul y verde pálidos, rosa o crema.
  - Cubiertas de teja curva, mixta, envejecida, pizarra o vidriada verde.
  - Carpinterías verde carruaje, añil, granate, madera, blanca o antracita.

  Así una calle no sale toda igual. Vale al traer el entorno, al colocarlos a mano y al cambiarles el estilo.
- **Cubiertas de teja:**
  - más gruesas (16 cm, de maqueta);
  - con alero de 45 cm sobre las fachadas libres y su remate;
  - con caballete en la cumbrera;
  - con una o dos chimeneas con su sombrerete, que atraviesan el faldón.
- **Fachadas** (cada edificio lleva unas cosas u otras según su estilo y su número):
  - **ventanas:** contraventanas de lamas abiertas a los lados, recercado con dintel, impostas entre plantas y sillares en las esquinas libres;
  - **portal:** puerta en la fachada de la calle, con su marco, hoja con cuarterones, montante si la planta es alta, escalón y guardapolvo;
  - **comercios:** toldos inclinados con faldón.
- **Cubiertas planas:**
  - casetón de escalera en los bloques;
  - máquinas de aire acondicionado;
  - depósito de agua en las casas y bloques del centro;
  - antena;
  - chimeneas en las azoteas de las casas.
- **Detalle por distancia en la vista 3D:**
  - cada edificio del entorno lleva dos versiones, completa y ligera, y se dibuja la completa de cerca (a menos de unos 160 m para un edificio de 20 m) y la ligera de lejos;
  - con un barrio entero (más de 150 edificios), solo los que están a menos de 150 m del origen del proyecto llevan la versión completa;
  - la imagen realista, el glTF y el IFC siguen haciendo la ligera cuando hay más de 150;
  - el barrio de prueba de 1272 edificios sigue cabiendo en la vista 3D: se monta en 7,4 s (antes 5,4 s) y ocupa 625 MB en la tarjeta (antes 435).
- `archisim render` admite `--camara=x,y,z,tx,ty,tz` para imágenes de cerca.

**Pendiente**
- Jardineras con flores, balcones con macetas, rótulos de los comercios y farolas en la fachada: piden colores de plantas que todavía no hay en los materiales del edificio.
- Buhardillas en las cubiertas de teja.

**Qué debe probar Antonio**
- `archisim entorno out/`, abrir `out/entorno.archisim`, Vista 3D: acercarse a la calle de las casas andaluzas y del centro histórico.
- `archisim render out/entorno.archisim calle.png 1600 --camara=8,-4,4.5,30,14,6`.
- Volver a traer Poetas Andaluces y moverse en 3D: cerca, el detalle; lejos, que vaya fluido.

---

## 2026-11-02 (82) · Cubiertas del entorno que siempre cierran, cumbrera girada y OpenStreetMap por otro camino

Rama `bloque/cubiertas-entorno`, con pull request. Formato `.archisim` versión 70: la cumbrera girada de los edificios del entorno. Las versiones anteriores avisan de que no pueden abrir el fichero.

**Hecho**
- **Cubiertas de teja rehechas:** antes salían del esqueleto recto del contorno. Con las huellas enrevesadas del Catastro, los faldones se perdían, no cerraban o subían en el aire. Ahora la cubierta es la más baja de unos pocos planos sobre todo el contorno:
  - **a dos aguas:** dos faldones que bajan desde la cumbrera;
  - **a cuatro aguas:** dos faldones más en las testas, si el edificio está exento; entre medianeras queda a dos aguas;
  - **techo:** un plano horizontal a 4,5 m sobre el alero, que corta lo que subiría más (una casa honda queda con la parte alta plana en vez de un faldón de 20 m).

  Cada plano cubre la parte del contorno donde es el más bajo, así que la cubierta cierra siempre, sea cual sea la forma (L, muescas, lados torcidos). Los muros suben hasta la cubierta por todos los lados (los hastiales) y el alero lleva su remate.
- **La cumbrera, paralela a la fachada de la calle** (o, sin calle, al lado libre más largo). En una hilera de adosados va a lo largo de la hilera, como en la realidad.
- **«Cumbrera girada»** en las propiedades del edificio del entorno (grupo de la cubierta) gira la cumbrera a escuadra para los casos en que la de siempre no es la buena. Se guarda en el fichero y en el IFC.
- **OpenStreetMap por otro camino:** en Windows salía «Network Error» con Overpass. Ahora se intenta en este orden:
  - Overpass por POST (como prefiere ese servicio);
  - sus dos servidores de reserva;
  - por último, el mapa del propio OpenStreetMap (`api.openstreetmap.org`), que da todo lo del recuadro.

  Si todo falla, la ventana dice qué contestó cada servidor.

**Pendiente**
- Faldón solo en la primera crujía de las casas hondas entre medianeras (ahora la parte alta queda plana a 4,5 m).
- Ortofoto como textura; detalle de los edificios por distancia.

**Qué debe probar Antonio**
- Repetir la descarga en Poetas Andaluces. Mirar las cubiertas: deben cerrar todas, y las de los adosados deben ir a lo largo de la hilera. Si alguna tiene la cumbrera al revés, seleccionarla y encender «Cumbrera girada».
- Que lleguen las calles y los árboles. Si no, mandarme el texto que sale en «No ha llegado».

---

## 2026-11-02 (81) · Entorno real: lo que salió en Punta Umbría

Rama `bloque/entorno-real`, con pull request. Sin cambios de formato.

Antonio probó «Descargar el entorno» en la Plaza Poetas Andaluces (Punta Umbría, huso 29). Llegaron el Catastro y la ortofoto. No llegaron OpenStreetMap (servidor saturado, error 502) ni el terreno (error 404 del IGN). Había cubiertas inclinadas en el aire.

**Hecho**
- **Terreno de cualquier sitio de España:** el servicio WCS que usaba no tiene el MDT en el huso 29. Ahora se piden las **teselas de alturas del IGN** (`xyz-mdt.idee.es`, el mismo MDT para toda España, unos 4 m por píxel). Con ellas se hace la malla de 5 m del recuadro, que entra como cualquier MDT.
- **OpenStreetMap con reintento:** si el servidor de Overpass está ocupado, se prueba con otros dos servidores públicos (kumi.systems y private.coffee).
- **Cubiertas imposibles:** una cubierta de teja que sube más de 4,5 m sobre el alero se hace plana. Pasaba en una casa honda con medianeras a los lados y detrás, que caía en un solo faldón desde la calle. También se hace plana si los faldones no cubren bien la huella (contornos enrevesados del Catastro).

**Pendiente**
- La ortofoto se ve borrosa de cerca: hay que llevarla como textura de verdad (bloque siguiente).
- Edificios del entorno con más detalle cerca y más ligeros lejos, por distancia.
- Las casas hondas entre medianeras quedan con cubierta plana; lo justo sería un faldón solo en la primera crujía, junto a la calle.

**Qué debe probar Antonio**
- Repetir la descarga en Poetas Andaluces con la versión de esta rama (o de `main` cuando se una). Debe llegar el terreno: la ortofoto ya no queda sobre un plano, sino sobre el terreno. Deben llegar también las calles y los árboles, aunque el servidor principal de OpenStreetMap esté ocupado.
- Mirar en 3D que ya no hay cubiertas en el aire.

---

## 2026-11-02 (80) · Pasada de cierre: comprobaciones y un barrio entero

Rama `bloque/cierre-v`, con pull request. Sin cambios de formato.

**Comprobado** (todo lo de CLAUDE.md, con `main` después de V1–V3)
- Formato, clippy y pruebas de todo el espacio de trabajo.
- Demo: IFC 4.3 e IFC4 válidos, 4 «NO CUMPLE» en el CTE (como antes), ida y vuelta idéntica salvo la fecha, importación del IFC, DXF válidos, PDF de los planos sano y muestrario válido.
- La casa dibujada con la app (`drawn_project`, `gpu_tests`): `sesion.ifc` y `tipos.ifc` válidos.
- Edificio de Florence Street, calles y entorno: IFC válidos.
- El pueblo con ortofoto: glTF válido.

**Medido: un barrio entero traído** (1272 edificios vestidos, 1272 parcelas, 38 calles, en 600 m de radio; ficheros inventados con el generador de los de prueba, ampliado)
- Con todo el detalle, cada edificio pesaba unos 11.600 triángulos: 16,4 millones en total. El IFC salía de 741 MB y la vista 3D no llegaba a montarse con 7 GB de memoria.
- **Arreglo, la versión ligera:** con más de 150 edificios vestidos en el proyecto, cada uno se hace en su versión ligera:
  - las ventanas son solo su vidrio, sin marco, travesaño, parteluz ni vierteaguas;
  - sin rejas;
  - las barandillas, sus dos pasamanos sin barrotes.

  La altura, los huecos, los balcones, los bajos comerciales, las cornisas y las cubiertas no cambian.
- Con ella:

  | | Antes | Ahora |
  |---|---|---|
  | Triángulos de los edificios | 14,8 millones | 2,3 millones |
  | IFC | 741 MB en 23 s | 180 MB en 6 s |
  | Escena 3D | no cabe en memoria | 5,4 s, 435 MB en la tarjeta |

  De lejos no se nota; de cerca, en un barrio de mil edificios, tampoco hacen falta los barrotes.

**Qué debe probar Antonio**
- Traer un barrio grande de verdad (radio de 500 m o más en una ciudad) y moverse en 3D: tiene que ir fluido. Comparar con un pueblo pequeño (menos de 150 edificios), que sigue con todo el detalle.

---

## 2026-11-02 (79) · V3: altura de los edificios con el LiDAR

Rama `bloque/lidar`, con pull request. Sin cambios de formato.

**Hecho**
- **Plantas de los edificios del entorno por el LiDAR del PNOA:** «Traer el entorno» reconoce el modelo digital de superficies (MDS05 del CNIG) por su nombre: «MDS…», «DSM…» o «superficie».
  - En cada huella de edificio, el MDS menos el MDT da su altura. Se toma la mediana, que no se deja engañar por chimeneas ni patios.
  - Las plantas salen de restar medio metro de cubierta y dividir por la altura de planta.
  - Si no hay MDT, el suelo es el décimo más bajo del MDS alrededor del edificio (las calles y patios de al lado).
- **Con el Catastro:** si llegan los dos, manda el LiDAR. El Catastro a veces no dice las plantas, o las dice mal; el LiDAR mide.
- **Después, solo:** si se trae solo el MDS (y el MDT si se quiere) a un proyecto que ya tiene edificios del entorno, estos cambian de altura.
- El informe dice cuántos edificios tomaron sus plantas del LiDAR. La ventana explica de dónde se descarga el MDS05.

**Pendiente**
- La descarga directa del MDS: el CNIG lo da por hojas en su Centro de Descargas, no he encontrado un servicio para pedirlo por recuadro.

**Qué debe probar Antonio**
- Del Centro de Descargas del CNIG, el MDT05 y el MDS05 de la hoja de un sitio que conozcas, y los ficheros del Catastro de esa zona. Soltarlos juntos en la ventana: las alturas tienen que parecerse a las reales. Mirar sobre todo las casas de 2 plantas junto a bloques de 6.
- Después, en un proyecto con edificios ya traídos, soltar solo el MDS: los edificios cambian de altura en un paso de Deshacer.

---

## 2026-11-02 (78) · V2: ortofoto sobre el terreno y las calles

Rama `bloque/ortofoto`, con pull request. Formato `.archisim` versión 69: la ortofoto. Las versiones anteriores avisan de que no pueden abrir el fichero.

**Hecho**
- **Ortofoto:** una foto aérea tendida sobre el terreno y, si se quiere, sobre las calles. Se guarda la imagen dentro del proyecto y el rectángulo de planta que cubre; se gira con el norte del proyecto.
  - **Vista 3D, imagen realista y modelo 3D (glTF):** una malla de hasta 256 × 256 cuadros, 3 cm por encima del terreno (o de la calle), con el color de la foto en cada esquina. Un clic sobre ella selecciona el terreno de debajo.
  - **Planta:** la foto debajo de todo en la planta del terreno; calles, parcelas y edificios se dibujan encima.
  - **Propiedades del proyecto** (sin nada seleccionado), grupo «Ortofoto»: de dónde viene, cuánto cubre, «Sobre las calles» y «Quitar la ortofoto».
- **De dónde sale:**
  - «Descargar el entorno» tiene un interruptor más, «Ortofoto (PNOA)»: pide al IGN la ortofoto más reciente del PNOA del mismo recuadro, un píxel cada 25 cm hasta 2048 × 2048;
  - «Traer el entorno» acepta también una imagen PNG con su fichero de georreferencia al lado (`foto.pgw`), como las que da el Centro de Descargas del CNIG o un SIG.
- **Arreglo:** la planta en pantalla y las exportaciones a PNG no dibujaban imágenes: las pegatinas sobre el suelo no salían. Ya salen.
- `archisim ortofoto proyecto.archisim [salida.archisim]` hace una **ortofoto de ensayo** desde el propio modelo (una vista desde arriba con algo de grano) y la tiende. Así se ve sin descargar nada. Escribe también la imagen con su `.pgw`, para soltarla en «Traer el entorno».
- La ortofoto no va al IFC: es un recurso de imagen, como las texturas.

**Pendiente**
- Tampoco aquí se ha podido probar la descarga real del PNOA desde el contenedor.
- La foto se ve con la finura de la malla (1,25 m por cuadro en 320 m). Si hace falta más detalle, el siguiente paso es llevarla como textura a la vista 3D y al glTF.

**Qué debe probar Antonio**
- `archisim cartografia crates/archisim-carto/tests/fixtures/pueblo-catastro.gml crates/archisim-carto/tests/fixtures/pueblo.osm crates/archisim-carto/tests/fixtures/pueblo-mdt05.asc --salida out/pueblo-geo.archisim`, después `archisim ortofoto out/pueblo-geo.archisim out/pueblo-orto.archisim`. Abrirlo: la planta con la foto debajo y el 3D con la foto sobre el terreno. Probar `archisim render out/pueblo-orto.archisim out/pueblo-orto.png`.
- En un proyecto real georreferenciado: Archivo → Descargar el entorno con «Ortofoto (PNOA)» encendida.
- Propiedades del proyecto → Ortofoto: apagar «Sobre las calles» y mirar el 3D.

---

## 2026-11-02 (77) · Descargar el entorno

Rama `bloque/descargar-entorno`, con pull request. Sin cambios de formato.

**Hecho**
- **Archivo → «Descargar el entorno (Catastro, OpenStreetMap, IGN)…»:** lo mismo que «Traer el entorno», pero sin bajar ficheros a mano. Con el proyecto georreferenciado, se eligen qué traer y el radio y se pulsa «Descargar». ArchiSim pide, uno tras otro y sin bloquear la ventana:
  - al Catastro (servicio INSPIRE WFS): los edificios (su uso), sus partes (las plantas) y las parcelas, en el sistema de coordenadas del proyecto. Se trocea la zona en recuadros que el Catastro acepta (4 km² de edificios y 1 km² de parcelas por petición);
  - a OpenStreetMap (Overpass): calles, árboles, alineaciones de árboles y edificios, por latitud y longitud;
  - al IGN (servicio WCS del MDT): el terreno MDT05 en malla ASC.
- Al terminar se abre «Traer el entorno» con lo que ha llegado, para elegir estilos, zona, altura de planta…, y dice lo que no ha llegado. Si no llega nada, la ventana se queda con el motivo de cada servicio y un enlace «Abrir la dirección» para probarla en el navegador.
- Lo que llega repetido en dos recuadros (un edificio partido por el borde) se trae una sola vez.
- `archisim cartografia --enlaces --proyecto p.archisim --radio 300` escribe las direcciones que se piden, para probarlas a mano.

**Pendiente**
- Desde aquí no hay salida a esos servicios, así que solo se ha probado con los ficheros de ejemplo haciendo de respuesta. La primera prueba real es la de Antonio. Lo más dudoso es el terreno del IGN: el nombre de la cobertura (`Elevacion25830_5`) y los ejes del recorte (`x`, `y`). Si falla, el enlace de la ventana dirá por qué.

**Qué debe probar Antonio**
- Un proyecto con su emplazamiento puesto (propiedades del proyecto sin nada seleccionado, «Emplazamiento (georreferencia)»). Archivo → Descargar el entorno, radio 200 m, Descargar. Al terminar, «Traer» y mirar planta y 3D.
- Si algo no llega, pulsar «Abrir la dirección» y decirme qué contesta el navegador.
- `archisim cartografia --enlaces --proyecto mi-proyecto.archisim`: pegar las direcciones en el navegador.

---

## 2026-11-01 (76) · Remates de U2, U5, U7 y U8

Rama `bloque/remates-u`, con pull request. Sin cambios de formato.

**Hecho**
- **Escaparates hacia la calle (U7):** el bajo comercial y la puerta grande de las naves solo van en las fachadas que dan a una calle, es decir, las que tienen el eje de un vial delante a menos de 30 m. Un edificio de esquina los lleva en sus dos calles. Las fachadas traseras llevan ventanas normales en la planta baja. Si no hay ninguna calle cerca, va en la fachada libre más larga.
- **Pegatinas que siguen a su muro (U8):** si mueves o giras el muro, la pegatina se mueve con él. Mantiene su distancia al arranque del muro, su altura y su cara. Si borras el muro, la pegatina se queda donde estaba.
- **Arrastrar pegatinas en 3D (U8):** con la pegatina seleccionada, arrástrala y se desliza sobre el plano de su cara, al centímetro, con su contorno de vista previa.
- **Acometidas unidas al edificio (U5):** en las propiedades de una tubería de red urbana, el botón «Unir a los edificios» lleva cada acometida hasta la instalación del edificio de su parcela:
  - el saneamiento, a la bajante más cercana (o al saneamiento del edificio), cayendo al 2 % hacia la arqueta;
  - las pluviales, a una bajante;
  - el abastecimiento, al contador (o al agua fría);
  - la baja tensión, a la caja general de protección (o al cuadro).

  Las que ya están unidas, o que no tienen a qué unirse, se dejan.
- **Bordillos y líneas de fachada en modo boceto (U2):** con una calle seleccionada, «Editar contorno» (o «Bordillos y fachadas en boceto» en sus Cambios de sección) pasa a líneas de boceto el bordillo y la línea de fachada de cada lado. Son cuatro líneas abiertas de un extremo a otro de la calle, y se editan con las órdenes de dibujo de siempre.
  - Al aceptar, donde las hayas movido, la calle cambia de sección, y entre dos quiebros de la línea hace una transición recta.
  - Si mueves la línea de fachada, la acera se ensancha o estrecha.
  - Si mueves el bordillo, la franja de dentro (el aparcamiento, por ejemplo) se ensancha o estrecha, y la acera se lleva hasta la fachada. Así se hacen ensanches, orejas de acera y retranqueos.
  - La calzada se queda en su sitio: si un bordillo empuja directamente la calzada por un solo lado, el cambio se reparte a los dos.
  - Todo va en un paso de Deshacer.
- **Eje en boceto:** el mismo modo sirve para el eje de la calle, como una sola línea abierta (botón «Eje en boceto»).

**Pendiente**
- Botón «Descargar el entorno»: bajarse el Catastro y OpenStreetMap directamente desde la georreferencia del proyecto y un radio (propuesta a Antonio).

**Qué debe probar Antonio**
- `archisim entorno out/` y `archisim render out/entorno.archisim out/entorno.png`: los escaparates del ensanche y del comercio dan a la Calle Mayor, no a la parte de atrás.
- Una pegatina sobre un muro: mover el muro y girarlo, y la pegatina va con él. En 3D, seleccionar la pegatina y arrastrarla por la fachada.
- Una calle seleccionada → «Editar contorno»: retranquear la línea de fachada de un lado en un tramo, o meter el bordillo para hacer una oreja de acera, y aceptar con Intro. Mirar la planta y el 3D.
- Una red de saneamiento con acometidas y, dentro de una parcela, una bajante: «Unir a los edificios».

---

## 2026-11-01 (75) · U8: pegatinas para el render

Rama `bloque/u8-pegatinas` (encima de U7), con pull request. Formato `.archisim` versión 68: pegatinas. Las versiones anteriores avisan de que no pueden abrir el fichero.

**Hecho**
- **Pegatina:** una imagen PNG, con su transparencia, pegada sobre una cara: un grafiti, un cartel, un rótulo de tienda, una mancha de humedad, una flecha gastada en el asfalto.
  - Se guarda la imagen dentro del proyecto, su centro, la cara (su normal), el giro sobre la cara y el ancho; el alto sigue la proporción de la imagen.
  - No sigue a la cara si esta se mueve, pero recuerda sobre qué elemento se pegó.
- **Herramienta Pegatina** en Arquitectura (tecla PE). Primero se elige la imagen en Propiedades («Elegir imagen PNG…»):
  - en la vista 3D, un clic en cualquier cara (muro, fachada de un edificio del entorno, suelo, calle, cubierta…) la pega ahí;
  - en planta, un clic junto a la cara de un muro la pega en esa cara, a la altura que diga la herramienta; lejos de los muros, va al suelo (o a la calle o al terreno que haya).
  - Se pueden mover, copiar, girar y reflejar con las órdenes de siempre. En Propiedades se cambian el ancho, la altura, el giro y la imagen.
- **Dónde sale:**
  - vista 3D, imagen realista y modelo 3D (glTF): la imagen hecha cuadrícula, cada cuadrito del color de su píxel; lo transparente no se dibuja;
  - en planta, la del suelo con su imagen y la de un muro como una línea fina de trazos;
  - en alzados y secciones no sale (es un recurso de render).
- **IFC:** `IfcBuildingElementProxy` (DECAL) con sus cuadritos de colores (`IfcIndexedColourMap`) y el conjunto `ArchiSim_Decal` con la imagen. Al importar vuelve a ser una pegatina.
- `archisim entorno out/` lleva cuatro pegatinas dibujadas aquí: un grafiti en la nave, un rótulo en el bajo comercial, una mancha de humedad en una casa y una flecha en la calle.

**Pendiente**
- Moverlas arrastrando sobre la cara en 3D (hoy, con Mover o desde Propiedades).
- Que sigan a su cara cuando el muro se mueve.

**Qué debe probar Antonio**
- `archisim entorno out/` y `archisim render out/entorno.archisim out/entorno.png`. Después, `archisim glb out/entorno.archisim out/entorno.glb` y abrir el glb en un visor.
- En la vista 3D: Arquitectura → Pegatina, «Elegir imagen PNG…» y clic en una fachada y en el suelo. Probar un PNG con transparencia (un logotipo recortado).

---

## 2026-11-01 (74) · U7: el entorno traído con sus edificios con estilo

Rama `bloque/u7-entorno` (encima de U6), con pull request. Sin cambios de formato.

**Hecho**
- Al **traer el entorno** (Archivo → Traer el entorno, o `archisim cartografia`), cada edificio del Catastro o de OpenStreetMap llega como edificio del entorno con el estilo que le corresponde. Se decide así:
  - **Uso:** el `currentUse` del Catastro (residencial, industrial, oficinas, comercial, servicios públicos) o las etiquetas de OpenStreetMap (`building`, `amenity`, `tourism`). Industrial → nave; servicios públicos → equipamiento; hotel → hotel de costa; oficinas de 4 plantas o más → oficinas; comercio → comercio con viviendas.
  - **Viviendas, por plantas, medianeras y zona:**
    - 1–2 plantas: entre medianeras, casa andaluza en el casco o adosada fuera de él; con una medianera, pareada; aislada, chalet; con mucha huella y sin medianeras, casa patio.
    - 3 plantas: casco histórico en el casco, comercio con viviendas en el ensanche, bloque de los 60–70 aislado en la periferia.
    - 4–6 plantas: casco histórico, ensanche o bloque de los 60–70 según la zona.
    - Más: bloque de los 60–70 (o ensanche hasta 8 plantas en el ensanche).
  - **Zona:** se calcula para cada edificio por lo edificado en 60 m alrededor: más del 45 % es casco, más del 28 % ensanche, menos periferia; si la mitad de lo de alrededor es industrial, polígono. También se puede fijar una zona para todo en la ventana (casco, ensanche, periferia o polígono industrial).
  - Las plantas del Catastro se conservan. Las medianeras salen solas, porque las partes del Catastro comparten lindes.
- La ventana de Traer el entorno tiene el interruptor «Edificios con su estilo» y la elección de la zona. El informe dice cuántos edificios hay de cada estilo.
- En las propiedades de un edificio del entorno, **«Seleccionar los del mismo estilo»** los selecciona todos para cambiarlos de una vez (una zona entera). También se pueden seleccionar con una ventana y cambiarles el estilo juntos.
- Las propiedades de un edificio del entorno enseñan su estilo justo debajo del volumen, sin los grupos de Aristas y Deformar.

**Pendiente**
- La fachada principal no se distingue todavía de las demás: todas las fachadas libres llevan los mismos huecos (los escaparates del bajo comercial salen en todas).
- Ortofoto del PNOA y alturas reales del LiDAR (después de U7 en la hoja de ruta).

**Qué debe probar Antonio**
- `archisim cartografia crates/archisim-carto/tests/fixtures/pueblo-catastro.gml crates/archisim-carto/tests/fixtures/pueblo.osm crates/archisim-carto/tests/fixtures/pueblo-mdt05.asc --salida out/pueblo.archisim`, y después `archisim render out/pueblo.archisim out/pueblo.png`.
- Con un GML real del Catastro de un casco antiguo (el de Vejer, Arcos…): Archivo → Traer el entorno, y mirar si los estilos elegidos tienen sentido. Después, cambiar los de una zona con «Seleccionar los del mismo estilo».

---

## 2026-11-01 (73) · U6: edificios paramétricos del entorno

Rama `bloque/u6-edificios`, con pull request. Los PR #142 (U4) y #143 (U5) ya están unidos a `main`. Formato `.archisim` versión 67: el estilo de una masa. Las versiones anteriores avisan de que no pueden abrir el fichero.

**Hecho**
- Un **edificio del entorno** es una masa por plantas de Concepto «vestida» con un estilo. Guarda su contorno, sus plantas, su altura de planta y los parámetros del estilo; las ventanas, balcones y cubierta se rehacen cada vez a partir de ellos.
- **Trece estilos**, cada uno con sus plantas, su altura de planta y sus acabados (se buscan en el proyecto por su nombre o se crean):
  - Casas: casa andaluza entre medianeras, casa patio, adosada, pareada, vivienda aislada (chalet).
  - Bloques: casco histórico, bloque de ensanche, comercio con viviendas, bloque de los años 60–70, hotel de costa.
  - Otros usos: oficinas de muro cortina, equipamiento, nave industrial.
- **Parámetros** de cada edificio: ritmo de huecos, ancho y alto de ventana, antepecho, cierre de los huecos (ventanas, rejas, balcones, terrazas corridas o muro cortina), vuelo, cubierta (plana con peto, a dos aguas o a cuatro aguas) y su pendiente, zócalo, bajo comercial con escaparates y rótulo, cornisa y patio.
- **Medianeras:** las fachadas que tocan otro volumen quedan ciegas y la cubierta no vierte sobre ellas. Entre medianeras, la cumbrera va paralela a la calle; en un edificio aislado, a lo largo de su lado mayor. Las cubiertas de teja salen del esqueleto recto, así que valen también para contornos en L.
- **En planta:** la huella en gris con el número de plantas en romanos, las medianeras más gruesas y el patio en blanco.
- **IFC:** cada edificio va como `IfcBuildingElementProxy` (ENVIRONMENT) con su cuerpo por materiales y el conjunto `ArchiSim_EnvBuilding`. Al importar vuelve a ser un edificio del entorno con el mismo estilo y los mismos acabados.
- **En la aplicación:**
  - ficha **Edificio del entorno** en Exterior: un clic en una parcela pone el edificio en su superficie edificable; con «Dibujar el contorno», se dibuja como una masa;
  - el estilo se elige en tarjetas que enseñan una fachada pequeña de cada uno;
  - en las propiedades de uno o de varios edificios a la vez: cambiar el estilo de todos, cambiar sus medidas o quitarles el estilo. Cualquier masa por plantas de Concepto puede recibir un estilo.
- `archisim entorno out/`: dos calles con los trece estilos (una fila de casas andaluzas entre medianeras, casco, ensanche, bloques, oficinas, hotel, colegio, nave, adosadas, pareadas, chalets y casa patio). Genera `entorno.archisim`, `entorno.ifc` y su planta en SVG y PNG.

**Pendiente**
- Más estilos (ensanche europeo, nórdico…) y los colores de cada edificio cambiados a mano, uno a uno (hoy se cambian los materiales del proyecto, que comparten los del mismo estilo).
- U7: que el Catastro traiga sus edificios con estilo.

**Qué debe probar Antonio**
- `archisim entorno out/`: abrir `out/entorno.archisim`, mirar la planta y la vista 3D. Después, `archisim render out/entorno.archisim out/entorno.png`.
- Exterior → Edificio del entorno: hacer clic en dos parcelas que se tocan y comprobar que la medianera queda ciega. Seleccionar varios edificios y cambiarles el estilo de una vez.

---

## 2026-11-01 (72) · U5: redes urbanas bajo la calle

Rama `bloque/u5-redes` (encima de U4), con pull request. Formato `.archisim` versión 66: sistemas y aparatos nuevos. Las versiones anteriores avisan de que no pueden abrir el fichero.

**Hecho**
- **Ocho redes nuevas** en la herramienta Tubería, cada una con su tubo y su profundidad usuales:

  | Red | Tubo usual | Profundidad del eje |
  |---|---|---|
  | Saneamiento | Ø 315 | 1,80 m |
  | Pluviales | Ø 400 | 1,50 m |
  | Abastecimiento | Ø 110 | 1,00 m |
  | Baja tensión | Ø 160 | 0,70 m |
  | Media tensión | Ø 160 | 1,00 m |
  | Alumbrado público | Ø 90 | 0,60 m |
  | Telecomunicaciones | Ø 110 | 0,60 m |
  | Gas | Ø 90 | 0,80 m |

  El saneamiento y las pluviales llevan pendiente. En Exterior hay una ficha **Redes** que abre directamente el saneamiento.
- **Aparatos nuevos** (ficha «Pozo y arqueta»), cada uno con su modelo 3D y su símbolo en planta. Se apoyan en la calle o bajan desde ella:
  - pozo de registro;
  - imbornal con su rejilla;
  - hidrante;
  - arqueta;
  - centro de transformación;
  - caja general de protección;
  - farola.
- En las propiedades de una tubería de red urbana:
  - **Pozos de registro:** en los extremos, en cada quiebro y a no más de 40 m, desde la solera hasta la calle.
  - **Acometidas a las parcelas:** una arqueta en el frente de cada parcela a menos de 25 m y su tubería hasta la red, a escuadra. Las de saneamiento caen al 2 % hacia la red.
  - **Perfil longitudinal (SVG):** escala horizontal 1:500 y vertical 1:50. Dibuja la calle, la tubería y los pozos, con la guitarra de distancias, cota de calle, cota de solera, profundidad y pendiente de cada tramo.
- **Mediciones:** la excavación en zanja de cada red, en m³ (ancho del tubo más 40 cm, desde 10 cm bajo la solera hasta la calle), junto a los metros de tubería y las unidades de cada aparato.
- **IFC:**
  - los cables van en `IfcCableCarrierSegment` (CONDUITSEGMENT);
  - los pozos y arquetas como `IfcDistributionChamberElement`;
  - imbornal, hidrante, transformador, caja general y farola con su clase;
  - cada red con su sistema (`SEWAGE`, `STORMWATER`, `WATERSUPPLY`, `ELECTRICAL`, `LIGHTING`, `COMMUNICATION`, `GAS`).
- `archisim calles out/` ahora tiene:
  - el saneamiento de la Calle Real con sus pozos y acometidas, y su perfil en `calles-perfil-saneamiento.svg`;
  - en la Calle Nueva, abastecimiento, alumbrado, baja tensión y telecomunicaciones, con acometidas, un hidrante, tres farolas y un imbornal.

**Pendiente**
- Las acometidas no se unen todavía a la instalación interior de cada edificio (al cuadro o al contador).
- Las farolas no forman aún un circuito con su cuadro de alumbrado.

**Qué debe probar Antonio**
- `archisim calles out/`: abrir `out/calles-perfil-saneamiento.svg` y mirar en planta las redes de la Calle Real y de la Calle Nueva.
- Exterior → Redes: dibujar un saneamiento a lo largo de una calle con parcelas. Después, en sus propiedades: «Pozos de registro», «Acometidas a las parcelas» y «Perfil longitudinal…».

---

## 2026-11-01 (71) · U4: marcas viales y pasos de peatones a voluntad

Rama `bloque/u4-marcas`, con pull request. Formato `.archisim` versión 65: marcas viales. El PR #141 (glorietas y plazas) ya está unido a `main`.

**Hecho**
- **Herramienta Marca vial** (Exterior). Las clases, según la Norma 8.2-IC, se eligen en tarjetas que enseñan cada marca pintada sobre asfalto:
  - **Líneas** (por puntos; Intro o doble clic para terminar):
    - continua y discontinua;
    - continua doble;
    - continua con discontinua;
    - de borde;
    - de detención;
    - de ceda el paso.
  - **Pasos de peatones** (dos clics, de un lado a otro de la calle):
    - Cebra: si cruza un vial, pasa a ser un paso de esa calle, que se mueve con ella y rebaja sus bordillos.
    - Con semáforo.
    - Sobreelevado: meseta de 12 cm con sus rampas.
  - **Flechas y símbolos** (un clic): de frente, izquierda, derecha y combinadas; «STOP»; triángulo de ceda el paso; «BUS». Se giran solas según el sentido del carril donde caen; en el carril a la derecha del eje, hacia delante.
  - **Cebreados y plazas** (por esquinas): cebreado; plaza de movilidad reducida, azul con borde blanco; plaza de motos con divisiones cada metro.
  - **Carga y descarga:** zigzag amarillo a lo largo de la línea dibujada.
  - **Pintura:** blanca, amarilla o azul, como materiales «Pintura vial …». Se ajustan el ancho de línea, el trazo y el vano, y el ancho del paso.
- **Rebajes de bordillo en los pasos de peatones de las calles.** Bajo el paso, el bordillo y la acera de al lado bajan a 2 cm sobre la calzada, con rampas de 1,20 m a cada lado. En planta, el pavimento táctil va en color.
- **Cruces en pendiente:** la placa, los bordillos y las aceras del cruce siguen ahora la rasante de las calles que se encuentran, en 3D y en el IFC.
- IFC: cada marca va como `IfcBuildingElementProxy` (`MARKING`) con su pintura en triángulos y `ArchiSim_Marking`, y se lee al importar. Los rebajes van en las piezas del vial.
- `archisim calles out/` ahora tiene:
  - pasos con rebajes en la Calle Real y en la Calle Nueva;
  - un paso sobreelevado;
  - ceda el paso con su triángulo en las entradas de la glorieta;
  - STOP con su línea al final de la Calle Nueva;
  - flechas, «BUS» y un cebreado;
  - una plaza de movilidad reducida y una de carga y descarga.

**Pendiente**
- Abrir la mediana en los cruces para los giros.
- Los pasos sobreelevados y con semáforo no rebajan el bordillo. Solo lo hace la cebra que pertenece a una calle.

**Qué debe probar Antonio**
- `archisim calles out/` y abrir `out/calles.archisim`: ver las marcas en planta y en 3D y los rebajes de los pasos.
- Exterior → Marca vial:
  - Cebra de un lado a otro de una calle: comprobar que la calle tiene su paso y sus rebajes.
  - Una flecha en cada carril.
  - Una línea discontinua.
  - Una plaza de movilidad reducida.

---

## 2026-11-01 (70) · U3, segunda parte: glorietas y plazas

Rama `bloque/u3-rotondas`, con pull request. Formato `.archisim` versión 64: glorietas y plazas. Los ficheros anteriores no tienen ninguna.

Antes de empezar se unieron a `main` los PR #138 (U1), #139 (U2) y #140 (U3, tipos de calle), en ese orden.

**Hecho**
- **Herramienta Glorieta** (disciplina Exterior, junto a Vial). Un clic en un cruce pone la glorieta en su centro; un clic fuera de un cruce, donde se haga. Se ajustan:
  - radio exterior (hasta el bordillo de fuera);
  - radio de la isleta, ajardinada o pavimentada;
  - borde montable de adoquín alrededor de la isleta, para camiones;
  - rasante y materiales (calzada, bordillo, isleta).
- **Las calles que llegan se recortan en su círculo.** Las que lo atraviesan, las que acaban dentro y las que acaban a menos de 3 m. Sus bordillos se unen al círculo con un arco del radio de esquina de cada calle, y la acera sigue alrededor con el ancho de la acera más estrecha. Por defecto el radio exterior es de 15 m, con 7 m de isleta y 1,5 m de borde montable: queda un anillo de 6,5 m. No se admite un anillo de menos de 4 m.
- **Plaza:** la misma pieza pavimentada entera al nivel de la calle, con una fuente o jardinera opcional en el centro.
- En planta, en 3D y en el render. El terreno se recorta bajo la glorieta.
- IFC: las piezas van con el vial, como `IfcPavement` e `IfcKerb`. La glorieta va como `IfcBuildingElementProxy` con su círculo y `ArchiSim_Roundabout`, y se lee de vuelta al importar.
- `archisim calles out/`: el cruce de la Avenida del Mar con la Calle Real es ahora la **Glorieta del Mar**, y el encuentro de las dos calles peatonales es la **Plaza del Pozo**.

**Pendiente**
- En planta, el eje de trazo y punto y el nombre de las calles siguen dibujándose sobre la glorieta.
- Las marcas de la glorieta (ceda el paso en las entradas, borde del anillo) van con U4.
- De U2: editar a mano el contorno de la acera y del bordillo en modo boceto.

**Qué debe probar Antonio**
- `archisim calles out/` y abrir `out/calles.archisim`: ver la Glorieta del Mar y la Plaza del Pozo en planta y en 3D.
- Dibujar dos calles que se crucen. Elegir Exterior → Glorieta y hacer clic cerca del cruce. Después, con la glorieta seleccionada, cambiar los radios, pasarla a plaza y moverla.

---

## 2026-11-01 (69) · U3, primera parte: todos los tipos de calle en tarjetas

Rama `bloque/u3-tipos-calle` (encima de U2), con pull request. Formato `.archisim` versión 63: franjas nuevas. Una versión anterior que abra un fichero con estas franjas avisa de que no lo puede leer.

**Hecho**
- **30 tipos de calle en seis grupos.** En «Tipo de vía» (Propiedades del vial y de la herramienta Vial) salen como tarjetas, cada una dibujada en sección: franjas a su altura, árboles, coches aparcados, autobús, carriles de tranvía y ancho total.
  - **Peatonales y de coexistencia:**
    - peatonal y peatonal arbolada;
    - plataforma única y coexistencia con alcorques;
    - casco histórico;
    - paseo marítimo.
  - **Residenciales:**
    - doble sentido con aparcamiento a los dos lados, a un lado o sin él;
    - un sentido con aparcamiento a uno o a los dos lados, o sin él;
    - aparcamiento en batería y en espiga.
  - **Arboladas:** a los dos lados, a un lado (acera con alcorques) y con franja verde continua.
  - **Avenidas y bulevares:**
    - mediana arbolada o ajardinada;
    - dos calzadas con aparcamiento;
    - bulevar con paseo central.
  - **Bici, bus y tranvía:**
    - carril bici;
    - carril bici bidireccional con separador;
    - carril bici en acera;
    - carril bus;
    - tranvía.
  - **Travesías, carreteras y caminos:**
    - travesía con arcenes;
    - calle de servicio;
    - carretera con arcén y cuneta;
    - camino rural.
- **Franjas nuevas:** carril bus, plataforma de tranvía, arcén, cuneta, acera con alcorques y carril bici en acera. La «franja verde» es la que antes se llamaba «Alcorques».
  - Los **alcorques** son de 1,20 m cada 6 m, dibujados en planta y en 3D.
  - El tranvía lleva sus **carriles**, con un ancho de vía de 1,435 m.
  - La cuneta queda 30 cm por debajo.
  - «Arbolado» planta un árbol en cada alcorque.
- **Guardar en la biblioteca:** en «Sección tipo» de un vial seleccionado, con un nombre. Se guarda la sección y sus materiales en `Tipos de calle.ascalle`, en la carpeta de la biblioteca. Esos tipos salen en las tarjetas, en el grupo «En mi biblioteca», y al elegirlos en otro proyecto traen sus materiales (si no existen, se crean).
- Una calle peatonal ya no necesita calzada.
- `archisim tipos-calle out/`: todos los tipos uno al lado de otro, por grupos. Saca el proyecto, el IFC (validado) y la planta y la axonometría en SVG.

**Pendiente (resto de U3)**
- Rotondas y plazas: no son una sección, sino un elemento propio del cruce.
- Que al traer OpenStreetMap cada calle tome su tipo: carril bus, tranvía, carril bici o peatonal. Va con U7.

**Qué debe probar Antonio**
- `archisim tipos-calle out/` y abrir `out/tipos-calle.archisim`: mirar los 30 tipos en planta y en 3D. ¿Las medidas son las que usáis? ¿Falta alguno?
- Con un vial seleccionado, pulsar la tarjeta de «Tipo de vía» y elegir otro tipo.
- Cambiar una franja y sus materiales y pulsar «Guardar en la biblioteca». Después, en otro proyecto, elegirlo en «En mi biblioteca».

---

## 2026-11-01 (68) · U2, segunda parte: aceras hasta la línea de fachada

En la misma rama `bloque/u2-secciones` (pull request de U2). Sin cambios de formato.

**Hecho**
- **La calzada se queda en su sitio** cuando cambia la sección: ensanchar una sola acera ya no desplaza los carriles; la mitad de la calzada sigue donde la pone la sección propia del vial. Los cruces miden cada lado por separado.
- **Aceras hasta las parcelas**: botón en «Cambios de sección». Mide cada metro, a escuadra con el eje, dónde está la línea de fachada de las parcelas a cada lado y lleva la acera de fuera hasta ella:
  - empieza un tramo nuevo donde la línea se mueve más de 25 cm; cada tramo llega al punto más cercano de la línea, así que la acera nunca entra en la parcela;
  - pasada la última parcela (en los cruces, por lo general) la acera sigue con el ancho que tenía junto a ella;
  - los lados sin parcelas o sin acera por fuera se quedan como estaban; aceras de menos de 90 cm no se hacen;
  - sustituye los cambios de sección que hubiera (se deshace en un paso).
- `archisim calles out/`: tres parcelas a los lados de la Calle Nueva, con la fachada retranqueada 1,5 m en la segunda, y sus aceras llevadas hasta ellas.

**Pendiente (resto de U2)**
- Editar a mano el contorno del bordillo y de la acera en modo boceto, como el forjado.

**Qué debe probar Antonio**
- `archisim calles out/` y abrir `out/calles.archisim`: en la Calle Nueva, la acera norte da un salto de 1,5 m donde cambia la parcela y la calzada sigue recta.
- Dibujar dos parcelas con distinta línea de fachada junto a un vial, seleccionarlo y pulsar «Aceras hasta las parcelas».

---

## 2026-11-01 (67) · U2, primera parte: cambios de sección a lo largo de la calle

Rama `bloque/u2-secciones` (encima de U1), con pull request. Formato `.archisim` versión 62.

**Hecho**
- **Cambios de sección**: desde una distancia del inicio del eje, la calle pasa a otra sección, con una transición.
  - Si las dos secciones tienen las mismas franjas en el mismo orden, sus anchos cambian poco a poco a lo largo de la transición: una acera que se ensancha, un aparcamiento que se estrecha.
  - Si no, el cambio es de golpe en la mitad de la transición: por ejemplo, una calle que pasa a plataforma única.
  - Las marcas viales, las plazas de aparcamiento y los cruces usan la sección del punto donde están.
- En Propiedades del vial, grupo «Cambios de sección»: desde, transición, tipo de vía de partida y franjas una a una; «Añadir cambio de sección».
- IFC: los cambios en `ArchiSim_Road.Changes`, leídos al importar.
- `archisim calles out/`: la Calle Real ensancha sus aceras al sur de la avenida y la Calle del Agua pasa a plataforma única arriba.

**Pendiente (resto de U2)**
- Editar a mano el contorno del bordillo y de la acera en modo boceto, como el forjado.
- Aceras que siguen la línea de fachada de las parcelas.

**Qué debe probar Antonio**
- `archisim calles out/` y abrir `out/calles.archisim`: mirar en planta y en 3D la transición de la Calle Real y el cambio de la Calle del Agua.
- Con un vial seleccionado, «Cambios de sección» → «Añadir cambio de sección», cambiar el ancho de una acera y la transición.

---

## 2026-11-01 (66) · U1: rasante y cruces de las calles

Rama `bloque/u1-rasante-cruces`, con pull request. Formato `.archisim` versión 61 (la rasante de los viales y el radio de sus esquinas; los proyectos antiguos se abren con calles horizontales y esquinas de 4 m).

**Hecho**
- **Rasante**: cada vial puede llevar puntos a lo largo de su eje con su cota y un acuerdo vertical parabólico en cada uno. Calzada, bordillos, aceras y marcas viales la siguen.
  - En Propiedades del vial, grupo «Rasante»: puntos (en, cota, acuerdo), la pendiente de cada tramo, «Tomar del terreno» (un punto cada 20 m con acuerdos de 20 m), «Añadir punto» y «Horizontal».
  - En planta, la pendiente de cada tramo con su flecha hacia abajo y la cota de cada punto.
- **Cruces**: donde se encuentran dos viales de la misma planta se hace el cruce solo, sin guardarlo, así que sigue a las calles al moverlas:
  - en cruz, en T (una calle que acaba en otra, en su eje o en su bordillo) y en L (dos calles que acaban en el mismo punto);
  - la calzada sigue de una a otra, los bordillos doblan la esquina con su radio («Radio de esquina» en la sección, 4 m por defecto), recto donde siguen en línea y en punta por fuera de una L, y las aceras rellenan cada esquina.
- **El terreno se recorta bajo las calles**: ya no tapa la calzada.
- **IFC 4.3**: cada vial lleva su eje como `IfcAlignment` (planta y alzado con pendientes y acuerdos). Las piezas con pendiente van trianguladas y los cruces son piezas más del vial.
- **Traer el entorno**: con MDT, las calles siguen el terreno con su rasante y se cruzan.
- **Plantilla**: materiales «Aglomerado asfáltico» y «Bordillo de granito», que la herramienta Vial toma por defecto (antes la calzada salía de hormigón, blanca).
- `archisim calles out/`: unas calles en ladera con un cruce, tres T y una L.

**Pendiente**
- Rebajes de bordillo y pasos de peatones en los cruces: con las marcas viales (U4).
- La placa del cruce es horizontal, a la cota del primer vial en ese punto. Si las calles llegan con pendientes muy distintas queda un pequeño escalón en el borde del cruce.
- Las medianas se interrumpen en el cruce; falta elegir si se abre un paso en ellas.

**Qué debe probar Antonio**
- `archisim calles out/` y abrir `out/calles.archisim`. Mirar en planta las esquinas redondeadas y las pendientes de la Calle Real y la Calle del Agua, y en 3D cómo suben siguiendo el terreno.
- Dibujar dos viales que se crucen, y luego uno que acabe en el bordillo de otro: deben salir el cruce y la T solos. Mover uno: el cruce lo sigue.
- En un vial sobre terreno, Propiedades → Rasante → «Tomar del terreno». Cambiar una cota y un acuerdo y mirar la planta y el 3D.
- Cambiar el «Radio de esquina» en la sección de un vial.

---

## 2026-11-01 (65) · v0.78: G1–G7, E17, el edificio y H1–H7 en `main`

Unidos #123 a #137: detalle a 1:20 (E17), G1 a G7 (dibujo rápido, modo boceto, Pintar y Dividir cara, lámparas en los puntos de luz, árboles hoja a hoja, remates y huecos), el edificio de Florence Street, y la lista del 31/10: puertas en muros cortina (H1), agua transparente (H2), contra incendios, llaves de paso y placas solares (H3), ascensores (H4), trepadoras (H5), calles por tipos (H6) y traer el entorno (H7). Formato `.archisim` versión 60. Lo que hay que probar de cada uno está en sus entradas (51 a 64).

---

## 2026-11-01 (64) · H7: traer el entorno desde cartografía gratuita

Rama `bloque/h7-cartografia` (encima de H6), con pull request. Sin cambios de formato: lo que se trae son elementos de siempre. Detalle para Antonio en `docs/ENTORNO.md`.

**Hecho**
- **Archivo → Traer el entorno (Catastro, OpenStreetMap, MDT)…** (también soltando los ficheros en la ventana) y la orden `archisim cartografia`:
  - del **Catastro** (GML INSPIRE): cada parte de edificio, un volumen de Concepto por plantas con las plantas sobre rasante del Catastro; cada parcela, una Parcela con su referencia catastral;
  - de **OpenStreetMap** (.osm): las calles como viales con su tipo de vía según la clase de la calle (avenida, calle de uno o dos sentidos con aparcamiento, plataforma única), estrechadas al hueco entre las parcelas; los árboles y las filas de árboles como especies de la biblioteca (naranjo, plátano, jacarandá, palmera…); los edificios solo si no hay Catastro;
  - del **CNIG** (MDT en ASC): un terreno con sus puntos dentro del radio.
- Todo se coloca por la georreferencia y el norte del proyecto. Si el proyecto no está georreferenciado, toma la de los ficheros, con el origen en su centro y la cota ±0,00 en el terreno de ese punto. «Llevar el origen…» (`--centrar`) lo mueve aunque ya lo estuviera.
- No se traen los edificios que pisan los forjados del proyecto. Todo se deshace en un paso.
- Nuevo crate `archisim-carto` (lectores sin dependencias) y ficheros de prueba inventados (un pueblo de 4 × 4 manzanas), hechos con `scripts/make_carto_fixtures.py`.

**Pendiente**
- Las calles son horizontales, a la cota media del terreno; falta la rasante de los viales para calles en pendiente.
- Los cruces entre calles se solapan.
- Altura real de los edificios (LiDAR del PNOA) en una vuelta futura.

**Qué debe probar Antonio**
- Descargar de la Sede del Catastro los GML INSPIRE de edificios (`buildingpart`) y parcelas de su municipio, el `.osm` de la zona desde openstreetmap.org → Exportar, y la hoja MDT05 del CNIG en ASC.
- Abrir su proyecto georreferenciado y hacer Archivo → Traer el entorno con esos ficheros. Mirar en planta y en 3D que los edificios y las calles caen donde deben.
- Sin descargar nada: `archisim cartografia crates/archisim-carto/tests/fixtures/pueblo-catastro.gml crates/archisim-carto/tests/fixtures/pueblo.osm crates/archisim-carto/tests/fixtures/pueblo-mdt05.asc --salida out/entorno.archisim` y abrir `out/entorno.archisim`.

---

## 2026-11-01 (63) · H6: calles por tipos

Rama `bloque/h6-calles` (encima de H5), con pull request. Formato `.archisim` versión 60 (la sección de los viales por franjas; los ficheros antiguos se abren con la sección clásica de sus medidas).

**Hecho**
- **Tipo de vía** al dibujar o editar un vial: calle de doble sentido con aparcamiento, de un sentido con aparcamiento, de plataforma única, con aparcamiento en batería, con carril bici, avenida con mediana arbolada y bulevar con paseo central. Es solo el punto de partida:
  - la sección se cambia **franja a franja**, de izquierda a derecha mirando en el sentido del eje: carril, aparcamiento, bordillo, acera, carril bici, alcorques o mediana, cada una con su ancho; se añaden, se quitan y se reordenan;
  - **aparcamiento** en línea, en batería o en espiga (pone el ancho usual a sus franjas y dibuja las plazas);
  - **plataforma única** (todo al mismo nivel, sin bordillo alto);
  - **orejas** en el acerado: la acera se ensancha sobre el aparcamiento entre dos distancias del eje, a la izquierda o a la derecha (el «quiebro» de las esquinas y los pasos);
  - **pasos de peatones** a una distancia del inicio, con su ancho; el botón «Añadir orejas» pone las dos orejas del último paso.
- **Marcas viales**: líneas entre carriles discontinuas, plazas de aparcamiento (no donde hay oreja) y cebreados, en planta y en 3D, del material «marcas viales».
- Materiales propios para alcorques, carril bici y marcas viales (si no se eligen, los de acera o calzada).
- **Arbolado**: en un vial con alcorques, el grupo «Arbolado» de sus propiedades planta un árbol cada 6 m por cada franja (naranjo, jacarandá, plátano de sombra, tipuana o palmera datilera), como plantación que luego se edita como cualquier otra.
- IFC 4.3: un `IfcPavement` por franja (también carril bici, mediana y alcorques) e `IfcKerb`; la sección entera en `ArchiSim_Road.Section` para leerla de vuelta.
- La demo lleva un paso de peatones delante de la casa; el edificio de Florence Street, un paso con orejas a los dos lados.

**Pendiente**
- Los viales siguen siendo de tramos rectos; las esquinas entre dos viales (cruces) no se resuelven solas.
- Las marcas viales no van al IFC.

**Qué debe probar Antonio**
- Exterior → Vial: en Propiedades, elegir «Avenida con mediana arbolada», dibujar el eje con dos clics e Intro.
- Con el vial seleccionado, en «Sección tipo»: cambiar una franja a carril bici, quitar una de aparcamiento, pasar el aparcamiento a batería, añadir un paso de peatones y sus orejas. Mirar la planta y el 3D.
- En «Arbolado», pulsar «Naranjo» y ver los árboles en los alcorques.

---

## 2026-11-01 (62) · H5: trepadoras y fachadas vegetales

Rama `bloque/h5-trepadoras` (encima de H4), con pull request. Sin cambios de formato.

**Hecho**
- **Trepadora** (Objetos → Vegetación): una planta sobre un paño de muro, de ancho y alto dados, con su soporte. Detalle en `docs/VEGETACION.md` §6 bis.
  - Soportes: cables de acero con sus anclajes, malla de acero sobre separadores, celosía de madera a 45° o ninguno.
  - Especies: hiedra, parra virgen, jazmín estrellado, buganvilla y glicinia.
  - Los tallos salen del suelo y se abren hacia arriba y a los lados, con hojas y flores; «Cuánto cubre» y «Variación».
  - Planta propia, 3D sin líneas de contorno en las hojas, e IFC `IfcGeographicElement` VEGETATION.
- **Fachada vegetal**: tres acabados nuevos en la plantilla, «Fachada vegetal · hiedra», «… jardín vertical» y «… parra virgen en otoño».
  - Pintados en una cara de muro (o como capa exterior de un tipo de muro), le salen hojas en 3D, en el render y en el glTF: unas 450 por m², siempre las mismas.
  - Las hojas son de la fachada: no salen en secciones ni alzados, como los ladrillos.
- La demo lleva una buganvilla en cables en la fachada oeste y la fachada norte vestida de hiedra. Fotos con `ARCHISIM_TREPADORAS_OUT=carpeta cargo test -p archisim-app climber_pictures`, tras `archisim demo out/`.

**Pendiente**
- Las hojas de la fachada vegetal son del color de su material, todas iguales; se podría variar el tono.

**Qué debe probar Antonio**
- Abrir la demo en 3D y mirar la fachada norte (hiedra) y la oeste (buganvilla en cables).
- Colocar una Trepadora desde Objetos → Vegetación contra un muro. En sus propiedades de tipo, cambiar especie, soporte y «Cuánto cubre».
- Pintar con Pintar la cara de un muro con «Fachada vegetal · jardín vertical».

---

## 2026-11-01 (61) · H4: ascensores

Rama `bloque/h4-ascensores` (encima de H3), con pull request. Formato `.archisim` versión 59 (los ascensores).

**Hecho**
- **El ascensor como elemento** (herramienta Ascensor en Arquitectura, tecla AS): un clic en el centro del hueco; Espacio gira las puertas. Va desde la planta en la que se coloca hasta la más alta (o la que se elija) y para en todas las de en medio. Lleva:
  - hueco con sus muros (o sin ellos, con grueso 0, si el hueco ya está dibujado con muros, como en el edificio);
  - foso bajo la primera parada, con su escalera de pates, y huida sobre la última, con su techo;
  - puertas de piso telescópicas en cada parada, con marco y botón de llamada;
  - guías, contrapeso, cables y máquina;
  - cabina con suelo, paredes, espejo, pasamanos, botonera y luz de techo (que se enciende de noche). Se dibuja en la planta que se elija.
- **Modelos** (EN 81-20 y EN 81-70): 450 kg (accesible tipo 1), 630 kg (tipo 2), 1000 kg, 1275 kg (tipo 3) y montacamillas de 1600 kg. Cada uno trae su cabina, su puerta y su hueco; todo se puede cambiar a mano en Propiedades.
- **Integración con el proyecto**: abre su hueco en los forjados que atraviesa (también en el de la primera parada si tiene foso) y lo vuelve a cerrar al moverlo o borrarlo. Se elige en todas las plantas que cruza.
- **Planta**: el hueco cortado, la cruz del vacío, la cabina (a trazos en las plantas en las que no está), guías y contrapeso, la puerta de piso, y el nombre con la carga.
- **IFC**: `IfcTransportElement` ELEVATOR con `ArchiSim_Elevator`, que se lee de vuelta. El hueco va como pieza aparte, que la importación salta.
- **Comprobación CTE**: cabina de 1,00 × 1,25 m como mínimo (1,10 × 1,40 m en edificios de otros usos de más de 1.000 m²) y puerta de 0,80 m, en Accesibilidad.
- **La cabina sola**, para un hueco dibujado con muros: la familia «Cabina de ascensor» en Objetos → Ascensores (`IfcTransportElement`).
- El edificio de Florence Street lleva su ascensor de 630 kg en el hueco del núcleo, de planta baja a la cubierta.
- Para que quepa la ficha, Ejes queda solo en Estructura (la tecla X sigue igual).

**Pendiente**
- Las puertas de piso son siempre telescópicas de dos hojas. Ascensores con dos embarques (cabina pasante) y escaleras mecánicas, si hacen falta.

**Qué debe probar Antonio**
- Abrir un proyecto con varias plantas, Arquitectura → Ascensor, clic donde va el hueco. Mirar la planta baja (foso a trazos, cabina) y las de arriba (cruz del hueco, puerta), y el 3D cortado con la caja de sección para ver la cabina, el foso y la huida.
- Moverlo: los huecos de los forjados le siguen. En Propiedades, cambiar el modelo a 1000 kg y la última parada.
- En el edificio (`archisim edificio out/`), el ascensor del núcleo en todas las plantas.

---

## 2026-11-01 (60) · H3: protección contra incendios, equipos de agua y placas solares

Rama `bloque/h3-incendios` (encima de H2), con pull request. Formato `.archisim` versión 58 (clases nuevas de aparatos y la red de protección contra incendios).

**Hecho**
- **Protección contra incendios**, como aparatos de Instalaciones, cada uno con su modelo 3D, su símbolo en planta y su clase IFC:
  - rociador (`IfcFireSuppressionTerminal` SPRINKLER);
  - BIE (HOSEREEL);
  - extintor;
  - detector de humo (`IfcSensor`);
  - pulsador y sirena (`IfcAlarm`);
  - alumbrado de emergencia y señal de salida (`IfcLightFixture` SECURITYLIGHTING; se encienden de noche).
- Los símbolos de planta van en rojo, como UNE 23032; la señal de salida, en verde. Tubería del sistema nuevo «Protección contra incendios», en rojo, e IFC FIREPROTECTION.
- **Equipos de agua**, con el color de su red: llave de paso (las dos cuñas del símbolo de siempre y su maneta en 3D), contador, depósito, grupo de presión y termo.
- **Placas solares**: fotovoltaicas y captadores térmicos (`IfcSolarDevice`). La caja del aparato es la fila: el ancho da los módulos (1,13 m cada uno) y la inclinación sale del alto sobre el fondo (planas si el alto es de 5 cm o menos). En Propiedades, módulos, inclinación y potencia pico (o superficie de captación).
- **Ficha Instalaciones** reordenada para que quepa en su rejilla: Clima (radiador, rejilla, difusor), Incendios, Equipos de agua y Placas solares; las demás clases se eligen en el «Tipo» del aparato, que ahora enseña solo las de su familia.
- **Comprobación DB-SI 4** (Colaboración → Comprobación CTE, sección nueva):
  - lo que pide la tabla 1.1 según el uso y la superficie (BIE, alarma, detección; contrastado con el texto de 2025);
  - extintores a 15 m de todo punto (en viviendas, solo de las zonas comunes);
  - BIE a 25 m y a no más de 50 m entre ellas;
  - pulsadores a 25 m;
  - rociadores: uno por cada 21 m², a 4,6 m como mucho;
  - detectores: uno por cada 60 m²;
  - luces de emergencia por planta.
  - Detalle en `docs/CTE.md`.
- La demo lleva llave de paso, extintor, detector, emergencia y una fila de placas en la cubierta. El edificio de Florence Street lleva extintor, emergencia y señal de salida en cada rellano, y placas en el pabellón. `archisim instalaciones out/` las pone todas.

**Pendiente**
- Las distancias del SI 4 son en línea recta, no por el recorrido. La alarma de Pública Concurrencia (por ocupación), la columna seca y los hidrantes no se comprueban todavía.

**Qué debe probar Antonio**
- `cargo run --release -p archisim-cli -- instalaciones out/` y abrir `out/instalaciones.archisim`: en la planta primera, los aparatos de incendios; en la baja, la llave de paso, el contador, el termo y el grupo de presión; las placas encima. Mirar los símbolos en planta y el 3D.
- En la ficha Instalaciones → Incendios, colocar un extintor y, en su Tipo, cambiarlo a BIE o a rociador.
- En el edificio, Comprobación CTE → «Protección contra incendios (DB-SI 4)».

---

## 2026-10-31 (59) · H1 y H2: puertas en muros cortina, locales cerrados por ellos y agua transparente

Ramas `bloque/h1-muro-cortina` y `bloque/h2-agua` (encima), con pull request cada una. Formato `.archisim` versión 57 (puertas de los muros cortina). Es el principio de la lista de Antonio del 31/10/2026 (H1–H7: muros cortina, incendios, ascensores, placas solares y agua, trepadoras, calles y cartografía).

**Hecho**
- **Puertas en muros cortina** (H1): una puerta de cualquier tipo de la biblioteca ocupa la celda de abajo de un paño, hasta el primer travesaño que quede a 2,00 m o más (si hay travesaños más bajos, la celda los junta). Se quitan los vidrios y el marco de abajo de esa celda; la puerta se hace con su familia a la medida del hueco. Mano y lado hacia el que abre, como en los muros.
  - En Propiedades del muro cortina, grupo «Puertas»: añadir en el paño N, cambiar paño, tipo, mano y lado, quitar.
  - Planta con el símbolo de la puerta a su escala, 3D, IFC (`IfcDoor` agregada al `IfcCurtainWall`, con su tipo) e importación de vuelta.
- **Los muros cortina cierran locales** (como «delimitación de habitación» de Revit): la varita y los locales que siguen a sus muros los cuentan. El contorno del edificio (cara exterior) sigue siendo el de los muros.
- En el edificio de Florence Street: las fachadas de vidrio de las viviendas tienen su puerta balconera de acero y vidrio, y el pabellón dos puertas al jardín. 86 de sus 117 locales quedan cerrados por muros o muros cortina.
- **Agua transparente** (H2): el material de categoría «agua» deja ver el fondo en la vista 3D (55 % de opacidad), en el render (como vidrio) y en el glTF.

**Pendiente**
- El resto de la lista (H3–H7), en las ramas siguientes.

**Qué debe probar Antonio**
- `cargo run --release -p archisim-cli -- edificio out/` y abrir `out/edificio.archisim`. En la planta 1, mirar las fachadas de vidrio: cada una con su puerta dibujada y su apertura. Seleccionar un muro cortina y, en Propiedades → Puertas, cambiar la puerta de paño, de tipo y de mano.
- Con la varita, clic dentro de una vivienda junto a la fachada de vidrio: el local debe cerrarse contra el muro cortina.
- Abrir la demo, ponerse en 3D sobre la piscina: se ve el fondo y su pendiente a través del agua.

---

## 2026-10-31 (58) · El edificio de Florence Street y vuelta de velocidad

Rama `bloque/edificio` (sobre `bloque/g7-huecos`), con pull request. Sin cambios de formato.

**Hecho**
- **`archisim edificio`**: el edificio de viviendas del máster de Antonio rehecho entero con ArchiSim (`crates/archisim-cli/src/edificio.rs`, descrito en `docs/EDIFICIO.md`).
  - Zócalo de ladrillo con café, oficina, helechera, bicicletas y trasteros.
  - 24 viviendas en cuatro plantas, alrededor de un núcleo de hormigón con escalera y patio.
  - Cubierta con jardín y pabellón de invierno.
  - Estructura, instalaciones, 117 locales, secciones, alzados, siete planos y entorno.
  - CTE: 0 incumplimientos.
- **`archisim medir proyecto <fichero>`**: mide un proyecto cualquiera (abrir, 3D con los triángulos por clase de elemento, IFC en los dos sentidos, CTE, mediciones, axonometría, secciones y plantas). Además, `ARCHISIM_MEDIR_PROYECTO` lleva la prueba de la escena 3D a ese proyecto.
- **Vuelta de velocidad** (tabla de antes y después en `docs/EDIFICIO.md`):
  - montar el edificio con sus planos: 146 s → 13 s;
  - secciones: 4–5 s → 0,6–0,9 s;
  - alzados: 11 s → 3 s;
  - axonometría de los planos: 768 MB → 69 MB;
  - IFC: 158 MB → 79 MB;
  - glTF: 663 MB → 179 MB.
  - Cómo:
    - las secciones no fabrican los muebles que no ven;
    - en los dibujos, los muebles van simplificados a celdas de 3 cm (`solid::with_coarse_props`);
    - la axonometría quita lo tapado (`axo::drop_hidden`);
    - el plano de presentación calcula cada dibujo una vez;
    - las mallas del IFC comparten vértices (`step::weld`);
    - el glTF escribe cada mueble una vez y lo coloca en cada objeto;
    - el PDF reutiliza los planos ya dibujados.
- **Alzados automáticos** medidos sobre el edificio (no sobre sus muebles ni sus vecinos) y nombrados por el norte verdadero.

**Pendiente**
- La lista de lo que falta, en `docs/EDIFICIO.md`. Lo primero:
  - puertas en muros cortina;
  - muros cortina que cierran locales;
  - protección contra incendios;
  - ascensor;
  - placas solares;
  - trepadoras en fachada.
- Los planos con alzados de fachadas de vidrio siguen pesados: el DXF del A-06 pesa 147 MB y el PDF tarda 32 s.

**Qué debe probar Antonio**
- `cargo run --release -p archisim-cli -- edificio out/`
- Abrir `out/edificio.archisim` en la aplicación, `out/edificio.ifc` en un visor y `out/edificio-planos.pdf`.
- Decir si se parece al edificio del máster y por qué hueco seguimos.

## 2026-10-31 (57) · Huecos de G3–G5 cerrados

Rama `bloque/g7-huecos` (sobre `bloque/g6-remates`), con pull request. Formato `.archisim` versión 56: pintura de piezas por material.

**Hecho**
- **Dividir cara en todas las caras.**
  - El botón abre un menú según el elemento:
    - forjados, pilares, vigas y zapatas: cara de arriba y cara de abajo, en planta;
    - cubierta: intradós;
    - muros: cara exterior e interior;
    - en todos: «otra cara (pinchándola en 3D)».
  - Con esta última, el siguiente clic en 3D elige la cara: un faldón de cubierta (se dibuja en planta), un lado de un pilar, de una viga o de una zapata, o el canto de un forjado.
  - Las caras que están de pie se dibujan en alzado, vistas desde fuera, en una vista propia con el contorno de la cara de referencia.
  - Cada zona se pinta con Pintar pinchando dentro de ella en 3D. Los faldones divididos se ven en la planta de la cubierta.
- **Pintar escaleras, barandillas y muros cortina**, en 3D: se pintan todas las piezas del mismo material que la que pinchas. Por ejemplo, todas las huellas, todos los montantes o todos los paneles.
- **Lámparas puestas como objeto = puntos de luz completos.**
  - En el plano de instalaciones salen con el símbolo de punto de luz, su «C1» y la línea del circuito.
  - En el IFC van en el sistema «Alumbrado».
- **Tuberías y conductos con detalle:**
  - tuberías: abrazadera cada 1,5 m y manguito de unión cada 3 m;
  - conductos: brida cada 1,2 m y en sus extremos.
- **Vegetación que faltaba, de cerca:**
  - palmeras datileras: folíolo a folíolo, plegados y caídos, con su raquis;
  - palmitos: abanicos con sus puntas colgando;
  - gramíneas: hojas plegadas por el nervio;
  - pitas: dientes en los bordes y espina en la punta;
  - retama: tallos verdes finos;
  - salicornia: tallos carnosos articulados.

**Pendiente**
- Pintar no llega a las piezas de los muebles de Técnica (siguen con la barra del objeto de la Maqueta).

**Qué debe probar Antonio**
1. En 3D, elige un pilar → Dividir cara → «Otra cara» y pincha un lado. Dibuja un rectángulo de 1 m de alto, Aceptar. Luego Pintar dentro: solo se pinta esa franja.
2. Elige una cubierta inclinada → Dividir cara → «Un faldón…» y pincha un faldón. Dibuja una zona y píntala: se ve en 3D y en la planta de la cubierta.
3. En 3D, Pintar sobre una huella de una escalera: cambian todas las huellas.
4. Pon un colgante desde la Maqueta y mira el plano de instalaciones: sale como punto de luz C1.
5. En Exterior, mira de cerca una palmera, un palmito, una pita y una retama.

---

## 2026-10-31 (56) · Remates de G2–G5: muros en alzado, zonas en el render, lámparas que cuentan y cipreses

Rama `bloque/g6-remates` (sobre `bloque/g4-instalaciones`), con pull request. Sin cambios de formato.

**Hecho**
- **Dividir cara de un muro**, en modo boceto y en alzado. Con un muro elegido, Dividir cara pregunta qué cara: exterior o interior.
  - Se abre una vista de dibujo propia con la cara del muro (la exterior vista desde fuera) y sus puertas y ventanas en gris como referencia.
  - Las zonas se dibujan con las órdenes de siempre. Al aceptar, cada contorno cerrado es una zona de la fachada, que toma el acabado que se veía.
  - Con Pintar, un clic dentro de la zona pinta solo esa zona.
  - La vista del boceto desaparece y se vuelve a la planta. Todo es un solo paso de Deshacer.
- **Editar contorno de un muro** = su perfil en alzado, como el «Editar perfil» de Revit, con las mismas herramientas.
  - El contorno mayor es el muro y los de dentro son huecos. Un hastial sube el muro hasta su punta.
- **Las zonas pintadas de las caras** (G3) salen ya en la imagen realista y en el modelo 3D exportado (glTF), con su material.
- **Lámparas puestas como objeto** (colgantes, plafones y apliques de la Maqueta): cuentan como puntos de luz del circuito C1 en la comprobación del REBT. No cuentan si ya hay un punto de luz debajo, a menos de 30 cm.
- **Ciprés y enebros hoja a hoja**: ramitas de escamas planas alrededor de un núcleo denso.
  - Cada planta tiene un tope de triángulos que descuenta ya la madera: unos 78 000 de cerca y 15 000 a media distancia.

**Pendiente**
- La retama sigue con sus ramitas verdes (ya son tallos, no masas).
- Las zonas de una cara de muro se pintan en 3D; en planta no se ven, porque la cara está de canto.

**Qué debe probar Antonio**
1. En planta, elige un muro de fachada (Tab si hay un eje encima) → Dividir cara → Cara exterior. Dibuja con Rectángulo un zócalo de 80 cm a lo largo y pulsa Aceptar.
2. En 3D, Pintar con un material y pincha en el zócalo: solo se pinta el zócalo.
3. Con el muro elegido, Editar contorno: dibuja un hastial (borra la línea de arriba y une las esquinas con un vértice más alto) y Aceptar.
4. Pon un colgante como objeto en un local y mira la comprobación del CTE (circuitos): C1 tiene un punto más.

---

## 2026-10-31 (55) · G4 y G5: lámparas en los puntos de luz, instalaciones con detalle y árboles hoja a hoja

Rama `bloque/g4-instalaciones` (sobre `bloque/g3-pintar`), con pull request. Formato `.archisim` versión 55: el punto de luz guarda su lámpara.

**Hecho**
- **Punto de luz con su lámpara** (G4). En Propiedades del punto de luz hay un grupo «Lámpara» con tarjetas en 3D:
  - «Empotrable» (el de siempre, ahora con aro y difusor);
  - las lámparas del proyecto (colgantes, plafones y apliques);
  - las de cada una de las ocho colecciones: al elegir una, se carga en el proyecto.
  - El aparato toma el tamaño de la lámpara y mantiene arriba su cota (en el techo).
  - De noche la pantalla se enciende como la de los objetos.
  - El IFC la escribe (`ArchiSim_Device.Fixture`) y la lee de vuelta si el proyecto tiene esa lámpara.
- **Instalaciones con el detalle de los muebles** (G4), modelos en `archisim_props::fine::services`:
  - interruptor y conmutador con tecla basculante y piloto;
  - enchufe con su copa, orificios y tomas de tierra; el de 25 A, más grande y con piloto rojo;
  - toma de TV con sus dos conectores, y de datos con su RJ45 y su tapa;
  - cuadro con puerta, mirillas ahumadas y fila de automáticos;
  - radiador de aluminio por elementos, con colectores, llave termostática, detentor, purgador y soportes;
  - rejilla con lamas inclinadas, difusor de techo con sus anillos, caldera mural con panel y tuberías;
  - montante de cobre con abrazaderas, y bajante con sus copas y abrazaderas.
  - En IFC, el cuerpo de cada aparato es ahora ese modelo (triángulos), en lugar de una caja.
- **Árboles y arbustos hoja a hoja** (G5): de cerca, cada mata de hojas anchas, finas (olivo, romero) o de acículas (pino) es un núcleo pequeño y oscuro con hojas sueltas alrededor: plegadas por el nervio y curvadas, a dos caras. Las flores son florecillas sueltas.
  - Cada árbol tiene un tope de hojas, unos 80 000 triángulos de cerca. A media distancia lleva menos hojas y más grandes; de lejos sigue como antes.
  - Ciprés, retama, palmeras, gramíneas y suculentas no cambian.
- Fotos de los aparatos sin la app: `archisim instalaciones out/` y luego `ARCHISIM_INSTALACIONES_OUT=carpeta cargo test -p archisim-app services_pictures`.

**Pendiente**
- Poner una lámpara de la Maqueta (un objeto) y que cuente como punto de luz en los circuitos, o al revés: de momento se elige la lámpara desde el punto de luz.
- Ciprés y retama hoja a hoja (sus escamas y ramitas siguen en masas).

**Qué debe probar Antonio**
1. `archisim instalaciones out/` y abre `out/instalaciones.archisim`. Selecciona la luz del salón: en Propiedades → Lámpara tiene el «Colgante de comedor».
2. Elige «Nórdico cálido» y pincha otra lámpara: en 3D (F3) cuelga la nueva. Prueba Empotrable.
3. Mira de cerca en 3D un enchufe, un interruptor, el cuadro y un radiador.
4. En Exterior, pon un olivo y un árbol frondoso y acércate en 3D: hojas sueltas, no bolas.

---

## 2026-10-31 (54) · G3: Pintar y Dividir cara en la barra

Rama `bloque/g3-pintar` (sobre `bloque/g2-boceto`), con pull request. Formato `.archisim` versión 54: caras pintadas de más elementos y zonas de caras.

**Hecho**
- **Pintar** en la barra de Modificar, siempre a mano, en todas las disciplinas.
  - Ahora pinta la cara pinchada de muros y volúmenes, y también de **forjados** (cara de arriba, de abajo y el canto de cada arista), **cubiertas** (cada faldón, el sofito y el frente de cada alero), **pilares, vigas y zapatas** (arriba, abajo y cada lado según hacia dónde mira).
  - Mejor en 3D. En planta pinta la cara de arriba de lo que pinches.
- **Dividir cara** en la misma barra, con un forjado, una zapata, un pilar o una viga elegidos.
  - Se abre el modo boceto de G2 sobre su cara de arriba, sin ocultar el elemento.
  - Cada contorno cerrado que dibujes es una zona. Al volver a dividir, las zonas existentes salen como líneas.
  - Con Pintar, un clic dentro de una zona pinta solo esa zona; fuera, la cara entera.
- Las zonas pintadas se ven:
  - en 3D, sobre la cara;
  - en planta, con su color.
  - Sirven para dibujar pavimentos distintos sobre un forjado.
- Intro acepta el boceto aunque antes se haya usado una orden (ya no la repite).

**Pendiente**
- Dividir las caras verticales (muros) en modo boceto: para eso hace falta dibujar en alzado. Los muros siguen dividiéndose con aristas en 3D (Concepto).
- El perfil en alzado del muro en modo boceto, por la misma razón.
- El render y el glTF todavía no dibujan las zonas, solo la pintura de caras enteras.

**Qué debe probar Antonio**
1. En 3D, pulsa Pintar, elige un material en Propiedades y pincha la cara de arriba de un forjado, el canto, un faldón de cubierta y un lado de un pilar.
2. En planta, elige un forjado y pulsa Dividir cara. Dibuja un rectángulo dentro y pulsa Aceptar (o Intro).
3. Pintar y pincha dentro del rectángulo: en planta se ve la zona coloreada y en 3D también.
4. Guarda, cierra y abre de nuevo: la pintura y las zonas siguen.

---

## 2026-10-31 (53) · G2: modo boceto como en Revit

Rama `bloque/g2-boceto` (sobre `bloque/g1-rapidos`), con pull request. Sin cambios de formato.

**Hecho**
- **Editar contorno** de forjados, cubiertas y terreno, desde la barra de Modificar (primer botón cuando hay uno elegido) o desde Propiedades.
- Al entrar, el elemento se oculta y su contorno vuelve como **líneas sueltas en magenta**, una por arista, en la capa «Boceto». Una barra arriba del dibujo trae las herramientas:
  - para dibujar: línea, rectángulo, polígono, arco y círculo;
  - para modificar: esquina (recortar o alargar dos líneas hasta que se encuentren), recortar, alargar, partir, desfase, mover, copiar y borrar;
  - Aceptar (Intro) y Cancelar.
- Valen también las órdenes escritas, los forzados y las cotas temporales de siempre.
- **Aceptar**: las líneas tienen que cerrar contornos. En un forjado, el mayor es su borde y los de dentro sus huecos; una cubierta o un terreno, un solo contorno. Los arcos entran como tramos cortos. Si quedan extremos sueltos, no se acepta y salen marcados con un círculo rojo.
- Al aceptar, el elemento toma el contorno, las líneas desaparecen y todo queda en **un solo paso de Deshacer**. Cancelar deja el proyecto y el historial como estaban.
- La cubierta guarda la pendiente de cada faldón que sigue sobre su arista, y los faldones nuevos toman la del más cercano. El terreno guarda la cota de los puntos que siguen en su sitio, y los nuevos toman la del más cercano.

**Pendiente**
- El perfil en alzado del muro sigue con su ventana propia; pasarlo al mismo modo boceto (en el alzado) va con G3, que usa este modo en las caras.

**Qué debe probar Antonio**
1. En una planta, elige un forjado. En la barra de Modificar, «Editar contorno».
2. Borra una línea y pulsa Aceptar: debe quejarse y marcar los dos extremos sueltos.
3. Dibuja con Línea, o usa Esquina, Recortar y Alargar, hasta cerrar el contorno, y Aceptar. Ctrl+Z lo deshace de una vez.
4. Dibuja un rectángulo dentro del forjado y Aceptar: queda como hueco.
5. Lo mismo con una cubierta: mira que los faldones conservan su pendiente.

---

## 2026-10-31 (52) · G1: arreglos rápidos de la lista del 31/10

Rama `bloque/g1-rapidos` (sobre `bloque/e17-detalle`), con pull request. Formato `.archisim` versión 53 (los elementos de dibujo pueden ir en un grupo).

Lista de Antonio del 31/10 (antes de la velocidad), repartida en cinco bloques:
- G1, arreglos rápidos (este);
- G2, modo boceto como en Revit;
- G3, Pintar y Dividir cara en la barra;
- G4, luminarias e instalaciones con detalle;
- G5, vegetación hoja a hoja.

**Hecho**
- **Importar DXF**: antes de entrar, una ventana con las unidades del dibujo y el tamaño que tendrá. ArchiSim las supone por el tamaño: un DXF que dice milímetros (o nada) y mide unos centímetros está dibujado en metros, como muchos. Por eso las copas de árbol salían diminutas y con líneas gordas.
- **Bloques como grupos**: cada bloque colocado del DXF entra como un grupo. Un clic elige el bloque entero; Mayús y clic lo quita. Clic derecho → Desagrupar, o Agrupar varias líneas elegidas. Al copiar un grupo, la copia es un grupo propio.
- **Líneas finas** en las vistas de dibujo (barra inferior).
- **Sin marcas comerciales** en la aplicación. Las teclas se llaman ahora «Dos letras», «Órdenes» y «Una letra». Sin aviso al crear una vista de dibujo ni un detalle.
- **Armado**:
  - ficha «Armado» en Estructura: clic en un pilar, una viga, una zapata o un forjado y se arma con lo habitual; queda elegido para cambiar sus barras en Propiedades. Sigue hasta Esc.
  - en planta a 1:50 o más:
    - las barras y el cerco de los pilares cortados, con su rótulo;
    - una barra de cada malla de zapatas y forjados con sus patillas abatidas, la superior a trazos, y su rótulo («Ø12 c/20», «sup.», «inf.»);
    - el rótulo de cada viga a lo largo de ella, en la planta del forjado que lleva.
- `archisim armado out/` saca también `armado-planta-0-50.svg` y `armado-planta-1-50.svg`.

**Qué debe probar Antonio**
1. Abre una vista de dibujo, Archivo → Importar DXF y elige el DXF de árboles del estudio. La ventana debe decir metros y un tamaño razonable; al importar, las copas a su tamaño y con líneas finas. Un clic en una copa la elige entera.
2. Pulsa el interruptor «Líneas finas» de la barra inferior en esa vista.
3. `cargo run -p archisim-cli -- armado out/` y abre `out/armado-planta-0-50.svg` y `out/armado-planta-1-50.svg`.
4. En un proyecto con pilares, Estructura → Armado y haz clic en uno: se arma y Propiedades enseña sus barras.

---

## 2026-10-31 (51) · E17: detalle en alzado y sección

Rama `bloque/e17-detalle`, con pull request. Formato `.archisim` versión 52 (un calco puede mostrar solo un rectángulo de lo que calca).

**Hecho**
- **Fachadas en alzados y secciones** a 1:50 o más (1:20, 1:10…): cada pieza de la fachada (ladrillos, bloques, paneles, placas, aplacados) dibujada con sus juntas, con los dinteles a sardinel y el frente de forjado; en sección, las tendeles cruzan la hoja de ladrillo cortada. A 1:100 o menos, como antes (la cara lisa).
- **Armado en sección** a 1:50 o más: puntos donde la barra cruza el plano de corte (las de pilares y vigas cortados) y líneas de las barras que van a lo largo del corte (longitudinales, cercos, mallas de zapatas y forjados con sus patillas).
- **Despiece de armaduras** (Archivo → «Despiece de armaduras (PDF)…»): hojas A3 con el cajetín de las de carpinterías. Por elemento (zapatas, pilares, vigas, forjados), cada forma de barra con su **marca**, su **forma dibujada** con la longitud de cada tramo en cm (patillas incluidas, cercos con sus dos lados), diámetro, número, longitud de una y de todas y peso; al final, el acero B 500 S por diámetros. Las barras son las mismas del 3D, las mediciones y el IFC; las de forjado cortadas por un hueco llevan marca propia.
- **Vista de detalle de una zona de una sección**: en las propiedades de una pestaña de sección o alzado, grupo «Detalle», botón «Vista de detalle de una zona»; dos clics marcan un rectángulo y se crea una vista de dibujo «Detalle de <sección>» a 1:10 con esa zona debajo, en gris, para dibujar encima con las órdenes de AutoCAD. Se coloca en un plano como cualquier vista de dibujo.
- `archisim fachadas out/` saca además `fachadas-alzado.svg` (alzado sur) y `fachadas-seccion.svg` a 1:50; `archisim armado out/` saca `armado-seccion.svg` a 1:20.

**Pendiente**
- El despiece no dibuja todavía los radios de doblado (las patillas van a escuadra) ni los solapes.
- Los valores de las comprobaciones del armado (recubrimientos, cuantías mínimas, separaciones) siguen pendientes de que Antonio los confirme.
- En sección, la trama de la hoja de ladrillo sigue debajo de las juntas; si molesta a 1:20, se quita cuando hay despiece.

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- fachadas out/` y abre `out/fachadas-alzado.svg` y `out/fachadas-seccion.svg`: aparejos a 1:50, dinteles, frentes de forjado y tendeles en la sección.
2. `cargo run -p archisim-cli -- armado out/` y abre `out/armado-seccion.svg` (1:20): pilares con sus barras y cercos, viga con sus barras, zapatas con su malla.
3. Abre `out/armado.archisim` en la aplicación, Archivo → «Despiece de armaduras (PDF)…», y mira las formas, marcas, pesos y el cuadro por diámetros.
4. En la misma, abre la sección A, en sus propiedades pulsa «Vista de detalle de una zona», marca dos esquinas sobre un nudo pilar–viga: debe abrirse la vista de dibujo con esa zona en gris; dibuja encima con LINEA.

---

## 2026-10-31 (50) · v0.77: E2, E7, E9, E11, E13 y remates en `main`

Unidos #117 a #122: galerías visuales (E2), vistas de dibujo y calcos (E7), fachadas pieza a pieza (E9), hormigón armado (E11), instalaciones segunda vuelta (E13) y los remates de E15 y E6. Formato `.archisim` versión 51. Lo que hay que probar de cada uno está en sus entradas (44 a 49).

---

## 2026-10-31 (49) · Remates: anclajes en 3D y en alzado (E15) y hueco de muro en más carpinterías (E6)

Rama `bloque/remates-e15-e6` (sobre `bloque/e13-instalaciones`), con pull request. Sin cambios de formato.

**Hecho**
- **Mover en alzado y sección** (E15): en una pestaña de alzado o sección, arrastra un objeto, una puerta o una ventana.
  - Se mueve a lo largo de la sección y en altura.
  - Sus esquinas, los medios de sus lados y su centro se pegan a las esquinas de lo dibujado (con un círculo donde se pega) y a las líneas de las plantas.
  - Al soltar, un objeto cambia su sitio y su altura sobre la planta; una puerta o ventana, su posición en el muro y su antepecho.
- **Mover en 3D** (E15): el mueble que arrastras, si no lo ha pegado una pared, se pega por sus esquinas, medios y centro a los de los muebles de al lado (a menos de 5 cm).
- **Hueco de muro y accesorios** (E6) ya también en la **ventana de guillotina**, las **puertas correderas** (normal y empotrada) y la **puerta pivotante**, como en la practicable:
  - posición del marco y su retranqueo;
  - mocheta;
  - dintel visto;
  - recercado;
  - albardilla;
  - en la guillotina, además, alféizar por dentro y parasol de lamas.

  En el taller (`archisim taller out/`) hay un ejemplo de cada una en la fila de huecos de muro.

**Pendiente**
- En alzado y sección todavía no se mueven muros, pilares ni otros elementos, ni hay copiar ni simetría.

**Qué debe probar Antonio**
1. Abre la demo → Alzado Sur. Arrastra una ventana hacia arriba hasta que su dintel se pegue a la línea de la planta o a otra ventana; suelta. En planta y en 3D debe estar con su nuevo antepecho.
2. En un alzado, arrastra un objeto (una farola, un coche) por su esquina hasta la de otro.
3. En 3D, arrastra una mesa junto a otra: debe pegarse arista con arista.
4. Tipos y materiales → una ventana de guillotina → pestaña del hueco: ponle recercado moldurado, dintel de ladrillo y albardilla. Haz lo mismo con una puerta corredera y una pivotante.

---

## 2026-10-31 (48) · Instalaciones, segunda vuelta (E13)

Rama `bloque/e13-instalaciones` (sobre `bloque/e11-armado`), con pull request. Formato `.archisim` versión 51: hay más clases de aparato y circuitos dados a mano. Los ficheros anteriores se abren igual.

**Hecho**
- **Mecanismos eléctricos** con su símbolo de planta:
  - interruptor y **conmutador**;
  - enchufe y **base de 25 A** de la cocina;
  - **tomas de TV y de datos**;
  - **cuadro eléctrico**.

  Se colocan con las fichas Enchufe, Interruptor y Cuadro de Instalaciones; la clase concreta se elige en «Tipo».
- **Circuitos del REBT** (ITC-BT-25, tabla 1), solos:
  - C1 luces e interruptores;
  - C2 enchufes;
  - C5 los enchufes de baños, aseos y cocinas (por el local donde están);
  - C3 la base de 25 A.

  En Propiedades del aparato → «Circuito» se cambia (C4 para la lavadora, por ejemplo), con su magnetotérmico y su sección.
- **En planta**:
  - el número de circuito junto a cada mecanismo («C2»);
  - una línea discontinua que une los de cada circuito desde el cuadro.
- **Comprobación**, sección «Electricidad (REBT, ITC-BT-25)»: puntos de cada circuito por planta contra los máximos de la tabla (30 en C1, 20 en C2, 2 en C3, 3 en C4, 6 en C5).
- **Montantes y bajantes**:
  - tubería vertical entre plantas (fichas Montante y Bajante), con la altura que suben;
  - se dibujan en todas las plantas que cruzan («M Ø40», «B Ø110»);
  - los tramos que acaban en ellos llevan su curva hacia arriba o hacia abajo.
- **Codos con su radio**: 1,5 veces el diámetro en tuberías y el ancho en conductos. El tramo se corta donde empieza la curva.
- **IFC**:
  - cuadro como `IfcElectricDistributionBoard`;
  - tomas de TV y datos como `IfcOutlet`;
  - montantes y bajantes como `IfcPipeSegment`;
  - el circuito dado a mano se lee de vuelta.
- `archisim instalaciones out/`: una casa de dos plantas con todo esto.

**Pendiente**
- Esquema unifilar del cuadro.
- Curvas en los conductos de aire (siguen con codo de inglete).
- Los montantes no se unen todavía con tes a las tuberías que pasan por su lado.

**Qué debe probar Antonio**
1. `archisim instalaciones out/` y abre `out/instalaciones.archisim`:
   - en Planta baja mira los símbolos y los circuitos;
   - en 3D, los codos curvos y la bajante con la curva del desagüe del baño.
2. Pon un enchufe en un local llamado «Baño»: debe salir C5. Cámbialo a C4 en sus propiedades.
3. Pon 21 enchufes en una planta, en C2: la comprobación debe avisar.
4. Exporta el IFC y míralo en otro visor: cuadro, tomas, montante y bajante con su clase.

---

## 2026-10-31 (47) · Hormigón armado (E11)

Rama `bloque/e11-armado` (sobre `bloque/e9-fachadas`), con pull request. Formato `.archisim` versión 50: el proyecto guarda el armado. Los ficheros anteriores se abren igual, sin armado. Según D26, ArchiSim **dibuja y comprueba** el armado; **no calcula** la estructura.

**Hecho**
- **Armado** de pilares y vigas de hormigón (rectangulares o circulares), zapatas aisladas y corridas, y forjados horizontales: en Propiedades → **«Armado (hormigón armado)»** → «Lleva armado», escrito como en un plano:
  - **pilares**: recubrimiento, barras (número y Ø), cercos (Ø y separación) y, si se quiere, cercos más juntos en los dos extremos;
  - **vigas**: inferior y superior (número y Ø) y estribos;
  - **zapatas y forjados**: malla inferior en x y en y (Ø y separación) y, si se quiere, superior.

  Sale con valores habituales que ya cumplen (4Ø16 con cercos Ø8 c/15, Ø12 c/20 en zapatas, Ø10 c/20 en forjados…).
- **Las barras se colocan solas** dentro del hormigón, con su recubrimiento:
  - **pilares**: primero las esquinas, luego los lados más largos;
  - **vigas**: estribos repartidos;
  - **zapatas**: mallas con patillas;
  - **forjados**: mallas en la capa de estructura (no en el solado), cortadas en los bordes y en los huecos.
- **3D**: las barras en gris acero; se ven con la caja de sección.
- **Planta a 1:20 (hasta 1:25)**: las barras y el cerco de los pilares cortados.
- **Mediciones**, capítulo 14 «Acero en barras»: kg por diámetro. Cada línea es un grupo de barras de un elemento («Pilar 12 · cercos Ø8 c/15 (20 de 1,05 m)»).
- **Comprobación del armado** (Código Estructural, solo lo que no necesita cálculo): recubrimientos, diámetros mínimos, número y separación de barras, cuantías geométricas mínimas (y máxima en pilares) y diámetro y separación de cercos y estribos. Aparece:
  - en Propiedades («Comprobación del armado»: qué no cumple);
  - en la ventana de comprobación, sección «Armado (Código Estructural)».
- **IFC**:
  - cada grupo de barras es un `IfcReinforcingBar` (barras como sólidos de barrido), parte de su elemento;
  - lo escrito va en el elemento y se lee al importar.
- `archisim armado out/`: un pórtico con zapatas, vigas, zapata corrida y forjado con hueco, todo armado (708 kg, 102 comprobaciones que cumplen).

**Pendiente**
- **Decisión para Antonio**: confirmar los valores de las comprobaciones:
  - recubrimiento de 25 mm en interior y de 50 mm en cimentación con hormigón de limpieza;
  - cuantías mínimas de 4 ‰ en pilares, 2,8 ‰ en vigas, 1,8 ‰ en losas y 0,9 ‰ en zapatas;
  - separaciones máximas.
- La **sección** con las barras cortadas y el **despiece dibujado** (formas de doblado, marcas de barra).
- Esperas y solapes entre plantas, y refuerzos sobre apoyos.
- Pasar el **modelo analítico** a un programa de cálculo.
- Al copiar un elemento, su armado no se copia.

**Qué debe probar Antonio**
1. Ejecuta `archisim armado out/` y abre `out/armado.archisim`.
2. Vista 3D → Caja de sección. Baja la tapa hasta cortar los pilares y el forjado: deben verse las barras, los cercos y las mallas.
3. Selecciona un pilar → Propiedades → Armado: cambia a 6Ø12 y los cercos a c/30. «Comprobación del armado» debe decir qué no cumple, y la ventana de comprobación también.
4. Planta baja a 1:20: acércate a un pilar y mira sus barras y su cerco.
5. Mediciones, capítulo 14: kg por diámetro, con el despiece de cada elemento.
6. Exporta el IFC y míralo en otro visor: las barras son armaduras de su pilar, viga, zapata o forjado.

---

## 2026-10-31 (46) · Fachadas pieza a pieza (E9)

Rama `bloque/e9-fachadas` (sobre `bloque/e7-vistas-dibujo`), con pull request. Formato `.archisim` versión 49: los tipos de muro pueden llevar fachada. Los ficheros anteriores se abren igual, con acabados lisos.

**Hecho**
- **Fachada de un tipo de muro**: en Tipos y materiales → tipo de muro exterior → grupo **«Fachada: aparejo y despiece»**, todo en tarjetas dibujadas como quedaría la fachada:
  - **Sistema**: ladrillo cara vista, bloque de hormigón, panel prefabricado, fachada ventilada o aplacado. Cada uno trae su pieza y su junta habituales.
  - **Aparejo**: a soga, a tizón, inglés, flamenco, palomero o junta continua.
  - **Pieza**: largo, alto, tizón y junta, en milímetros, y el color de la junta (mortero; en la ventilada, junta abierta oscura).
  - **Dibujo**: tizones de otro color, hiladas de otro color o rombos, con su segundo material.
  - **Dinteles a sardinel** sobre puertas y ventanas.
  - **Frente de forjado**: sin pieza propia, plaquetas o ladrillo a sardinel, con su material y su vuelo.
- **Cómo se colocan las piezas**:
  - Hilada a hilada desde la cota 0, así que las hiladas casan entre muros y plantas.
  - Cada paño entre huecos empieza en la jamba: en las hiladas pares, con media pieza.
  - Las esquinas con otro muro con fachada se traban: en una hilada llega la soga de un muro y en la otra la del otro.
  - Se recortan donde la fachada se corta: cubiertas, perfiles de alzado, huecos en arco.
  - El frente de forjado sale solo donde la fachada pasa por delante del canto de un forjado (el que llega hasta la hoja exterior), sin muros ni niveles especiales.
- **En 3D y en la imagen realista**, cada pieza es un volumen 6 mm fuera de la cara, con la junta del color del mortero detrás. Se seleccionan con su muro y se recortan con él.
- **En planta a 1:20 (y hasta 1:25)**: las llagas de la hoja exterior en la hilada del plano de corte.
- **Mediciones**: capítulo 13 «Fachadas: piezas»: unidades por tipo y material, con enteras y cortadas de cada muro, y el frente de forjado aparte.
- **IFC**: piezas del muro (`IfcBuildingElementPart`) con su material, una por material y muro; la fachada del tipo se lee de vuelta al importar.
- **Plantilla**: ocho tipos nuevos: ladrillo visto a soga, inglés, flamenco con tizones oscuros y blanco con rombos; bloque de hormigón; paneles prefabricados; ventilada de placas; aplacado de piedra.
- `archisim fachadas out/` hace un bloque de dos plantas con cada uno.

**Pendiente**
- **Alzados y secciones**: siguen enseñando la capa lisa; queda dibujar el despiece en ellos a escala de detalle.
- Las jambas, el alféizar y el dintel por dentro del hueco no llevan piezas: se ve la capa con su textura.
- Los muros curvos siguen con el acabado liso.
- El palomero no deja huecos que atraviesen el muro: los huecos se ven del color de la junta.

**Qué debe probar Antonio**
1. Ejecuta `archisim fachadas out/` y abre `out/fachadas.archisim`. En 3D, acércate a cada bloque y mira:
   - el aparejo y las esquinas trabadas;
   - los dinteles a sardinel sobre las ventanas;
   - la banda del frente de forjado entre las dos plantas.
2. Abre Tipos y materiales → «Fachada ladrillo visto a soga 30» → grupo Fachada. Cambia el aparejo a flamenco, el dibujo a rombos y el frente de forjado a ladrillo a sardinel: el 3D lo sigue.
3. Pon uno de esos tipos a un muro de tu proyecto con forjados: el frente debe salir solo donde el forjado llega a la fachada.
4. Planta a 1:20: las llagas de la hoja exterior.
5. Mediciones, capítulo 13: piezas enteras y cortadas por muro.
6. Exporta el IFC y míralo en otro visor: las piezas son partes de cada muro.

---

## 2026-10-31 (45) · Vistas de dibujo y calcos (E7)

Rama `bloque/e7-vistas-dibujo` (sobre `bloque/e2-galerias`), con pull request. Formato `.archisim` versión 48: el proyecto guarda las vistas de dibujo y los calcos. Los ficheros anteriores se abren igual.

**Hecho**
- **Vistas de dibujo**: espacios solo de dibujo, como el espacio modelo de AutoCAD, para detalles constructivos y esquemas. Están en el Navegador → Proyecto → Planos → **Vistas de dibujo** → «+ Nueva vista de dibujo» (se crea a 1:20).
  - Cada una se abre en su pestaña, un lienzo blanco donde se dibuja en metros reales con las órdenes de AutoCAD (LINEA, CIRCULO, EQ, RR…), con sus forzados y el orto (F8).
  - Archivo → **Importar DXF en la vista** mete un DXF en ella.
  - En Propiedades (sin nada seleccionado) se cambian su nombre y su escala, o se borra.
  - **Se colocan en los planos**: arrastra la vista de dibujo del navegador al plano y queda a su escala, con su nombre como título.
- **Calcos**: debajo de una vista de dibujo o de una planta se puede poner cualquier planta, sección o vista de dibujo, como referencia para dibujar encima. Cada calco tiene:
  - **color** (todo de un color, o sus colores);
  - **opacidad**;
  - **mover X/Y**;
  - **girar**.

  En una vista de dibujo, en sus Propiedades → Calcos; en una planta, en las Propiedades de la vista → Calcos → «Añadir calco…».
- Si se borra lo que muestra un calco, el calco desaparece; una vista no puede ser su propio calco.

**Pendiente**
- Mover y girar el calco con el ratón (hoy con números en Propiedades).
- Las vistas de dibujo no van al IFC (son dibujo 2D, como en Revit).

**Qué debe probar Antonio**
1. Navegador → Proyecto → Planos → Vistas de dibujo → **+ Nueva vista de dibujo**. Se abre «Detalle 1»: dibuja con L, C, EQ… y con Archivo → Importar DXF en la vista mete un detalle del estudio.
2. Propiedades de la vista → Calcos → Añadir calco… → Planta · Planta baja. Ponle color, 30 % de opacidad, muévelo y gíralo.
3. Crea un plano y arrastra la vista de dibujo desde el navegador hasta él: debe quedar a 1:20, titulada con su nombre. Exporta el PDF de los planos.
4. En una planta → Propiedades de la vista → Calcos → Añadir calco… → tu vista de dibujo: el detalle se ve debajo de la planta.

---

## 2026-10-30 (44) · Galerías visuales en todo (E2)

Rama `bloque/e2-galerias` (sobre `main`, v0.76), con pull request. Sin cambios de formato ni de IFC.

**Hecho**
- Las opciones de **cómo se dibuja en planta** se eligen en tarjetas **dibujadas en planta**, cada una como quedaría: dibujo en planta (presentación, según el estilo, técnico), copa en presentación, estilo técnico y de presentación, color o relleno de la copa. Antes se dibujaban en 3D, donde todas se veían iguales.
- Las opciones **de cada ejemplar** (un árbol con su propio dibujo, su copa, su color) también van en tarjetas dibujadas en planta, en Propiedades → «Este objeto». Antes eran listas de texto.
- En Tipos y materiales, la **trama de corte** de un material se elige en tarjetas que la dibujan sobre su color de corte, y la **textura en 3D** en tarjetas con la muestra del material con cada textura.
- Todo lo demás ya iba en tarjetas desde las versiones 0.73 y 0.74: el modelo 3D y las opciones de los objetos, las de puertas y ventanas (en alzado o en 3D) y los materiales de cada pieza. Así que ya no quedan listas de texto en las opciones de objetos, árboles, puertas, ventanas ni materiales.

**Pendiente**
- Las listas de configuración (calidad del 3D, plantillas de vista, órdenes) siguen como desplegables: no son opciones de diseño.

**Qué debe probar Antonio**
1. Abre la demo, selecciona el olivo → Propiedades → «Este objeto» → **Copa**: cada tarjeta es la copa dibujada en planta. Elige otra y mira la planta.
2. En el tipo del árbol, **Dibujo en planta** y **Estilo**: también en planta.
3. Tipos y materiales → un material → **Trama de corte** y **Textura en 3D**: tarjetas con su dibujo.

---

## 2026-10-30 (43) · Versión 0.76

Las PR #113–#116 unidas a `main`: terreno con contorno a mano, cotas y flechas de pendiente (E5), explanaciones bajo el edificio (E8), perfil de alzado de los muros (E3) y armarios empotrados (E10). Formato `.archisim` versión 47. Qué probar: entradas 39 a 42.

---

## 2026-10-30 (42) · Armarios empotrados (E10)

Rama `bloque/e10-armarios` (sobre `bloque/e3-perfil`), con pull request. Sin cambios de formato ni de IFC.

**Hecho**
- Familia **Armario empotrado** (biblioteca → Armarios). Va de suelo a techo, con:
  - casco y zócalo;
  - puertas **batientes** (las parejas abren desde el centro) o **correderas** (en dos guías, alternas);
  - tapajuntas;
  - interior a elegir: **Baldas**, **Barra y balda** o **Cajones y barra**.
- Con «Abierto en 3D» se ve por dentro: las batientes giran y las correderas se deslizan.
- Dos tipos en el catálogo: «Armario empotrado 180» (batiente) y «Armario empotrado corredero 240».
- Las dos maneras de D25, con la misma familia, desde Propiedades → **Empotrado**:
  - **Encajar entre tabiques**: el armario toma el ancho de cara a cara de los muros que tiene a los lados y se centra entre ellos (el número de puertas sigue al ancho).
  - **Abrir hueco en el muro**: colocado dentro de un muro, abre en él un hueco sin carpintería de su ancho y su alto (un tipo «Hueco de armario 180×250» de la familia Hueco).
- En planta: contorno, barra en discontinua, hojas batientes o las dos guías de las correderas, y tapajuntas.
- IFC: `IfcFurniture` con su modelo 3D.

**Pendiente**
- El hueco del muro y el armario no quedan atados: si mueves uno, el otro se queda. D25 pedía una sola familia; aquí es la misma familia con dos acciones.
- Que la altura se ajuste sola al techo.

**Qué debe probar Antonio**
1. Dibuja dos tabiques paralelos a 2,10 m y un muro de fondo. Desde la biblioteca, coloca «Armario empotrado 180» contra el fondo, entre los tabiques → Propiedades → Empotrado → **Encajar entre tabiques**. Comprueba que llena el hueco y que pasa a tres puertas si lo ensanchas.
2. Cambia en su tipo «Puertas correderas», el interior («Cajones y barra») y «Abierto en 3D» a 70. Míralo en 3D.
3. Coloca otro dentro de un muro grueso → **Abrir hueco en el muro**. Mira el hueco en planta y en 3D.

---

## 2026-10-30 (41) · Muros, segunda vuelta: el perfil de alzado (E3)

Rama `bloque/e3-perfil` (sobre `bloque/e8-explanaciones`), con pull request. Formato `.archisim` versión 47 (los muros pueden guardar su perfil; los ficheros anteriores se abren igual).

**Hecho**
- **Perfil en alzado** de un muro recto, como «Editar perfil» de Revit: el contorno del muro visto desde su cara exterior y huecos de cualquier forma. Lo que queda fuera del contorno o dentro de un hueco desaparece del muro: en 3D, en la planta (donde el plano de corte no corta el muro, el muro se abre como sobre una puerta) y en el IFC.
- En Propiedades del muro, grupo **Perfil en alzado**:
  - **Hastial**: sube 1,50 m en el centro.
  - **Inclinado**: el remate baja 1,00 m hacia el final.
  - **Quitar perfil**.
  - **Editar perfil…**: abre una ventana con el muro en alzado, sus puertas y ventanas como referencia y el rectángulo original en discontinua. Ahí:
    - se arrastran los vértices (se ajustan al centímetro y a los bordes del muro);
    - un doble clic en un lado añade un vértice y un clic derecho lo quita;
    - el vértice elegido se puede escribir a lo largo y en altura;
    - se añaden huecos cuadrados o redondos, que se editan igual;
    - **Aplicar** lo deja en el muro (un paso de Deshacer).
- Un perfil más alto que el muro lo sube, si su altura es libre: un hastial sobre un muro de 3 m deja el muro a la altura de la cumbrera.
- El perfil sigue al muro:
  - si el muro se alarga o acorta, se estira con él;
  - al **Dividir en dos**, cada parte se lleva su trozo de perfil y de huecos.
- **IFC**: cada recorte es un `IfcOpeningElement` con su forma que vacía el muro, así que cualquier programa ve el muro recortado. ArchiSim lo lee de vuelta como perfil, no como huecos.

**Pendiente**
- Editar el perfil sobre la vista de alzado o de sección (hoy es una ventana propia).
- Perfil en muros curvos.
- Que las mediciones descuenten lo recortado: hoy el muro se mide por su rectángulo.

**Qué debe probar Antonio**
1. Abre `out/demo.archisim`. Selecciona la fachada este → Propiedades → Perfil en alzado → **Hastial**. Mira la Vista 3D. Como su altura va atada a la planta de cubierta, se recorta en lo alto; prueba también con un muro de altura libre.
2. **Editar perfil…** en un muro de altura libre: baja un vértice de arriba, añade un **Hueco redondo**, muévelo y **Aplicar**. Mira la planta (si el plano de corte pasa por el hueco, el muro se abre) y el 3D.
3. **Dividir en dos** ese muro: cada parte conserva su trozo.
4. Exporta el IFC y ábrelo en otro programa: el muro recortado con la forma del perfil.

---

## 2026-10-30 (40) · Terreno que se adapta al edificio (E8)

Rama `bloque/e8-explanaciones` (sobre `bloque/e5-terreno`), con pull request. Formato `.archisim` versión 46 (el terreno guarda sus explanaciones y el levantamiento original; los ficheros anteriores se abren igual, sin explanaciones).

**Hecho**
- **Explanaciones**: plataformas horizontales dentro del terreno, cada una con su contorno, su cota y su talud (por defecto 1:1). Dentro, el terreno queda a la cota de la plataforma; alrededor, el talud baja o sube hasta encontrar el terreno. Donde dos se tocan, gana la más baja (el vaciado del sótano manda sobre la plataforma de la planta baja).
- **Explanar bajo el edificio** (Propiedades del terreno → Explanaciones): hace una plataforma bajo cada forjado de la planta del terreno y de las de debajo (sótanos), a la cara inferior del forjado y con 50 cm de margen. Las cubiertas planas no cuentan.
- En Propiedades se cambian la cota y el talud de cada plataforma (talud en H:V: 1 = 45°, 2 = 1:2), se ven el **desmonte** y el **terraplén** en m³, y «Quitar explanaciones» devuelve el terreno del levantamiento.
- El levantamiento original se guarda aparte: al cambiar la cota de un punto, moverlo o quitarlo, el terreno se vuelve a explanar. Los puntos que añaden las plataformas no se ven como puntos del levantamiento ni se pueden arrastrar.
- **Planta**: el borde de cada plataforma con línea de trazo y punto, y «Explanación −0,35» por fuera de su lado más largo; las curvas de nivel ya siguen el terreno explanado.
- **Mediciones**: capítulo 12 «Movimiento de tierras» con desmonte (T01) y terraplén (T02) en m³, con clave para asignarles precio del banco.
- **IFC**: la superficie del terreno sale ya explanada; `ArchiSim_Terrain` lleva las plataformas, el levantamiento y los volúmenes (`CutVolume`, `FillVolume`), y la importación lo recupera todo.

**Pendiente**
- Dibujar una plataforma a mano (hoy salen de los forjados) y escribir `IfcEarthworksCut`/`IfcEarthworksFill` como elementos con su sólido.
- Las pasadas del pincel de terreno sobre un terreno explanado se pierden si después se vuelve a explanar.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim` → selecciona el terreno (clic en el jardín, lejos de la casa) → Propiedades → Explanaciones → **Explanar bajo el edificio**. Mira el desmonte y el terraplén, y en planta las curvas de nivel rodeando la casa y la línea «Explanación».
2. Cambia el talud de la plataforma 1 a 2,00 y su cota a −1,00: el desmonte crece y las curvas se separan.
3. Vista 3D: el terreno a la cota de la plataforma bajo la casa, con su talud.
4. Mediciones: capítulo «12 Movimiento de tierras».
5. Exporta el IFC y ábrelo en otro programa: el terreno ya explanado y, en sus propiedades `ArchiSim_Terrain`, `CutVolume` y `FillVolume`.

---

## 2026-10-30 (39) · Terreno, segunda vuelta (E5)

Rama `bloque/e5-terreno` (sobre `main`, v0.75), con pull request. Formato `.archisim` versión 45 (el terreno guarda su borde dibujado y lo que enseña en planta; los ficheros anteriores se abren igual, con las cotas de los puntos ocultas).

**Hecho**
- Herramienta **Terreno**, con cuatro modos:
  - **Puntos** y **Línea de nivel**, como antes.
  - **Contorno**: el borde del terreno como un polígono. Al cerrarlo (clic en el primer vértice, Intro o doble clic) se crea el terreno con ese borde, aunque tenga entrantes (ya no es la envolvente). Si la planta ya tiene terreno, este toma el borde y se le añaden puntos por el borde a la cota del suelo.
  - **Varita**: un clic en una curva de nivel de un DXF dibujado en la planta la pasa al terreno, a la cota del texto-número más cercano (o a la escrita en la herramienta si no hay ninguno).
- **Cotas de los puntos ocultas por defecto.** Se encienden en Propiedades → En planta. Con un clic en el número se escribe la cota ahí mismo; Intro la aplica y Esc deja el punto como estaba.
- **Flechas de pendiente** en planta, hacia donde baja el terreno y con su pendiente en %, también desde Propiedades.
- **Editar contorno** (E4) edita el borde dibujado; «Quitar el contorno dibujado» vuelve al de siempre.
- En el IFC, el borde y las dos opciones van en `ArchiSim_Terrain`, y la importación los recupera.

**Pendiente**
- Cotas de nivel colocadas a mano sobre el terreno: hoy se ve la cota de los puntos y la de las curvas.

**Qué debe probar Antonio**
1. Proyecto nuevo → Terreno → modo **Contorno**: dibuja una L y ciérrala. Luego, en modo Puntos, da cotas dentro. El terreno no ocupa la esquina que falta (planta y 3D).
2. Selecciona el terreno de la demo → En planta → enciende **Cotas de los puntos** y **Flechas de pendiente**. Haz clic en un número, escribe 0,50 e Intro.
3. Importa un DXF topográfico como dibujo en la planta (Archivo → Importar DXF) → Terreno → **Varita** → clic en una curva con su cota escrita al lado.

## 2026-10-30 (38) · Versión 0.75: carpintería completa, barandillas, E6, E4 y E3 en `main`

Unidos a `main` los PR #103 a #112:
- Paquete 9 de carpintería:
  - ventanas con detalle, persiana, contraventanas y rejas;
  - puertas especiales y correderas;
  - guillotina, pivotante, plegable y garaje;
  - arcos y huecos de forma.
- Barandillas con tipo, también en las escaleras.
- Diálogo de puertas y ventanas al estilo ArchiCAD (E6, sus tres entregas).
- Editar contorno en modo boceto (E4).
- Dividir muros y franjas pintadas (E3, primera parte).

Formato `.archisim` versión 44. Qué probar de cada parte: las entradas 27 a 37.

## 2026-10-30 (37) · Muros, segunda vuelta, primera parte (E3)

Rama `bloque/e3-muros` (sobre `bloque/e4-contorno`), con pull request. Sin cambios de formato ni de IFC.

**Hecho**
- En Propiedades del muro, un grupo nuevo, **Caras y división**:
  - **Pintar franja**: una cara (interior o exterior), desde y hasta qué altura sobre la base, y el material. Sirve para zócalos, arrimaderos o bandas de fachada, a todo lo largo del muro y sin dibujar aristas en Concepto. Es una zona pintada de las de siempre, así que se ve en 3D, render y alzados.
  - **Dividir en dos** a la distancia que se diga desde su inicio (como «Dividir elemento» de Revit). La segunda parte lleva el tipo, la altura, las restricciones y la fase; las puertas y ventanas que quedan más allá del corte; la pintura de sus caras; y la parte de las zonas pintadas que le toca. Las dos partes se unen en el corte. No corta por una puerta o ventana, ni deja trozos de menos de 5 cm, ni corta muros curvos.
  - **Pintar a mano…** abre la herramienta Pintar sin pasar por Concepto. La ficha de Arquitectura ya tiene sus doce herramientas.
- La envoltura de la capa de acabado en los extremos ya estaba (v0.73).

**Pendiente** (la segunda parte de E3)
- Perfil de alzado editable del muro, con huecos de forma libre: cambia el formato `.archisim`, el 3D, la planta y el IFC, así que va en un bloque propio.
- Dividir muros curvos; dividir con un clic en planta (hoy se escribe la distancia).

**Qué debe probar Antonio**
1. Selecciona un tabique → Caras y división → franja interior de 0,00 a 1,00 con un azulejo → **Pintar franja**. Míralo en 3D.
2. En el mismo muro, **Dividir en dos** a 2,00 m. Cambia el tipo de una de las partes y comprueba que la otra sigue igual y que las ventanas siguen en su sitio.
3. Ctrl+Z deshace la división de una vez.

## 2026-10-30 (36) · Editar contorno en modo boceto (E4)

Rama `bloque/e4-contorno` (sobre `bloque/e6-clasificacion`), con pull request. Sin cambios de formato ni de IFC.

**Hecho**
- Botón **Editar contorno** en Propiedades de un forjado, una cubierta o un terreno. Entra en modo boceto como el de Revit: el contorno (y los huecos del forjado) en magenta sobre la planta, y el modelo no cambia hasta Finalizar.
- Con el ratón:
  - se arrastran vértices y aristas (la arista se mueve paralela);
  - doble clic añade un vértice;
  - Supr quita el vértice elegido.
- En la barra de arriba:
  - **Desfase** de todo el contorno, hacia fuera o hacia dentro;
  - **Arista en arco**, con la flecha en tanto por ciento de la arista;
  - **Recortar/alargar a esquina**: se elige una arista y luego la otra;
  - **Añadir hueco** y **Quitar hueco**, solo en forjados;
  - **Finalizar** (Intro) y **Cancelar** (Esc).
- Finalizar es un solo paso de Deshacer. Si el contorno no vale (se cruza o un hueco queda fuera), se queda en el boceto y explica por qué.
- Cubiertas: cada arista conserva su pendiente; un vértice nuevo parte la arista y las dos mitades toman la misma pendiente.
- Terreno: los puntos del borde se mueven, se añaden (con la cota interpolada) o se quitan.

**Pendiente**
- Los arcos se guardan como 16 tramos rectos: el forjado no tiene aún aristas curvas de verdad (haría falta cambiar el formato).
- Dibujar huecos de forma libre dentro del boceto (hoy se añade un cuadrado de 1 × 1 y se edita).

**Qué debe probar Antonio**
1. Selecciona el forjado de la cubierta de la demo → **Editar contorno**. Arrastra la arista sur 1 m hacia fuera y pulsa Intro. Luego deshaz con Ctrl+Z.
2. Otra vez: elige una arista y pulsa **Arista en arco** con 25 %; **Desfase** de 0,20 y Desfasar. Pulsa Esc: no debe cambiar nada.
3. Recorta una esquina: añade dos vértices con doble clic cerca de una esquina, quita la esquina con Supr, y luego **Recortar/alargar a esquina** sobre las dos aristas.
4. Haz lo mismo con una cubierta y comprueba en 3D que los faldones siguen bien.

## 2026-10-30 (35) · Representación, clasificación y propiedades (E6, tercera entrega)

Rama `bloque/e6-clasificacion` (sobre `bloque/e6-hueco`), con pull request. Sin cambios de formato; suben de versión todas las familias de puertas y ventanas. Con esta, E6 queda completo. Detalle en `docs/CARPINTERIA.md` §11.

**Hecho**
- **Representación**: «Marco cortado en planta» blanco o del color de corte del material.
- **Clasificación**: identidad, clase IFC y código de clasificación (GuBIMClass, Uniclass 2015, OmniClass), exportado como `IfcClassificationReference` del tipo.
- **Propiedades**: mediciones del tipo (hueco de obra, superficie del hueco, paso libre).
- La demo clasifica la puerta de entrada.

**Pendiente**
- Hueco de muro y accesorios en guillotina, correderas de puerta y pivotante; tramas propias del marco en sección.

**Qué debe probar Antonio**
1. P-01 → Representación → «Marco cortado en planta: Color del material»; mira la planta a 1:50.
2. P-01 → Clasificación: escribe un código de GuBIMClass, exporta el IFC y míralo en tu visor (clasificación del tipo de puerta).
3. P-01 → Propiedades: hueco, superficie y paso libre (0,86 m en la demo).

## 2026-10-30 (34) · Hueco de muro y accesorios (E6, segunda entrega)

Rama `bloque/e6-hueco` (sobre `bloque/e6-hojas`), con pull request. Sin cambios de formato; suben de versión la ventana practicable, la corredera y la puerta abatible. Detalle en `docs/CARPINTERIA.md` §10.

**Hecho**
- Pestaña **Hueco de muro**: posición del marco (centrado, por fuera o por dentro, con retranqueo), mocheta, dintel visto (hormigón, piedra, madera, acero, sardinel de ladrillo, arco rebajado de ladrillo) y recercado (plano, moldurado, con clave).
- Pestaña **Accesorios**: alféizar por dentro, albardilla sobre el hueco y parasol de lamas horizontales o verticales.
- 3D, alzados, planta (mocheta cortada, recercado y parasol), render e IFC.
- Instrucción `prism` en las recetas (contornos convexos en alzado).
- Taller: fila de siete huecos con todo esto.

**Pendiente**
- Las mismas piezas en guillotina, correderas de puerta y pivotante.
- Tercera entrega: tramas y líneas en planta y sección, clasificación y propiedades.

**Qué debe probar Antonio**
1. Tipos y materiales → Ventanas → una practicable → **Hueco de muro**: pon «Posición del marco: Por fuera» con 2 cm; en planta el marco se va a la fachada en todas las de ese tipo.
2. Mocheta de 5 cm y «Dintel visto: Arco rebajado de ladrillo»: míralo en 3D y en un alzado.
3. **Accesorios**: parasol de lamas verticales, cambia el ancho y la separación; alféizar y albardilla.
4. Puertas → P-01: recercado con clave y dintel de piedra.
5. Exporta el IFC: sigue validando y el hueco lleva sus piezas.

## 2026-10-30 (33) · Puertas y ventanas al estilo ArchiCAD, primera entrega (E6)

Rama `bloque/e6-hojas` (sobre `bloque/barandillas-escalera`), con pull request. Sin cambios de formato; suben de versión las familias de puertas y ventanas. Detalle en `docs/CARPINTERIA.md` §9.

**Hecho**
- En «Tipos y materiales», puertas y ventanas con **seis pestañas** bajo la vista previa: Hojas, Hueco de muro, Accesorios, Representación, Clasificación y Propiedades. La vista (alzado, planta, sección, 3D) queda siempre arriba y cambia con cada valor.
- Pestaña **Hojas**: dimensiones, hojas y su funcionamiento, y los grupos «Estilo de hoja» y «Manilla y herrajes».
- **Retícula a medida** en las hojas de puerta y **cuarterones a medida** en las ventanas (vidrios a lo ancho y a lo alto).
- **Altura de la manilla** en puertas y ventanas y **caras de la manilla** en puertas.

**Pendiente**
- Segunda entrega: telar, mocheta, dintel y arcos de albañilería; persiana con cajón, albardilla y parasol de lamas.
- Tercera: tramas y líneas en planta y sección, clasificación y propiedades completas.

**Qué debe probar Antonio**
1. Vista → Tipos y materiales → Puertas: elige P-01 y recorre las seis pestañas; la vista de arriba no se mueve.
2. En Hojas → Estilo de hoja, elige «Retícula a medida» y cambia los vidrios a lo ancho y a lo alto; míralo en 3D.
3. En Manilla y herrajes, sube la altura a 1,40 y pon «Solo del lado al que abre»: en 3D la manilla sube y sale en una sola cara.
4. Ventanas: «Cuarterones» → «A medida» con 3 × 4, y «Manilla: altura» a 0,40.
5. Abre un proyecto anterior: sus tipos siguen igual (la manilla a 1,02, centrada en las ventanas).

## 2026-10-30 (32) · Barandillas de escalera con tipo (E12, remate)

Rama `bloque/barandillas-escalera` (sobre `bloque/barandillas`), con pull request. Formato `.archisim` versión 44 (las escaleras guardan el tipo de sus barandillas; las de antes se abren igual). Detalle en `docs/BARANDILLAS.md`, «Barandillas de escalera».

**Hecho**
- La escalera tiene «Tipo de barandilla» en Propiedades, con los mismos tipos que las barandillas sueltas; «Sencilla» es la de siempre.
- Con tipo, la barandilla va por fuera de la escalera (7 cm), fijada al canto, inclinada con cada tramo y con el pasamanos a 90 cm sobre los bordes de las huellas; en las compensadas y de caracol se juntan los trozos cortos del lado de dentro.
- 3D, alzados, render, glTF e IFC (un cuerpo por material, y el nombre del tipo en `ArchiSim_Stair`, que la importación recupera).
- Al copiar un módulo, las barandillas (sueltas y de escalera) llevan el tipo de la copia.
- `archisim escaleras` pone tipo a cinco escaleras.

**Pendiente**
- Pasamanos curvo continuo en el lado de dentro de las compensadas y de caracol (hoy va por trozos rectos).

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- escaleras out/` y abre `out/escaleras.archisim`: mira en 3D la recta (vidrio con pinzas), la L compensada (contemporánea), la U (clásica, con balaustres torneados), la de caracol (industrial) y la recta de zanca central (nórdica).
2. Selecciona una escalera, cambia «Tipo de barandilla» y luego «Barandillas» a un solo lado: debe seguir el tipo.
3. Comprueba en un alzado que el pasamanos va paralelo a la línea de los peldaños.
4. Exporta el IFC y míralo en otro visor: la barandilla de la escalera sale con sus materiales.

## 2026-10-30 (31) · Barandillas con tipo (E12)

Rama `bloque/barandillas` (sobre `bloque/arcos`), con pull request. Formato `.archisim` versión 43 (las barandillas guardan su tipo; las de antes se abren igual). Detalle en `docs/BARANDILLAS.md`.

**Hecho**
- **Tipos de barandilla**: familia de sistema «Barandilla» con las ocho colecciones y «A tu gusto»: montantes (cuadrado, redondo, pletina, sin postes), pasamanos (rectangular, redondo, pletina, madera moldurado, sin pasamanos), relleno (barrotes, barrotes y pletina, balaustres torneados, vidrio, vidrio con pinzas, chapa perforada o lisa, lamas, cables, malla, forja con volutas), montante de arranque (más grueso, con bola, pilastra), anclaje (placa, al canto, empotrado) y hueco mayor entre barrotes (10 cm, CTE).
- La plantilla trae once tipos; las barandillas nuevas toman «Barandilla · Contemporáneo» (o «Sencilla», la de siempre).
- En Propiedades de la barandilla y de la herramienta: «Tipo de barandilla» y, debajo, los valores del tipo en tarjetas con su 3D.
- 3D, alzados, render, glTF e IFC (un `IfcRailing` con un cuerpo por material); la barandilla de la cubierta de la demo es ahora de vidrio con pinzas.
- Taller: fila de las once barandillas en L.

**Pendiente**
- Barandillas de escalera con tipo; balaustres y barrotes a medida; planta de las barandillas sin postes.

**Qué debe probar Antonio**
1. Herramienta **Barandilla**: dibuja una en L. En Propiedades, cambia el **Tipo de barandilla** entre las once y míralas en 3D.
2. En el tipo, cambia **Relleno** (prueba balaustres, forja con volutas, cables y malla), **Pasamanos**, **Montante de arranque** y **Anclaje** «Al canto».
3. Elige «Sencilla» y comprueba que vuelve la barandilla de antes.
4. Exporta el IFC de la demo: la barandilla de la cubierta sale como `IfcRailing` de vidrio con pinzas.
5. Abre un proyecto antiguo con barandillas: deben verse igual que antes.

## 2026-10-30 (30) · Pivotante, plegable, garaje, y arcos y huecos de forma (paquete 9, cuarta parte)

Rama `bloque/arcos` (sobre `bloque/correderas`), con pull request. Sin cambios de formato. Nuevas familias de sistema «Puerta en arco» y «Ventana en arco»; suben de versión «Puerta abatible», «Puerta pivotante», «Puerta plegable», «Puerta de garaje» y «Hueco». Detalle en `docs/CARPINTERIA.md` §7 y §8; el lenguaje de recetas, en `docs/FAMILIAS.md` (`outline`, `opening_shape`).

**Hecho**
- **Pivotante** con pivotes y tirador largo; **plegable** con guía, bisagras y «Abierta en 3D (%)»; **garaje** seccional (guías, carriles, muelles), basculante (contrapesos) y enrollable (lamas, tambor), con seis acabados, puerta peatonal y «Abierta en 3D (%)».
- **Huecos de forma**: medio punto, rebajado, apuntado, carpanel y óculo. El muro se recorta con la forma en 3D, alzados, secciones, render e IFC, y las mediciones descuentan la forma.
- **Puerta en arco**: hojas que siguen el arco, o puerta rectangular con fijos laterales y fijo en arco (la de la foto de Antonio), cuarterones y vidrieras.
- **Ventana en arco** (con fijo en arco, hojas en arco o fija; óculo) y **recercados** de piedra: plano, moldurado y con clave e impostas.
- **Hueco** sin carpintería con las mismas formas.
- Taller: fila de pivotantes, plegables y de garaje, y fila de arcos (con la puerta de la foto).

**Pendiente**
- Recercado en los huecos sin carpintería; herradura y lobulado; arcos en muros curvos.
- Las puertas y ventanas en arco no tienen aún modelo de colección (su 3D es el de la receta, sin herrajes finos).

**Qué debe probar Antonio**
1. Pon una **Puerta en arco** y elige «Puerta con fijos en arco», hoja «Vidriera» y «Cuarterones de los vidrios»: debe parecerse a la de tu foto. Míralo en 3D, en un alzado y en el IFC (el hueco del muro sale en arco).
2. Cambia el **Arco** a rebajado, apuntado y carpanel, y la **flecha**.
3. Una **Ventana en arco** con recercado «Con clave e impostas», y un **óculo**.
4. Un **Hueco** de medio punto entre dos estancias.
5. Una **puerta de garaje** seccional con ventanas y puerta peatonal, abierta al 50 %; una **plegable** abierta al 40 %; una **pivotante**.

## 2026-10-29 (29) · Correderas, guillotina, y la reja en el IFC (paquete 9, tercera parte)

Rama `bloque/correderas` (sobre `bloque/ventanas`), con pull request. Sin cambios de formato; el IFC añade la reja (`IfcRailing`) y las contraventanas (`IfcShadingDevice`). Las familias «Ventana corredera», «Ventana de guillotina», «Puerta corredera» y «Puerta corredera empotrada» suben de versión. Detalle en `docs/CARPINTERIA.md` §6.

**Hecho**
- **Reja y contraventanas como elementos propios**: en el IFC (la reja con su peso estimado), en los alzados, secciones y render, y en las mediciones (capítulo 11, «Cerrajería y protecciones»: reja en kg, contraventanas en m²). Al importar el IFC no se duplican.
- **Ventana y balconera corredera** con detalle en 3D: carriles, hojas solapadas, perfil (estándar, rotura de puente térmico, PVC, madera, acero fino, minimalista), cierre (uñero, manilla embutida, maneta, tirador de barra), cuarterones, mosquitera, persiana con capialzado, contraventanas y reja.
- **Puerta corredera sobre el muro** colgada de carril visto de granero, carril con galería o carril oculto, con las hojas y tapajuntas de la abatible y su tirador (uñero, barra, asa de granero); y **empotrada**, que entra en el muro.
- **Ventana de guillotina**: dos hojas en sus planos, cierre de media luna, asas y, en madera, cuernos.
- «Abierta en 3D (%)» en cada corredera y guillotina colocada.
- Taller: ocho correderas, cinco balconeras y variantes (cuatro hojas, minimalista, mosquitera, persiana, reja), tres guillotinas, ocho puertas correderas y dos empotradas.

**Pendiente**
- Pivotante, plegable y de garaje.
- La versión de la reja que va al IFC y a los alzados es la sencilla (sin volutas).
- Los proyectos de antes: Biblioteca → actualizar familias.

**Qué debe probar Antonio**
1. Una **ventana corredera**: Editar tipo → «A tu gusto»: Perfil (prueba el minimalista), Cierre, Cuarterones y Mosquitera; en «Persiana», actívala y bájala al 50 %.
2. Una **puerta corredera**: cambia la Guía entre carril visto, con galería y oculto, y el Tirador. Selecciona la puerta colocada y pon «Abierta en 3D» al 70 %.
3. Una **guillotina** de la colección Clásica, subida al 40 %.
4. Pon una **reja** a una ventana, exporta el IFC y ábrelo en otro programa: debe salir como barandilla (`IfcRailing`) con su peso en `ArchiSim_OpeningPart`. Mira también Mediciones: capítulo 11.
5. Mira un **alzado** de una fachada con rejas y contraventanas.

## 2026-10-29 (28) · Carpintería con detalle: las ventanas y las puertas especiales (paquete 9, segunda parte)

Rama `bloque/ventanas` (sobre `main` v0.74), con pull request. Sin cambios de formato ni de IFC (la familia «Ventana practicable» sube a la versión 9). Diseño en `docs/CARPINTERIA.md` §5.

**Hecho**
- **Ventana practicable con detalle en 3D**: la receta sigue siendo la ventana (planta, alzados, IFC y mediciones). En 3D, ArchiSim hace el marco con su galce, los montantes, las hojas solapando el marco, el vidrio con sus junquillos, los cuarterones, la manilla de cada hoja donde cierra según abra (practicable, oscilobatiente, abatible, proyectante, basculante, pivotante) y las bisagras del lado del giro. Las hojas fijas llevan el vidrio en el marco.
- **Ocho colecciones y «A tu gusto»**: Perfil (aluminio recto o redondeado, PVC, madera, madera con moldura, acero fino), Cuarterones (cuadrícula, cuadrícula fina, horizontales, verticales, solo arriba) y Manilla (moderna, de latón, cremona vista, falleba de forja).
- **Por fuera**: la persiana con sus guías y lamas bajadas al porcentaje que se diga; contraventanas (mallorquinas, de tablas o de cuarterones), abiertas contra la fachada o cerradas; y rejas (barrotes, barrotes y pletinas, cuadrícula, forja con volutas), planas sobre la fachada o de cajón con su vuelo. Las rejas y las contraventanas se dibujan también en planta.
- **Tarjetas en 3D** en Editar tipo: la reja y las contraventanas se ven desde la calle.
- **Puertas especiales** (pedidas por Antonio en esta sesión): hojas de chapa (lisa, embutida, con ventanilla cuadrada, ojo de buey o mirilla alargada), lisas con ventanilla y acorazada; barra antipánico, placa de empuje con tirador y escudo de seguridad; cierrapuertas y zócalo de acero. Taller: cortafuegos EI2 60 con ojo de buey, de hospital con ventanilla, de quirófano de dos hojas, metálica embutida, cortafuegos de dos hojas EI2 90 y acorazada (`docs/CARPINTERIA.md` §4 bis).
- **De lejos**: las puertas y ventanas ya no se simplifican juntando puntos (eso cerraba el vidrio y las ventanas lejanas se veían como bloques oscuros). Ahora su versión de lejos es una ventana sencilla del propio generador: marco, hojas y vidrio, sin herrajes, junquillos ni volutas.
- **Arreglo de las puertas de la v0.74**: en un proyecto nuevo, los herrajes salían con el primer material del proyecto (el mortero), porque «Acero inoxidable» no estaba en la plantilla. Ahora la plantilla añade de la paleta los materiales que piden las familias de puertas y ventanas.
- **Taller**: una fachada con las ocho ventanas y otra con persiana, mallorquinas, contraventanas cerradas y tres rejas. Fotos con `ARCHISIM_VENTANAS_OUT=carpeta cargo test --release -p archisim-app window_pictures`, que guarda también `ventanas.archisim`.

**Pendiente**
- La reja y las contraventanas aún no van en el IFC, en los alzados ni en las mediciones (solo en 3D y en planta).
- Corredera y guillotina, y las demás puertas, con el mismo sistema.
- Los proyectos de antes tienen su copia de la familia: para ver las opciones, Biblioteca → actualizar familias.

**Qué debe probar Antonio**
0. Una puerta abatible → Editar tipo → «A tu gusto»: Hoja «Chapa con ojo de buey», Manilla «Barra antipánico», Cierrapuertas y, en Datos, resistencia EI2 60. Prueba también la de dos hojas (las dos llevan barra) y la Acorazada con Escudo de seguridad y Mirilla.
1. Proyecto nuevo, una fachada con una ventana practicable. Mírala en 3D por dentro y por fuera.
2. Selecciónala → Editar tipo: cambia la colección («Modelo 3D») y, en «A tu gusto», el Perfil, los Cuarterones y la Manilla mirando las tarjetas.
3. En «Por fuera»: pon una Reja de forja con volutas, márcala «de cajón» y cambia el vuelo; luego prueba Mallorquinas abiertas y cerradas. Mira la planta: la reja de cajón sale delante de la fachada.
4. Activa la persiana y pon «Persiana: bajada» al 50 %.
5. Exporta el IFC: la ventana es la de siempre (la reja todavía no va).

## 2026-10-29 (27) · v0.74: la cadena del taller y la carpintería, unida a `main`

Antonio pidió unir a `main` todo lo pendiente (pull requests #76 a #102, encadenados) antes de seguir con las ventanas. `main` había avanzado por su lado con las versiones 0.71 a 0.73 (E1, E14–E16), así que la unión no fue directa:

- **Formato**: la versión 40 de `main` (extremos de muro que no se unen) y la 41 (envolver capas) se quedan como están; las piscinas construidas, que en la rama también eran la 40, pasan a ser la **42**. Un fichero guardado con la rama de piscinas (versión 40) se abre igual y exporta el mismo IFC (comprobado con la demo).
- **Vista 3D**: los cortes macizos de la v0.73 (cada capa en su color de corte, el relleno de los muebles cortados por la caja de sección, el corte en color liso) funcionan sobre la vista 3D de la cadena, que dibuja los muebles y las puertas como un modelo por tipo repetido. El relleno de los muebles cortados recorre también esos modelos.
- **Opciones de los objetos**: siguen en tarjetas (las de la cocina a tu gusto), que sustituyen al selector en imágenes de la v0.73.

Validado: formato, clippy, 847 pruebas, demo, IFC 4.3 e IFC4, sesión y tipos de la app, muestrario, ida y vuelta, DXF y fotos de la demo cortada.

**Qué debe probar Antonio**
1. Abre un proyecto tuyo de antes: debe abrir sin avisos.
2. Vista 3D → caja de sección sobre la cocina o el salón: los muros cortados por capas y los muebles cortados macizos; cambia el corte a Negro o Gris.
3. Maqueta: selecciona un sofá y cambia su modelo en las tarjetas.

## 2026-10-29 (26) · Carpintería con detalle: las puertas (paquete 9)

Rama `bloque/carpinteria` (sobre `bloque/personalizar`), con pull request. Sin cambios de formato ni de IFC (la familia «Puerta abatible» sube de versión). Diseño y taller futuro en `docs/CARPINTERIA.md`.

Antonio preguntó si las puertas y ventanas tenían el mismo mimo que los muebles del taller (tiradores, pomos, molduras) y pidió hacerlo, empezando por las puertas, con detalle según la distancia y dejando planteado un taller para dibujar hojas, molduras y rejas a medida.

**Hecho**
- **Puerta abatible con detalle en 3D**: la receta sigue siendo la puerta (planta, alzados, IFC y mediciones no cambian) y pide a ArchiSim que fabrique en 3D la hoja, el forro, los tapajuntas por las dos caras (en un muro de fachada, solo por dentro), las bisagras, la manilla con su roseta y su bocallave, el tope, el pasador de la hoja pasiva en las de dos hojas y la mirilla.
- **Ocho colecciones** («Modelo 3D»): cada una con su hoja, tapajuntas, manilla y bisagras. Y **A tu gusto**: Hoja (lisa, ranurada, ranurada vertical, dos, cuatro o seis cuarterones, plafonada, moldura aplicada, vidriera, media vidriera, vidriera con junquillos, lamas, tablas con travesaños y cruz por detrás), Tapajuntas (sin, plano, redondeado, moldurado, con junquillo), Manilla (palanca con roseta, con placa o recta, pomo, tirador de barra, sin manilla), Bisagras (ocultas, de pala, de pernio) y Mirilla, además del material de los herrajes.
- **Tarjetas en 3D**: en Editar tipo, las opciones de las puertas que fabrica ArchiSim se ven en tarjetas con la puerta en su muro, casi de frente.
- **Detalle según la distancia**: cada tipo de puerta es un solo modelo colocado en cada puerta, con versiones más sencillas al alejarse (como los muebles); la sombra, siempre con la versión fina.
- **Taller**: una tabiquería con las ocho puertas y una fachada con tres puertas de entrada (clásica de dos hojas y seis cuarterones, mediterránea de media vidriera y rústica de tablas). Fotos con `ARCHISIM_PUERTAS_OUT=carpeta cargo test --release -p archisim-app door_pictures`.
- Las hojas y las molduras son **datos** (`LeafDesign`, `Profile`), no programa: el taller de carpintería futuro podrá guardar hojas, molduras y rejas con nombre que aparezcan como una tarjeta más (`docs/CARPINTERIA.md` §4).

**Pendiente**
- Las demás puertas (corredera, pivotante, plegable, de garaje) siguen con el 3D de su receta; después, las ventanas (hojas, junquillos, cremonas, contraventanas, persianas y rejas).
- Los proyectos de antes tienen su copia de la familia: para ver las opciones, Biblioteca → actualizar familias.
- El taller de carpintería (hojas, molduras y rejas a medida) está planteado, no hecho.

**Qué debe probar Antonio**
1. Proyecto nuevo → Maqueta, dibuja una habitación y pon una puerta abatible. Acércate y aléjate: de cerca se ven la manilla, las bisagras y los tapajuntas.
2. Selecciona la puerta → Editar tipo: en «Modelo 3D» cambia la colección y en «A tu gusto» la Hoja, el Tapajuntas, la Manilla y las Bisagras mirando las tarjetas. Prueba también la Mirilla.
3. En Editar tipo, pon «Nº de hojas» a 2 y el ancho a 1,45 m, y mira la hoja pasiva con su pasador. Prueba también la tarja y un fijo lateral: siguen saliendo de la receta, junto a las hojas nuevas.
4. Exporta el IFC: la puerta es la de siempre (la receta), con sus hojas.
5. Lee `docs/CARPINTERIA.md` §4 (taller de hojas, molduras y rejas) y dime si es el camino.

## 2026-10-29 (25) · Cocina a tu gusto, opciones en tarjetas y Maqueta siempre en color

Rama `bloque/personalizar` (sobre `bloque/biblioteca-taller`), con pull request. Sin cambios de formato ni de IFC (las familias de cocina suben de versión).

Antonio, al ver el PR #100: le gusta que cada pieza tenga un modelo y se elija dentro, pero la cocina tiene que poder personalizarse además de las ocho colecciones; en Propiedades y en Editar tipo, las opciones tienen que verse en tarjetas, sean lo que sean; los materiales, con unos recomendados en tarjetas y los demás después; y la Maqueta, siempre en color como en Arquitectura y con líneas finas.

**Hecho**
- **Cocina a tu gusto**: el módulo bajo, la columna, el mueble alto y la campana tienen una sección «A tu gusto» con **Frente** (liso, de cantos redondeados, con marco de acero, cuarterón, cuarterón con moldura, moldura, tablas, listones, acanalado, rejilla, vidrio, vidrio con junquillos, malla), **Tirador** (sin tirador, gola, pomo de madera o de latón, argolla, concha, barra corta o larga, lengüeta de cuero, uñero), **Apoyo** (zócalo, rodapié con moldura, patas, bastidor de acero), y, según la pieza, **Fregadero**, **Grifo**, **Placa**, **En la pared** (armarios, vitrinas o cuatro clases de baldas) y **Forma de la campana**. Cada una empieza en «Como la colección». Una prueba coloca todas las opciones en las ocho colecciones y comprueba que nada queda en el aire (`a_kitchen_to_ones_taste_stands`); por ella, los tiradores de los cajones con cuarterón van sobre el panel hundido y los de vidrio, rejilla o malla, sobre el marco.
- **Opciones en tarjetas** (`app/cards`): en Propiedades (tipo de un objeto), en Editar tipo (puertas y ventanas) y en la barra de la Maqueta, cada opción de una lista se ve como tarjeta con su miniatura: los objetos en 3D, las puertas y ventanas en alzado (las hojas fija, practicable, oscilobatiente…). Se ve la elegida; un clic abre todas.
- **Materiales en tarjetas**: la muestra con su textura; un clic abre «Recomendados para esta pieza» (lo que le darían las ocho colecciones, los de la paleta de su clase y los del proyecto de su clase) y «Otros materiales del proyecto», con buscador. En Propiedades, Editar tipo, la barra de la Maqueta, las capas y accesorios de los tipos de muro y forjado, los muros cortina y Concepto.
- **Maqueta**: siempre en color (sin atenuación por disciplina) y siempre con líneas finas.
- La barra de la Maqueta ya no se sale de la ventana: los materiales que no caben van a «+N».

**Pendiente**
- Las miniaturas enseñan la pieza entera: en el grifo o la placa, el cambio es pequeño en la tarjeta (se ve bien al elegirlo).
- Las opciones de cada objeto concreto («Este objeto»: el dibujo de un árbol) y la ventana en esquina siguen en lista.
- Los proyectos de antes tienen su copia de las familias de cocina: para ver «A tu gusto», Biblioteca → actualizar familias.

**Qué debe probar Antonio**
1. Proyecto nuevo → Maqueta → Amueblar → Cocina. Coloca un «Bajo cajonera 60», selecciónalo y, en la barra de abajo, cambia **Frente**, **Tirador** y **Apoyo** mirando las tarjetas. Con varios módulos en fila, «a toda la fila» los cambia todos.
2. Cambia «Qué lleva» a Fregadero y mira **Fregadero** y **Grifo** (también en Técnica → Propiedades, al final del tipo).
3. En la barra, pulsa un material (por ejemplo, Frentes): arriba los recomendados con su textura, abajo los demás.
4. Vista → Tipos y materiales → Ventanas: en «Hoja 1», las tarjetas en alzado. En Muros, el material de un rodapié.
5. Con Técnica en la disciplina Estructura o Instalaciones, pasa a la Maqueta: todo debe verse en color, con líneas finas.

---

## 2026-10-29 (24) · El taller pasa a la biblioteca: paquetes 2 a 8

Rama `bloque/biblioteca-taller` (sobre `bloque/remates-modelos`), con pull request. Sin cambios de formato. Cambia el IFC de las piezas que se pasan (lámparas como `IfcLightFixture`, piezas nuevas).

Antonio aprobó los cuatro grupos: cocina y baño (2a, 2b), dormitorio y luces (3, 4), exterior, urbano y estudio (5, 6), y hostelería, oficinas, tiendas, deporte y piscinas (7, 8).

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquetes 2 a 8 en la biblioteca»)
- 32 familias de siempre suben de versión con el modelo de cada una de las ocho colecciones (cocina, baño, dormitorio, estudio, terraza, calle, plantas, decoración y cuadros); 53 familias nuevas (tocador, cuna, litera, lámparas, mesa, silla y sofá de terraza, bares, oficinas, tiendas, piscinas, gimnasio, pistas, gradas, parque infantil…).
- Como en el paquete 1, los modelos antiguos ya no se ofrecen; las piezas de la biblioteca van al más parecido de cada colección y tres cambian de nombre (Kentia, Tetera y cuencos, Cama infantil 90×190). La nueva mesa de jardín se llama **Mesa de terraza** porque «Mesa de exterior» ya era la del bistró.
- Una pieza nueva de la biblioteca por cada familia nueva; en la Maqueta, temas nuevos «Deporte», «Hostelería y comercio» y, en Exterior, «Piscinas y deporte».
- El taller sigue montando todo con las familias de la biblioteca; solo guarda la planta y la farola de la segunda entrega.

**Pendiente**
- La planta y la farola del taller, cuando Antonio las mire.
- Las fotos de todas las colecciones con las familias ya de sistema (las pruebas `*_pictures` siguen funcionando igual).

**Qué debe probar Antonio**
1. Abre un proyecto nuevo con la versión del pull request. En la Maqueta, Amueblar → Cocina, Baño, Dormitorio, Deporte y Hostelería y comercio; Exterior → Jardín y terraza, Mobiliario urbano y Piscinas y deporte. Coloca alguna pieza de cada uno y mírala en 3D.
2. Elige una colección (por ejemplo, Rústica) y coloca un inodoro, una cama y una farola: deben salir los modelos de esa colección.
3. Abre un proyecto tuyo de antes con inodoros o camas: debe abrirse igual. Si en la Biblioteca actualizas sus familias, los modelos antiguos pasan al nórdico cálido y las medidas se conservan.
4. Exporta el IFC y comprueba que las lámparas salen como luminarias (`IfcLightFixture`).

---

## 2026-10-29 (23) · Revisión automática de los modelos: nada en el aire

Misma rama `bloque/remates-modelos` y mismo pull request que la (22). Sin cambios de formato ni de IFC.

Antonio eligió, de las propuestas, la **revisión de modelos**: que una prueba busque lo que flota en todos los modelos, como las trece piezas de su lista, antes de que entren en la biblioteca.

**Hecho**
- `archisim_props::check`: parte cada modelo en sus piezas (triángulos que comparten esquinas), mira cuáles se tocan (a menos de 4 mm, se cruzan o una está dentro de otra) y busca las que ninguna cadena de piezas une al suelo (o a la pared, o al techo, en lo que va colgado: `anchors_for`). De cada pieza suelta da su papel, su caja, a cuánto está y de qué pieza. Las hojas y flores no se miran.
- Dos pruebas que ya no dejan pasar nada suelto: `nothing_floats` (archisim-props: todos los modelos de todas las familias, con sus medidas por defecto) y `nothing_in_the_air` (biblioteca: todas las piezas del taller, con sus medidas del taller). Con `--nocapture` dicen qué está suelto y dónde.
- La primera pasada encontró **164 tipos del taller y 37 modelos de la biblioteca** con algo en el aire. Arreglados todos. Lo más visible: la mesa de ping-pong (el tablero no apoyaba en las patas: 4 cm), los cuatro **tocadores** (el espejo, en la pared), las **cunas** (barandillas a 2 cm de los postes), la **litera clásica**, las **sillas de exterior** nórdica, industrial y años 50 (listones sin travesaños, patas a 5 mm del aro), las **mesas de exterior** industrial y rústica, las **tumbonas** de teca, las **duchas de piscina** (columnas a 3 cm de la bandeja, alcachofa y volante sueltos), la **farola fernandina** y las mediterránea y rústica (farol a 5 cm), la **canasta** y el **tobogán** (escalera hasta la plataforma), la **cinta de correr** (consola), el **columpio** (travesaño), los **bancos** de calle nórdico, años 50 e industrial, la **cesta de la papelera**, las **sillas de bar** japandi, industrial y clásica, la **mesa de bar** clásica, el **banco corrido** industrial (respaldo sin tablero), la **mampara** nórdica, los **puestos de trabajo** contemporáneo (bandeja de cables) y rústico, las **mesas expositoras** (balda y género), los **probadores** (cortina bajo la barra), los **grifos** (manetas), el **frigorífico clásico** y los **altos rústicos** (cornisa y barra de ganchos), los **apliques** años 50 e industrial, las **camas** (almohadas sobre el colchón), el **espejo industrial** del baño, la **lámpara de arco**, las **butacas** redonda y de ratán, las **cortinas** (barra en la pared), el **radiador** (secciones unidas), el **recibidor**, la **hamaca**, las **señales**, las **bicicletas**, la **fuente de fundición**, las **jardineras** y la **costilla de Adán**. Los tiradores con muesca de las cómodas y mesitas estaban 8 mm delante del frente.

**Qué debe probar Antonio**
1. Abre `taller.archisim` en la versión del pull request y mira, en 3D y de cerca, las piezas que te suenen de esta lista.
2. Si algo sigue mal, dime el tipo: esta prueba ve lo que está en el aire, pero no lo que **atraviesa** otra pieza (como la tela del galán), ni lo que sobresale o está a una altura rara; eso sigue necesitando tus ojos.

---

## 2026-10-29 (22) · Remates de modelos: lo que Antonio vio flotando o atravesado

Rama `bloque/remates-modelos` (sobre `bloque/paquete-8d`), con pull request. Sin cambios de formato ni de IFC; solo los modelos 3D del taller.

Antonio, mirando el taller, señaló trece modelos. Arreglados uno a uno y mirados desde cuatro lados y desde abajo:
- **Mesa de ping-pong**: los postes de la red ya no sobresalen; están junto al canto del tablero, sujetos con su pinza (una placa encima y la mordaza debajo).
- **Bicicleta estática**: la barra del manillar llega al manillar y a la consola.
- **Aparcabicis mediterráneo**: las volutas cuelgan de la barra de arriba, sin aire. **Rústico**: un poste en cada extremo del tronco (y más entre medias si es largo).
- **Silla de trabajo contemporánea** (y la de la biblioteca de siempre): el respaldo va delante de la barra; la barra sale de debajo del asiento, sube por detrás y sostiene el respaldo y el reposacabezas, que ya no flota.
- **Tumbona de piscina clásica**: el cuerpo de mimbre sigue bajo el respaldo, así que las patas de atrás apoyan en él. **Industrial y años 50**: las patas de atrás llegan al bastidor del asiento y un tirante sostiene el respaldo.
- **Piscina rústica**: quitadas las cinco piedras de adorno que parecían bultos.
- **Silla de exterior clásica**: bastidor del asiento sobre las patas; el arco del respaldo baja hasta él y las volutas se apoyan en una barra. **Mediterránea**: quitadas las volutas de debajo del asiento; en su lugar, un travesaño bajo entre las patas.
- **Literas** (y todas las camas con barandillas o piecero): el edredón queda dentro de los barrotes, sin pasar al otro lado.
- **Espejo de pie años 50**: las patas delanteras se unen al aro por abajo, no a media altura del espejo.
- **Galanes** contemporáneo, nórdico, años 50 y rústico: el palo llega a la percha, y la barra del pantalón está delante del palo con un brazo corto, así que la tela ya no lo atraviesa (el de nórdico y años 50 pierde la bandeja, que chocaba con el pantalón).

Para mirar cualquier pieza sola desde cinco puntos de vista: `ARCHISIM_PIEZAS_OUT=carpeta ARCHISIM_PIEZAS="Litera|Galán" cargo test --release -p archisim-app -- named_pictures` (sin `ARCHISIM_PIEZAS`, lista los tipos del taller).

**Qué debe probar Antonio**
1. Abre `taller.archisim` en la versión del pull request y mira las trece piezas de tu lista en 3D, girando alrededor.
2. Dime si ves más piezas con partes en el aire o que se atraviesan; con el nombre del tipo (como en tu lista) las encuentro enseguida.

---

## 2026-10-28 (21) · Paquete 8, tanda 8d: la piscina construida, que excava el terreno

Rama `bloque/paquete-8d` (sobre `bloque/paquete-8c`), con pull request. **Formato `.archisim` versión 40** (piscinas, `pools`; los ficheros anteriores se abren sin cambios). Cambia el IFC (piezas nuevas) y la aplicación (herramienta nueva).

Antonio: «con qué seguimos ahora?» → tanda 8d. Decisiones: contorno libre como un forjado; fondo con pendiente; IFC por piezas (solera `IfcSlab`, paredes `IfcWall`, revestimiento `IfcCovering`, coronación `IfcSlab`, en un `IfcElementAssembly` «Piscina», y el agua como `IfcSpace`); las piscinas-objeto de la 8a también recortan el terreno.

**Hecho**
- Elemento nuevo **Piscina** (`archisim-core::model::pools`): el borde del agua, profundidad menor y mayor con la dirección de la pendiente, resguardo, grueso del vaso, ancho de coronación, coronación sobre la planta y cuatro materiales. Superficie, perímetro y volumen de agua.
- 3D (`archisim-geom::pools`): solera y paredes de hormigón, revestimiento interior, coronación y agua; el fondo sigue la pendiente.
- **Recorte del terreno**: el terreno pierde el hueco del vaso (su contorno exterior), con sus paredes y su fondo, y también las áreas pintadas y la hierba que caían dentro. Lo hacen las piscinas construidas y las piscinas-objeto de la biblioteca.
- Planta: coronación, agua en azul claro, vaso oculto en discontinua, flecha de la pendiente con las dos profundidades, nombre y superficie. Categoría de visibilidad nueva «Piscinas».
- IFC: el conjunto «Piscina» con sus piezas (las paredes con `Pset_WallCommon` exteriores y portantes y su superficie lateral; la coronación como `IfcCovering` COPING, como las albardillas, para que cumpla los requisitos IDS de forjados) y `ArchiSim_Pool` para leerla de vuelta; el agua como `IfcSpace` «Lámina de agua» con superficie y volumen. La importación la recupera entera (ida y vuelta sin diferencias). `scripts/validate_ifc.py` comprueba las piscinas (apartado 14).
- Aplicación: herramienta **Piscina** en Urbanismo y en la Maqueta (Exterior → Terreno y caminos), con polígono y rectángulo; la pendiente sale a lo largo del primer lado dibujado. Propiedades con medidas, pendiente (en grados, «Girar 90°» e «Invertir»), materiales y mediciones (lámina de agua, volumen de agua, excavación aproximada). Esquinas arrastrables; mover, copiar, girar y simetría.
- La demo lleva la piscina del jardín como piscina construida (antes era un dibujo 2D).

**Pendiente**
- Escaleras romanas y escalerillas en la piscina construida; formas hechas (riñón, ovalada) como atajos del contorno.
- Las piscinas dentro de módulos no se copian al juntar el modelo (como las plantaciones).

**Qué debe probar Antonio**
1. Abre la demo (`archisim demo out/`) y mira la piscina del jardín en planta y en 3D: el terreno debe tener el hueco.
2. En Urbanismo, herramienta Piscina (teclas P S): dibuja una en forma de L sobre un terreno; cambia las profundidades, gira la pendiente y arrastra una esquina.
3. Exporta a IFC y ábrelo en tu visor: comprueba el conjunto «Piscina», sus piezas y el agua como espacio con su volumen.

---

## 2026-10-28 (20) · Paquete 8, tanda 8c: pistas, gradas, parque infantil y calistenia

Rama `bloque/paquete-8c` (sobre `bloque/paquete-8b`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca.

Antonio: «Con qué seguimos ahora?» → tanda 8c. Después: «No hay de fútbol, no? Tanto sala como hierba» → pista de fútbol sala y campo de fútbol 11 y 7.

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 8, tanda 8c»)
- Diez familias nuevas, un modelo de cada una con sus colores por materiales: **pista de pádel** (20 × 10 m, césped, cristal escalonado y malla, red, puertas junto a la red y cuatro focos que se encienden de noche), **pista de tenis** (reglamentaria, con líneas de dobles e individuales, red con su caída al centro y silla de árbitro, sobre su zona de seguridad), **pista de baloncesto** (28 × 15 m con líneas, zonas pintadas, línea de triple y una canasta en cada fondo, con el mástil detrás de la línea de fondo), **pista de fútbol sala** (40 × 20 m, áreas de 6 m, puntos de 6 y 10 m, porterías de 3 × 2 m), **campo de fútbol** de hierba segada a franjas (fútbol 11, 105 × 68 m, o fútbol 7, 65 × 45 m, con áreas, puntos, arcos, banderines de córner y porterías), **grada** (de hormigón, de 1 a 10 filas, un asiento cada medio metro y barandilla), **columpio** (asiento plano y asiento cuna), **tobogán** (torre con escalera, plataforma a 1,2 m y tejadillo), **balancín**, **balancín de muelle**, **estación de calistenia** (dominadas a tres alturas, escalera horizontal, paralelas y barras de flexiones sobre caucho) y **elíptica de parque** (biosaludable).
- En el taller, después del gimnasio: las tres pistas en fila (la grada delante de la de tenis) la pista de fútbol sala y los dos campos de fútbol, y el parque infantil con la calistenia.

**Qué debe probar Antonio**
1. Abre `taller.archisim` (te lo mando) en la versión del pull request y ve a las pistas, después del gimnasio.
2. Comprueba las medidas y líneas de las pistas y los campos en planta y en 3D; cambia el campo de fútbol 11 a 7 y el largo y las filas de la grada. Las medidas de fútbol 7 (área de 13 × 30 m, área pequeña de 5 × 12 m, punto a 9 m, círculo de 6 m, porterías de 6 × 2 m) son las habituales; dime si tu federación usa otras.
3. Mira los focos del pádel de noche, y dime qué falta en el parque (arenero, tirolina, mesa de ajedrez, más aparatos biosaludables…).

---

## 2026-10-28 (19) · Paquete 8, tanda 8b: deporte en casa y gimnasio

Rama `bloque/paquete-8b` (sobre `bloque/paquete-8a`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca.

Antonio: «Sigue con el trabajo» → tanda 8b.

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 8, tanda 8b»)
- Diez familias nuevas, un buen modelo de cada una y sus colores por materiales (sin colecciones, como se decidió): **canasta de baloncesto** (portátil, con base lastrada y altura del aro regulable de 2 a 3,05 m), **portería** (de 1,2 m a reglamentaria de 7,32 × 2,44, con red), **mesa de ping-pong** (plegable sobre ruedas, con red y líneas), **cama elástica** (redonda, con muelles, protector y red de seguridad; diámetro regulable), **cinta de correr**, **bicicleta estática**, **banco de pesas** con su soporte y la barra con discos, **mancuernero** de dos baldas, **espaldera** de madera por cuerpos de 90 cm y **esterilla de yoga** con bloques y pesa rusa.
- En el taller, después de las piscinas: el jardín (canasta, portería, dos mesas de ping-pong —azul y verde— y cama elástica) y el gimnasio con su pared.
- Arreglo de la tanda 8a: la forma de la piscina (rectangular, escalera romana, desbordante) no se aplicaba al elegirla; ahora sí. La escalera romana queda bajo el agua y solo se ve en sección.

**Qué debe probar Antonio**
1. Abre `taller.archisim` (te lo mando) en la versión del pull request y ve al deporte, después de las piscinas.
2. Cambia la altura del aro, el tamaño de la portería (prueba 7,32 × 2,44), el diámetro de la cama elástica y los cuerpos de la espaldera.
3. Cambia colores: tablero de la mesa, protector de la cama elástica, tapizado del banco. Dime qué falta en casa o en el gimnasio.

---

## 2026-10-28 (18) · Paquete 8, tanda 8a: piscinas como objeto y duchas de exterior

Rama `bloque/paquete-8a` (sobre `bloque/paquete-7c`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca.

Antonio: «Antes de eso, creo que sería interesante meter equipamiento deportivo y piscinas». Eligió los cuatro grupos de deporte (jardín y casa, gimnasio, pistas y equipamiento público, parque infantil y calistenia), las piscinas de las dos maneras (primero un objeto, después una herramienta constructiva que excava el terreno) y colecciones solo donde tenga sentido. Plan del paquete 8: 8a piscinas como objeto y ducha; 8b deporte en casa y gimnasio; 8c pistas, gradas, parque infantil y calistenia; 8d piscina constructiva.

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 8, tanda 8a»)
- Familia **Piscina** con un modelo por colección: vaso de hormigón bajo el suelo revestido de gresite, pizarra o hormigón, lámina de agua, coronación, playa alrededor, escalerilla y focos. Largo, ancho, profundidad del agua y ancho de playa son parámetros; la forma puede ser rectangular, con escalera romana o desbordante (rebosadero con rejilla). La de los años 50 es un riñón y la clásica acaba en medio punto con escalones semicirculares.
- Familia **Ducha de piscina** con un modelo por colección (poste de roble, pilar encalado con azulejo, columna cromada curvada, caño de bambú, columna de acero, poste con regadera, tubo negro con llave de volante, columna de latón acanalada).
- En el taller, una piscina por colección con su ducha y dos tumbonas, después de las tiendas.

**Pendiente**
- La piscina como objeto no excava el terreno: el vaso queda por debajo del suelo y, si hay terreno, lo atraviesa. Eso lo resuelve la tanda 8d (herramienta constructiva).

**Qué debe probar Antonio**
1. Abre `taller.archisim` (te lo mando) en la versión del pull request y ve a las piscinas, después de las tiendas.
2. Cambia largo, ancho, profundidad y ancho de playa; prueba las tres formas en una misma colección.
3. Mira la vista de noche (los focos se encienden) y dime qué cambiarías, colección por colección.

---

## 2026-10-28 (17) · Paquete 7, tanda 7c: las tiendas de las ocho colecciones

Rama `bloque/paquete-7c` (sobre `bloque/paquete-7b`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca. Con esta tanda queda modelado el paquete 7 y, con él, el plan entero de la biblioteca nueva (paquetes 1 a 7), a falta de la revisión de Antonio.

Antonio: «Con qué seguimos ahora?» → tanda 7c, tiendas.

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 7, tanda 7c»)
- Cinco familias nuevas, cada una con un modelo por colección: **mostrador de tienda** (con caja registradora y lector de tarjetas hacia el dependiente, baldas por detrás), **estantería de tienda** (de pared, con género: cajas, tarros y ropa doblada), **mesa expositora** (para el centro, con ropa doblada encima y cajas en la balda de abajo), **burro de ropa** (con perchas y prendas) y **probador** (espejo, perchas, taburete y cortina medio corrida).
- En el taller, una tienda por colección a continuación de las oficinas: dos estanterías y el probador en la pared, el mostrador, la mesa expositora y el burro delante.

**Qué debe probar Antonio**
1. Abre `taller.archisim` (te lo mando) en la versión del pull request y ve a las tiendas, después de las oficinas.
2. Alarga una estantería y sube su altura (las baldas se reparten de nuevo); alarga el burro (salen más perchas); ensancha el probador.
3. Dime qué cambiarías, colección por colección.

---

## 2026-10-28 (16) · Paquete 7, tanda 7b: las oficinas de las ocho colecciones

Rama `bloque/paquete-7b` (sobre `bloque/paquete-7a`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca.

Antonio: «qué toca ahora?» → tanda 7b, oficinas.

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 7, tanda 7b»)
- Cinco familias nuevas, cada una con un modelo por colección: **puestos de trabajo** (mesa bench de puestos enfrentados con mampara, monitor y teclado en cada puesto), **mesa de reuniones** (con caja de conexiones en el tablero), **mostrador de recepción** (repisa alta para visitantes, un tramo a 80 cm para silla de ruedas y, detrás, la mesa de trabajo a 74 cm con cajonera y monitor), **armario de oficina** (puertas abajo y archivadores en baldas encima) y **mampara acústica** (panel de fieltro, de lamas, de malla o biombo de tres hojas).
- Las sillas son las de cada colección: la silla de trabajo de la tanda 6b en los puestos y la silla de comedor en la mesa de reuniones.
- En el taller, una oficina por colección a continuación de los bares: armario en la pared, recepción con su mampara, puestos para cuatro y mesa de reuniones para seis.

**Qué debe probar Antonio**
1. Abre `taller.archisim` (te lo mando) en la versión del pull request y ve a las oficinas, después de los bares.
2. Cambia el número de puestos por lado y el largo de la mesa bench; alarga el mostrador y comprueba que el tramo bajo queda a 80 cm.
3. Dime qué cambiarías, colección por colección.

---

## 2026-10-28 (15) · Paquete 7, tanda 7a: la hostelería de las ocho colecciones

Rama `bloque/paquete-7a` (sobre `bloque/paquete-6b`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca.

Antonio, con el paquete 6 terminado: «con qué seguimos ahora?» → paquete 7 (comercio, hostelería y oficinas) en tres tandas; empieza por la hostelería (7a).

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 7, tanda 7a»)
- Cinco familias nuevas, cada una con un modelo por colección: **barra de bar** (frente hacia los clientes con encimera volada y reposapiés; detrás, el lado de servicio con armarios, bandeja de acero y balda de vidrio), **contrabarra** (armarios bajos con encimera y, encima, baldas con botellas), **mesa de bar** (baja o alta), **silla de bar** y **banco corrido**.
- Lo que cambia de una colección a otra: el frente de la barra (listones de roble, fábrica encalada con azulejos, laminado de color con bandas cromadas, listones de roble ahumado, microcemento con tira de luz, piedra en hiladas, tablas en bastidor de acero con remaches, cuarterones entre pilastras), la contrabarra (baldas flotantes, hornacinas de medio punto, espejo con postes de latón, cuadrícula de nichos, panel iluminado con baldas de vidrio, baldas gruesas con escuadras de forja y barricas, tubo negro, espejo enmarcado con cornisa), la mesa (tres patas, azulejo con pie de forja, laminado con borde cromado, aspa de roble, disco de acero, barrica, pie de fundición en X, mármol con trípode de volutas), la silla y el banco.
- Las tiras de luz de la barra contemporánea y el panel de su contrabarra se encienden de noche.
- En el taller, un bar por colección a continuación de los estudios: la contrabarra en la pared, la barra delante con tres taburetes de la colección y un banco corrido con dos mesas y sus sillas.

**Qué debe probar Antonio**
1. Abre `taller.archisim` (te lo mando) en la versión del pull request y ve a los bares, después de los estudios.
2. Mira cada barra por los dos lados (el de los clientes y el de servicio), la contrabarra de frente y el rincón del banco; de noche, la luz del bar contemporáneo.
3. Alarga una barra y un banco corrido; sube una mesa a 1,05 m (mesa alta).
4. Dime qué cambiarías, colección por colección.

---

## 2026-10-28 (14) · Paquete 6, tanda 6b: el estudio de las ocho colecciones

Rama `bloque/paquete-6b` (sobre `bloque/paquete-6a`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca.

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 6, tanda 6b»)
- **Escritorio** por colección, con o sin cajonera a un lado: de roble sobre patas abiertas con cajón de uñero (nórdico), pintado con patas torneadas y argollas (mediterráneo), de teca sobre patas de compás con cajonera flotante (años 50), tablón sobre costados macizos con balda (japandi), tablero fino sobre patines de acero y cajonera con ruedas (contemporáneo), tablón sobre caballetes (rústica), madera sobre bastidor de acero con cajonera metálica (industrial) y escritorio de tapete de piel con canto de latón, patas acanaladas y cajones moldurados (clásica).
- **Silla de trabajo** por colección: giratoria de carcasa de roble (nórdico), cubeta de color giratoria (años 50), silla de oficina de malla (contemporáneo), taburete-silla de acero con aro reposapiés (industrial); el mediterráneo, japandi, rústico y clásico usan su silla de comedor.
- En el taller, un estudio por colección a continuación de los rincones de salón: el escritorio con su lámpara de mesa, la silla delante y la estantería de la colección.

**Qué debe probar Antonio**
1. Abre `taller.archisim` (te lo mando) en la versión del pull request y ve a los estudios, después de los rincones de salón.
2. Cambia la cajonera de un escritorio (a la izquierda, a la derecha, sin ella) y su ancho.
3. Dime qué cambiarías, colección por colección.

---

## 2026-10-28 (13) · Paquete 6, tanda 6a: plantas de interior, decoración y cuadros de las ocho colecciones

Rama `bloque/paquete-6a` (sobre `bloque/paquete-5b`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca.

Antonio, con el paquete 5 terminado: «qué toca ahora?» → paquete 6 (plantas, decoración y estudio); esta tanda son las plantas y la decoración, el estudio va en la 6b.

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 6, tanda 6a»)
- **Planta de interior** por colección, cada una en su maceta y hoja a hoja: ficus lira (nórdico, maceta blanca sobre trípode de roble), limonero con sus limones (mediterráneo, terracota), costilla de Adán con las hojas partidas (años 50, maceta cónica sobre patas), sansevieria (japandi, piedra), ave del paraíso (contemporáneo, hormigón), helecho (rústica, cesta de mimbre), potos colgante (industrial, cubo de acero sobre soporte) y kentia (clásica, jardinera esmaltada).
- **Decoración** de mesa y balda por colección (libros, jarrones, fruteros, tetera, farol, velas encendidas de noche, candelabros) y **cuadro o espejo** de pared (lámina, platos, espejo sol, kakemono, lienzo, espejo de madera, reloj de estación, óleo con marco dorado).
- En el taller, un rincón de salón por colección a continuación de las calles: su aparador con la decoración encima, el cuadro sobre él y la planta al lado.
- El limonero comparte el árbol del olivo (`small_tree`), con hojas anchas y fruta.

**Qué debe probar Antonio**
1. Abre `taller.archisim` (te lo mando) en la versión del pull request y ve a los rincones de salón, después de las calles.
2. Mira las plantas de cerca, la decoración sobre cada aparador y el cuadro; de noche, las velas encendidas.
3. Cambia la altura de una planta y el ancho de un cuadro.
4. Dime qué cambiarías, colección por colección.

---

## 2026-10-28 (12) · Paquete 5, tanda 5b: mobiliario urbano de las ocho colecciones

Rama `bloque/paquete-5b` (sobre `bloque/paquete-5a`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca.

Antonio, con la terraza resuelta: «qué toca ahora?» → tanda 5b, lo urbano.

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 5, tanda 5b»)
- Siete piezas de calle con un modelo por colección, añadidos después de los de siempre (los proyectos de antes no cambian): **banco**, **farola**, **papelera**, **bolardo**, **jardinera** (con las plantas de la terraza: olivo, gramíneas o lavanda, como el macetón de la colección), **aparcabicis** y **fuente de beber**.
- Las farolas se encienden de noche y se exportan como `IfcLightFixture`; la clásica es la farola de fundición del taller.
- Ocho calles en el taller, a continuación de las terrazas: banco, farola, papelera, dos bolardos, jardinera, aparcabicis de tres arcos y fuente.
- El banco de calle se llama «Banco de calle» en el taller, para no confundirse con el banco de dormitorio de cada colección.

**Pendiente**
- La revisión de Antonio de los paquetes 2 a 5.

**Qué debe probar Antonio**
1. Descarga ArchiSim-Windows del pull request de este bloque (pestaña Checks) y abre `taller.archisim` (te lo mando).
2. En la Maqueta, las calles están a continuación de las terrazas: mira las siete piezas de cada colección, de día y de noche (las farolas encendidas).
3. Selecciona un banco de calle y quita el respaldo o alárgalo; selecciona una jardinera y alárgala: las plantas se reparten de nuevo.
4. Dime qué cambiarías, colección por colección.

---

## 2026-10-27 (11) · Tanda 5a, segunda vuelta: sombrillas y plantas de las terrazas

Rama `bloque/paquete-5a` (el mismo pull request). Sin cambios de formato; en el taller.

Antonio: «Por qué las sombrillas aparecen saliendo desde mitad de la butaca. Las macetas y las enredaderas no están al nivel de las plantas que hiciste al principio».

**Hecho**
- **Sombrillas**: en el taller cada sombrilla estaba en el mismo punto que su tumbona, así que el mástil salía por el centro. Ahora la de mástil se pone al lado del cabecero y le da sombra; las de brazo lateral (contemporánea e industrial) tienen el pie al lado y el toldo sobre el cabecero. El macetón y la silla suelta se apartan medio metro.
- **Plantas de los macetones**, rehechas hoja a hoja como la espatifilo y la pilea del taller (`fine::garden_plants`): un **olivo** de dos troncos retorcidos con cinco ramas, ramillas y hojas estrechas de dos verdes (haz y envés plateado); **gramíneas** con unas sesenta hojas largas que se arquean hacia fuera y espigas que cabecean; **lavanda** con su mata de hojas grises y tallos con espigas de flores. Mediterránea, contemporánea y clásica llevan olivo; nórdica, japandi e industrial, gramíneas; años 50 y rústica, lavanda.
- **Trepadora de las pérgolas** (rústica, industrial, clásica): una buganvilla con su tallo leñoso que sube enroscado al pilar y sigue por la viga, con brotes, hojas acorazonadas en sus tallitos, ramas que cuelgan donde va en horizontal y racimos de brácteas fucsia. Tiene sus propios materiales («Tallo de la trepadora», «Hojas de la trepadora», «Flores de la trepadora»), distintos de los de la planta del macetón.
- Materiales nuevos en la paleta: hoja y envés de olivo, corteza de olivo, gramínea, espiga, hoja de lavanda, corteza, hoja y flor de buganvilla.
- **Macetones**: la tierra queda 4 cm por debajo del borde, abombada y con algún terrón (en los cuadrados, plana), y el macetón tiene su borde; antes la maceta estaba maciza hasta arriba y la planta salía de un plano liso.
- **Tumbona contemporánea**: el larguero a la altura del asiento va ahora de la cabecera a los pies, así que las patas traseras llegan a él, y un tirante sube del larguero al respaldo; antes las patas acababan en el aire.
- **Vista 3D**: las hojas menudas (las de estas plantas) se dibujan sin líneas de contorno. Con contorno, cada hoja de olivo o de gramínea salía como un trazo oscuro y la planta se veía negra; ahora se ve su verde. Los muebles y las plantas de interior siguen como estaban.

**Qué debe probar Antonio**
1. Abre `taller.archisim` (te lo mando) en la versión de este pull request y ve a las terrazas.
2. Mira cada tumbona con su sombrilla: el mástil va al lado del cabecero, no a través de la tumbona.
3. Acércate a los macetones y a las pérgolas rústica, industrial y clásica: dime si el olivo, las gramíneas, la lavanda y la buganvilla están ya al nivel de las plantas de interior.

---

## 2026-10-27 (10) · Paquete 5, tanda 5a: jardín y terraza de las ocho colecciones

Rama `bloque/paquete-5a` (sobre `bloque/paquete-4`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca.

Antonio, con los paquetes 2 a 4 esperando su revisión: «Paquete 5: exterior y urbano». Esta tanda es el jardín y la terraza; lo urbano va en la 5b.

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 5, tanda 5a»)
- Tres piezas nuevas con un modelo por colección: **mesa de exterior** (con sus sillas alrededor), **silla de exterior** y **sofá de exterior** (con cojines de asiento, de respaldo y sueltos).
- «Tumbona», «Sombrilla», «Macetón» y «Pérgola» ganan ocho modelos más, uno por colección, después de los suyos (los proyectos de antes no cambian). El macetón lleva las plantas de siempre (olivo, gramíneas, lavanda) en la maceta de cada colección.
- Ocho terrazas en el taller: la pérgola con la mesa y sus sillas debajo, el sofá, la tumbona con su sombrilla, el macetón y una silla suelta.

**Pendiente**
- Tanda 5b: lo urbano (bancos, papeleras, farolas, jardineras, bolardos).
- La revisión de Antonio de los paquetes 2 a 5.

**Qué debe probar Antonio**
1. Descarga ArchiSim-Windows del pull request de este bloque (pestaña Checks) y abre `taller.archisim` (te lo mando).
2. En la Maqueta, las terrazas están entre las lámparas y los baños: mira mesa, sillas, sofá, tumbona, sombrilla, macetón y pérgola de cada colección.
3. Selecciona una mesa de exterior y cambia «Sillas alrededor» y el largo: las sillas se reparten de nuevo.
4. Dime qué cambiarías, colección por colección.

---

## 2026-10-27 (9) · Paquete 4: la iluminación de las ocho colecciones

Rama `bloque/paquete-4` (sobre `bloque/paquete-3`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca. El IFC gana `IfcLightFixture` para las familias que lo piden (validado).

Antonio, con cocina, baño y dormitorio esperando su revisión: «Paquete 4: iluminación».

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 4»)
- Cinco lámparas por colección: colgante, plafón, aplique, de pie y de mesa (la de mesa es la de su mesita de noche, a escala). Lo que es pantalla, difusor, papel, ratán, bombilla o llama se enciende de noche en la Maqueta.
- En el IFC son `IfcLightFixture` con su `IfcLightFixtureType` (punto de luz; el aplique, luz dirigida), y se leen de vuelta como lámparas.
- Ocho paredes de lámparas en el taller (cómoda con su lámpara, aplique, lámpara de pie, y colgante y plafón a 2,60 m); fotos de día y de noche.
- Material nuevo en la paleta: Papel de arroz.

**Pendiente**
- La revisión de Antonio de los paquetes 2, 3 y 4; después, a la biblioteca.
- Farolas y balizas de exterior van con el paquete 5.

**Qué debe probar Antonio**
1. Descarga ArchiSim-Windows del pull request de este bloque (pestaña Checks) y abre `taller.archisim` (te lo mando).
2. En la Maqueta, las lámparas están entre los dormitorios y los baños: mira las cinco de cada colección.
3. En la barra de la Maqueta, cambia «Luz: Día» a «Noche» y mira cómo se encienden y cómo iluminan la pared.
4. Exporta el IFC y ábrelo en tu visor: las lámparas deben salir como luminarias.

---

## 2026-10-27 (8) · Paquete 3, segunda vuelta: el dormitorio completo

Rama `bloque/paquete-3` (la misma del pull request #86). Sin cambios de formato; en el taller, no en la biblioteca.

Antonio, tras ver los dormitorios: «Completar el dormitorio».

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 3, segunda vuelta»)
- Cama infantil en las ocho colecciones: la cama de la colección, más baja y estrecha, con una barrera en la mitad de la cabecera, su ropa de cama y un muñeco.
- Piezas nuevas en el taller, una por colección: **cuna** (barrotes, rejilla, lamas, panel o tubo alrededor del colchón; la de los años 50 y la clásica sobre patas), **litera** (dos camas sobre cuatro postes, barrera arriba y escalera), **galán de noche** (con un pantalón doblado en la barra; el mediterráneo y el clásico son silla galán) y **espejo de pie** (apoyado en la pared; el de los años 50 en caballete y el clásico basculante entre dos postes).
- Cada dormitorio del taller suma el galán y el espejo, y sigue la pared con el cuarto infantil: cama, cuna y litera.

**Pendiente**
- Lo mismo que en la entrada anterior: la revisión de Antonio de cocina, baño y dormitorio, y después los paquetes 2 y 3 a la biblioteca.

**Qué debe probar Antonio**
1. Descarga ArchiSim-Windows del pull request #86 (pestaña Checks) y abre `taller.archisim` (te lo mando de nuevo).
2. En cada dormitorio, a la derecha del tocador: el galán, el espejo de pie, la cama infantil, la cuna y la litera.
3. Dime qué cambiarías, colección por colección.

---

## 2026-10-27 (7) · Paquete 3: el dormitorio de las ocho colecciones

Rama `bloque/paquete-3` (sobre `bloque/paquete-2b`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca.

Antonio, con la cocina y el baño esperando su revisión: «Paquete 3: dormitorio».

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 3»)
- Cama, mesita de noche (con su lámpara), armario y cómoda hechos en las ocho colecciones, como modelos nuevos de las familias de siempre (los proyectos antiguos no cambian).
- Dos piezas nuevas en el taller: el banco a los pies de la cama y el tocador (mesa con su cajón, espejo en la pared y taburete), uno por colección.
- La ropa de cama de verdad: el colchón con su sábana, el edredón que cae por los lados y los pies con sus pliegues, la sábana vuelta sobre el edredón, almohadas, manta a los pies y cojines (en la clásica, además, almohadones de respaldo y un rulo).
- Ocho dormitorios montados en el taller, cada uno con su pared; fotos por colección.

**Pendiente**
- Que Antonio revise los dormitorios (y la cocina y el baño); con su visto bueno, los paquetes 2 y 3 a la biblioteca: el banco y el tocador como familias nuevas.
- Cuna, cama infantil y litera en las colecciones (la «Cama infantil» de la biblioteca sigue como está), galán de noche y espejo de pie.

**Qué debe probar Antonio**
1. Descarga ArchiSim-Windows del pull request de este bloque (pestaña Checks) y abre `taller.archisim` (te lo mando).
2. En la Maqueta, a la derecha de los baños están los ocho dormitorios: mira la cama y su ropa, las mesitas con sus lámparas, el armario, la cómoda, el banco y el tocador de cada uno.
3. Selecciona una cama y cambia en Propiedades «Manta a los pies» y «Cojines», y el ancho: la ropa de cama se rehace.
4. Dime, dormitorio por dormitorio, qué cambiarías.

---

## 2026-10-27 (6) · Paquete 2, tanda 2b: el baño de las ocho colecciones

Rama `bloque/paquete-2b` (sobre `bloque/paquete-2a`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca.

Antonio, tras ver las cocinas: «sigue con el baño».

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Tanda 2b»)
- Lavabo, inodoro, bidé, ducha, bañera, espejo y toallero hechos en las ocho colecciones, con sus grifos (los de la cocina a escala de lavabo), mamparas o cortinas, rociadores, bañeras exentas, de patas, de obra o de madera, y toallas en los toalleros.
- Son modelos nuevos de las familias de siempre: los proyectos antiguos no cambian.
- Ocho baños montados en el taller, cada uno con su pared; fotos por colección.

**Pendiente**
- Que Antonio revise los baños (y las cocinas); con su visto bueno, el paquete 2 entero a la biblioteca.
- Grifería suelta (portarrollos, barra de apoyo) y mampara de esquina para baños accesibles en las colecciones.

**Qué debe probar Antonio**
1. Descarga ArchiSim-Windows del pull request de este bloque (pestaña Checks) y abre `taller.archisim` (te lo mando).
2. En la Maqueta, a la derecha de las cocinas están los ocho baños: mira lavabo y grifo, inodoro y bidé, ducha, bañera, espejo y toallero de cada uno.
3. Dime, baño por baño, qué cambiarías.

---

## 2026-10-27 (5) · Paquete 2, tanda 2a: la cocina de las ocho colecciones

Rama `bloque/paquete-2a` (sobre `bloque/diseno`), con pull request. Sin cambios de formato; en el taller, no en la biblioteca.

Antonio eligió el paquete 2 (cocina y baño) antes que los clásicos de dominio público.

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Tanda 2a»)
- La cocina por módulos de la biblioteca hecha en las ocho colecciones: módulos bajos (cajonera, puertas, fregadero, horno, lavavajillas, placa, botellero, esquina), columnas (despensa, horno y microondas, frigorífico), muebles altos o baldas, y campanas. Cada colección con sus frentes, tiradores, zócalo o patas, fregadero, grifo, placa, horno, campana y pared.
- Son modelos nuevos de las familias de siempre: los proyectos antiguos no cambian, y se siguen pegando con la encimera continua.
- Ocho cocinas montadas en el taller, cada una con su pared; fotos por colección.
- Arreglado del paquete 1: pomos, anillas y remates de barra de cortina, que estaban del revés.

**Pendiente**
- Que Antonio revise las ocho cocinas; con su visto bueno, a la biblioteca (familias con los modelos por colección y las colecciones que los eligen).
- Tanda 2b: el baño.
- Isla, frigorífico de pie y electrodomésticos sueltos en las colecciones (quedan los de la biblioteca).

**Qué debe probar Antonio**
1. Descarga ArchiSim-Windows del pull request de este bloque (pestaña Checks) y abre el taller: `archisim taller salida` y abre `salida\taller.archisim` (o el fichero que te mando).
2. En la Maqueta, mira las ocho cocinas: frentes, tiradores, fregadero y grifo, placa, campana y baldas o armarios.
3. Selecciona un módulo y cambia «Colección» en la barra del objeto: el módulo cambia y sigue pegado a los de al lado con la encimera continua.
4. Dime, cocina por cocina, qué cambiarías.

---

## 2026-10-27 (4) · Diseño: los modelos de los fabricantes

Rama `bloque/diseno` (sobre `bloque/biblioteca-paquete-1`), con pull request. Sin cambios de formato; el IFC gana `Pset_ManufacturerTypeInformation` en las piezas de diseño (validado).

Antonio eligió seguir con la importación de modelos de diseño (lo acordado tras el paquete 1) antes del paquete 2.

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Diseño: los modelos oficiales de los fabricantes»)
- ArchiSim lee **FBX** (binario y de texto), **3DS** y **STL**, además de OBJ, glTF y COLLADA, y abre directamente el **.zip** que se descarga del fabricante (elige el mejor modelo de dentro, encuentra sus texturas y dice qué trae que no lee: SketchUp, Revit, ArchiCAD…).
- Unidades supuestas por el tamaño cuando el fichero no las dice (OBJ, 3DS, STL).
- **Aligerar sin perder la forma**: los modelos de cientos de miles de caras bajan a 50.000 (o lo que se elija) colapsando aristas; también las versiones de lejos de todos los modelos importados, que antes se deformaban.
- Diálogo de importar nuevo: planta y alzado con el frente marcado y botones de girar, detalle, y «Pieza de diseño de un fabricante» con fabricante, modelo, referencia, diseñador, año y enlace, que van al tipo y al IFC; «Guardarla en mi biblioteca» la deja en `Modelos 3D/Diseño/<Fabricante>/`.
- Pestaña **Diseño** en Amueblar (Maqueta) y carpeta «Diseño» en la galería, con el fabricante y el diseñador en la nota.
- Materiales del modelo con la textura de ArchiSim que dice su nombre (cuero, tela, madera, mármol…), en español, inglés, italiano, alemán y francés.
- `archisim diseno <modelo o .zip> [carpeta] [Fabricante]`: lo mismo por línea de órdenes, diciendo qué ha leído.
- Comparativa de aligerado (sofá clásico de 33.948 caras a 4.000 y 1.200, antes y ahora) enviada a Antonio.

**Pendiente**
- SketchUp (.skp), Rhino (.3dm) y DWG 3D no se leen (formatos cerrados o sin especificación libre): hay que pedir al fabricante FBX, OBJ o 3DS.
- Aligerar un modelo muy pesado que se deja tal cual en la carpeta de la biblioteca se hace al abrir la galería (unos segundos la primera vez); lo que se importa con el diálogo ya se guarda aligerado.
- Paquete «Diseño» de clásicos de dominio público (Thonet nº 14, Calvet, Hill House…) y paquete 2 (cocina y baño).

**Qué debe probar Antonio**
1. Descarga ArchiSim-Windows del pull request de este bloque (pestaña Checks).
2. Descarga de la web de un fabricante el modelo 3D de una pieza (por ejemplo Vitra, Fritz Hansen, Cassina, Knoll, Kartell…) en FBX, OBJ o 3DS; el .zip tal cual vale.
3. Arrastra el .zip a la ventana de ArchiSim (o Archivo → Importar modelo 3D). Mira en el diálogo: medidas, unidades, planta y alzado. Si el frente no queda abajo en la planta, pulsa «Girar».
4. Activa «Pieza de diseño de un fabricante», rellena fabricante, modelo y diseñador, deja «Guardarla en mi biblioteca» e importa. Colócala y mírala en la Maqueta.
5. Exporta el IFC y comprueba en tu visor (o en ArchiCAD) que la pieza lleva fabricante y modelo.
6. En un proyecto nuevo, Maqueta → Amueblar → Diseño: la pieza debe estar ahí.
7. Si algo se lee mal, pásame el nombre del fabricante y el formato, o ejecuta `archisim diseno ruta\al\fichero.zip salida` y pégame lo que dice.

---

## 2026-10-27 (3) · El paquete 1 entra en la biblioteca

Rama `bloque/biblioteca-paquete-1` (sobre `bloque/rendimiento-3d`), con pull request. Sin cambios de formato; el IFC solo cambia por los modelos nuevos (validado).

Antonio, tras ver el paquete 1 en 3D y pedir el rendimiento: «Perfecto, seguimos con lo siguiente», que era llevar el paquete a la biblioteca, añadir las colecciones nuevas y quitar los modelos antiguos.

**Hecho** (detalle en `docs/BIBLIOTECA_3D.md`, «Paquete 1 en la biblioteca»)
- Las 14 familias del salón y comedor (sofá, butaca, puf, silla, taburete, mesa, mesa de centro, mesa auxiliar, aparador, estantería, mueble de TV, alfombra, cortina y chimenea) dibujan con los modelos nuevos; su «Modelo 3D» son las ocho colecciones. Familia nueva: **Vitrina**. Piezas nuevas: «Vitrina 90» y «Chimenea colgante».
- La mesa lleva sus sillas alrededor, ahora las de su colección (la clásica, redonda, alrededor del pie); el sofá, cojines y una manta doblada; la estantería, sus baldas.
- Colecciones nuevas: **Contemporáneo, Rústica, Industrial y Clásica**. Una pieza en una colección toma el modelo de esa colección, salvo que tenga el suyo.
- Los modelos antiguos ya no se ofrecen; su código sigue para abrir los proyectos de antes. Al actualizar una familia, un modelo que ya no existe pasa al de por defecto (`reapply_family`; prueba `an_old_model_goes_back_to_the_default`).
- El sofá rinconera sigue con sus modelos de antes: al juntar dos sofás nuevos en L, toma el más parecido.
- El taller se queda con la planta, el fregadero y la farola. Las pruebas del 3D usan ahora el salón de la biblioteca en las ocho colecciones (`collections_scene`, `scene_benchmark`); `ARCHISIM_COLECCIONES_OUT=carpeta cargo test --release -p archisim-app -- collection_pictures` hace una foto por colección.

**Pendiente**
- Sofá rinconera con los modelos nuevos.
- Afinar los colores de cada colección pieza a pieza si Antonio lo pide (la biblioteca los pone por categoría: madera, tela, metal…, no a mano como en el taller).
- Siguiente bloque: importación mejorada de modelos oficiales de fabricantes (carpeta «Diseño») y paquete 2 (cocina y baño).

**Qué debe probar Antonio**
1. Descarga ArchiSim-Windows del pull request de este bloque (pestaña Checks).
2. Proyecto nuevo: en la Maqueta, Amueblar, coloca sofás, mesas, aparadores, alfombras… y cámbialos de colección (las ocho).
3. Abre un proyecto antiguo con muebles: se ve como antes. Si en la Biblioteca pulsas «Actualizar familias», sus muebles pasan a los modelos nuevos.

---

## 2026-10-27 (2) · Rendimiento 3D: la Maqueta con proyectos grandes

Rama `bloque/rendimiento-3d` (sobre `bloque/paquete-1a`), con pull request. Sin cambios de formato ni de IFC (el IFC sale de `archisim-geom`, que solo gana `object_instance` y `model_solids_except`).

Antonio preguntó por el límite de 256 MB y cómo optimizar los modelos y el programa; decidió (27/10/2026) adelantar este bloque al paquete 2, con las llamas planas.

**Hecho** (todo en `archisim-app::view3d`)
- **Esquinas compartidas y compactas**: cada esquina se guarda una vez y los triángulos dicen cuáles unen (índices); la esquina ocupa 48 bytes en vez de 72 (normal en 16 bits, color sRGB en 8 bits, datos sueltos en bytes). `scene::Vertex::new`, `Mesh`, `MeshBuilder`.
- **Muebles por tipo una sola vez**: los objetos que ArchiSim fabrica (todos los de la biblioteca salvo plantas y modelos importados) se suben a la tarjeta una vez por tipo (`Group`) y se dibujan donde está cada uno (`Instance`: giro, posición, corte, selección y atenuación por disciplina en el sombreador). `archisim_geom::solid::object_instance` da el modelo en sus ejes y `model_solids_except` el resto.
- **Menos detalle a lo lejos**: cada modelo de más de 1.500 triángulos lleva dos versiones más bastas (agrupando esquinas cercanas del mismo color, `coarser`), y cada objeto se dibuja con la que corresponde a lo que ocupa en pantalla (`level_for`). Las sombras usan la intermedia.
- **Nada fuera de la vista**: los elementos dibujados una vez van en trozos de 32.768 triángulos con su caja, y lo que cae fuera de la cámara no se manda a dibujar (`frustum`, `in_sight`), ni los objetos.
- La selección por rayo, las cajas de los elementos y el ajuste a vértices en 3D recorren también los objetos colocados (`Scene::hit_in` devuelve el triángulo, `Hit`).
- **Llamas planas**: cada lengua es una silueta plana en dos planos cruzados (a ±35° del frente), con su corazón más claro (papel `flame2`, «Llama clara»); unas 40 caras por llama en vez de unas 200. En la chimenea, «Con llamas» y «Con leña» por separado (el material de la leña pasa a llamarse `wood`).

**Medidas** (`ARCHISIM_MEDIR_3D=1 cargo test --release -p archisim-app -- scene_benchmark --nocapture`; tarjeta por software, así que los tiempos valen para comparar):

| | antes | ahora |
|---|---|---|
| Taller (242 objetos): memoria en la tarjeta | 608 MB | 85 MB |
| Taller: fotograma | 726 ms | ~140 ms |
| Proyecto repetido (602 objetos, 12 tipos ×30 más el taller): memoria | 1.311 MB | 85 MB |
| Proyecto repetido: fotograma | 1.784 ms | ~230 ms |

- Ventana real abierta con Xvfb: el taller completo en la Maqueta, sin cerrarse, de lejos y acercándose.

**Pendiente**
- Las imágenes recortadas con transparencia (hojas, visillos con dibujo) siguen en el bloque técnico A; las llamas no las necesitaron.
- Construir la escena del taller sigue tardando unos 2 s (los modelos y sus normales); se puede guardar por tipo entre cambios si molesta.

**Qué debe probar Antonio**
1. Descarga ArchiSim-Windows del pull request de este bloque (pestaña Checks).
2. Abre el `taller.archisim` completo y entra en la Maqueta: muévete, acércate y aléjate. Dime si va fluido en tu portátil y si notas algún mueble que cambie raro al alejarte.
3. En una chimenea, apaga «Con llamas» y deja «Con leña» (para D5 Render).

---

## 2026-10-27 · Paquete 1: la vista 3D ya no se cierra con proyectos grandes; alfombra años 50 y chimenea colgante

Rama `bloque/paquete-1a` (pull request #79). Sin cambios de formato ni de IFC.

Antonio (27/10/2026, madrugada): al abrir `taller.archisim` la aplicación se cerraba al entrar en la vista 3D, y tuvo que borrar la mitad de las piezas para verlo; todo bien salvo la alfombra años 50, «rara»; echa en falta una chimenea colgante «rollo moderna nórdica» (mandó la foto de una Gyrofocus).

**Hecho**
- **Vista 3D con modelos grandes**: la escena del taller son 8,7 millones de vértices (600 MB) y la tarjeta solo admite memorias de 256 MB por bloque, así que wgpu paraba el programa. Ahora cada clase de triángulos se sube en bloques de 128 MB como mucho (`view3d::render::upload`); prueba `workshop_scene_size`, que dibuja el taller entero.
- **Alfombra años 50** rehecha: círculos de dos colores repartidos en diagonal, sin tocarse, los mayores con un aro (sin las esquirlas, que se veían como astillas levantadas); las piezas del dibujo quedan casi a ras.
- **Chimenea colgante** (modelo «Colgante» de «Chimenea (taller)», pieza «Chimenea colgante · Nórdico cálido»): fuego abierto en un cuenco redondo de acero bajo una campana acampanada, colgados del tiro en medio de la sala, con tres tirantes, nada apoyado en el suelo. La Gyrofocus (Focus, Dominique Imbert) es un diseño protegido, así que no se copia su forma (cuerpo cerrado en gota con una boca); la nuestra es la tipología general de hogar central suspendido.
- **Llama**: color nuevo de la paleta para el fuego de todas las chimeneas, que con «Luz» casi no se veía sobre fondo claro.

**Pendiente**
- Lo mismo de la entrada anterior: aprobación del paquete 1 y llevarlo a la biblioteca.
- Con 600 MB de escena, la Maqueta irá pesada en un portátil: hará falta dibujar con menos detalle los objetos lejanos (niveles de detalle por distancia), sobre todo en el taller, que tiene dos copias de todo.

**Qué debe probar Antonio**
1. Descarga ArchiSim-Windows del pull request #79 (pestaña Checks) cuando termine.
2. Abre el `taller.archisim` completo (sin borrar nada) y entra en la vista 3D: ya no debe cerrarse. Dime si va muy lento.
3. Mira la alfombra años 50 y la chimenea colgante, al final de la fila de chimeneas.

---

## 2026-10-26 (7) · Paquete 1c: almacenaje, alfombras, cortinas y chimeneas; correcciones de Antonio

Rama `bloque/paquete-1a` (pull request #79, para que Antonio descargue la aplicación). Sin cambios de formato ni de IFC; es el taller.

Antonio miró en 3D las tandas 1a y 1b y pidió corregir siete piezas que flotaban o se atravesaban (hecho, ver la entrada anterior); después: «Perfecto, sigamos con la biblioteca».

**Hecho**
- Tanda 1c: 56 modelos más, una pieza por colección: aparadores, librerías (con libros), muebles de TV (con televisor), vitrinas (con cerámica), alfombras, cortinas y chimeneas (detalle en `docs/BIBLIOTECA_3D.md`, «Tanda 1c»). Con esto el paquete 1 (salón y comedor) está completo en el taller (124 piezas en total con la planta, el fregadero y la farola).
- Frentes, tiradores y patas reutilizables para los muebles de los paquetes siguientes (`fine::storage`: `Panel`, `Pull`).
- La foto del taller encuadra mejor las piezas altas.
- IFC del taller validado.

**Pendiente**
- Lo que diga Antonio del paquete 1 completo. Al aprobarlo: llevar las piezas a la biblioteca, añadir las colecciones contemporánea, rústica, industrial y clásica a `archisim_library::collections` y quitar los modelos antiguos.
- Después: importación mejorada de modelos oficiales de fabricantes (carpeta «Diseño») y paquete 2 (cocina y baño).

**Qué debe probar Antonio**
1. Mira las láminas que te mando en el chat.
2. Descarga ArchiSim-Windows del pull request #79 (pestaña Checks), abre `taller.archisim` y recorre en la Maqueta las filas nuevas; en las cortinas, cambia «Abierta» de 0 a 1; en las librerías, apaga «Con libros».
3. Pon la luz de noche en la Maqueta y mira el fuego de las chimeneas.

---

## 2026-10-26 (6) · Paquete 1b: sillas, taburetes y mesas de las ocho colecciones

Rama `bloque/paquete-1a` (la misma de la tanda 1a). Sin cambios de formato ni de IFC; es el taller, no entra nada en la biblioteca.

Antonio, al ver la tanda 1a: «me parece muy bueno hasta ahora». Decidió además (26/10/2026) que el mobiliario de diseño protegido (LC2, Togo, Eames Lounge, Barcelona, Egg, Wassily…) no se modela ni con otro nombre: se mejorará la importación de los modelos oficiales de los fabricantes (carpeta «Diseño» de la biblioteca, tras el paquete 1), habrá un paquete «Diseño» de clásicos de dominio público (Calvet, Thonet nº 14, Hill House, Café Museum, Postsparkasse, Windsor, bergère Luis XV) y piezas propias con el gesto de cada época.

**Hecho**
- Ocho **sillas**, ocho **taburetes** y 24 **mesas** (comedor, centro y auxiliar), una por colección (detalle en `docs/BIBLIOTECA_3D.md`, «Tanda 1b»).
- Prueba nueva: los materiales de cada pieza del taller existen en la paleta.
- Correcciones tras la primera revisión de Antonio en 3D: el cojín de las butacas nórdica y contemporánea ya no atraviesa el respaldo; en la silla contemporánea el respaldo va sobre las barras; en la rústica las tablillas llegan al asiento; en la industrial el aro une las patas y el respaldo se sujeta con dos pletinas; en la clásica los montantes suben a sujetar el medallón y un husillo lo apoya en el asiento; en la mesa de comedor industrial la barra une los dos marcos bajo el tablero.
- IFC del taller validado (68 piezas nuevas delante de las que sustituirían).

**Pendiente**
- Lo que diga Antonio de las sillas, los taburetes y las mesas.
- Tanda 1c: almacenaje (aparadores, librerías, muebles de TV, vitrinas), alfombras, cortinas y chimeneas por colección.
- Al aprobar el paquete 1: llevarlo a la biblioteca, añadir las colecciones nuevas a `archisim_library::collections` y quitar los modelos antiguos.

**Qué debe probar Antonio**
1. Mira las láminas de mesas que te mando en el chat.
2. `git checkout bloque/paquete-1a` y `cargo run --release -p archisim-cli -- taller out/taller`; abre `out/taller/taller.archisim` y en la Maqueta recorre las filas de sillas, taburetes y mesas.
3. Selecciona una mesa de comedor y cambia el «Modelo 3D», el largo y el ancho; comprueba que las patas y los travesaños siguen al tablero.

---

## 2026-10-26 (5) · Paquete 1a: sofás, butacas y pufs de las ocho colecciones

Rama `bloque/paquete-1a`, encima de `bloque/taller-2` (#76). Sin cambios de formato ni de IFC; es el taller, no entra nada en la biblioteca.

Antonio aprobó la calidad del taller y decidió (26/10/2026): biblioteca entera así, por paquetes (1 salón y comedor … 7 comercio, hostelería y oficinas), **por colecciones** (ocho: nórdico cálido, mediterráneo, años 50, japandi, contemporáneo, rústica, industrial y clásica), quitando los modelos antiguos al aprobar cada paquete, y los bloques técnicos (copas de árbol, luz de la Maqueta) al final. Inventario en el documento «Biblioteca de objetos de ArchiSim: inventario frente a Paralives».

**Hecho**
- Ocho **sofás**, ocho **butacas** y ocho **pufs**, uno por colección (detalle en `docs/BIBLIOTECA_3D.md`, «Tanda 1a»). Antonio vio los sofás y le parecieron bien.
- **Capitoné** en la tela rellena: botones en diamante con sus pliegues.
- Materiales nuevos de la paleta para las colecciones nuevas.
- IFC del taller validado (28 piezas nuevas delante de las que sustituirían).

**Pendiente**
- Lo que diga Antonio de las butacas y los pufs.
- Tanda 1b: sillas, taburetes y mesas por colección; 1c: almacenaje, alfombras, cortinas y chimeneas.
- Las colecciones contemporánea, rústica, industrial y clásica en `archisim_library::collections` (hoy solo existen en el taller), al meter el paquete en la biblioteca.

**Qué debe probar Antonio**
1. Mira las láminas de butacas y pufs que te mando en el chat.
2. `git checkout bloque/paquete-1a` y `cargo run --release -p archisim-cli -- taller out/taller`; abre `out/taller/taller.archisim` y en la Maqueta recorre las filas: delante cada pieza nueva, detrás la de la biblioteca.
3. Selecciona una butaca y cambia el «Modelo 3D» entre colecciones, el ancho y la altura del respaldo.

---

## 2026-10-26 (4) · M1, segunda entrega del taller: planta, fregadero y farola

Rama `bloque/taller-2`, encima de `main` (v0.70), con pull request para Antonio. Sin cambios de formato (la familia Vegetación no cambia) y sin versión nueva: es el taller, no entra nada en la biblioteca.

Pedido por Antonio el 26/10/2026 con ocho capturas, cuatro nuestras y sus contrapartidas de Paralives: «las hojas son planos estáticos antinaturales, los cojines no se recuestan sobre los respaldos, el fregadero son unos tubos extruidos que ni se tocan, en la farola hay elementos al aire… quiero que sean visualmente preciosos». Pidió también decompilar la biblioteca de Paralives para remodelarla: no se hace (sus modelos son de su estudio y su licencia no lo permite; principio de sala limpia), así que los modelos se hacen desde cero con el mismo cuidado.

**Hecho**
- **Planta de interior (taller)**, dos modelos: **espatifilo** en maceta esmaltada (hojas lanceoladas con nervio, venas, pliegue en V, punta caída y giro; peciolos que salen de la tierra y siguen como nervio de la hoja; dos flores blancas) y **pilea** en maceta de barro con plato (hojas redondas sujetas por debajo en peciolos largos). Maceta con grueso, borde y cara interior; tierra con terrones.
- **Módulo fregadero (taller)**: el módulo de la biblioteca con fregadero de acero encastrado (ceja sobre la encimera, seno de esquinas redondeadas, fondo hacia la válvula, cestillo) y **grifo de caño alto de una pieza** con la maneta naciendo del cuerpo. El mueble ya no se rebaja bajo el seno.
- **Farola de fundición (taller)**: basa ochavada, un solo torneado de la basa al capitel, cruceta, volutas bajo la bandeja y farol de cuatro caras con montantes, cristales con junquillo, bandas, tejadillo curvo y remate. Nada al aire. Se enciende de noche.
- Formas nuevas para todo el taller (`fine::shape`): tubos por curvas suaves, torneados de n lados, placas, cáscaras por rectángulos redondeados y hojas con grueso.
- La prueba del taller vigila un máximo de triángulos por pieza: planta ≤ 17.000 (espatifilo 16.600, pilea 14.650; las de la biblioteca, 1.600), fregadero ≤ 14.000 (5.500; antes 3.000), farola ≤ 12.000 (5.700; antes 1.200). Un sofá tiene 18.500.
- Fotos de estudio: encuadre por el tamaño real del modelo y `ARCHISIM_TALLER_SOLO` para hacer solo unas.
- **Cojines**: lo que pedías ya está en el sofá del taller de la entrega anterior (cojines de respaldo recostados, cojines sueltos apoyados y girados), pendiente de tu visto bueno.
- **Árbol**: probado y descartado por ahora (ramilletes de hojas sueltas: de lejos mejora, de cerca sigue facetado y pesa el triple). Lo que hace bonitos los árboles de Paralives son hojas pintadas en una textura con transparencia; queda propuesto como bloque propio.

**Pendiente**
- Lo que diga Antonio de las tres piezas: proporciones, colores, si las plantas y la farola están a la altura.
- Bloque propuesto: copas de árbol con hojas recortadas por textura (vista 3D, render y `.glb`).
- Bloque propuesto: la luz de la Maqueta (la calidez y la penumbra de los rincones que se ve en Paralives; hoy la penumbra solo sale en calidad «Bonita»).
- Cuando haya paquete aprobado: sustituir en la biblioteca la planta de interior, el bajo fregadero y la farola fernandina.

**Qué debe probar Antonio**
1. Mira las fotos del chat (antes y después de cada pieza, con la misma cámara).
2. `cargo run --release -p archisim-cli -- taller out/taller` y abre `out/taller/taller.archisim`. En la Maqueta (Tab), gira alrededor de cada pieza nueva (delante) y la de la biblioteca (detrás). Pon la luz en Noche y mira la farola.
3. Selecciona la planta y cambia en Propiedades el «Modelo 3D» entre Espatifilo y Pilea, la altura y el diámetro de la maceta.
4. Selecciona el fregadero y cambia el ancho (0,60 – 1,20), las puertas y el tirador.
5. Abre `out/taller/taller.ifc` en ArchiCAD o Revit: las piezas nuevas deben verse con su forma, como mobiliario.

---

## 2026-10-27 · v0.73, segunda vuelta: cortes macizos en todo, galería del modelo 3D, navegación 3D

Misma rama `bloque/e16-envolver` (PR #80), con lo que Antonio vio al probarla: los muros se cortan bien, pero faltaban forjados y objetos; la galería de tipos crecía sola; faltaba elegir el estilo 3D viendo la imagen; el zoom 3D se paraba y el desplazamiento con la rueda iba duro. Sin cambios de formato ni de IFC.

**Hecho**
- **Forjados y cubiertas cortados, macizos y por capas**: igual que los muros, cada capa con su color de corte y una línea entre capas (antes se veía el interior: la cara inferior del forjado).
- **Objetos cortados, macizos**: un mueble, un electrodoméstico, una persona o un coche cortado por la caja de sección enseña su sección rellena en el plano del corte, con el color de corte de sus piezas. Un módulo de cocina cortado a 60 cm se ve como un bloque, no como la caja vacía de sus tableros; un sofá cortado por el respaldo y los brazos sigue enseñando el asiento entre ellos. Las hojas de los árboles se quedan como están.
- **La galería de tipos ya no crece sola** hacia la derecha (pasaba al elegir tipo de muro, forjado… desde que tiene carpetas).
- **Estilo 3D en imagen**: en Propiedades de un objeto, «Tipo», las opciones que cambian su modelo 3D (Modelo 3D de muebles y sanitarios, tirador y frentes de la cocina; porte, forma de la copa y follaje de la vegetación) se eligen en una galería con el 3D de cada opción, como las tarjetas de la Maqueta.
- **Zoom en 3D**: la rueda acerca hacia lo que hay bajo el cursor (no hacia un punto fijo que podía quedar lejos) y nunca se queda parada: cerca de una superficie va despacio, y si se sigue, la atraviesa.
- **Desplazar con la rueda pulsada**: lo que se agarra va pegado al cursor, esté cerca o lejos.

**Pendiente**
- La galería con imagen para el dibujo en planta de los árboles (estilo técnico, de presentación, color) y para los demás desplegables: es el bloque E2.
- Los objetos solo se rellenan con la caja de sección (con «Muros recortados» de la Maqueta los objetos no se cortan, como antes).

**Qué debe probar Antonio**
1. Vista 3D → caja de sección por un lado del edificio: el forjado y la cubierta deben verse con sus capas, sin huecos. Baja la tapa de la caja a 0,60 m sobre la cocina y el salón: los muebles cortados deben verse macizos.
2. Selecciona un muro y abre el selector de tipo: la galería debe quedarse quieta.
3. Selecciona un sofá y, en Propiedades → Tipo, haz clic en «Modelo 3D»: debe salir una imagen por modelo. Lo mismo con un árbol en «Porte» y «Forma de la copa».
4. En 3D, acércate con la rueda a una ventana o a un mueble: debe acercarse a lo que señalas sin pararse. Desplaza con la rueda pulsada: lo que agarras debe seguir al ratón.

---

## 2026-10-26 (6) · v0.73: envolver capas y cortes macizos en 3D (E16)

Rama `bloque/e16-envolver`, montada sobre `bloque/e14-modificar` (#78), con pull request para Antonio. **Formato `.archisim` versión 41** (el envolvente de los tipos de muro; abre todas las anteriores). Pedido por Antonio el 26/10/2026: «Envolver en extremos» como Revit, también en las jambas de puertas y ventanas y en 3D; y que lo cortado en 3D se vea macizo.

**Hecho**
- **Envolver** en el tipo de muro (Tipos y materiales → muro → grupo «Envolver»), con dos opciones de cuatro valores (Ninguno, Exterior, Interior, Ambos):
  - **En extremos**: en un extremo libre (cuadrado, también los de «No permitir unión»), el acabado da la vuelta y tapa los cantos de las demás capas, en una franja tan ancha como él. Con Ambos, el exterior tapa hasta el acabado interior.
  - **En huecos**: el acabado entra en las jambas, el dintel y el alféizar de puertas y ventanas hasta la carpintería (el exterior, desde la fachada hasta el marco; el interior, desde la habitación hasta el marco).
  - En **planta**, **3D** (y por tanto secciones, alzados, render y `.glb`) e **IFC** (en un grupo de propiedades propio del tipo, `ArchiSim_WallType`, que vuelve al importar; la forma del muro en IFC no cambia, como en Revit). En 3D se decide por capas enteras: una capa entra en el remate si su mitad queda por fuera del marco.
  - Las fachadas que ya había siguen como se dibujaban: el revoco exterior envuelve los huecos y los extremos no.
- **Lo cortado en 3D se ve macizo** (caja de sección y muros recortados de la Maqueta). Antes se veía la cara interior del otro lado del muro, y parecía hueco. Ahora:
  - **Capas** (por defecto): cada capa con su color de corte, el mismo del poché de la planta, y una línea fina entre capas.
  - **Blanco, Negro o Gris**: todo lo cortado de un color liso.
  - Se elige en Propiedades de la vista 3D → Caja de sección → «Lo cortado», y en la Maqueta junto a los botones de muros recortados.

**Pendiente**
- Los tipos de muro guardados en la biblioteca (`.astipos`) no llevan todavía el envolvente (tampoco llevan los accesorios).
- En 3D, una capa partida por el marco entra entera o no entra (en planta el remate llega justo al marco).
- Los forjados cortados en 3D se ven macizos pero sin línea entre sus capas.

**Qué debe probar Antonio**
1. Descarga la versión del pull request. Abre la demo y pon la vista 3D con la caja de sección activa (Propiedades → Caja de sección → «Planta en 3D»): los muros cortados deben verse macizos, con el ladrillo y los enlucidos de su color. Cambia «Lo cortado» a Negro y a Blanco.
2. En la Maqueta, muros «Recortados»: lo mismo, con el selector junto a los botones.
3. Tipos y materiales → un muro de fachada → «Envolver»: pon «En extremos: Exterior». Dibuja un muro suelto de ese tipo: en planta y en 3D el revoco debe dar la vuelta en las puntas.
4. «En huecos: Interior» en un tipo con ventana: el enlucido debe entrar en las jambas hasta el marco. Prueba Ambos.
5. Exporta el IFC y vuelve a importarlo: el tipo debe conservar sus opciones.

---

## 2026-10-26 (5) · v0.72: Modificar como Revit, uniones, atajos de Revit y anclajes de los objetos (E14, E15)

Rama `bloque/e14-modificar`, pull request #78. **Formato `.archisim` versión 40** (los extremos de muro que no se unen; abre todas las anteriores); sin cambios de IFC; la familia Ventana practicable sube a la versión 8. Segunda vuelta el mismo día, tras probar Antonio la primera: Reflejar como Revit, deshacer, permitir unión, atajos de Revit y Tab. Antonio dio el visto bueno a E1 (unido a `main` como v0.71, #77) y respondió D25–D28.

**Hecho**
- **Cuatro órdenes nuevas en Modificar**, en un grupo propio al final de la barra (no hace falta seleccionar antes, como en Revit):
  - **Alinear caras** (`ALC`): la línea de referencia (cara o eje de un muro, un eje, un plano de referencia, una línea 2D, el canto de cualquier cosa) y después la cara del elemento que se lleva a ella. Se mueve en perpendicular, como al arrastrarlo: los muros unidos se alargan para seguirlo.
  - **Esquina** (`ESQ`, la TR de Revit): dos muros, cada uno por la parte que se queda; se alargan o se recortan hasta cerrar la esquina. Sigue activa para la siguiente esquina.
  - **Hasta límite** (`LIM1`) y **Varios al límite** (`LIM`): el límite (eje de un muro, eje, plano de referencia o línea) y después el muro o los muros, por la parte que se queda.
- **Reflejar como Revit** (sustituye a Simetría en la barra): con lo seleccionado, un clic en una línea (cara o eje de muro, eje, línea 2D) la toma como eje y sale la copia reflejada (MM); con la opción D, el eje se dibuja con dos puntos (DM); C cambia entre copiar y mover. La Simetría de AutoCAD (SI, con sus tres pasos) sigue en el buscador.
- **Deshacer**: Ctrl+Z no funcionaba mientras un botón de la barra (Esquina, por ejemplo) tenía el foco del teclado; ahora sí. Y U (DESHACER) escrito dentro de una orden deshace el último paso sin salir de ella.
- **Permitir / No permitir unión** en cada extremo de muro, como Revit: clic derecho cerca del extremo, o en Propiedades → Construcción → «Unión al inicio» / «Unión al final». Un extremo sin unión queda libre y cuadrado aunque toque otro muro (ninguno de los dos se ingletea ni hace T ahí), y al mover un muro el otro no lo sigue.
- **Atajos de teclado como Revit**, por defecto: dos letras y la herramienta empieza sin Intro (WA muro, DR puerta, WN ventana, CM componente, SB suelo, CL pilar, BM viga, GR rejilla, RP plano de referencia, DI cota, EL cota de nivel, TX texto, RM habitación, TG etiquetar, MV mover, CO copiar, RO rotar, RE escala, MM y DM reflejar, AR matriz, AL alinear, TR esquina, OF desfase, MA igualar propiedades, DE borrar, ZA/ZE/ZF zoom, TL líneas finas, HH/EH ocultar, HR mostrar, PT pintar, SF dividir cara; y algunos propios: RF cubierta, ST escalera, RA barandilla, CW muro cortina, FT cimentación, SE sección). **KS** abre la lista (también en el menú, «Atajos de teclado y ratón»). En Vista → Teclas se elige Revit, AutoCAD (orden + Intro) o ArchiCAD (una letra).
- **Tab ya no cambia a la Maqueta**: solo recorre los elementos que se pisan bajo el cursor, como en Revit. La Maqueta es **F4** (o el interruptor de arriba).
- **Simetría** ya vale para objetos, pilares, vigas, barandillas, ejes y planos de referencia. Un mueble va a su sitio simétrico, girado para mirar al lado simétrico (no se construye «al revés»). **Escala** se apaga cuando lo seleccionado no se puede escalar, en lugar de fallar.
- **Puntos de anclaje de los objetos en planta**: las esquinas, los puntos medios de los lados, las aristas y el centro de la caja de cada objeto, y su punto de inserción, son puntos de forzado. Valen para arrastrar, Mover, Copiar, Girar, Simetría y Matriz desde una esquina exacta. Los árboles solo dan su tronco.
- **D28**: el giro de las hojas de las ventanas no se dibuja en planta salvo que el tipo lo pida («Giro de las hojas en planta»), y entonces va con guiones.
- Lo de los cubos en el taller: la planta, el fregadero y la farola nuevos están en la rama `bloque/taller-2` de la otra conversación; una versión sin esa rama no tiene esos modelos y los dibuja como cajas. No se ha perdido nada.

**Pendiente**
- E15 en alzado, sección y 3D: hoy en esas vistas no se mueve con puntos de forzado (en 3D se arrastra sobre el suelo; en alzado y sección no se edita). Va con E7 (vistas de dibujo) o en un bloque propio, como diga Antonio.
- Recortar y extender muros curvos.
- «Envolver en extremos» (Revit): que la capa de acabado dé la vuelta en un extremo libre. Hoy un extremo sin unión queda cuadrado con todas las capas cortadas; hace falta que Antonio diga si va por tipo de muro (Ninguno / Exterior / Interior, como Revit) y si también en las jambas en 3D.

**Qué debe probar Antonio**
1. Descarga la versión del pull request y abre la demo. En proyectos tuyos, **Biblioteca → Actualizar familias**.
2. Dibuja dos muros que no se toquen, en ángulo. Barra de arriba → **Esquina**: pincha el primero y el segundo; la esquina se cierra. Haz lo mismo con dos muros que se cruzan, pinchando la parte que quieres conservar.
3. Un muro largo como límite y tres tabiques que no llegan o que se pasan: **Varios al límite** → pincha el muro largo y después cada tabique; Intro.
4. **Alinear caras**: pincha la cara de un muro y después la cara paralela de otro muro: se coloca a haces. Prueba también con un mueble contra la cara de un muro.
5. Coloca un mueble y empieza un Mover: al acercarte a sus esquinas deben salir los forzados. Haz una **Simetría** de un mueble: debe quedar en el lado simétrico mirando hacia el otro lado.
6. Ventanas: en planta, sin giro.
7. **Reflejar**: selecciona un muro o un mueble, MM y pincha la cara de otro muro: sale la copia reflejada en un solo clic. DM y dos clics: eje dibujado.
8. **Deshacer**: haz una Esquina con el botón de la barra y pulsa Ctrl+Z: se deshace. Dentro de la orden, U + Intro también.
9. **Permitir unión**: dos muros en L; clic derecho cerca de la esquina sobre uno → «No permitir unión en este extremo»: los dos quedan cuadrados, solapados. Mueve uno: el otro no lo sigue. Vuelve a permitirla desde el mismo menú o en Propiedades.
10. **Atajos**: escribe WA, DR, MV, MM, AL, TR… sin Intro. KS para la lista. Comprueba que Tab sobre dos elementos que se pisan ya no te lleva a la Maqueta (F4 sí). Editar tipo → Representación → «Giro de las hojas en planta»: aparece a guiones.

---

## 2026-10-26 (4) · v0.71: arreglos rápidos de la lista del 26/10/2026 (E1)

Rama `bloque/d1-arreglos`, con pull request para Antonio. Sin cambios de formato `.archisim` ni de IFC; cinco familias de puertas y ventanas suben de versión. Antonio entregó el 26/10/2026 una lista larga de mejoras; está contrastada con lo que ya hay y ordenada en bloques E1–E13 en `docs/HOJA_DE_RUTA.md` §10, con cuatro decisiones nuevas (D25–D28). Este bloque hace lo rápido.

**Hecho**
- **La Maqueta ya no se queda en blanco**: entrar en ella con Estructuras o Instalaciones activas, o coger dentro una herramienta de otra disciplina (pilar, tubería, terreno, volumen), ya no apaga el resto del edificio. La Maqueta enseña siempre todo en color; al volver a Técnica, la atenuación por disciplina sigue como estaba.
- **Líneas de apertura**: en las puertas (abatible, pivotante, plegable) salen **con guiones** por defecto en alzados y secciones, con su propio parámetro «Líneas de apertura (alzado y sección)»; el giro en planta sigue aparte («Línea del giro (planta)»). En las **ventanas** (practicable, corredera, guillotina) **no salen** en los alzados y secciones del modelo salvo que el tipo lo pida («Líneas de apertura en alzados y secciones del modelo»), y cuando salen van con guiones. En el plano y la memoria de carpinterías y en el diálogo del tipo salen siempre, porque ahí explican el funcionamiento.
- **Mover un muro unido mueve solo ese muro**, como en Revit: los muros que llegan a él (en esquina o en T) no se desplazan, solo se alargan o acortan sobre su propio eje para seguir tocándolo. Antes, en una esquina el vecino se torcía o se desplazaba con él. Arreglado también que un tabique dibujado hasta el eje del muro (dentro de su grueso) no lo siguiera.
- **Carpetas al elegir tipo** en Propiedades: muros en «Muros exteriores (fachada)» y «Muros interiores»; forjados por función; puertas y ventanas por familia, como en el diálogo de tipos.

**Pendiente**
- De E1, nada. Siguiente según el orden propuesto: E2 (galerías visuales en todas las opciones), si Antonio lo confirma.
- Decisiones D25–D28 (armarios empotrados, hormigón armado, fachadas al detalle, giro de las ventanas en planta).

**Qué debe probar Antonio**
1. Descarga ArchiSim-Windows del pull request de esta rama (GitHub → Actions) y abre la demo o un proyecto tuyo. En proyectos tuyos: **Biblioteca → Actualizar familias**, para que puertas y ventanas tomen las líneas nuevas.
2. Maqueta: en Técnica elige la disciplina Estructuras, pasa a la Maqueta (Tab): todo debe verse en color. Dentro, coge Terreno o un Volumen del catálogo: sigue en color.
3. Haz una sección por una puerta y una ventana: la puerta con el triángulo a guiones; la ventana sin triángulo. Selecciona la ventana → Editar tipo → Representación → activa «Líneas de apertura en alzados y secciones del modelo»: aparece a guiones. Archivo → Plano de carpinterías: las ventanas siguen con su triángulo.
4. Dibuja un rectángulo de muros y un tabique hasta el eje de uno de ellos. Selecciona el muro de arriba y muévelo en diagonal: él se mueve entero, los laterales solo se alargan (no se tuercen) y el tabique lo sigue.
5. Selecciona un muro → Propiedades → pincha en el nombre del tipo: la galería debe salir en dos carpetas, exteriores e interiores. Igual con una puerta (por familias).

---

## 2026-10-26 (3) · v0.70: árboles de AD5 en planta (T3)

Pedido por Antonio el 26/10/2026, con el DXF «Árboles AD5 Planta» (cuatro árboles dibujados en el estudio): tenerlos en planta como una visualización más bonita. Directamente en `main`: es pequeño y no cambia el formato `.archisim` ni el IFC. La familia Vegetación pasa a la versión 3.

**Hecho**
- **Cuatro estilos de planta nuevos** en la familia Vegetación, para cualquier especie: **AD5 círculos** (tres copas superpuestas en manchas transparentes con anillos discontinuos), **AD5 racimos** (racimos de hojas sobre una mancha clara, con matas de hierba dentro), **AD5 estrella** (rayos del tronco al borde) y **AD5 copa** (el círculo de la copa con una masa irregular de hojas). Se eligen como «Estilo de presentación» o «Estilo técnico» del tipo, o como «Estilo» de un ejemplar.
- Cada árbol lleva el dibujo **a la medida de su copa**, estirado lo justo para seguir su contorno, y **girado distinto en cada ejemplar**: una alineación no se ve repetida.
- Las manchas llevan el **color de hojas de la especie** con la **opacidad que tenían en AD5** (con la opacidad por defecto); en «líneas» quedan solo las líneas, en «rellena» las manchas opacas, en «solo color» sin líneas. El tronco es el de cada planta. Las flores de las especies que florecen salen encima.
- En alzado y sección, que no son dibujos de lado, se dibujan con el estilo de ArchiSim más parecido (nube, follaje o contorno).
- El DXF se convierte con `scripts/make_ad5_trees.py` a `crates/archisim-flora/src/ad5_trees.txt`; el DXF no se sube al repositorio. La trama de hierba del DXF no se copia: ArchiSim dibuja sus propias matas.
- `archisim vivero out/vivero` dibuja todo el vivero en cada estilo AD5: `vivero-ad5-circulos-planta.svg`, `…-racimos-…`, `…-estrella-…`, `…-copa-…`.

**Pendiente**
- Lo que diga Antonio. Ideas: líneas en el verde de AD5 en lugar de con la plumilla de la vista (hoy van en tinta, como el resto del dibujo); un dibujo de lado propio de AD5 para los alzados.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- vivero out/vivero` y abre en el navegador `out/vivero/vivero-ad5-circulos-planta.svg` y los otros tres: compáralos con tus bloques de AutoCAD.
2. En un proyecto tuyo con árboles: **Biblioteca → Actualizar familias** (para que la familia Vegetación pase a la versión 3). Selecciona un árbol → Propiedades → «Estilo de presentación» → «AD5 copa» (y los otros tres). Cambia también «Color en presentación» a líneas, rellena y solo color.
3. Haz una plantación en línea (Urbanismo → Plantación) con «AD5 círculos»: los árboles deben verse girados unos respecto a otros.
4. Mira un alzado con esos árboles: deben salir dibujados de lado, no con el dibujo de planta.

---

## 2026-10-26 (2) · Todo unido en `main` (v0.69)

Antonio dio el visto bueno el 26/10/2026: unidas en `main` todas las ramas pendientes, en orden: F1 (#66), C2 (#67), A1 (#68), C3 (#69), C4 (#70), C5 (#71), C6 (#72), C7 (#73), C8 (#75), el taller de modelos M1 (#74) y los árboles en línea T2 (#65). T2 se había numerado también v0.61; entra sin cambiar el número de versión, que queda en 0.69. Los conflictos eran solo de documentación (bitácora, hoja de ruta, CLAUDE.md) y de número de versión.

**Qué debe probar Antonio**
1. Descarga la aplicación de `main` (o `cargo run --release -p archisim-app`) y abre la demo: todo lo de C1–C8 debe estar, además del sofá del taller (`archisim taller out/taller`) y los cuatro estilos de árboles en línea (`archisim vivero out/vivero`).

---

## 2026-10-26 · v0.69: pincel único, cubiertas del suelo, rocas (C8)

Rama `bloque/c8-pincel`, encima de `bloque/c7-deudas` (#73), con pull request para Antonio. **Formato `.archisim` versión 39** (el aspecto de un material puede llevar hierba y flores; abre todas las anteriores). Pedido por Antonio el 26/10/2026 tras probar C5, con una captura de Paralives.

**Hecho**
- **Un solo Pincel, en Técnica y en Maqueta**: en Técnica está en la ficha Urbanismo (tecla `PI`); en la Maqueta, en Exterior → Terreno y caminos. Ya no hay un pincel por cada terreno.
- **Modos** (botones arriba del panel y en la barra contextual): Pintar, Borrar, Subir, Bajar, Suavizar, Allanar y Esparcir. Borrar quita lo pintado (vuelve a verse el terreno) y, si se quiere, las plantas y rocas que haya debajo.
- **Cabezales**: redondo, cuadrado, difuminado (más pequeño en el borde, para trazos suaves) y salpicado (manchas sueltas). Tamaño y fuerza con deslizadores; el contorno del pincel se ve en planta y en 3D.
- **Paleta de cubiertas** con muestras dibujadas: césped, césped natural, hierba alta, pradera seca, pradera con flores amarillas, flores silvestres, margaritas, amapolas; tierra, tierra oscura, camino de tierra, arena, grava, losas de piedra, hojarasca y corteza de pino. Cada una es un material del proyecto (se crea la primera vez que se usa).
- **Hierba y flores de verdad**: las cubiertas de césped y pradera levantan en 3D matas de hierba con su altura y flores de colores; en planta, trazos de hierba y puntos de flores. En el render y en el `.glb` también. Al pasar de unas 16 000 matas se aclaran para que la vista siga fluida.
- **Rocas y elementos naturales** (categoría nueva, en Urbanismo → Rocas y en la Maqueta → Exterior → Rocas y troncos): roca angulosa, canto rodado, laja, peña de 2 m, roca con musgo, grupos de rocas, de cantos y con musgo, cantos rodados sueltos, tronco caído y tocón. Varias variantes de forma por roca. IFC `IfcGeographicElement`.
- **Esparcir** coloca plantas o rocas sobre el terreno, giradas al azar y sin pisarse; con «Variar» alterna las variantes de la misma roca.

**Pendiente**
- Lo que diga Antonio del pincel. Ideas que no entraron: pintar sobre forjados y cubiertas (ahora solo terreno), más especies de flor, rocas con textura de estratos.

**Qué debe probar Antonio**
1. Abre la demo, ficha Urbanismo → Pincel. En Propiedades: elige «Flores silvestres», cabezal cuadrado, y pinta sobre el terreno en planta. Mira el resultado en la Maqueta.
2. Cambia a Borrar y pasa por encima: debe volver el terreno de antes.
3. Prueba los cabezales difuminado y salpicado con «Grava» y «Camino de tierra».
4. Modo Esparcir → elige «Roca angulosa 80» con «Variar» encendido, y pinta: deben salir rocas de varias formas. Bórralas con Borrar y «Plantas y rocas» activado.
5. En la Maqueta: Exterior → Terreno y caminos → Pincel, y el panel flotante; Exterior → Rocas y troncos.
6. Subir, Bajar, Suavizar y Allanar sobre el terreno, y Deshacer.
7. Exporta el IFC (rocas y troncos como elementos geográficos) y el `.glb` (Archivo → Exportar modelo 3D) y ábrelo en Blender o D5: la hierba va dentro.

---

## 2026-10-25 (10) · M1: taller de modelos de alta calidad, primera entrega (el sofá)

Rama `bloque/modelos`, encima de `bloque/c7-deudas` (#73), con pull request para Antonio. Sin cambios de formato ni de IFC, y sin versión nueva: es el taller, no entra nada en la biblioteca.

Lo que pidió Antonio: «necesito crear mejores modelos de los que tenemos, pero ir poco a poco: primero me enseñas lo que hagas y después, cuando tengamos un paquete, los incluimos en la biblioteca. Tienen que ser modelos de alta calidad, iguales o mejores que Paralives».

**Hecho**
- **Tela rellena** como pieza nueva para los modelos: caras que se abomban, asiento que se hunde donde uno se sienta, pliegues que tiran de las esquinas, pequeñas irregularidades y el vivo de las costuras en relieve. Cojines sueltos cosidos por el canto, con las esquinas en punta. Patas torneadas que se abren un poco.
- **Primer modelo: el sofá** (familia «Sofá (taller)»), con sus medidas, plazas y de 0 a 4 cojines sueltos. Dos tipos de prueba: 3 plazas en lino arena y 2 plazas en terciopelo salvia.
- **La tela se dibuja suave en el 3D**: sin las rayas de puntos que salían en los pliegues de los cojines, solo con su contorno. Solo afecta a los modelos del taller; los de la biblioteca se ven igual que antes.
- Pesa lo mismo que el sofá de la biblioteca (18.500 triángulos frente a 19.100). Una prueba vigila que ninguna pieza del taller pese más de vez y media la que sustituye.
- `archisim taller out/taller`: cada pieza nueva delante de la que sustituiría, con un tabique detrás (proyecto, IFC validado, axonometría y planta). Fotos de estudio con el dibujo 3D de la Maqueta: `ARCHISIM_TALLER_OUT=out/taller cargo test -p archisim-app workshop_pictures`.
- Descrito en `docs/BIBLIOTECA_3D.md`, «Taller de modelos de alta calidad».

**Pendiente**
- Lo que diga Antonio del sofá: proporciones, lo hundido del asiento, el vivo, los cojines sueltos.
- Las piezas siguientes del paquete, en el orden que diga Antonio. Propuesta: butaca, cama con ropa de cama, silla y mesa de comedor, y después cocina y baño.
- Cuando el paquete esté aprobado: meterlo en la biblioteca en lugar de los modelos de ahora, en la Maqueta y en las colecciones.

**Qué debe probar Antonio**
1. Mira las fotos que te mando en el chat: «antes y después» y las vistas del sofá nuevo.
2. `cargo run --release -p archisim-cli -- taller out/taller` y abre `out/taller/taller.archisim`. Ve a la Maqueta (Tab) y gira alrededor de los sofás: delante, los nuevos; detrás, los de la biblioteca.
3. Selecciona un sofá nuevo y cambia en Propiedades el largo, las plazas y los cojines sueltos: debe rehacerse con sus cojines.
4. Abre `out/taller/taller.ifc` en ArchiCAD o Revit: los sofás nuevos deben verse con su forma, como mobiliario.

---

## 2026-10-25 (9) · v0.68: deudas de escaleras y buhardillas (C7)

Rama `bloque/c7-deudas`, encima de `bloque/c6-documentacion` (#72), con pull request para Antonio. **Formato `.archisim` versión 38** (las escaleras guardan si sus mesetas van partidas y la meseta de llegada de las de caracol; abre todas las anteriores). Con esto el orden C1–C7 queda hecho.

**Hecho**
- **Mesetas partidas a 45°**: en una L, la meseta del giro se parte por la diagonal en dos peldaños triangulares; en una U, en tres. La escalera queda de un solo tramo y con las tabicas justas (la forma hecha quita los peldaños que sobran de los tramos). En la herramienta: Giros → «Meseta partida a 45°»; en Propiedades: Forma → «Mesetas partidas a 45°»; en la Maqueta: Construir → Escaleras → «En L con meseta partida». Planta, 3D, IFC (tramo `WINDER`, escalera `QUARTER_WINDING_STAIR`/`HALF_WINDING_STAIR`) y vuelta del IFC.
- **CTE**: las mesetas partidas solo se admiten en uso restringido (DB-SUA 1, 4.2.1). En uso general salen como incumplimiento; en vivienda no se les piden los 5 y 44 cm de los peldaños curvos.
- **Meseta de llegada de las de caracol**: un sector a la altura de la planta de arriba que sigue el giro, 90° por defecto en las nuevas; en Propiedades, «Meseta de llegada (°)» (0 la quita). La barandilla sigue por ella.
- **Buhardillas donde se juntan dos limahoyas**: en una cubierta en T o en cruz, por encima del punto donde llegan las dos limahoyas el faldón principal son dos caras en el mismo plano. Antes una buhardilla sobre la línea entre ellas «no cabía»; ahora cuenta como un solo faldón y corta las dos caras, con las tejas alrededor. Esa línea tampoco se dibuja ya como limahoya.
- `archisim escaleras out/`: doce escaleras (L y U con mesetas partidas, caracol con meseta de llegada). `archisim cubiertas out/`: una casa en T con su buhardilla sobre el encuentro.

**Pendiente**
- Lo que diga Antonio de C1–C7. Del orden pactado no queda nada.

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- escaleras out/` y abre `out/escaleras.archisim`: las dos últimas son la L y la U con mesetas partidas; la de caracol con mástil lleva la meseta de llegada. Míralas en planta baja y primera y en la Maqueta.
2. Herramienta Escalera → Forma «En L» → Giros «Meseta partida a 45°», y dibújala. Selecciónala y cambia en Propiedades la Forma entre «Tramos y mesetas», «Mesetas partidas» y «Peldaños compensados»; mira la comprobación del CTE con uso general y con uso restringido.
3. Una de caracol: cambia «Meseta de llegada (°)» a 120 y a 0.
4. `cargo run -p archisim-cli -- cubiertas out/` y abre `out/cubiertas.archisim`: la casa en T de abajo tiene una buhardilla justo encima de donde se juntan las limahoyas. Prueba a colocar otra en el mismo sitio en tu propia cubierta en T.
5. Exporta el IFC de los dos y ábrelos en ArchiCAD o Revit.

---

## 2026-10-25 (8) · v0.67: memoria de carpinterías y cuadro de superficies (C6)

Rama `bloque/c6-documentacion`, encima de `bloque/c5-exterior` (#71), con pull request para Antonio. Sin cambios de formato ni de IFC.

**Hecho**
- **Memoria de carpinterías** (Archivo → Memoria de carpinterías (PDF)…): hojas A3 con el mismo cajetín que el plano de carpinterías, ocho tipos por hoja. Cada tipo con su marca, su nombre, un alzado pequeño a 1:100 y su descripción con palabras: «Ventana de 2 hojas practicables, de 1,80 m de ancho por 1,30 m de alto (medidas del hueco), con antepecho a 0,90 m. Carpintería de aluminio lacado, con marco de 6 cm de cara vista y 7 cm de fondo; acristalamiento de vidrio doble.», la descripción que tenga el tipo, la familia, las unidades por planta y la situación: en qué locales está, y las puertas entre qué dos locales.
- **Cuadro de superficies** (Archivo → Cuadro de superficies (PDF)…): la superficie útil de cada local por plantas (número, nombre, uso y m², con la útil de la planta), el resumen por plantas con la útil y la construida, y la útil por usos. Las cifras son las mismas de la comprobación CTE. Si una planta tiene muchos locales, la lista sigue en la columna siguiente o en otra hoja.
- **Plano de carpinterías**: cada tipo dice ahora también el **antepecho** de las ventanas («0,90 m», «0,90 y 1,10 m» si hay varios, «sin antepecho» en las balconeras) y la **situación** (unidades por planta). «2 hojas practicables» concuerda en plural.

**Pendiente**
- Lo que Antonio eche en falta del plano y de la memoria (otras columnas, otro orden, el texto de la memoria a su manera).
- C7: mesetas partidas a 45°, meseta de llegada de las de caracol, buhardillas sobre limahoyas.

**Qué debe probar Antonio**
1. Abre la demo (`cargo run --release -p archisim-app -- out/demo.archisim`).
2. Archivo → **Memoria de carpinterías (PDF)…** y guárdala. Ábrela: comprueba que la descripción de cada puerta y ventana es la que pondrías en una memoria y que la situación (los locales) es la correcta.
3. Archivo → **Cuadro de superficies (PDF)…**: compara los m² con los de la tabla de Superficies y con la comprobación CTE.
4. Archivo → **Plano de carpinterías (PDF)…**: mira las filas nuevas de Antepecho y Situación.

---

## 2026-10-25 (7) · v0.66: Exterior y Concepto en la Maqueta (C5)

Rama `bloque/c5-exterior`, encima de `bloque/c4-visualizacion` (#70), con pull request para Antonio. **Formato `.archisim` versión 37**: abre todas las anteriores. Guarda las zonas pintadas sobre el terreno y los varios dibujos de planta de un tipo. El IFC no cambia: el terreno sale igual y las zonas pintadas no van en él.

**Hecho**
- **Pinceles de Exterior** (Maqueta → Exterior → Terreno y caminos; o la herramienta Pincel, con sus maneras en la barra de arriba):
  - **Subir, Bajar, Alisar y Aplanar** el terreno arrastrando, más en el centro del pincel que en el borde. «Aplanar» lo deja a la altura del punto donde empiezas.
  - **Césped, Grava y Camino** pintan zonas sobre el terreno. Si pintas una encima de otra, la de debajo se recorta. En planta salen con su color; en 3D, como una capa fina con su textura.
  - **Esparcir plantas** de la especie que elijas en Propiedades, separadas según su tamaño y apoyadas en el terreno.
  - Si la planta no tiene terreno, el primer trazo crea uno llano de 40 × 40 m.
  - Cada trazo, sea largo o corto, se deshace de una vez.
  - Radio y fuerza (o densidad, en las plantas) en la barra.
- **Flechas y aros en los volúmenes de Concepto** (en 3D, con un volumen seleccionado):
  - flechas en los cuatro lados para empujar ese lado (con Alt, por los dos);
  - una flecha arriba para la altura (por plantas enteras si el volumen va por plantas);
  - un cuadrado en una esquina para escalarlo entero;
  - el aro naranja para girarlo, de 15 en 15° o libre con Mayús.
  - Mientras arrastras se ve como quedará.
- **Árboles** (remates de A1):
  - al elegir dibujos de un DXF con muchos, el interruptor **«Varios dibujos, que se alternan»** deja elegir varios; cada árbol toma uno, siempre el mismo, y una fila de olivos ya no es el mismo dibujo repetido;
  - el **dibujo en alzado** también se elige de esos DXF, viéndolo: Propiedades del objeto → Dibujo en alzado → «De mi biblioteca, de frente…» o «de lado…», o al cargar un DXF con varios bloques.

**Pendiente**
- Las zonas pintadas no van al IFC.
- Esparcir plantas no cuenta las plantas de una Plantación que ya estén allí.
- Los caminos se pintan a mano alzada. Para uno con su sección y bordillos sigue estando Camino o calle.

**Qué debe probar Antonio**
1. Proyecto nuevo, Tab a la Maqueta, Exterior → Terreno y caminos → **Subir**. Arrastra sobre el suelo varias veces: sale una loma. Prueba **Alisar** y **Aplanar** encima, y Ctrl+Z: cada trazo se deshace entero.
2. **Césped** y **Camino**: pinta una pradera y atraviésala con un camino. Mira la planta (Técnica): las dos zonas con su color.
3. **Esparcir plantas**: en Propiedades elige la especie (por ejemplo Olivo) y arrastra. Cambia la densidad en la barra.
4. Exterior → Formas → **Volumen**, dibuja uno y selecciónalo en 3D: tira de las flechas de los lados y de arriba, del cuadrado de la esquina y del aro.
5. Con un tipo de árbol, «Símbolo de planta» → «De mi biblioteca…», enciende **«Varios dibujos, que se alternan»**, elige tres y «Usar». Pon una fila de árboles: verás los tres dibujos repartidos.
6. Abre un proyecto guardado con una versión anterior: debe abrirse igual.

---

## 2026-10-25 (6) · v0.65: salida para visualización (C4)

Rama `bloque/c4-visualizacion`, encima de `bloque/c3-maqueta` (#69), con pull request para Antonio. Sin cambios de formato ni de IFC.

**Hecho**
- **El proyecto para D5, Twinmotion o Blender**: Archivo → **Exportar modelo 3D (glTF)…** guarda todo el proyecto en un `.glb`:
  - un objeto por elemento, con su nombre («Muro 12», «Sofá de 3 plazas 40»);
  - los materiales con su nombre y su color; los que tienen textura (ladrillo, madera, piedra, telas…) la llevan como imagen, puesta igual que en la vista 3D, para cambiarla en el programa de render si se quiere; el vidrio, transparente;
  - a escala y de pie. También `archisim glb proyecto.archisim`, y la demo y `archisim exportar` lo dejan junto al IFC.
- **Render con texturas, atardecer y noche**: Renderizar usa la luz de la vista 3D (Día, Atardecer o Noche) y sus texturas.
  - De noche se encienden las lámparas, las velas, la chimenea y las farolas; brillan y alumbran lo que tienen cerca, **con sus sombras**.
  - Al atardecer, sol bajo y anaranjado, cielo cálido y lámparas a media luz.
  - En la línea de órdenes, `--atardecer`, `--noche` y `--sin-texturas`.
- **Texturas «En imagen»** en la vista 3D (Propiedades de la vista 3D → Texturas):
  - son las mismas texturas, sacadas de imágenes que se hacen una vez en lugar de calcularse en cada punto;
  - es lo que usan ahora **por defecto los Mac con Intel**, en vez de las ligeras;
  - las mismas imágenes van en el render y en el `.glb`.
- **Alzados y planos sin espera al soltar** (remate de F1): al acabar de mover o acercar un alzado, una sección o un plano, el dibujo nuevo se hace aparte y, mientras tanto, se sigue viendo el anterior en su sitio.

**Pendiente**
- Con OpenGL (tarjetas antiguas o Linux sin Vulkan), «En imagen» no se ve bien: allí se usan las ligeras.
- El `.glb` de la demo pesa unos 44 MB, casi todo de los árboles. Si D5 o Twinmotion van lentos, se puede exportar la vegetación más ligera.
- Las sombras de las lámparas están en el render. En la vista 3D en tiempo real, las lámparas alumbran sin sombras.

**Qué debe probar Antonio**
1. Abre la demo, Archivo → **Exportar modelo 3D (glTF)…**, y ábrelo en D5 o en Twinmotion (o en Blender: Archivo → Importar → glTF). Mira que entre a escala y de pie, que los materiales tengan sus nombres y que el ladrillo y la madera lleven su textura.
2. En la Maqueta, pon **Noche** (arriba, «Luz») y en Propiedades de la vista 3D → **Renderizar**: las lámparas encendidas con sus sombras. Repite con Atardecer.
3. En tu MacBook: Propiedades de la vista 3D → Texturas debe decir **En imagen**. Mira que el ladrillo y la madera se vean como en el PC y que el 3D no vaya más lento.
4. Abre un alzado y desplázalo con el botón derecho, o acércalo con la rueda: al soltar, la imagen no se congela; el dibujo fino aparece un momento después.
5. `cargo run --release -p archisim-cli -- render out/demo.archisim out/noche.png 1600 --noche`.

---

## 2026-10-25 (5) · v0.64: detalles de la Maqueta y de la interfaz (C3)

Rama `bloque/c3-maqueta`, encima de `bloque/arboles-dxf` (#68), con pull request para Antonio. Sin cambios de formato ni de IFC (las encimeras con copete salen en el `IfcFurniture` «Encimera» de siempre).

Antonio pidió seguir la hoja de ruta en orden (C3 → C4 → C5 → C6 → C7) con los remates de A1, C2 y F1. Los de la cocina van aquí.

**Hecho**
- **Habitación en un solo Deshacer**: sus cuatro muros, su suelo y su local se deshacen y rehacen de una vez («Habitación»).
- **Mover en 3D junto a las paredes**: un mueble (o lo que esté seleccionado) arrastrado en 3D se pega a la cara del muro cuando se acerca a menos de 15 cm, y después a la del muro que la cruza, en la esquina. Mientras se mueve, unas cotas azules como las temporales de la planta miden lo que queda libre hasta los muros en sus cuatro lados. Los muros, puertas y ventanas no se pegan: siguen sus reglas.
- **Puertas y ventanas por el centro, desde un extremo o repartidas**, en la barra de la herramienta:
  - **Libre**: como siempre, donde está el cursor;
  - **Por el centro**: en el centro del tramo libre del muro, entre los muros que lo encuentran y las otras carpinterías, medido en la cara hacia la que abre;
  - **Desde un extremo**: la jamba a la distancia que se escribe (30 cm de partida) del extremo más cercano al cursor;
  - **Repartidas**: las que se digan (2 de partida), con machones iguales entre ellas y en los extremos, todas en un paso. Si no caben, lo dice: «no caben 3 de 1,80 en el tramo libre de 4,20».
- **Un mismo dibujo para los sí o no**: las casillas de todos los paneles y diálogos son ahora interruptores, como «Rejilla» o «Calco» en Propiedades.
- **Cocina** (remates de C2):
  - los módulos bajos tienen **Vuelo delante** y **Vuelo detrás** (sección Encimera): la encimera sale más que el mueble, para una barra con taburetes;
  - y **Copete**: una tira de 2 cm de grueso en el borde de atrás. En un tramo solo va donde no hay otro módulo detrás, así que en una isla espalda con espalda no sale. Se ve en 3D, va en el IFC con la encimera y se mide aparte en Mediciones («Copete de …», en metros).
  - **Dos sofás en L se convierten en una rinconera**: un sofá recto con la espalda contra el extremo de otro y el lado contra su frente, del mismo fondo y altura, se une con él en un «Sofá rinconera» del largo del primero y con el brazo del segundo, a la derecha o a la izquierda.
- `archisim cocina` pone copete a la L y una barra de 30 cm a un lado de la isla.

**Pendiente**
- Mientras se arrastra un mueble en 3D, sus flechas y el punto de giro se quedan donde estaba hasta soltarlo.
- La encimera de un tramo se sigue dibujando en planta módulo a módulo.

**Qué debe probar Antonio**
1. Maqueta → Construir → Habitación, dos clics. Ctrl+Z una vez: deben irse los cuatro muros, el suelo y el local. Ctrl+Y: vuelven.
2. En la Maqueta, coge un sofá y llévalo hacia una pared: se pega a ella y, cerca de la esquina, también a la otra. Mira las cotas azules mientras lo mueves.
3. Herramienta Ventana. En la barra de arriba, elige **Por el centro** y pasa por la fachada de un dormitorio: la ventana se centra entre los tabiques. Prueba **Desde un extremo** con 0,30 y **Repartidas** con 3 en una fachada larga. Ctrl+Z quita las tres a la vez.
4. Mira los paneles: Propiedades de la vista (Rejilla, Calco), Capas, Coordinación. Todo lo que era una casilla es ahora un interruptor.
5. `cargo run --release -p archisim-cli -- cocina out/cocina` y abre `out/cocina/cocina.archisim`: la L con copete y la isla con barra. Mira en 3D la barra y el copete, y en Mediciones el capítulo 10.
6. Coloca dos «Sofá de 3 plazas» en L (el segundo girado, con la espalda contra el extremo del primero): al soltarlo se hacen una rinconera.

---

## 2026-10-25 (2) · T2: árboles en línea (preparada como v0.61; entra en `main` con la v0.69)

Rama `bloque/arboles-linea`, encima de `bloque/tramas` (#64), con pull request. Sin cambios de formato; la familia Vegetación pasa a la versión 2.

Antonio pidió árboles en planta y alzado «en ese estilo», el de unas bibliotecas de CAD que no se pueden redistribuir, pero sin copiarlos. Miré sus dibujos solo para sacar los rasgos generales del género, y los estilos nuevos salen del generador de plantas de ArchiSim: cada árbol se dibuja desde sus propias ramas y matas de hojas, así que no hay ninguna forma calcada.

**Hecho**
- Cuatro estilos nuevos para el dibujo de la vegetación, en planta y en alzado:
  - **Corona**: rosetas de hojas alrededor del borde, con el centro abierto.
  - **Silueta**: la copa maciza en el color de la línea, con su borde de hojas y las ramas en blanco a través; en alzado, el tronco también macizo.
  - **Ramitos**: ramas con foliolos a pares, como plumas.
  - **Ramas y borde**: la estructura de ramas dentro de un contorno dentado.
- Se eligen en Propiedades, como los demás estilos (técnico, de presentación o el de cada ejemplar).
- `archisim vivero out/` dibuja el vivero entero en cada estilo, en planta (1:200) y en alzado (1:100).

**Pendiente**
- Los proyectos que ya tenían árboles los ven después de Biblioteca → Actualizar familias.
- Ajustes según lo que diga Antonio: grosor de las rosetas de la corona, densidad de los ramitos.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- vivero out/vivero` y abre `out/vivero/vivero-silueta-planta.svg`, `vivero-corona-planta.svg`, `vivero-ramitos-planta.svg` y `vivero-ramas-y-borde-planta.svg`, y los `…-alzado-1.svg` de cada uno.
2. En un proyecto, elige un árbol y, en Propiedades → Dibujo en planta, pon el estilo de presentación en «silueta» y el color en «líneas». Mira la planta y un alzado.
3. En un proyecto antiguo: Biblioteca → Actualizar familias, y después lo mismo.

---

## 2026-10-25 · v0.60: tramas de presentación (T1)

Rama `bloque/tramas`, encima de `bloque/figuras-2` (#63), con pull request para Antonio. **Formato `.archisim` versión 36**: abre todas las anteriores. Solo sube para que una versión anterior del programa avise de que el fichero es más nuevo.

Lo que pidió Antonio: «patrones de relleno para dibujo arquitectónico con un grosor de línea fina, solo en gris, en un formato estilizado para presentaciones limpias con un toque humano».

**Hecho**
- 28 tramas nuevas, dibujadas de cero para ArchiSim:
  - **Madera**: en tablas, vetas, terminada, pino, roble, arce, abedul, fresno, nogal y caoba.
  - **Metal**: cepillado, perforado, chapa lagrimada, chapa grecada y malla.
  - **Hormigón**: visto, en bruto, desnudo, adoquín en espiga y encofrado con tablas.
  - **Piedra**: grava gruesa, caliza, bloques, sillería, terrazo, camino de piedras, adoquín en abanico y mampostería.
- Van a tamaño real y pieza a pieza: cada tabla, piedra o agujero es distinto. Las juntas van al tresbolillo; las vetas siguen la ondulación de su tabla sin cruzarse; hay catedrales, nudos y radios del roble.
- El trazo es a mano: las líneas ondulan un poco y a veces no llegan a la esquina.
- Si se cambia el contorno, lo que queda dentro no se mueve.
- En un área muy grande se dibujan con líneas sencillas en lugar de con un relleno macizo.
- En el selector de tramas salen por familias: Madera, Metal, Hormigón y Piedra.
- En DXF, las tramas dibujadas pieza a pieza (también las de P1: piedra irregular, veta, grava y césped punteados) van como líneas, no como un patrón aproximado.
- `archisim tramas out/` hace una lámina con todas a 1:20 y a 1:50 (SVG, PDF, DXF y proyecto).

**Pendiente**
- Ajustes de densidad y de carácter de cada trama según lo que diga Antonio al verlas impresas.
- Los DXF de árboles y arbustos que mandó Antonio el 25/10/2026 son de CAD素材.com, una biblioteca de otros. No entran en el repositorio. Propuesta: una orden para cargar los bloques de un DXF en su biblioteca local.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- tramas out/tramas` y abre `out/tramas/tramas.pdf`: hoja 1 a 1:20, hoja 2 a 1:50. Mira si alguna trama está demasiado cargada o vacía.
2. Abre `out/tramas/tramas.archisim`, elige un cuadro y cambia su patrón en Propiedades → Sombreado → Patrón. Las tramas nuevas están abajo, por familias.
3. En un proyecto, elige un local y, en **Pavimento en planta**, pon Roble o Terrazo. Gira la trama y cambia su escala.
4. Exporta a DXF un plano con una de estas tramas y ábrelo en AutoCAD.

---

## 2026-10-24 (7) · v0.59: Tab entre elementos, cambios por ejemplar, galería en 3D y dibujos propios en alzado

Rama `bloque/figuras-2`, sobre C1 (lleva dentro #62), pull request para Antonio. **Formato `.archisim` versión 35**: abre todas las anteriores.

Lo que pidió Antonio al ver C1.

**Hecho**
- **Tab en planta**, como en Revit: con la flecha sobre varios elementos que se pisan (un eje sobre un muro, un muro sobre un forjado), Tab pasa al siguiente, Mayús+Tab al anterior, y el clic elige el resaltado. Abajo aparece cuál es («Tab: Muro (2 de 3)»). Fuera de ahí, Tab sigue cambiando entre Técnica y Maqueta.
- **Lo que se cambia en la Maqueta es del ejemplar**:
  - medidas, colores y opciones de una pieza cambian solo esa pieza, que recibe su tipo propio «(ejemplar)»;
  - el tipo de la biblioteca no cambia;
  - «Aplicar a todos», en la barra del objeto, lo lleva al tipo y a todas sus piezas;
  - al borrar la pieza se va su tipo propio.
- **Galería de objetos de Técnica en 3D**, como el catálogo de la Maqueta (la tarjeta del objeto elegido también).
- **Dibujos propios en alzado** (Propiedades del objeto → Dibujo en alzado):
  - DXF de frente o de lado para las vistas técnicas, y PNG con fondo transparente para las de presentación;
  - se dibujan de pie en alzados, secciones y axonometrías, tan altos como el objeto, mirando a quien mira y en su orden de profundidad.
- **Imagen PNG en planta de presentación**, en lugar del símbolo, del tamaño del objeto y girada con él.
- Ejemplos dibujados para ArchiSim en `docs/ejemplos` (árbol en DXF, persona en PNG, árbol en planta en PNG), que usa `archisim figuras`.

**Pendiente**
- Varios dibujos por especie, para que una fila de árboles no se repita (hoy, uno de frente y uno de lado por tipo).
- Las imágenes de planta de las plantas con tamaño propio usan el tamaño de su tipo.
- C2 sigue.

**Qué debe probar Antonio**
1. Abre un proyecto con un eje sobre un muro. Con la flecha, pon el cursor encima y pulsa Tab: se resalta el muro. Haz clic y queda elegido. Pulsa Mayús+Tab para volver al eje.
2. En la Maqueta, coloca dos sofás iguales del catálogo. Cambia el color o el ancho de uno: el otro no cambia, y uno nuevo del catálogo sale como el original. Pulsa «Aplicar a todos» en la barra: cambian los dos.
3. En Técnica, herramienta Objeto: la galería y la tarjeta del objeto se ven en 3D.
4. Selecciona un árbol. En Propiedades → Dibujo en alzado, carga `docs/ejemplos/arbol-alzado.dxf` (DXF de frente) y mira un alzado y la vista 3D de un plano. Prueba con un DXF vuestro.
5. Carga `docs/ejemplos/persona-alzado.png` en una persona (PNG de frente) y mira un alzado con estilo de presentación (por ejemplo, la sección del plano A-03).
6. En Propiedades → Símbolo de planta → Imagen en planta de presentación, carga `docs/ejemplos/arbol-planta.png` en un árbol y mira la planta de presentación.
7. `cargo run --release -p archisim-cli -- figuras out/figuras`: al final de la fila están el olivo dibujado (DXF y PNG en planta) y la persona en imagen.

---

## 2026-10-24 (6) · v0.58: C1, árboles, personas y coches en alzado, sección y axonometría

Rama `bloque/c1-figuras`, pull request para Antonio. Sin cambios de formato ni de IFC: la familia «Persona» pasa a la versión 3, con más materiales, y los proyectos la cogen de la biblioteca al actualizar familias.

Antonio confirmó el orden C1–C7 de la hoja de ruta común (§9). Este es C1.

**Hecho**
- **Plantas en alzados y secciones** como las dibuja un arquitecto, no con la red de triángulos de su 3D:
  - la misma planta vista de lado: copa, tronco desde el suelo, frondas;
  - en técnico, el estilo técnico de la especie en líneas y en blanco, de modo que tapa lo de detrás;
  - en las vistas y planos con estilo de presentación, su estilo y sus colores (nube, follaje, acuarela, ramas, flores, frutos);
  - las palmeras por sus frondas, de la más lejana a la más cercana;
  - cada planta en su sitio del orden de profundidad: el edificio la tapa o ella tapa al edificio.
- **Axonometrías**: cada árbol de pie mirando a quien mira, con su estilo de presentación, sin facetas.
- **Personas y coches**:
  - rehechos en el estilo de la biblioteca acogedora: figuras redondeadas con ropa, piel y pelo de colores, y coches de formas suaves con ruedas gruesas;
  - en alzados y secciones, por su **silueta**: blanca con su contorno en técnico, y cada pieza en su color en presentación.
- Los cuerpos lisos (un árbol de la biblioteca que no es generado, un mueble redondo) dibujan ahora su contorno en alzado, que antes salía en blanco.
- Los alzados pesan mucho menos: el sur de la demo pasa de 38 MB a 24 MB, y el de `figuras` es de 0,6 MB.
- `archisim figuras out/`: árboles, palmeras, arbustos, personas, coches y una bicicleta en fila delante de un muro, en alzado 1:50 técnico y en color y en axonometría. `archisim vivero out/` escribe también un alzado de cada fila del vivero.

**Pendiente**
- En las axonometrías, las personas y los coches siguen con su volumen 3D, que es como se ven bien en 3D.
- C2 (cocina y muebles, segunda vuelta) es lo siguiente.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- figuras out/figuras` y abre en el navegador `out/figuras/figuras-alzado-tecnico.svg`, `figuras-alzado-color.svg` y `figuras-3d.svg`. Mira si los árboles, las personas y los coches están dibujados como los quieres en un alzado.
2. Abre la demo, ve a la pestaña «Alzado Sur» (Navegador → Proyecto → Secciones y alzados) y mira los árboles y el coche. Cambia en Propiedades el estilo de una planta (técnico y de presentación) y míralo en el alzado.
3. Abre el plano A-03 Presentación: la sección y la vista 3D deben llevar los árboles en color.
4. `cargo run --release -p archisim-cli -- vivero out/vivero`: un alzado por cada grupo de especies (`vivero-alzado-*-color.svg` y `-tecnico.svg`).

---

## 2026-10-25 (4) · v0.63: árboles en planta elegidos de un DXF, viéndolos (A1)

Rama `bloque/arboles-dxf`, encima de `bloque/c2-cocina` (#67), con pull request para Antonio. Sin cambios de formato ni de IFC: el símbolo de planta del tipo ya se guardaba desde el bloque 6.

Antonio mandó un DXF con 76 árboles en planta, un bloque cada uno, y pidió usarlos como dibujo en planta viendo una previsualización al elegir. Los bloques se llaman «樹木平面（CAD素材.com）…»: son de la biblioteca de CAD素材.com, de terceros. Antonio puede usarlos en sus proyectos y en su biblioteca, pero el fichero no entra en el repositorio, que es GPL y de sala limpia.

**Hecho**
- **Elegir entre los dibujos de un DXF que es una biblioteca**:
  - en Propiedades → Símbolo de planta → «Importar DXF…», si el fichero tiene dos o más bloques colocados, se abre una ventana con todos ellos;
  - cada dibujo se ve como lo dibujará la planta en ese tipo, a su tamaño y en líneas finas;
  - van numerados como se leen en la lámina, por filas desde arriba a la izquierda; con el cursor encima, el nombre del bloque;
  - un clic se lo pone al tipo, en un paso de Deshacer.
  - Un DXF con un solo dibujo sigue entrando entero, como antes.
- **Tu biblioteca de símbolos**:
  - el DXF importado se copia a la carpeta «Símbolos de planta» de la biblioteca (Documentos/ArchiSim/Biblioteca, o la que tengas elegida);
  - el botón «De mi biblioteca…» abre la misma ventana con los DXF de esa carpeta, uno por pestaña, sin buscar el fichero.
- **Previsualización con su dibujo**:
  - la tarjeta del tipo en Propiedades y la galería de objetos enseñan su planta con el símbolo, en lugar del 3D, cuando el tipo tiene un dibujo propio;
  - las miniaturas de tipo llevan ya el símbolo y la imagen de planta (antes salía siempre el dibujo de la familia).
- Los árboles se estiran a la copa del tipo, como los demás símbolos de vegetación: el mismo dibujo vale para un olivo de 4 m y una encina de 9 m.
- Probado con el DXF de Antonio, desde fuera del repositorio: 76 dibujos, en el orden de la lámina, y la encina de la demo dibujada con el árbol 7.

**Pendiente**
- Varios dibujos por especie, para que una hilera no repita el mismo árbol.
- El mismo DXF para los dibujos de alzado (hoy el alzado toma el fichero entero).
- Un DXF de personas o coches funciona igual, pero los objetos que no son de vegetación usan el tamaño del dibujo y no el del objeto.

**Qué debe probar Antonio**
1. Abre la demo (`cargo run --release -p archisim-app -- out/demo.archisim`) y selecciona la encina, el árbol grande a la derecha de la casa.
2. En Propiedades, baja a «Símbolo de planta» y pulsa «Importar DXF…». Elige tu fichero de árboles: debe abrirse la ventana con los 76 dibujos.
3. Haz clic en uno: la encina debe dibujarse con él en planta, y la tarjeta de arriba debe enseñar su planta. Prueba Deshacer.
4. Selecciona otro árbol y pulsa «De mi biblioteca…»: deben salir los mismos 76 sin buscar el fichero.
5. Mira la planta de presentación (plano A-03) y a 1:100: el dibujo del DXF sustituye al de ArchiSim.

---

## 2026-10-25 (3) · v0.62: C2, cocina y muebles, segunda vuelta

Rama `bloque/c2-cocina`, encima de `bloque/fluidez` (#66), con pull request para Antonio. Sin cambios de formato: los tramos de encimera se calculan, no se guardan. El IFC cambia: lleva una encimera por tramo.

**Hecho**
- **Encimera continua de verdad**:
  - qué es un tramo: los módulos bajos que se tocan, a la misma altura y con la encimera del mismo material, en fila, en L, en U o en isla;
  - en 3D, secciones, alzados y axonometrías el tramo tiene una sola encimera, con el hueco de cada fregadero, sin juntas ni grietas, y los módulos van sin la suya;
  - separado del tramo, un módulo recupera su encimera.
- **Cocina en esquina**:
  - un módulo girado un cuarto de vuelta, acercado al extremo de una fila, se pega con su lateral contra el frente del último y su trasera a paño con el final de la fila;
  - también al revés, la fila hacia el tramo;
  - la encimera sale en L.
- **Isla por módulos**: los módulos espalda con espalda se pegan por la trasera, con los extremos alineados, y hacen una isla con una sola encimera.
- **Pegarse al arrastrar en planta**: lo que se pegaba al colocar o al arrastrar en 3D también se pega al arrastrarlo en planta (módulos, sofás, estanterías…). Los que se unen en uno, como sofás y estanterías, se unen al soltar.
- **Sofá rinconera** (familia nueva):
  - tramo a lo largo y tramo hacia delante, a la derecha o a la izquierda, con plazas en cada uno y la de la esquina, y los tres modelos del sofá;
  - en la biblioteca, 260×170 y 300×200;
  - en la barra del objeto: el lado, las plazas de cada tramo y sus materiales.
- **Color libre** en la barra del objeto:
  - las muestras de una pieza tienen al final «Color libre», con rueda, campos R, G y B y «Aplicar»;
  - crea un material como el de la pieza en ese color, conservando su textura, y se deshace en un paso;
  - el color de la **encimera** se aplica a todo su tramo, para que siga siendo una sola.
- **Mediciones**: capítulo «10 Mobiliario de cocina»:
  - encimeras por material, en metros a lo largo de los frentes, también la de un módulo suelto;
  - muebles de cocina por tipo, en unidades.
- **IFC**:
  - cada tramo es un `IfcFurniture` «Encimera», con su tipo por material, su material y el pset `ArchiSim_Worktop` (largo, superficie y módulos);
  - los módulos del tramo usan la geometría de su tipo sin encimera;
  - al importar, la encimera no se lee como objeto: vuelve a salir de los módulos (la cocina de ejemplo vuelve con sus 69 piezas).
- `archisim cocina out/` lleva además una cocina en L con fregadero y placa, una isla de seis módulos y un sofá rinconera.
- Revisado en la ventana real: la L y la isla en la Maqueta, el sofá rinconera con su barra y el color libre aplicado a unos frentes.

**Pendiente**
- El vuelo de la encimera de la isla (hoy, a paño con los módulos) y los remates de la encimera contra la pared (copete).
- Que un sofá recto acercado en esquina a otro se convierta en un rinconera.
- En planta, la encimera del tramo aún se ve como los rectángulos de cada módulo.
- C3 (detalles de la Maqueta y de la interfaz) es lo siguiente.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- cocina out/cocina` y abre `out/cocina/cocina.archisim`. En la Maqueta, al fondo: la cocina en L y la isla tienen una encimera de una pieza, con el hueco del fregadero.
2. Desde Amueblar → Cocina → Bajos, pon un módulo; gíralo con el anillo un cuarto de vuelta y acércalo al extremo de la fila de la L: debe pegarse en esquina. Pon dos espalda con espalda para empezar una isla.
3. En Técnica, en planta, selecciona un módulo de la isla y arrástralo un poco lejos y de vuelta: al acercarlo a otro, debe pegarse.
4. Selecciona un módulo del tramo y, en la barra del objeto, cambia «Encimera» a otro color: debe cambiar la encimera entera. Prueba «Frentes» → «Color libre»: elige un color con la rueda y pulsa «Aplicar».
5. Amueblar → Sofás y sillones → «Sofá rinconera 260×170». En su barra, cambia «Rinconera» a Izquierda y las plazas de cada tramo.
6. Pestaña Mediciones: capítulo «10 Mobiliario de cocina», con las encimeras en metros y los módulos por unidades.
7. Exporta el IFC de la cocina y ábrelo en ArchiCAD o Revit: cada tramo debe salir como un mueble «Encimera».

---

## 2026-10-25 (2) · v0.61: alzados que se abren y se mueven sin espera, y líneas finas en planta y 3D (F1)

Rama `bloque/fluidez`, pull request para Antonio. Sin cambios de formato ni de IFC.

Antonio dio por buenas la 0.58, la 0.59 y la 0.60: unidas a `main` (#62, #63, #64). Además pidió líneas finas también en planta y en 3D, y que el programa no tardase al abrir un alzado ni al desplazar con el botón derecho.

**Lo que pasaba**
- Al desplazar o acercar, la planta, los alzados y los planos se volvían a dibujar enteros a cada movimiento del ratón.
- El alzado sur de la demo tardaba 1,8 s en cada uno de esos dibujos. Era un dibujo de 24 MB:
  - 148.000 triángulos blancos, cada uno suelto;
  - los muebles de dentro de la casa, aunque los tapa la fachada.

**Hecho**
- **Desplazar y acercar sin espera** en planta, alzados, secciones y planos:
  - mientras se arrastra o se gira la rueda, se mueve la imagen ya dibujada;
  - al pararse (0,15 s sin moverse y el botón suelto), se dibuja una vez con todo su detalle;
  - lo que entra por los bordes sale en blanco hasta ese momento.
- **Alzados y secciones más ligeros**, con el mismo dibujo (comparado píxel a píxel con el de antes):
  - lo que queda entero detrás de algo opaco (el interior, la cara de atrás de las cosas) ya no se dibuja;
  - los triángulos blancos seguidos van en un solo trazo;
  - fuera, las astillas de menos de 1 mm², que son caras vistas de canto;
  - el dibujo de cada árbol visto de lado se guarda, en lugar de rehacerlo a cada redibujo.
- **Volver a un alzado ya abierto** es inmediato: se guardan los cuatro últimos mientras el modelo no cambie.
- Medido en la demo (`archisim medir vistas out/demo.archisim`):

  | | Antes | Ahora |
  |---|---|---|
  | Redibujo del alzado sur entero | 1,8 s | 0,3–0,4 s, solo al soltar |
  | Abrir el alzado sur | unos 2 s | unos 0,6 s |
  | Peso del alzado sur (SVG y PDF) | 24 MB | 5,6 MB |

- **Líneas finas**:
  - ficha «Líneas finas» en la barra de abajo de la planta y de la vista 3D, como ya estaba en alzados y secciones (el icono «Grosor real» de los forzados desaparece);
  - en 3D, las aristas pasan de dos píxeles a uno, también en la Maqueta;
  - la misma opción vale para todas las vistas, y está también en el menú Vista y en Propiedades de la planta.
- Orden nueva: `archisim medir vistas proyecto.archisim`, lo que tarda cada alzado, sección y planta en pantalla.

**Pendiente**
- El dibujo final, al soltar, sigue tardando unas décimas en los alzados grandes. Si molesta, el siguiente paso es dibujarlo en segundo plano.
- C2 (cocina y muebles, segunda vuelta) es lo siguiente, en `bloque/c2-cocina`.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim`. En el Navegador → Proyecto, doble clic en «Alzado Sur»: debe abrirse en menos de un segundo.
2. En el alzado, mantén el botón derecho y arrastra: el dibujo debe seguir al ratón sin retraso. Al soltar, se completa lo que entra por los bordes. Lo mismo con la rueda para acercar.
3. Haz lo mismo en la planta y en un plano (A-03).
4. Abajo a la izquierda, en la planta, pulsa «Líneas finas»: todas las líneas a un píxel. Vuelve a pulsar: grosor real.
5. F3 (vista 3D): pulsa «Líneas finas» en la barra de abajo. Las aristas deben verse más finas, y la barandilla y la escalera más claras.
6. Si tienes un proyecto de AD5 grande, ábrelo y pasa `cargo run --release -p archisim-cli -- medir vistas tuproyecto.archisim`. Mándame lo que salga.

---

## 2026-10-24 (5) · v0.57: los remates de la 0.48, rehechos sobre la 0.56

Rama `bloque/remates-2`, pull request para Antonio (sustituye a #54). **Formato `.archisim` versión 34**: abre todas las anteriores, también los ficheros guardados con la 0.48, que tenía su propia versión 32.

Antonio pidió rehacer sobre la versión actual los remates del 23/10, que se habían quedado en una rama de la 0.48. Casi todo se ha traído tal cual. Las buhardillas no: la 0.53 ya tenía unas más completas (ventanas de cubierta, tejas y canalones), así que se quedan esas. Las buhardillas de un fichero de la 0.48 se colocan de nuevo, al abrirlo, en el mismo punto y con sus medidas.

**Hecho**
- **Texturas ligeras en 3D**: en las propiedades de la vista 3D, Texturas «Completas», «Ligeras» o «Sin texturas». Las ligeras se dibujan más sencillas, para las tarjetas gráficas de los Mac con Intel, y son las de serie en esos Mac. Ahora incluyen también las telas, fibras, terrazo y mármol de la Maqueta. Texturas, Imagen y la calidad del Renderizado son listas desplegables, para que el panel no se ensanche.
- **Puertas y ventanas en muros curvos**: el hueco es recto y en escuadra con el muro en su centro. Se ven en planta y 3D, salen en el IFC y se importan.
- **Instalaciones, segunda vuelta**:
  - pendiente de las tuberías;
  - codos y tes que salen solos del trazado (en el IFC, `IfcPipeFitting` e `IfcDuctFitting`);
  - radiadores, rejillas y difusores;
  - comprobación CTE de diámetros y pendientes (HS 4 y HS 5).
- **Presupuesto**:
  - la descomposición de cada partida, que se abre con ▸;
  - totales con gastos generales, beneficio industrial, PEC e IVA;
  - en el BC3, la descomposición (`~D`) y los porcentajes (`~K`).
- **Interferencias**: reglas por parejas de disciplinas y holguras. Lo que queda demasiado cerca sale en ámbar y se puede pasar a incidencias BCF.
- Revisado en la ventana real: la vista 3D con texturas ligeras y la tabla de Mediciones con su presupuesto.

**Pendiente**
- En Mediciones, el botón «Partida…» queda al borde derecho y hay que desplazar la tabla para verlo.
- Lo demás, en `docs/HOJA_DE_RUTA.md` §9 (C1–C7), a la espera del orden de Antonio.

**Qué debe probar Antonio**
1. Abre la demo (`out/demo.archisim`) y pulsa F3. En Propiedades, cambia Texturas a «Ligeras» y luego a «Sin texturas»: el 3D debe cambiar sin colgarse. En el MacBook con Intel deben salir «Ligeras» de serie.
2. Dibuja un muro curvo (Muro → arco) y pon en él una puerta y una ventana: deben quedar rectas, en escuadra con el muro. Mira la planta, el 3D y exporta el IFC.
3. Disciplina Instalaciones: dibuja una tubería de saneamiento con un quiebro y dale pendiente en Propiedades. Mira el codo en 3D y pon un radiador. Después, Colaboración → Comprobación CTE: deben salir diámetros y pendientes.
4. Pestaña Mediciones: abre `docs/ejemplos/banco-ejemplo.bc3` con «Abrir banco BC3…», asigna una partida y despliega su descomposición con ▸. Mira los totales con GG, BI e IVA y exporta el BC3.
5. Si guardaste algún proyecto con la 0.48 y buhardillas, ábrelo: las buhardillas deben seguir donde estaban.

---

## 2026-10-24 (4) · Hoja de ruta común entre conversaciones

En `main`, solo documentación (sin cambios de código, formato ni IFC).

Antonio trabaja con varias conversaciones a la vez y pidió una hoja de ruta común para no desandar lo andado. En esta conversación se habló de Paralives: no se usa su biblioteca (son modelos con derechos de su estudio y ArchiSim es GPL y de sala limpia), se replica lo que la hace bonita. Y de que los árboles se ven feos en alzado y sección: las secciones dibujan las aristas de la malla 3D de la copa, no un árbol.

**Hecho**
- `docs/HOJA_DE_RUTA.md` §9: la lista única de lo que falta (C1–C7), lo que ya está hecho y no se reabre, y la regla para trabajar a la vez: cada conversación marca en §9 el bloque que coge antes de tocar código.

**Pendiente**
- Que Antonio confirme o cambie el orden de §9. Propuesta: C1 (figuras y vegetación en alzado y sección, y coches y personas en el estilo de la biblioteca) primero.

**Qué debe probar Antonio**
- Nada que ejecutar. Leer `docs/HOJA_DE_RUTA.md` §9 y decir el orden.

---

## 2026-10-24 (3) · v0.56: la interfaz en islas, avisos con Deshacer y tres maneras de abrir las cosas (UI4)

Rama `bloque/islas`, sobre la 0.55 (lleva dentro #59), pull request para Antonio. Sin cambios de formato ni de IFC.

Antonio preguntó si se me había olvidado el rediseño de la interfaz del concepto. Se me había quedado a medias: las láminas «Técnica» y «Piezas comunes». Esto es lo que faltaba.

**Hecho**
- **Ventana en islas**: las fichas, Propiedades, el dibujo y el Navegador son tarjetas con esquinas redondeadas y sombra suave, separadas sobre un fondo cálido; el gris de antes pasa a una paleta crema.
- **Tres maneras de abrir las cosas**, cada una para lo suyo:
  - **panel lateral**, que entra deslizándose por la derecha y ocupa todo el alto entre las barras, para lo que se gestiona: Plantas, Capas de dibujo, Estilos de presentación, Parámetros del proyecto y Biblioteca;
  - **burbuja junto a su botón**, para lo corto: «+ Añadir planta» (en el Navegador, bajo las plantas) pide nombre, altura y si va encima o debajo, dibuja una pequeña sección con la planta nueva y explica qué pasa («Se pone a +3,55. Cubierta sube 3,00 m»);
  - **diálogo en el centro con el fondo oscurecido**, solo para decidir: el tipo ya está en el proyecto, purgar tipos sin usar, informe de importación.
- **Avisos abajo en el centro**, con un punto verde o rojo, y **Deshacer** en el mismo aviso cuando lo que se acaba de hacer cambió el modelo.
- **Tarjeta de tipo de puerta y ventana** con Planta · Alzado · 3D: por defecto en alzado, que es como se reconoce una carpintería.
- La caja de búsqueda de la barra superior ya no se monta sobre deshacer y rehacer cuando el nombre del fichero es largo.

**Pendiente**
- Del concepto quedan detalles menores: unificar todos los interruptores y botones con el mismo dibujo, y las opciones de colocación de huecos «Por el centro / Desde un extremo / Repartidas».
- La lista anterior sigue esperando el orden de Antonio: exportar `.glb`, render con texturas y de noche, pinceles de exterior, segunda vuelta de la cocina, detalles de la Maqueta, flechas de Concepto, deudas de escaleras y buhardillas, más láminas de documentación, decisiones D4, D5, D7, D8–D12, el catálogo de AD5 y las reglas del CTE.
- #54 (remates) espera su decisión: rehacerlo sobre la 0.56 o cerrarlo.

**Qué debe probar Antonio**
1. Abrir la demo: `cargo run --release -p archisim-app -- out/demo.archisim`. La ventana debe verse en tarjetas separadas sobre fondo crema.
2. Navegador → Proyecto → «+ Añadir planta»: la burbuja sale junto al botón. Cambiar la altura y «Encima / Debajo» y mirar la sección y la frase de abajo; «Añadir planta» y comprobar en «Plantas…» que las de encima han subido.
3. Justo después, abajo en el centro, el aviso con **Deshacer**: pulsarlo y ver que la planta desaparece y las demás vuelven a su cota.
4. «Plantas…», Capas, Biblioteca: entran por la derecha, con todo el alto. Purgar tipos (en Biblioteca): sale en el centro, con el fondo oscurecido.
5. Seleccionar una ventana: en Propiedades, la tarjeta del tipo con Planta · Alzado · 3D.

---

## 2026-10-24 (2) · v0.55: cocina por módulos, catálogo en árbol, diálogos y plano de carpinterías (UI2 y UI3)

Rama `bloque/cocina`, pull request para Antonio. Sin cambios de formato (familias nuevas, que los proyectos cargan de la biblioteca al usarlas) ni de IFC (los módulos son `IfcFurniture`).

Antonio dio por buena la 0.54 («funciona todo, sigue con lo que falta»): se unió a `main` (#58, que llevaba dentro #56 y #57). Esto es lo que faltaba del concepto.

**Hecho**
- **Catálogo en árbol**: grupo → tema → clase. Debajo de los temas, una fila de fichas con sus clases y «Todas»:
  - en Cocina: Bajos, Altos, Columnas, Campanas, Islas, Sobre la encimera, Electrodomésticos, Cocinas enteras;
  - en Ventanas y Puertas: Practicables, Abatibles, Correderas, Guillotina…;
  - en lo demás, las carpetas de la biblioteca.
- **Cocina por módulos**:
  - módulos bajos de 15 a 120 cm (cajonera, puertas, fregadero con grifo, horno, lavavajillas, placa sobre cajones, botellero, esquina), cada uno con su encimera hasta su borde. Al acercar uno a otro se pegan, y las encimeras se ven como una sola;
  - columnas (despensa, horno y microondas, frigorífico integrado);
  - frentes liso, con marco, ranurado o con cristal, también en los muebles altos (hay «Alto vitrina 80» con cristal);
  - 15 tipos nuevos en la biblioteca.
- **Barra del objeto**: además de girar, duplicar y los materiales, enseña lo que se puede elegir del mueble según su receta: «Qué lleva», cajones y puertas como botones, frente y tirador en una lista con «a toda la fila» para los módulos que se tocan en línea. La tarjeta dibuja el mueble en 3D.
- **Diálogos**: todos se abren junto al botón que los llama (Plantas…, Biblioteca, CTE…), no en la esquina sobre las herramientas; no se pliegan y tienen las mismas esquinas redondeadas y sombra. «Tipos y materiales», que es grande, sale en el centro.
- **Plano de carpinterías** (Archivo → Plano de carpinterías (PDF)…):
  - cada tipo de puerta y ventana que usa el proyecto, en alzado desde el exterior a 1:50, con ancho y alto acotados, su sección y sus datos: familia, medidas, apertura, carpintería y unidades;
  - seis por hoja A3, con cajetín. Los dibujos son los mismos del diálogo de tipos, que salen de las recetas.
- `archisim cocina out/`: la cocina de ejemplo en cuatro filas, una por frente (proyecto, IFC, planta y axonometría).
- Pruebas: módulos y estilos distintos en `archisim-props`; en la app, el tema Cocina con sus clases, la fila de módulos y «a toda la fila» frente a un solo módulo; las hojas de carpinterías y su PDF; la cocina de ejemplo con su 3D.
- Revisado en la ventana real: la cocina en la Maqueta con la barra de un módulo, el catálogo de Cocina con sus clases, el diálogo Plantas junto a su botón y las hojas de carpinterías de la demo.

**Pendiente**
- Encimeras de verdad continuas en el IFC y las mediciones (hoy cada módulo mide la suya); módulos de esquina en L con su encimera en ángulo; islas por módulos.
- Rueda de color libre (hoy, la paleta acogedora y los materiales del proyecto).
- Más hojas de documentación con el mismo cajetín (memoria de carpinterías, cuadro de superficies).

**Qué debe probar Antonio**
1. `archisim cocina out/` y abre `out/cocina.archisim`. Entra en la Maqueta, selecciona un módulo y, en su barra, cambia «Qué lleva» (de cajonera a fregadero), los cajones, el frente y el tirador. Prueba «a toda la fila».
2. En un proyecto tuyo: Amueblar → Cocina → Bajos. Pon una cajonera, un fregadero y un lavavajillas uno junto a otro contra una pared: deben pegarse y verse con una sola encimera. Estira el último hasta el muro con su flecha.
3. Construir → Ventanas: prueba las fichas Practicables, Correderas y las demás.
4. Navegador → Plantas…: el diálogo debe salir junto al botón, no arriba a la izquierda.
5. Archivo → Plano de carpinterías (PDF)… con la demo o con un proyecto de AD5. Ábrelo y dime qué datos faltan para que valga como plano del estudio.

---

## 2026-10-24 · v0.54: manejo común, menú del clic derecho y barra del objeto (UI1), unido a la 0.53

Rama `bloque/manejo`, pull request para Antonio. Sin cambios de formato ni de IFC.

Al probar la 0.49 de esta rama, Antonio echó de menos lo que ya tenía en la 0.53 de `bloque/escaleras`: el contorno de selección en lugar de pintarlo todo de azul, ver en vivo lo que se gira o se estira, la decoración, los muros recortados como en Los Sims y el día y la noche con colores cálidos. Esa rama, con `bloque/maqueta-2` dentro, aún no estaba unida a la versión principal y esta salió de la 0.48. Así que se ha unido aquí, como versión 0.54:
- la barra del objeto sustituye a la tarjeta flotante de la 0.49 de la Maqueta; sus muestras ofrecen primero los colores de la paleta acogedora que le van a cada pieza y después todos los materiales;
- el anillo de giro de la 0.49 se queda, pero naranja, delante del objeto como en planta, y gira sobre el centro del mueble;
- arrastrar muebles como en Paralives vale ya en los dos entornos; lo demás seleccionado se mueve con su vista previa;
- la cámara gira alrededor de lo seleccionado, ahora con el botón derecho.


Antonio aprobó el concepto de interfaz (artefacto «ArchiSim · concepto de interfaz», seis tableros) después de pedir sus cambios. Pidió quitar la barra negra de teclas, usar una barra del objeto como la de Paralives, cambiar el ratón (izquierdo elige y mueve, rueda desplaza, derecho mantenido gira, un clic derecho abre un menú), usar flechas y un aro distintos para estirar y girar, y que los objetos crezcan solo hacia donde se estiran. Este es el primer bloque (UI1). Los de después son el catálogo en árbol con la cocina por módulos (UI2) y las fichas y diálogos unificados con el plano de carpinterías (UI3).

**Hecho**
- **Ratón**, igual en planta y en 3D:
  - **izquierdo**: un clic selecciona; arrastrar en vacío abre una ventana de selección (de izquierda a derecha, lo que queda dentro; al revés, lo que toca); arrastrar lo seleccionado o un mueble lo **mueve** sobre su plano, con la distancia en una etiqueta;
  - **rueda pulsada**: desplaza la vista; girar la rueda acerca y aleja;
  - **derecho mantenido**: gira la vista 3D; en planta, desplaza.
- **Menú del clic derecho** (un solo clic, sin arrastrar), en planta y en 3D:
  - sobre un elemento: Propiedades, Cortar, Copiar, Pegar, Duplicar, Ocultar, Aislar, Seleccionar todos los de este tipo (también objetos), Llevar a la planta y Borrar;
  - en vacío: Pegar, Seleccionar todo y Mostrar todo;
  - Pegar pone la copia donde se abrió el menú; Cortar no borra nada hasta pegar, y entonces mueve;
  - Ocultar y Aislar valen para la sesión y no tocan el proyecto ni el IFC;
  - Ctrl+C, Ctrl+X y Ctrl+V hacen lo mismo, y Esc cierra el menú sin perder la selección.
- **Tiradores de los objetos**:
  - **flechas azules** en los lados derecho e izquierdo y en el frente (en 3D, también arriba); el objeto **crece solo hacia la flecha** y el lado contrario se queda donde estaba (se marca con un punto blanco); con **Alt**, crece por los dos lados;
  - **punto naranja** sobre un arco, delante del objeto, para girarlo a mano: de 15 en 15°, y de grado en grado si el cursor se aleja; mientras se gira, el anillo se ve entero;
  - en 3D, las flechas quedan un poco fuera del objeto, para que un mueble pequeño se pueda coger por su cuerpo y no por un tirador.
- **Sin el cartel negro de teclas** sobre el dibujo. Lo que hace el clic con la herramienta en uso aparece en gris al final de la barra de arriba; el resto, al dejar el cursor encima.
- **Barra del objeto** en la Maqueta, en lugar de la tarjeta flotante:
  - abajo a la izquierda, con su dibujo y su nombre en una etiqueta amarilla;
  - Girar, Invertir (puertas, ventanas y muros), Duplicar, Igualar y Borrar;
  - **sus materiales** como muestras redondas, que abren los colores del proyecto: cambian solo ese objeto (si su tipo lo comparten otros, se le hace uno propio);
  - Más….
- **Puertas y ventanas en alzado** en las tarjetas del catálogo de la Maqueta y en la barra del objeto; las tarjetas son algo más grandes, con el nombre entero en dos líneas.
- Pruebas nuevas: el menú del clic derecho en planta (Ocultar, Aislar, Copiar y Pegar, Cortar y Pegar), los materiales de la barra, la vista 3D con el botón derecho (gira sin mover nada, un clic abre el menú, el izquierdo arrastrando mueve) y el estirado por un solo lado y con Alt en planta y en 3D.
- Revisado en la ventana real (Xvfb): el menú en planta y en 3D, girar con el derecho, las flechas y el arco en planta, la barra del coche con sus muestras y el catálogo de ventanas en alzado.

**Pendiente**
- UI2: el catálogo en árbol (grupo → categoría con iconos → tipo) y la cocina por módulos (encimera que se une, cajones, tiradores, fregadero, placa, muebles altos, campanas y estilos).
- UI3: fichas y diálogos unificados (que nada aparezca en una esquina, como «Plantas») y el plano de carpinterías con alzados.
- Mover en 3D se hace sobre el plano del punto que se coge; todavía no se pega a las paredes ni muestra cotas temporales como en planta.

**Qué debe probar Antonio**
0. Comprueba que sigue todo lo de la 0.53: contorno de selección, decoración y colecciones, muros delante bajos, día y noche, escaleras.
1. Abre la demo (`out/demo.archisim`). En planta, haz clic derecho sobre un muro: debe salir el menú. Prueba Ocultar y después, con clic derecho en vacío, Mostrar todo. Prueba Copiar y luego clic derecho en otro sitio → Pegar.
2. Pulsa F3. Mantén el botón derecho y arrastra: la vista gira y no se mueve nada. Con la rueda pulsada, desplaza. Selecciona el coche con el izquierdo y arrástralo: se mueve por el suelo. En vacío, arrastra para hacer una ventana de selección (de izquierda a derecha y al revés).
3. Con el coche seleccionado, en planta o en 3D, estira una flecha azul: debe crecer solo hacia ese lado. Repítelo con Alt pulsado: crece por los dos. Coge el punto naranja y gíralo.
4. Entra en la Maqueta. Selecciona el coche o un mueble: abajo a la izquierda sale su barra. Cambia el color de la carrocería con su muestra redonda. Mira el catálogo Construir → Ventanas: deben verse en alzado.
5. Dime si el menú tiene lo que usas y si la barra del objeto te deja hacer sin teclado lo que hacías con teclas.
## 2026-10-24 (2) · v0.53: escaleras en L, en U, compensadas y de caracol, con zancas, zanca central, peldaños volados o mástil

Rama nueva `bloque/escaleras`, sacada de `bloque/maqueta-2`, con su pull request para que Antonio la revise. **Formato `.archisim` versión 33** (las escaleras guardan su forma y estructura en `design`; las de versiones anteriores se abren como tramos y mesetas sobre losa, igual que eran). Detalle en `docs/ESCALERAS.md`.

Antonio pidió mejorar mucho la forma de crear escaleras: en U, «diferentes tipos de castelillete», caracol. Lo he entendido como tipos de **estructura** (losa, zancas laterales, zanca central, peldaños volados, mástil); si quería decir otra cosa, que lo diga.

**Hecho**
- Formas hechas en dos clics, que miden lo que pide la altura: recta, en L, en U (con su ojo) y de caracol; y la libre de siempre. Espacio gira la L, la U o el caracol al otro lado mientras se dibuja; la vista previa dice tabicas, huellas y si cumple el CTE.
- Giros con meseta o con **peldaños compensados**, repartidos en cuatro peldaños antes y después, todos con la misma huella en la línea de huella (a 50 cm del lado interior).
- Estructura: losa (helicoidal en caracol), dos zancas laterales, zanca central, peldaños volados, mástil central. Con o sin tabica, y material del peldañeado (madera, piedra) con su grosor.
- Barandillas con pasamanos, listón bajo, postes y barrotes a 11 cm, siguiendo la escalera por las mesetas y los giros; la de caracol, solo por fuera.
- Planta genérica para todas (línea de corte en zigzag, lo de encima a trazos, mástil, línea de huella con su flecha), 3D y IFC (`IfcStair` con su forma, `WINDER`/`SPIRAL`, zancas `IfcMember STRINGER`), importación de vuelta igual.
- CTE: huella en la línea de huella, lado ancho ≤ 44 cm, lado estrecho ≥ 5 cm en vivienda, aviso de escaleras sin tabica en uso general.
- En la Maqueta, Construir → Escaleras: diez tarjetas con su miniatura en 3D (recta, L con meseta, L compensada, U con meseta, U compensada, caracol, de zancas, de zanca central, de peldaños volados, libre). Las escaleras ya no se cortan con los «muros recortados»: se ven enteras, como los muebles.
- Propiedades de una escalera: forma (meseta o compensada), giro total y sentido del caracol, radio del mástil, estructura, tabicas, zancas, peldañeado.
- `archisim escaleras out/`: las diez, cada una hasta la planta primera.

**Pendiente**
- Las mesetas partidas a 45° y la meseta de llegada de las de caracol.
- El `.glb` del proyecto para D5 o Twinmotion.

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- escaleras out/` y abre `out/escaleras.archisim`: diez escaleras, todas de 17 tabicas de 17,5 cm. Míralas en planta (baja y primera) y en la Maqueta.
2. Herramienta Escalera → Forma «En U (ida y vuelta)»: clic en el arranque, mueve el ratón hacia donde sube (pulsa Espacio para que gire al otro lado) y clic. Prueba «Giros: peldaños compensados» y mira el reparto de los peldaños.
3. «De caracol»: clic en el centro y clic hacia donde arranca. Cambia la estructura a «Losa helicoidal» o «Zancas helicoidales».
4. Selecciona una escalera y cambia en Propiedades → Forma y estructura: compensada ↔ meseta, zancas, sin tabica, peldañeado de madera.
5. Exporta el IFC y ábrelo en ArchiCAD o Revit: las escaleras deben llegar con sus tramos, zancas y materiales, y con su tipo (en U, compensada, de caracol).

---

## 2026-10-24 (1) · v0.52: cámara alrededor de la selección, mobiliario urbano, chimeneas y más mobiliario

Misma rama `bloque/maqueta-2` y pull request #56. Sin cambios de formato `.archisim` ni de IFC (las familias de mobiliario urbano suben de versión con los mismos parámetros y un «Modelo 3D»). Detalle en `docs/BIBLIOTECA_3D.md` y `docs/MAQUETA.md` §6 sexies.

Antonio probó v0.51 (fluida incluso en su MacBook Pro de 2016) y pidió: mejores modelos (el mobiliario urbano era muy básico y las farolas no alumbraban), más accesorios y mobiliario, chimeneas, que la cámara gire alrededor de lo seleccionado y mejorar mucho las escaleras (en U, tipos de estructura, caracol). Las escaleras van en su propia rama, después de esto.

**Hecho**
- La cámara gira alrededor de lo seleccionado.
- Mobiliario urbano rehecho: bancos, farolas (báculo, fernandina, globo, baliza), papeleras, bolardos, buzones, contenedores, fuentes, jardineras, alcorques, aparcabicis, señales y bicicletas, con 3 o 4 modelos cada uno; 24 tipos nuevos.
- Las farolas y las chimeneas brillan y alumbran de noche (las farolas, hasta 11 m).
- Chimeneas (de obra, estufa de leña, moderna lineal), perchero y recibidor, sillas de oficina, mesas de exterior con sus sillas, silla colgante y hamaca, radiadores, aire acondicionado, ventiladores de techo, pianos, cama cabaña y litera, estantería con objetos; 22 tipos nuevos.
- La demo tiene dos farolas fernandinas junto al camino.

**Pendiente**
- Escaleras: en U, en L, peldaños compensados, caracol, tipos de estructura (zancas laterales, zanca central, losa, peldaños volados), con o sin tabica: rama `bloque/escaleras`, lo siguiente.
- El `.glb` del proyecto para D5 o Twinmotion.

**Qué debe probar Antonio**
1. Selecciona un mueble en la Maqueta y gira la cámara: debe girar a su alrededor, sin perderlo de la pantalla.
2. Demo en la Maqueta, **Luz: Noche**: las dos farolas del camino se encienden y alumbran el suelo.
3. Exterior → Mobiliario urbano y Jardín y terraza: bancos, farolas, papeleras, fuentes, jardineras, mesas de exterior y la hamaca, con sus modelos nuevos (cámbialos en «Modelo 3D»).
4. Amueblar → Salón: una chimenea de obra o una estufa de leña contra un muro; de noche, el fuego alumbra el salón.
5. `cargo run -p archisim-cli -- modelos out/`: las cuatro primeras filas son todo lo nuevo.

---

## 2026-10-23 (6) · v0.51: imagen de la Maqueta y miniaturas en 3D

Misma rama `bloque/maqueta-2` y pull request #56. Sin cambios de formato `.archisim` ni de IFC (los tipos de textura nuevos se guardan como los de siempre). Antonio eligió seguir por los puntos 2 (imagen) y 3 (miniaturas en 3D) y dejar para después el `.glb` para D5 y Twinmotion. Detalle en `docs/MAQUETA.md` §6 quinquies.

**Hecho**
- Cielo y suelo con bruma detrás del modelo en la Maqueta; la cuadrícula, dibujada en ese suelo.
- Menú **Luz**: día (sol del proyecto), atardecer (sol bajo, dorado) y noche (las lámparas encienden sus pantallas y bombillas y alumbran alrededor).
- Texturas de lino, bouclé, punto, terciopelo, mimbre, terrazo y mármol, que las telas, fibras y piedras de la paleta toman solas.
- **Captura grande…** en el menú **Imagen**: PNG de 3840 píxeles de ancho.
- **Miniaturas en 3D** en el catálogo, también en los colores de la colección elegida.
- Arreglo: líneas blancas alrededor de todo de noche (la imagen quedaba medio transparente en los contornos y el vidrio).

**Pendiente**
- El `.glb` de todo el proyecto para D5, Twinmotion o Blender (lo siguiente, cuando digas).
- La imagen realista (`archisim render`) sin las texturas nuevas ni la noche; sombras de las lámparas.

**Qué debe probar Antonio**
1. Abre la demo en la Maqueta. Gira la cámara hasta ver el horizonte: cielo azul arriba, el suelo perdiéndose en la bruma.
2. **Luz: Atardecer** y luego **Noche**: de noche, la lámpara de la mesita y la de pie del salón se encienden y alumbran el suelo y las paredes de su habitación.
3. Acércate al sofá con **Imagen: Bonita**: el lino, los cojines de terciopelo y la manta de lana deben tener su textura; una butaca de ratán, su trenzado.
4. Amueblar → Salón y Decoración: las tarjetas son ahora las piezas en 3D. Elige **Colección: Japandi**: salen con sus colores.
5. **Imagen → Captura grande…** y guarda el PNG: ábrelo, son 3840 píxeles de ancho, listos para pasarlos a una IA o a D5.

---

## 2026-10-23 (5) · v0.50: colecciones y piezas en el mismo estilo

Misma rama `bloque/maqueta-2` y pull request #56. Sin cambios de formato `.archisim` ni de IFC (la pérgola sale como `IfcBuildingElementProxy`; lo demás, `IfcFurniture`). Detalle en `docs/BIBLIOTECA_3D.md` («Colecciones») y `docs/MAQUETA.md` §6 quater.

**Hecho**
- Cuatro **colecciones** con su paleta: nórdico cálido, mediterráneo, años 50 y japandi. Cada pieza de la biblioteca tiene su versión en cada una («Sofá de 3 plazas · Japandi»): madera, telas, cojines, metal, cerámica, piedra y fibra de la colección, y el modelo 3D que le va (cama de lamas en japandi, taburete de enea en mediterráneo…). Sábanas, pantallas, vidrio, cromados y porcelana se quedan como están.
- En la Maqueta, **Colección** encima del catálogo (cada tarjeta lleva la tira de colores de la colección y la pieza se coloca ya en ella) y **Aplicar** para pasar lo seleccionado; «Sin colección» lo devuelve.
- 44 tipos nuevos: camas con cabecero tapizado o de lamas, con colcha a los pies y cojines; mesitas de patas cónicas y flotante; taburetes (madera, tapizado, enea); islas de cocina (con voladizo, mesa de trabajo con cestas, con fregadero); cosas de la encimera (tablas y aceite, botes, cafetera y tazas, hierbas); toallas (dobladas, colgadas, enrolladas); cestas; cuadros, tríptico, espejo de arco, espejo sol y reloj; cojines de suelo; mantas (doblada, pila, en escalera); tumbonas, cama de exterior, sombrillas, macetones (olivo, ánfora, gramíneas, lavanda) y pérgolas.
- Exterior tiene la pestaña **Jardín y terraza**. Lo de la encimera, las toallas y las mantas se posan solas donde se pinchan; los taburetes y lo del jardín, en el suelo.
- `archisim modelos out/` empieza con una fila por colección (las mismas once piezas en los cuatro estilos) y luego todas las piezas nuevas.

**Pendiente**
- Estanterías con objetos; muebles en L; más colecciones si las quieres (rústica, industrial…).
- Lo que dijiste en el punto 3 (texturas como imágenes, cielo, lámparas que alumbran de noche, captura grande) y el 4 (exportar el proyecto entero a `.glb` para D5 o Twinmotion).

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- modelos out/` y abre `out/modelos.archisim` en la Maqueta con imagen Bonita: las cuatro primeras filas son las mismas piezas en nórdico, mediterráneo, años 50 y japandi; detrás, todas las piezas nuevas. Dime qué colección o qué pieza cambiarías.
2. En la demo, Maqueta → Amueblar → **Colección: Japandi**. Mira Dormitorio y Cocina: cada tarjeta lleva la tira de colores de Japandi. Pon una cama y una mesita: deben salir en roble ahumado y lino piedra, la cama con cabecero de lamas.
3. Selecciona con un recuadro todo el salón de la demo, elige **Mediterráneo** y pulsa **Aplicar**: sofá, butaca, alfombra y lámpara cambian de golpe. Ctrl+Z lo deshace en un paso.
4. Exterior → **Jardín y terraza**: una pérgola con cañizo, dos tumbonas y una sombrilla junto a la casa; y un macetón con olivo.
5. Amueblar → Decoración: un cuadro y un espejo de arco contra una pared (se pegan de espaldas), unas mantas en escalera y un cojín de suelo.

---

## 2026-10-23 (4) · v0.49: colocar como en Paralives

Misma rama y pull request #56. Sin cambios de formato. Detalle en `docs/MAQUETA.md` §6 ter.

**Hecho**
- Lo pequeño (decoración, lámparas de mesa, plantas) se posa solo en la mesa, la balda o la encimera que hay debajo, en 3D y en planta.
- En la Maqueta, los muebles se arrastran por el suelo sin herramienta, viéndolos donde quedarán; cerca de un muro se pegan a él de espaldas, mirando a la habitación. También al colocarlos.
- Muebles que se unen: dos de cocina, altos, estanterías, aparadores o sofás iguales, uno junto a otro, se hacen uno (con sus puertas o plazas).

**Pendiente**
- Unirse al arrastrar en planta; muebles en L.

**Qué debe probar Antonio**
1. En la Maqueta de la demo, pincha el sofá y arrástralo por el salón: acércalo a otra pared y suéltalo; debe quedar de espaldas a ella.
2. Amueblar → Decoración → Jarrón con ramas, y pincha encima de la mesa del comedor: debe quedar sobre el tablero. Prueba también una lámpara de mesa sobre la mesita de noche.
3. Amueblar → Cocina → «Muebles de cocina 240» junto al que ya hay, en línea: deben quedar como un solo mueble de 4,80 m.
4. Pon dos sofás iguales uno al lado del otro: uno solo, más largo, con más plazas.

---

## 2026-10-23 (3) · v0.49: biblioteca acogedora (al modo de Paralives)

Misma rama `bloque/maqueta-2` y pull request #56. Sin cambios de formato `.archisim`. Detalle en `docs/BIBLIOTECA_3D.md` («Biblioteca acogedora»).

Antonio probó en el Mac la Maqueta con sombras y pidió seguir por la biblioteca, para tener la calidad y el aire acogedor de Paralives.

**Hecho**
- Nueve familias nuevas con su 3D hecho por ArchiSim y sus símbolos de planta: butaca (4 modelos), puf (3), mesa auxiliar (3), aparador (2), alfombra (4), lámpara (4, la colgante con su cable), planta de interior (5), cortina (3, abierta o corrida) y decoración (5: jarrón, frutero, libros y vela, cerámicas, cesta).
- Sofá con cojines sueltos y manta; 34 tipos nuevos en la biblioteca (`archisim modelos out/` los coloca todos).
- Paleta acogedora de 24 materiales y **color por pieza** en la tarjeta de la Maqueta (solo ese objeto; un paso de Deshacer).
- Pestaña **Decoración** en Amueblar (alfombras, lámparas, plantas, cortinas y decoración).
- La demo tiene un salón vestido (sofá acogedor, alfombra, butaca, lámpara y planta).
- Arreglo: con los muros recortados, las pantallas de las lámparas (y cualquier pieza alta de un mueble) desaparecían; ahora un mueble se corta por donde se apoya, no por su pieza más baja.

**Pendiente**
- Decoración que se apoya sola en mesas y baldas (hoy, con el desfase de la base).
- Más colecciones y piezas en el mismo estilo (dormitorio, cocina, baño).

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- demo out/` y abre `out/demo.archisim` en la Maqueta, imagen Bonita: el salón con su sofá con cojines y manta, la alfombra, la butaca, la lámpara y la planta.
2. Amueblar → **Decoración**: pon una alfombra, una lámpara de pie, una planta y unas cortinas delante de una ventana.
3. Selecciona el sofá: en la tarjeta, cambia la tapicería, los cojines y las patas con los colores de cada fila. Pon otro sofá igual: debe quedarse como estaba.
4. `cargo run -p archisim-cli -- modelos out/` y abre `out/modelos.archisim`: las dos primeras filas son todas las piezas nuevas. Dime cuáles te convencen y cuáles cambiarías: es lo que más mejora con tu ojo.

---

## 2026-10-23 (2) · v0.49: Maqueta, segunda vuelta (revisión de Antonio)

Rama `bloque/maqueta-2`, pull request para Antonio (v0.48 ya unida a `main`). Sin cambios de formato `.archisim` ni de IFC. Detalle en `docs/MAQUETA.md` §6 bis.

Antonio probó v0.48 y pidió: que el recorte de muros no corte los muebles; el modo de Los Sims en que se ocultan solo los muros de delante; ver el objeto estirarse mientras se arrastra; girar a cualquier ángulo; que la selección no tape el material con azul; y muebles estilizados que, como en Paralives, crezcan con fluidez al estirarlos.

**Hecho**
- **Los muebles no se cortan** con los muros recortados (quedan enteros; los de las plantas de arriba desaparecen). La caja de sección sigue cortándolo todo. Cada vértice del 3D sabe qué es su elemento (`view3d/cutaway.rs`) y el sombreador y la selección aplican la misma regla.
- **Muros delante bajos**, nuevo modo y el de entrada en la Maqueta: los muros entre la cámara y el centro de la vista bajan a 30 cm, con sus puertas y ventanas; los del fondo, enteros; sigue a la cámara.
- **Estirar en vivo** en 3D: el objeto se dibuja como quedará mientras se arrastra el pinzamiento (con sus puertas, plazas o cajones nuevos); al soltar cambia el modelo.
- **Giro libre**: anillo en el suelo alrededor del objeto (saltos de 15°, Mayús libre, también en vivo), ángulo escrito en la tarjeta junto a «Girar», y Mayús+Espacio (15°) al colocar.
- **Selección con contorno naranja** en 3D; los colores y texturas quedan tal cual.
- **Muebles que crecen por piezas**: sección `stretch` en las recetas (`docs/FAMILIAS.md`). Sofá (plazas), Mesa (sillas), Armario y Mueble alto (puertas), Estantería (baldas) y Cómoda (columnas); vale también al estirar en planta.
- **Más mullidos**: cojines, almohadas y edredón hinchados (`Builder::pillow`) y aristas redondeadas de los muebles sombreadas suaves en 3D.
- Esc, Espacio y Supr funcionan en la vista justo después de pinchar una tarjeta o un botón (el botón ya no se queda con el teclado).
- **W A S D y Q E** en la Maqueta: moverse por el suelo hacia donde mira la cámara, bajar y subir; con Mayús, más rápido.
- **Sombras del sol y luz de ilustración** (V1, primera vuelta; `docs/MAQUETA.md` §4): niveles de imagen Ligera, Normal y Bonita en la barra de la Maqueta y en Propiedades de la vista 3D. Las sombras siguen la fecha y la hora del sol del proyecto.
- El contorno de la selección se reescribió sin bucles: el compilador de sombreadores de Windows no lo aceptaba y el 3D no se habría dibujado allí.

**Pendiente**
- Los pinzamientos se quedan en su sitio mientras se gira el objeto (se recolocan al soltar).
- Un catálogo de muebles más estilizado al modo de Paralives (diseños nuevos, no solo los de hoy más mullidos) y la rueda de color por pieza (MQ2).
- V1, la imagen (sombras, luz de ilustración, niveles de calidad).

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim` (antes `cargo run -p archisim-cli -- demo out/`) y pulsa **Maqueta**: los muros de delante bajos y los del fondo enteros. Gira la cámara alrededor de la casa: los que bajan cambian con ella. Prueba también «Muros recortados» y «Muros bajos»: armario, frigorífico y cama siguen enteros.
2. Pincha el armario del dormitorio: contorno naranja, su madera se ve igual. Arrastra el cuadradito azul de un lado: crece mientras arrastras y gana puertas al pasar de unos 1,30 m.
3. Arrastra el punto azul del anillo del suelo: gira a saltos de 15°; con Mayús pulsada, libre. En la tarjeta, escribe 30 junto a «Girar» y pulsa «Girar».
4. Amueblar → Salón → un sofá: estíralo a lo largo y mira cómo gana un cojín; la mesa del comedor, sus sillas.
5. Cambia el material del sofá con él seleccionado (Más… → material): se ve el cambio sin deseleccionar.
6. En el MacBook: dime si girar la cámara con los muros de delante bajos va fluido.
7. En la Maqueta, muévete con W A S D, baja y sube con Q y E.
8. Arriba, **Imagen: Ligera · Normal · Bonita**. En el PC, Normal y Bonita: sombras de árboles, muebles y tabiques; cambia la hora del sol en Propiedades del proyecto y míralas moverse. En el MacBook empieza en Ligera: prueba Normal y dime si va fluido o si se cuelga.

---

## 2026-10-23 · v0.48: entorno Maqueta y cubiertas (buhardillas, tejas y canalones)

Rama `bloque/maqueta`, pull request para Antonio. Formato `.archisim` versión 32 (abre todas las anteriores). Diseño en `docs/MAQUETA.md`, hoja de ruta §8.

Antonio quiere un editor tan intuitivo como Los Sims y tan modular como Paralives, con una imagen cartoon con sombras que no castigue a su MacBook de 2016. Decidido con él: no es otro programa ni otra disciplina, sino un entorno (Técnica · Maqueta) sobre el mismo modelo. Al probar, pidió además buhardillas (no se dejaban colocar: el elemento no existía) y tejas y canalones.

**Hecho**
- **Buhardillas y ventanas de cubierta** (K1): a dos aguas, a un agua y planas, y ventanas en el plano del faldón. Viven en su cubierta: se colocan por el centro del frente, miran aguas abajo, cortan el faldón solas y siguen a la cubierta (mover, girar, simetría, cambiar sus lados). Herramienta Cubierta → «Buhardilla» o «Ventana de cubierta» en la barra de arriba; Propiedades propias (clase, ancho, altura del frente, pendiente, ventana del frente, materiales). Se seleccionan, mueven, copian y borran solas.
- **Cubrición** (K2), en Propiedades de la cubierta: teja árabe, mixta, plana, pizarra o chapa (hiladas escalonadas y cobijas o juntas en 3D, caballete en cumbreras y limatesas, rayado en la planta de cubiertas) y canalón de media caña o cuadrado con bajantes hasta la planta más baja.
- **IFC**: la buhardilla, `IfcElementAssembly` con frente y laterales (`IfcWall`), cubierta (`IfcSlab` `ROOF`) y ventana; la ventana de cubierta, `IfcWindow` `SKYLIGHT`; las tejas, `IfcCovering` `ROOFING` que cubre la cubierta; canalones y bajantes, `IfcPipeSegment` `GUTTER` y `RIGIDSEGMENT`. Los faldones llevan los huecos y sus cantidades netas. Al importar un IFC de ArchiSim vuelven con su cubierta, no como muros o tuberías sueltos.
- **Mediciones y BC3**: m² de cubrición (con nº de piezas), ml de caballete, canalón y bajante, ud de buhardilla.
- **Entorno Maqueta** (MQ1, primera vuelta): botones Técnica · Maqueta arriba a la derecha y tecla Tab; el 3D a toda la ventana; catálogo abajo (Construir · Amueblar · Exterior, por temas y estancias, con miniaturas); tarjeta junto a lo seleccionado (girar, duplicar, cuentagotas, borrar, Más…); plantas arriba y abajo; cuadrícula de 50 cm con ajuste; **Habitación** (cuatro muros, suelo y local de una vez).
- **Muros recortados** en el 3D de los dos entornos: arriba, recortados a 1,20 m o bajos a 30 cm, con los cortes rellenos.
- `archisim cubiertas out/`: una casa con dos buhardillas a dos aguas, una a un agua, una plana y ventanas de cubierta, y cuatro garajes con cada clase de teja; también la demo lleva teja árabe, canalón y dos ventanas de cubierta en el porche, y teja mixta en la caseta.

**Pendiente**
- V1, la imagen (sombras, penumbra guardada, luz de ilustración, texturas como imagen para los Mac con Intel, niveles de calidad): siguiente bloque.
- De la Maqueta: «solo los muros de delante», miniaturas en 3D, arrastrar objetos por el suelo en 3D, Habitación en un solo paso de Deshacer (hoy tres), rueda de color por pieza (MQ2).
- Buhardillas: en cubiertas con limahoyas que pasen por encima de un encuentro; de momento deben caber en un solo faldón.

**Qué debe probar Antonio**
1. `archisim cubiertas out/` y abre `out/cubiertas.archisim`: mira la vista 3D, la planta de cubiertas (planta baja a 1:100) y las mediciones (Navegador → Tablas → Mediciones, capítulo Cubiertas).
2. En la demo, selecciona la cubierta del porche: en Propiedades → Cubrición, cambia la teja y quita y pon el canalón.
3. Herramienta Cubierta (T) → arriba «Buhardilla» → clic en un faldón (en planta o en 3D). Selecciónala, cambia su clase y su altura en Propiedades, muévela arrastrando, y mueve o gira la cubierta: la buhardilla debe ir con ella. Pruébala demasiado arriba: debe avisar de que no cabe.
4. Pulsa **Maqueta** (arriba a la derecha) o Tab. Prueba Construir → Habitaciones → Habitación (dos esquinas), luego Puertas y Ventanas, Cubiertas → A dos aguas (clic dentro del edificio) y Buhardilla; Amueblar → Salón → un sofá. Selecciona el sofá: en la tarjeta, Girar, Duplicar y Cuentagotas. Cambia entre muros arriba, recortados y bajos, y entre plantas con ▲▼.
5. En el MacBook: entra en la Maqueta con los muros recortados y gira la cámara; dime si va fluido.
6. Exporta el IFC de `cubiertas.archisim` y ábrelo en ArchiCAD o Revit: buhardillas, ventanas de cubierta, tejas y canalones deben verse en su sitio.

---

## 2026-10-22 (13) · v0.47.2: el 3D en el MacBook Pro de 2016

El muestreo del Mac de Antonio (MacBook Pro 2016, Intel con AMD Radeon, macOS 15 con controladores parcheados) muestra el programa esperando, sin hacer nada: no se queda colgado nuestro código, sino la tarjeta gráfica al pintar. Solo pasa con algo dibujado, es decir, cuando corre el sombreador de las caras, que desde hoy (bloque Formas) dibuja las texturas de los materiales. El compilador de sombreadores de AMD de ese Mac se cae también con Safari.

**Hecho**
- **Texturas de los materiales opcionales** (Propiedades de la vista 3D → «Texturas de los materiales»). Apagadas, el código de texturas ni siquiera llega a la tarjeta gráfica. En los Mac con Intel vienen apagadas por defecto; la elección se guarda en las preferencias.
- El vigilante solo apunta las esperas de verdad: un fotograma que no termina. Antes también apuntaba la ventana quieta esperando al ratón.

**Confirmado por Antonio** (22/10/2026, noche): con las texturas apagadas el 3D vuelve a ir fluido en su Mac; eran las texturas.

**Pendiente**
- Una versión de las texturas que su tarjeta aguante (sin `switch` ni bucles en el sombreador, o hechas como imagen y no calculadas), para poder encenderlas también en los Mac con Intel.

**Qué debe probar Antonio**
1. Baja la 0.47.2 del pull request #53 y entra en el 3D con la demo: debe ir fluido, con colores lisos.
2. En Propiedades de la vista 3D, enciende «Texturas de los materiales»: si se cuelga, era eso. Vuelve a abrir ArchiSim, quedarán apagadas.

---

## 2026-10-22 (12) · v0.47.1: lentitud, recuadro blanco y cierres del 3D en Mac

En la rama `bloque/render-presto` (#53), sobre lo de los bloques 2–7, tras la prueba de Antonio («más lento al abrir en Windows y en Mac; al dibujar un muro o un forjado sale un borde blanco enorme que tapa la cuadrícula; el Mac se cierra al entrar en la vista 3D»).

**Hecho**
- **Lentitud**: medido con `archisim medir` frente a `main`. Dos culpables:
  - Los accesorios de los tipos (bloque 5) rehacían el índice de muros de todo el proyecto por cada muro. Con 1100 muros, la planta en pantalla había pasado de 17 a 877 ms y el 3D de 170 a 954 ms. Ahora se calcula una vez: 39 y 155 ms.
  - Buscar una familia por su nombre leía y analizaba las 54 recetas cada vez. Empezar un proyecto nuevo había subido a 0,5 s; ahora se leen una sola vez y son 0,02 s.
- **Recuadro blanco**: la vista previa en planta (bloque 3) tapaba su zona con papel blanco. Ahora vuelve a dibujar la cuadrícula encima del papel, así que solo se ve lo que cambia.
- **Mac y 3D**:
  - En pantallas Retina el 3D se dibujaba al doble de una resolución que ya es doble: imágenes de unos 5000 × 3000 píxeles con cuatro muestras, cientos de MB de la tarjeta gráfica. Ahora, en Retina, a la resolución de la pantalla (y nunca más de 4096 píxeles de lado).
  - Un error de la tarjeta gráfica ya no cierra el programa: la vista 3D se detiene con un aviso.
  - **Vigilante**: si la ventana deja de responder más de 4 segundos (la pelota de playa), se apunta qué estaba haciendo (preparar la escena 3D, subirla a la tarjeta gráfica, dibujarla…).
  - **Registro de errores**: cualquier fallo se apunta en `errores.log`, en la carpeta de ajustes de ArchiSim. Al abrir otra vez, ArchiSim lo aparta como `errores-anterior.log` y avisa de dónde está.

**Pendiente**
- Si el Mac se sigue cerrando, leer su `errores-anterior.log`. No tengo un Mac para reproducirlo.

**Qué debe probar Antonio**
1. Abre ArchiSim en Windows y en Mac: ¿arranca y abre la demo con la rapidez de antes?
2. Dibuja un muro y un forjado: mientras los colocas, la cuadrícula debe seguir viéndose alrededor (sin recuadro blanco).
3. En el Mac, entra en la vista 3D (F3) varias veces, gira y haz zoom. Si se cierra, vuelve a abrir ArchiSim: avisará de un fichero `errores-anterior.log` en `~/Library/Application Support/ArchiSim/` (en Windows, `%APPDATA%\ArchiSim\`). Mándamelo.

---

## 2026-10-22 (11) · Revisión de Antonio, bloque 7: Render y Presto

Rama `bloque/render-presto` (sobre `bloque/simbolos`), pull request para Antonio. v0.47. Formato `.archisim` versión 31 (abre todas las anteriores). Sin cambios en el IFC. Descrito en `docs/RENDER_PRESUPUESTOS.md`. Con este bloque la revisión del 22/10/2026 queda completa.

**Hecho**
- **Renderizado**: imagen realista con el sol del proyecto, sombras, luz del cielo y vidrio, calculada en el procesador (sin tarjeta gráfica). En la vista 3D, Propiedades → Renderizado (Borrador, Normal, Alta) desde la cámara de la vista, mientras se sigue trabajando; Guardar PNG. Orden `archisim render`.
- **Presupuesto en Mediciones**: capítulos y partidas con cantidad, precio, importe, totales y ejecución material.
- **Bancos de precios BC3**: abrir cualquier banco FIEBDC-3 (precios calculados por descomposición cuando no los trae), buscar sin tildes, asignar una partida a cada tipo, acabado o instalación; precio a mano; aviso si la unidad no coincide.
- **BC3 para Presto** con los códigos, resúmenes, precios y textos del banco y las mediciones elemento a elemento.
- Banco de ejemplo propio (`docs/ejemplos/banco-ejemplo.bc3`, precios inventados) y la demo con su presupuesto.

**Pendiente**
- Render: texturas dibujadas, luces artificiales, rebotes de luz en interiores; que la caja de sección recorte la imagen.
- Presupuesto: descomposición propia, costes indirectos, GG y BI; partidas por elemento suelto.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-cli -- demo out/` y luego `cargo run --release -p archisim-cli -- render out/demo.archisim out/demo-render.png`: mira la imagen (sol de la mañana desde el sureste, sombras de los árboles en el suelo).
2. Abre `out/demo.archisim` en la aplicación, ve a la Vista 3D, gira la cámara a tu gusto y pulsa Propiedades → Renderizado → Renderizar (prueba Borrador y luego Normal). Cambia el día y la hora del sol en Propiedades del proyecto y vuelve a renderizar. Guarda el PNG.
3. Navegador → Proyecto → Tablas → **Mediciones**: el presupuesto de la vivienda con el banco de ejemplo. Pulsa **Abrir banco BC3…** y abre un banco real del estudio (el de tu comunidad o uno exportado de Presto); en una fila, **Partida…**, busca y **Asignar**. Escribe un precio a mano en otra.
4. **Exportar BC3…** y ábrelo en Presto: comprueba capítulos, códigos, precios, textos y las líneas de medición.

---

## 2026-10-22 (10) · Revisión de Antonio, bloque 6: Símbolos DXF

Rama `bloque/simbolos` (sobre `bloque/muebles`), pull request para Antonio. v0.46. Formato `.archisim` versión 30. Sin cambios en el IFC. Descrito en `docs/BIBLIOTECA_3D.md` («Símbolos de planta desde DXF»).

**Hecho**
- **Símbolo de planta desde DXF** para cualquier tipo de objeto (Propiedades → Símbolo de planta → Importar DXF…): sus líneas, arcos, círculos, polilíneas y rellenos con sus colores y grosores, estirado al objeto o a su medida; cambiar y quitar.
- La demo dibuja un árbol con un símbolo de CAD.

**Pendiente**
- Elegir un bloque concreto de un DXF con muchos.

**Qué debe probar Antonio**
1. En la demo, mira el árbol de abajo del todo: un símbolo de CAD verde (copa, círculo y ramas).
2. Selecciona otro árbol → Propiedades → Símbolo de planta → Importar DXF… y elige un símbolo de árbol del estudio (un DXF con un solo árbol). Cambia «Tamaño» entre «Del objeto» y «Del dibujo».
3. Haz lo mismo con un mueble (un sofá o una cama del estudio) con «Del dibujo».

---

## 2026-10-22 (9) · Revisión de Antonio, bloque 5: Muebles y accesorios

Rama `bloque/muebles` (sobre `bloque/modelado-2`), pull request para Antonio. v0.45. Formato `.archisim` versión 29 (abre todas las anteriores). IFC: accesorios como `IfcCovering`. Descrito en `docs/BIBLIOTECA_3D.md` («Muebles y accesorios»).

**Hecho**
- **Estirar muebles en la vista 3D** con cuadros azules en sus lados, frente y altura.
- **Frentes**: cajones y tiradores (barra, pomo, uñero, asa, sin tirador) en mesita, armario, encimera, mueble alto y mueble TV; **cómoda** y **escritorio** nuevos.
- **Baño y cocina**: espejo, toallero, portarrollos, barra de apoyo, campana extractora y balda.
- **Accesorios de los tipos**: rodapiés, molduras, cornisas y albardillas en los tipos de muro (siguen a sus muros y se cortan en puertas y ventanas) y canto (cornisa o alero) en los de forjado; en 3D, planta, secciones, alzados e IFC.

**Pendiente**
- Llevar los accesorios en `.astipos` (del IFC de ArchiSim ya vuelven); accesorios en muros curvos y en cubiertas inclinadas.

**Qué debe probar Antonio**
1. Abre la demo: en 3D mira los rodapiés por dentro y la cornisa de piedra de la cubierta; en el alzado sur, la cornisa.
2. Selecciona en 3D un mueble (el armario o la mesa) y arrastra los cuadros azules: ancho, fondo y altura.
3. Tipos y materiales → Muro de fachada → Accesorios → «Cornisa»: aparece en todos los muros de fachada. Prueba «Moldura» a 1 m y mira cómo se corta en las ventanas.
4. Tipos y materiales → un tipo de forjado → Canto → «Alero».
5. Coloca una Cómoda y un Escritorio; en Propiedades del tipo, cambia cajones, columnas, cajonera y tirador.
6. `archisim modelos out/` y mira `out/modelos-3d.svg`: todos los muebles y accesorios nuevos, de frente.

---

## 2026-10-22 (8) · Revisión de Antonio, bloque 4: Modelado

Rama `bloque/modelado-2` (sobre `bloque/inicio`), pull request para Antonio. v0.44. Formato `.archisim` versión 28 (abre todas las anteriores). Sin cambios en el IFC (los volúmenes de Concepto no se exportan). Descrito en `docs/FORMAS.md` §5.

**Hecho**
- **Dividir** caras de volúmenes con una línea; cada parte se pinta (también en planta) o se empuja aparte.
- **Empujar cualquier cara**: lados (el contorno sigue editable), base, partes divididas y caras de sólidos, hacia fuera o hacia dentro.
- **Deformar**: retorcer (girando el ratón) y doblar (con Mayús); torsión, curvatura y dirección en Propiedades.
- **Perfiles de Seguir**: tubo, L, U, doble T, cornisa, media caña o tomado del dibujo.
- **Redondear** aristas de los volúmenes seleccionados desde la barra bajo las pestañas.

**Pendiente**
- Dividir solo entre dos aristas (hoy, de borde a borde) y empujar caras curvas.

**Qué debe probar Antonio**
1. `archisim formas out/` y abre `out/formas.archisim`; mira la vista 3D: torre retorcida, torre doblada, bloque escalonado, cornisa y tubo.
2. Concepto → Arista con rectángulo, empújalo 3 m. Con Empujar, clic junto a un lado en planta y aléjate: el volumen crece por ese lado.
3. Concepto → Dividir: en 3D, dos clics cruzando la cara de arriba. Empuja una de las partes hacia arriba y pinta la otra de madera.
4. Concepto → Deformar: clic en el volumen y gira el ratón a su alrededor; con Mayús, dóblalo. Prueba también en Propiedades → Deformar.
5. Concepto → Seguir: en Propiedades elige Perfil «Cornisa» y dibuja un camino. Dibuja una polilínea cerrada con el dibujo 2D y prueba «Tomar del dibujo…».
6. Selecciona un volumen y pulsa «Redondear» en la barra bajo las pestañas.

---

## 2026-10-22 (7) · Revisión de Antonio, bloque 3: Inicio y vistas previas

Rama `bloque/inicio` (sobre `bloque/graficos`), pull request para Antonio. v0.43. Sin cambios en el formato `.archisim` ni en el IFC. Descrito en `docs/INICIO.md`.

**Hecho**
- **Pantalla de inicio** al abrir sin fichero: proyecto nuevo, abrir, importar IFC, proyecto en equipo, primeros pasos y los recientes con un dibujo de su planta y cuándo se cambiaron. Archivo → Abrir reciente y Archivo → Pantalla de inicio.
- **Vista previa real en la planta**: antes del clic se ve lo que se coloca con su dibujo de verdad (mueble, puerta o ventana en su muro cortado, muro con capas y uniones, pilar, viga, forjado); al arrastrar, lo que se mueve en su sitio nuevo y sin dibujar en el antiguo.

**Pendiente**
- Vista previa real para cimentaciones, plantaciones, instalaciones y módulos, y al arrastrar en 3D.

**Qué debe probar Antonio**
1. Abre ArchiSim sin fichero (desde el menú de inicio o el icono): sale la bienvenida. Abre la demo con «Abrir…», ciérrala y vuelve a abrir ArchiSim: la demo sale en Recientes con su planta. Clic derecho → «Quitar de la lista».
2. En la demo, Objeto con una mesa: mueve el ratón por el salón y verás la mesa con sus sillas antes de hacer clic. Prueba Puerta sobre un muro: se ve la hoja y el muro cortado.
3. Selecciona la cama y arrástrala: se ve en su sitio nuevo y desaparece del antiguo; Esc cancela.

---

## 2026-10-22 (6) · Revisión de Antonio, bloque 2: Gráficos y vistas

Rama `bloque/graficos`, pull request para Antonio. v0.42. Formato `.archisim` versión 27 (abre todas las anteriores). Sin cambios en el IFC salvo que los planos de referencia no se exportan. Descrito en `docs/GRAFICOS.md`.

**Hecho**
- **Visibilidad y gráficos** por vista, como en Revit: por categoría, visible, color de líneas, relleno de corte, relleno de superficie, transparencia, medios tonos, tramas, grosor y, en muros, qué líneas de capas se ven (todas, solo la cámara —aislamiento y cámara juntos— o solo el contorno). Se imprime igual en PDF y DXF.
- **Plantillas de vista**: AD5 (blanco con líneas negras, muros con solo la cámara, sin tramas, jardín y urbanismo en pastel), Albañilería y Superficies; se guardan plantillas nuevas desde la ventana VG.
- **Vistas guardadas** de cada planta (nombre, escala, plano de corte y gráficos) en el navegador, arrastrables a los planos. La vista de cada planta recuerda ya su aspecto en el proyecto.
- **Plantas de techo**: el forjado de encima, luminarias, instalaciones y vigas; sin mobiliario ni pavimentos.
- **Planos de referencia** (Estructura o Documentación → Plano ref., tecla Q): verdes, con nombre, en todas las plantas; los muros, líneas y cotas se fuerzan a ellos.
- **Tipografía**: IBM Plex Sans (libre) por defecto en textos, cotas, locales, etiquetas, cajetines y tablas, como contornos (igual en pantalla, PDF y DXF). La de trazo sigue en Normas gráficas.
- **Unidades**: metros por defecto (también centímetros y milímetros) en Vista → Unidades; se escribe en la unidad elegida o con sufijo (`270cm`).
- **Líneas finas / grosor real** en la barra inferior.

**Pendiente**
- Gráficos por categoría en secciones, alzados y 3D; sustituciones por elemento y por filtro; falsos techos como elementos.

**Qué debe probar Antonio**
1. Abre la demo. En el navegador, bajo Planta baja, abre «Planta baja — AD5»: muros blancos con solo la cámara, sin tramas, jardín en pastel. Compárala con «— albañilería», «— superficies» y «— techos».
2. En tu planta, sin nada seleccionado, Propiedades → «Visibilidad y gráficos…»: cambia el relleno de corte de los muros, la transparencia de la vegetación o apaga las tramas; luego «Plantilla» → AD5.
3. Clic derecho en una planta del navegador → «Planta de techos». Arrástrala a un plano.
4. Estructura → Plano ref. (Q): dos clics; dibuja un muro y comprueba que se fuerza a él.
5. Vista → Unidades: metros; escribe «2,70» en una cota temporal y en Propiedades. Prueba el botón de grosor real de la barra inferior.
6. Mira los textos y cotas con la letra nueva; si prefieres la de antes, Normas gráficas → Tipografía.

---

## 2026-10-22 (5) · Revisión de Antonio, bloque 1: Urbanismo

Directo a `main` (arreglos pequeños). v0.41.1. Sin cambios en el formato `.archisim` ni en el IFC. Antonio entregó su lista de feedback acumulado; queda repartida en siete bloques en `docs/HOJA_DE_RUTA.md` §7.

**Hecho**
- Al seleccionar un árbol (en planta o en 3D), cambiar su tipo abre la galería en su carpeta y solo con vegetación, personas y vehículos; un banco o una farola, solo con mobiliario urbano. Antes salía todo el mobiliario.
- **Vista previa de la calle** mientras se dibuja: calzada, aparcamiento, bordillos y aceras pintados con su ancho real.
- **Referencia del vial**: eje, borde izquierdo o borde derecho de las aceras, en la barra bajo las pestañas («Referencia», tres dibujos). Dibujando por el borde de la parcela, la calle queda hacia fuera.
- **Referencia de los muros** en la misma barra (cara exterior, eje, cara interior), además de en Propiedades.
- **Editar un vial después**: con el vial seleccionado, sus puntos del eje se arrastran; doble clic en el vial añade un punto; clic en un punto y Supr lo quita. La sección y los materiales ya se cambiaban en Propiedades.
- Con letra Grande, el buscador de la barra superior ya no tapa deshacer y rehacer.

**Qué debe probar Antonio**
1. Urbanismo → Vial. En la barra bajo las pestañas, «Referencia»: elige el primer dibujo (borde izquierdo) y dibuja de izquierda a derecha: la calle queda debajo de la línea, con sus bandas pintadas mientras mueves el ratón.
2. Selecciona la calle: arrastra un punto del eje; doble clic en medio del vial para añadir otro; clic en él y Supr.
3. Selecciona un árbol y pulsa su tipo en Propiedades: la galería abre en los árboles. Prueba también en la vista 3D.

---

## 2026-10-22 (4) · Letra grande y misiones de iniciación (I6)

Rama `bloque/iniciacion` (sobre `bloque/biblioteca-3d`), pull request para Antonio. v0.41. Sin cambios en el formato `.archisim` ni en el IFC. Descrito en `docs/INICIACION.md`. Con esto la interfaz por disciplinas (I1–I6) queda completa.

**Hecho**
- **Tamaño de letra** Normal, Grande (120 %) y Muy grande (140 %), en Vista → Tamaño de letra: crece toda la ventana a la vez (fichas, barra contextual, Propiedades, navegador, diálogos) sin que nada se corte.
- **Preferencias recordadas** en este ordenador: tamaño de letra, tema claro u oscuro y teclas de AutoCAD (antes se perdían al cerrar).
- **Misiones de iniciación**: la primera vez, una tarjeta ofrece empezarlas (y elegir el tamaño de letra); después, en Ayuda → Misiones de iniciación. Seis: tu primer muro, puertas y ventanas, tu primer forjado, míralo en 3D, tu primera planta y tu primer plano. Cada paso rodea en azul el control que hay que usar y se marca solo al hacerlo (también por otro camino: tecla, buscador). Saltar paso, dejar la misión, siguiente misión; las hechas quedan con ✓.
- Corregido de paso: con la ventana Plantas abierta y Propiedades mostrando la planta, los campos de nombre y cota de los dos sitios se confundían (mismo identificador interno).

**Pendiente**
- Más misiones (secciones y alzados, tipos y materiales, cotas, Concepto, trabajo en equipo) según lo que Antonio vea que cuesta encontrar.
- Recordar también la disposición de las paletas y la última carpeta.

**Qué debe probar Antonio**
1. Para ver la bienvenida como alguien nuevo, borra el fichero de preferencias (en Mac: `~/Library/Application Support/ArchiSim/preferencias.json`; en Windows: `%APPDATA%\ArchiSim\preferencias.json`) y abre ArchiSim. Elige «Grande» en la tarjeta y mira que todo crece; vuelve a «Normal» en Vista → Tamaño de letra.
2. Pulsa Empezar y haz la primera misión siguiendo los anillos azules; prueba en la segunda a pulsar la tecla P en vez de la ficha.
3. Cierra y vuelve a abrir: el tamaño y el tema oscuro (si lo pusiste) se mantienen y la bienvenida no vuelve a salir. En Ayuda → Misiones de iniciación, mira las ✓.
4. Dime qué otras misiones pondrías y si los textos se entienden a la primera.

---

## 2026-10-22 (3) · Biblioteca básica de modelos 3D (L3)

Rama `bloque/biblioteca-3d` (sobre `bloque/modelado`), pull request para Antonio. v0.40. Sin cambios en el formato `.archisim`. Descrito en `docs/BIBLIOTECA_3D.md`.

**Hecho**
- **El 3D de los muebles lo hace ArchiSim desde sus medidas**, como los árboles: sofás, sillas, mesas (con sus sillas), mesas de centro, camas con almohadas y edredón, mesitas con lámpara, armario, estantería con libros, mueble de TV, muebles de cocina con fregadero, grifo y placa, muebles altos, frigorífico, lavadora, inodoro y bidé (de pie y suspendidos), lavabo (pedestal, mueble, suspendido), bañera, duchas con mampara, personas (hombre, mujer, caminando) y coches (berlina, compacto, todoterreno). Nada descargado ni con licencia de nadie.
- Cada familia tiene en Propiedades un grupo **Modelo 3D**: el estilo y un material por pieza (tapicería, cojines, patas, encimera, cromados, vidrio…). Cambiar ancho, plazas o número de sillas rehace el modelo.
- Tres familias nuevas (Mesa de centro, Mesita de noche, Mueble TV), 19 tipos nuevos en la plantilla y diez materiales (Tela, Edredón, Cromado, Encimera…).
- IFC: cada tipo lleva su modelo una sola vez (mapa de representación con color por pieza) y los ejemplares lo comparten.
- Crate nuevo `archisim-props`. `archisim modelos out/` coloca los 41 objetos en filas y escribe proyecto, IFC, axonometría y planta.

**Pendiente**
- Más objetos (encastres, campana, luminarias, oficina, plantas de interior).
- Biblioteca ampliada descargable con modelos CC0 importados.
- Retocar proporciones de lo que Antonio vea raro.

**Qué debe probar Antonio**
1. `archisim modelos out/` y abre `out/modelos.archisim`; en 3D recorre las filas (salón, comedor, dormitorio, cocina, baño, personas y coches). Mira también `out/modelos-3d.svg`.
2. Selecciona el «Sofá de 3 plazas», en Propiedades cambia el ancho a 3000 y las plazas a 4: deben salir cuatro cojines. Cambia «Modelo 3D» a Clásico y luego a Nórdico.
3. En la «Mesa de comedor 160×90», sube las sillas a 8 y mira cómo se reparten.
4. Cambia el material «Tapicería» del sofá a otro de la lista y míralo en 3D.
5. Exporta el IFC y ábrelo en tu visor: cada mueble con sus colores.

---

## 2026-10-22 (2) · Formas de Concepto y materiales de visualización (M1–M3)

Rama `bloque/modelado` (sobre `bloque/equipo`), pull request para Antonio. Formato `.archisim` versión 26 (abre las anteriores tal cual). v0.39. Diseño en `docs/FORMAS.md`.

**Hecho**
- **Formas** (Concepto → Formas): esfera, cilindro, cono o tronco de cono, y **revolución** de un medio perfil dibujado abatido sobre la planta. Radios y altura en Propiedades.
- **Aristas achaflanadas o redondeadas** (Propiedades → Aristas) en esquinas, coronación y base de los volúmenes por contorno, y arriba y abajo en las formas redondas. No destructivas: siguen al volumen.
- **Unir, restar e intersecar** volúmenes (varios seleccionados → Operaciones con volúmenes), con cada cara conservando su material: el corte de un cilindro de hormigón en un bloque de ladrillo queda de hormigón. **Intersecar caras** dibuja aristas sueltas donde se cruzan.
- **Materiales de visualización**: cada material tiene un aspecto en 3D (color de superficie y textura: ladrillo, piedra, baldosa, madera, tablas, hormigón visto, enfoscado, césped, grava, agua, chapa) con el tamaño de su pieza. La vista 3D los dibuja en cada cara sin imágenes. Se pinta cara a cara con Pintar, también las caras de esferas, revoluciones y sólidos.
- La plantilla da su aspecto a los materiales que se ven y trae cuatro acabados nuevos: Ladrillo visto, Piedra, Tarima de madera y Césped.
- Los volúmenes se dibujan en planta por su huella real (con huecos). `archisim formas out/` junta todas las formas, operaciones y materiales en `formas.archisim`, con planta y axonometría.

**Pendiente**
- Texturas en las axonometrías de los planos, en los PDF y en el IFC.
- Editar un sólido ya operado (hoy, deshacer y repetir) y redondear sus aristas.
- Pintar zonas de una cara de volumen limitadas por aristas.

**Qué debe probar Antonio**
1. `archisim formas out/` y abrir `out/formas.archisim`. En 3D, mira el ladrillo del bloque, también en el redondeo de las esquinas; el corte del patio cilíndrico en gris hormigón; la esfera de piedra sobre la peana achaflanada; y el jarrón con la barriga de madera.
2. En un proyecto nuevo: Concepto → Formas → Cilindro, dos clics; en Propiedades → Aristas, «Redondeo», 300 mm, Arriba. Haz un bloque con Volumen que lo atraviese, selecciona los dos con Mayús y prueba Unir, Restar e Intersecar (y Deshacer entre medias).
3. Revolución: clic en un punto (el eje) y dibuja hacia la derecha y hacia arriba el medio perfil de una columna con basa y capitel; clic otra vez en el último punto.
4. Tipos y materiales → un material → Aspecto en 3D: cambia la textura y el tamaño de la pieza y míralo en 3D. Pinta una sola cara de un volumen con Pintar.

---

## 2026-10-22 · Trabajo en equipo (4.6)

Rama `bloque/equipo`, pull request para Antonio. v0.38. Sin cambios en el formato `.archisim` ni en el IFC. Diseño en `docs/EQUIPO.md`.

**Hecho**
- **Proyecto compartido en una carpeta** (Google Drive, Dropbox o un NAS; D20): Colaboración → **Compartir en equipo…** y → **Abrir proyecto de equipo…** (o doble clic en `equipo.asequipo`). Cada persona trabaja en su copia, también sin conexión, y solo escribe sus propios ficheros: Drive nunca tiene que mezclar dos versiones del mismo.
- **Publicar y Recibir** en la barra superior, con el número de elementos por publicar y de cambios por recibir. Los cambios se guardan elemento a elemento y se aplican en el mismo orden en todos los ordenadores (reloj lógico, no la hora de cada uno). Lo que ya no encaja (una puerta en un muro que otro borró) se deja fuera con un aviso, igual para todos.
- **Reservas por elemento y por zona** (D21): reservar la selección, dibujar una zona (dos esquinas) o la planta entera. Lo que se cambia sin que nadie lo tenga se reserva solo; lo que se dibuja nuevo es de quien lo dibuja. Lo que tiene otro no se deja cambiar («reservado por Ana: pídeselo»). Si dos reservan a la vez, se lo queda el primero.
- **Peticiones y mensajes**: «Pedir» en Propiedades cuando lo tiene otro; a él le llega el mensaje con «Liberar».
- **Presencia**: un círculo por persona con sus iniciales y su color en la barra superior (apagado si no está). En la planta, lo reservado se ve del color de su dueño y las zonas con su nombre. Cursor de los compañeros opcional y apagado (D22).
- **Ventana Equipo**: personas y su planta, publicar con nota, reservas, mensajes, historial y opciones. En Propiedades, de quién es cada elemento y quién lo cambió por última vez.
- **Copia de trabajo** en la carpeta (`trabajo/<nombre>.archisim`): Guardar la escribe, y el programa la guarda solo cada minuto y al cerrar; al volver a abrir, sigue lo no publicado. Si la misma persona lo tiene abierto en dos ordenadores, avisa.
- **Identificadores**: cada persona numera sus elementos nuevos en un bloque propio, así que dos personas dibujando a la vez nunca chocan. El `GlobalId` de cada elemento no cambia. Las copias de módulos se numeran por encima de todo lo usado.
- Crate nuevo `archisim-team`. `archisim equipo prueba out/` comparte la casa de la demo entre Antonio y Ana (reservas, una zona, dos publicaciones y una petición) y escribe `out/equipo/` y `equipo-recibido.archisim` e `.ifc`; `archisim equipo <carpeta>` dice quién está y qué ha hecho cada uno.

**Pendiente**
- Servidor propio para la presencia al momento (con Drive, unos segundos de retraso).
- Compactar `cambios/` (crece con cada publicación; solo guarda lo cambiado).
- Recibir solo sin pulsar; reservar tipos desde el diálogo de tipos (hoy se reservan al cambiarlos).
- Medir con modelos muy grandes: cada cambio compara el proyecto entero para saber qué se tocó.

**Qué debe probar Antonio**
1. En un solo ordenador: `archisim equipo prueba out/`, y en la aplicación Colaboración → Abrir proyecto de equipo… → `out/equipo/equipo.asequipo`, como «Antonio Fernández». Mira los círculos de Antonio y Ana arriba, los tres muros reservados de tu color, la zona «Jardín» de Ana en azul y su mensaje en la ventana Equipo (pulsa «Liberar»).
2. Intenta mover el muro del huerto de Ana: no debe dejarte, y debe decir que es suyo.
3. Con dos ordenadores (el PC y el MacBook) y una carpeta de Google Drive: comparte un proyecto desde uno y ábrelo desde el otro con otro nombre. Dibuja en los dos a la vez, publica en uno y mira cómo «Recibir» se ilumina en el otro a los pocos segundos.
4. Cierra sin publicar, vuelve a abrir: lo no publicado debe seguir ahí.

---

## 2026-10-21 (noche, 3) · Vegetación generada: vivero y plantaciones

Rama `bloque/vivero` (sobre `bloque/mallas`, #42), pull request para Antonio. Formato `.archisim` versión 25 (abre las anteriores tal cual). v0.37. Diseño en `docs/VEGETACION.md`.

**Hecho**
- **Los árboles crecen** (crate nuevo `archisim-flora`, sin dependencias, sin código de nadie): de una especie y una semilla salen el tronco o troncos (inclinados y retorcidos), las ramas por órdenes dentro de la forma de la copa, las matas de hojas, flores y frutos; en las palmeras, el estípite con anillos y las frondas pinnadas o en abanico; en gramíneas, pitas y yucas, sus hojas en roseta. La misma semilla da siempre la misma planta; cada planta del proyecto, la suya (sacada de su `GlobalId`: una copia es otra planta).
- **Familia de sistema «Vegetación»**: cada especie es un tipo con altura, ancho, tronco, fuste, porte (árbol, conífera, palmera, arbusto, mata, gramínea, roseta), forma de copa (11), troncos, inclinación, tortuosidad, ramas, ángulo, caída, follaje (9), densidad, matas, frondas, floración, fruto y sus colores. Cada planta, su semilla, su alto y ancho propios y su variación.
- **3D** en tres niveles de detalle (entera / ligera / muy ligera) según cuántas plantas tenga el proyecto; las hojas, redondeadas y sin aristas entre sus caras. **IFC**: cada planta con su malla (`IfcTriangulatedFaceSet` con colores) y sus valores, que vuelven idénticos al importar.
- **Planta** en 13 estilos sacados de la propia planta (círculo, contorno, dentado, nube, a mano, ramas, hojas, ramas y hojas, follaje, punteado, radial, frondas, acuarela), en líneas, transparente, rellena o solo color, con flores y frutos de su color; se simplifica sola a escalas pequeñas.
- **Biblioteca**: 64 especies integradas (pino piñonero, olivo, acebuche, encina, alcornoque, eucalipto, castaño, jacaranda, ciprés, naranjo, almez, palmeras, romero, lentisco, retamas, almajo, salicornia… y de clima templado y cálido), en la galería de Vegetación (Entorno › su grupo). Vegetación empieza ahora con un olivo.
- **Vivero** (Urbanismo, o «Vivero…» en una planta): especies del proyecto, todos sus parámetros con deslizadores, la planta en 3D y en planta técnica y de presentación al momento, «🎲 Otro ejemplar», variación, duplicar especie y traer de la biblioteca.
- **Plantación** (Urbanismo, tecla J): por clics, Spline o Elegir línea; a lo largo de la línea o dentro del contorno; número de plantas, especies mezcladas, variación de tamaño y de forma, irregularidad y azar. Se ven las plantas antes de plantar; luego, la plantación se cambia en Propiedades y sus plantas se rehacen; moverla, copiarla o borrarla lleva sus plantas. Su línea se ve verde discontinua en pantalla (no se imprime).
- **Tirador** en el borde de la copa de una planta seleccionada: su ancho; con Ctrl, alto y ancho en proporción. En sus Propiedades, «🎲 Otra planta».
- La demo tiene olivo, encina, almendro en flor, palmera datilera, romero, lavanda y una hilera de 8 cipreses (plantación). `archisim vivero out/` planta todas las especies (y un paseo y un arriate) en `vivero.archisim`, `vivero.ifc` y plantas 1:200 de presentación y técnica.

**Pendiente**
- Tiradores en 3D (alto y ancho arrastrando en la vista 3D).
- En secciones y alzados, las palmeras salen como trazos sueltos y las copas sin contorno.
- Hojas con textura (M3): hoy las matas son cuerpos facetados de color, redondeados al sombrear.
- Setos como masa continua en planta; estaciones (caducas en invierno, otoño).
- Una planta movida a mano dentro de una plantación vuelve a su sitio al cambiar la plantación.
- Las medidas y colores de las 64 especies son una propuesta: Antonio las corrige en el Vivero.

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- demo out/` y `cargo run --release -p archisim-app -- out/demo.archisim`: en la planta, la hilera de cipreses, el olivo, la encina, el almendro en flor y la palmera; F3 para verlos en 3D.
2. Urbanismo → **Vivero**: elige el Olivo y mueve **Tortuosidad**, **Inclinación**, **Forma de la copa** y **Densidad**: el 3D y las dos plantas cambian al momento, y también los olivos del proyecto. Pulsa **🎲 Otro ejemplar** varias veces. Trae de la biblioteca el **Pino piñonero** y la **Palmera canaria**.
3. Urbanismo → **Vegetación**: abre la galería (Entorno › Árboles mediterráneos, Palmeras, Arbustos…) y coloca varias especies. Selecciona una: arrastra el **tirador** del borde de la copa (con Ctrl, también crece en altura) y pulsa **🎲 Otra planta**.
4. Urbanismo → **Plantación**: tres clics en curva y doble clic (o clic derecho): se plantan 8 olivos. En Propiedades, cambia el **Número de plantas**, la **Irregularidad**, la **Variación de tamaño** y pulsa **🎲 Otro**. Elige otra especie en la galería con **Mayús** para mezclarla.
5. Plantación con **Distribución: Dentro del contorno** y cuatro clics: un bosquete. Y otra con el método **Spline** de la barra de arriba.
6. Propiedades de una planta → «Este ejemplar» y «Dibujo»: prueba los estilos (nube, follaje, ramas, punteado, acuarela) y los colores; y en la vista, Presentación → Bosque.
7. Exporta el IFC y ábrelo en ArchiCAD o Revit: cada árbol con su forma y sus colores (`IfcGeographicElement`).
8. `cargo run -p archisim-cli -- vivero out/` y abre `out/vivero-presentacion.svg`: todas las especies, para corregir medidas y colores.

---

## 2026-10-21 (noche, 2) · Modelos 3D (L1–L2), vértices y árboles con su copa

Rama `bloque/mallas` (sobre `main` con #41), pull request para Antonio. Formato `.archisim` versión 24 (abre las anteriores tal cual). v0.36.

**Hecho**
- **Árboles con su copa por defecto**: los árboles de la biblioteca se dibujan con su copa (forma, relleno, opacidad, color) en cualquier vista, también en las técnicas, así que lo que se cambia se ve enseguida. En el tipo, «Dibujo en planta»: presentación (por defecto), según el estilo o técnico; en cada árbol, «del tipo» o uno propio.
- **Vértices como en ArchiCAD**: con una línea, polilínea, relleno o forjado seleccionado, **doble clic en una arista** añade un vértice allí, que se arrastra como cualquier otro. Un **clic en un vértice** lo elige (se ve con un círculo azul) y **Supr** quita solo ese vértice, no el elemento. En arcos, el vértice parte el arco en dos de la misma circunferencia.
- **Importar modelos 3D** (L1): Archivo → **Importar modelo 3D (OBJ, glTF, DAE)…**, o soltar el fichero en la ventana. Lee:
  - **COLLADA (.dae)**, lo que exporta SketchUp (también el gratuito): componentes, pulgadas y eje Z;
  - **OBJ** con su **MTL** y texturas;
  - **glTF** y **GLB** (Blender, catálogos).
  El diálogo dice medidas, caras y materiales, y pide nombre, qué es (mobiliario, cocina, sanitarios, vegetación, mobiliario urbano, personas, vehículos), unidades y eje vertical. Pasa a ser un **tipo de objeto**: su 3D es el del modelo con sus materiales (uno del proyecto por cada uno) y los colores de sus texturas; su planta, el **contorno visto desde arriba**; la altura del tipo lo escala entero. Los muebles se colocan por el centro de su espalda; árboles, personas y mobiliario urbano, por el centro de su base.
- **Niveles de detalle** (L2): cada modelo guarda tres versiones (el modelo, unas 4.000 caras y unas 600). Con muchos modelos en el proyecto (más de 400.000 caras), todas las vistas toman la más ligera que cabe, para que un plan con cientos de árboles siga yendo fluido. En Propiedades → «Modelo 3D»: fichero, caras de cada versión y la que se está viendo.
- **IFC**: el modelo va una sola vez en el tipo (`IfcRepresentationMap` con un `IfcTriangulatedFaceSet` por material, con su color y el de cada cara) y cada objeto lo coloca; con la clase de lo que es (`IfcFurniture`, `IfcGeographicElement` VEGETATION, `IfcVehicle`…). Valida en IFC 4.3 e IFC4.
- **Biblioteca**: los `.obj`, `.gltf`, `.glb` y `.dae` de la carpeta de la biblioteca salen en la galería de objetos (por la carpeta en la que están: «Vegetación», «Cocina»…) y se cargan al elegirlos. «Guardar en la biblioteca» de un tipo con modelo lo guarda como `.glb` en `Modelos 3D/<qué es>/`, que también abre cualquier otro programa.
- La demo lleva un árbol importado de un fichero de SketchUp de prueba (junto a la entrada) y sale en la planta, el 3D, la lámina A-03 y el IFC.

**Pendiente**
- Las texturas se ven como colores en los vértices (en 3D no hay todavía texturas de verdad: va con M3).
- Un modelo como volumen de Concepto (para encajes de SketchUp) no está aún.
- Al reimportar el IFC, un objeto con modelo 3D vuelve con la caja de su familia (el modelo no viaja de vuelta).
- Los modelos dentro de módulos (I5) no se copian.
- La carpeta de la biblioteca con muchos modelos pesados tarda la primera vez que se abre la galería (luego se recuerdan).
- El `.skp` de SketchUp no se puede leer (formato cerrado): hay que exportar a DAE.

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- demo out/` y `cargo run --release -p archisim-app -- out/demo.archisim`.
2. En la planta, los árboles se ven con su copa aunque la vista sea técnica. Seleccione uno y cambie «Copa en presentación» del tipo: se ve al momento. Pruebe «Dibujo en planta: según el estilo» y cambie el estilo de la vista.
3. Vista 3D (F3): delante de la entrada está el árbol importado de SketchUp (copa redonda y tronco).
4. Exporte desde SketchUp un árbol, una silla y un coche como **COLLADA (.dae)** (Archivo → Exportar → Modelo 3D) y llévelos a ArchiSim con Archivo → Importar modelo 3D. Mire medidas, unidades y eje en el diálogo, impórtelos y colóquelos. Mire el 3D, la planta (técnica y en estilo Bosque) y Propiedades → «Modelo 3D». Si tiene modelos en OBJ o glTF de catálogos, pruébelos también.
5. Ponga algunos de esos ficheros en la carpeta de la biblioteca, dentro de una carpeta «Vegetación» o «Cocina», y abra la galería de Objetos o de Vegetación: deben salir con su planta.
6. Exporte el IFC y ábralo en otro visor: los modelos deben salir con sus colores.
7. Dibuje un relleno rectangular, selecciónelo, haga **doble clic en una arista**: arrastre el vértice nuevo. Haga clic en ese vértice y pulse **Supr**: vuelve el rectángulo. Pruebe lo mismo con una polilínea y con un forjado.

---

## 2026-10-21 (noche) · Vegetación, mobiliario urbano y rellenos

Rama `bloque/vegetacion` (sobre `main` con #39 y #40), pull request para Antonio. Formato `.archisim` versión 23 (abre las anteriores tal cual).

**Hecho**
- **Vegetación** (Urbanismo) abre directamente los árboles, sin pasar por los muebles; la galería solo enseña Entorno, Gente y Vehículos, y sus miniaturas dibujan cada copa como en presentación, así que se distingue cada especie a simple vista.
- **Mobiliario urbano** (Urbanismo, herramienta nueva): farola de báculo, farola de vial, baliza de jardín, buzón, papelera, bolardo, fuente de beber, aparcabicis, contenedor de residuos, señal de tráfico, jardinera, alcorque y banco; cada uno con planta técnica (1:50) y de presentación (la farola, con su círculo de luz). IFC: `IfcFurniture`.
- **Dibujo de cada árbol**: en el tipo, «Copa en presentación» con siete formas (lóbulos, círculo, acuarela, ramas, follaje, palmera, conífera), relleno (transparente, rellena, contorno) y opacidad. En el **propio árbol** (Propiedades → «Este objeto»): «Dibujo en planta» según el estilo, siempre técnico o siempre de presentación; y forma, relleno, opacidad y color propios. Así se controla el dibujo árbol a árbol sin depender del estilo de la vista.
- **Biblioteca ampliada**: 83 tipos (38 árboles —plátano, encina, alcornoque, olivo, jacaranda, ciprés, palmera datilera…—, 14 arbustos y setos, y farolas, personas y vehículos variados) con `GlobalId` fijos. Biblioteca → «Instalar la biblioteca ampliada» los copia a la carpeta de la biblioteca, en `Ampliada/`; desde ese momento salen en las galerías de Vegetación y Mobiliario urbano y se cargan al elegirlos. También `archisim biblioteca --ampliada [carpeta]`, y en el repositorio en `biblioteca-ampliada/`.
- **Rellenos directos**: el segmento **Relleno** de la barra inferior tiene las mismas variantes que Línea: rectángulo, polígono, spline, polígono regular, círculo y elipse (órdenes RELLRECT, RELLPOLIG, RELLSPLINE, RELLREGULAR, RELLCIRC, RELLELIPSE), y «Por recinto o contorno» (SB) como antes. Se dibuja y queda relleno, sin contorno previo.
- **Trama a la vista**: al elegir la trama (barra inferior, propiedades del sombreado y pavimento de los locales) se ve su dibujo junto al nombre, y al pulsar, una cuadrícula con todas, técnicas y de presentación.
- **Opacidad del relleno**: deslizador de 5 a 100 % en la barra inferior y en las propiedades del sombreado; sale en pantalla, SVG y PDF.

**Pendiente**
- Los árboles nuevos son recetas (planta y 3D sencillo de cajas); los modelos 3D de malla bonitos llegan con L1–L2 (importar glTF/OBJ y niveles de detalle).
- En el DXF los rellenos semitransparentes no salen (el DXF no tiene transparencia de sombreado de forma fiable): solo su contorno.
- El deslizador de opacidad en Propiedades es corto (la paleta es estrecha); el número se puede teclear.
- Las especies y tamaños de la biblioteca ampliada son una propuesta: Antonio puede corregir nombres, diámetros y colores.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim` (antes, `cargo run -p archisim-cli -- demo out/`).
2. Urbanismo → **Vegetación**: debe salir directamente un árbol, y al pulsar su nombre, la galería de árboles con cada copa dibujada distinta. Coloque un par.
3. Seleccione un árbol → Propiedades → **Este objeto** → «Dibujo en planta: presentación»: ese árbol se dibuja relleno aunque la vista sea técnica. Pruebe forma (acuarela, palmera…), opacidad y color propio. Más abajo, en el tipo, «Copa en presentación» cambia todos los de ese tipo.
4. Urbanismo → **Mobiliario urbano**: farolas, bancos, papeleras, bolardos… Póngalos junto al vial y mírelos también en un estilo de presentación (Propiedades de la vista → Presentación → Bosque).
5. Vista → Biblioteca… → **Instalar la biblioteca ampliada**; vuelva a Vegetación: en la galería aparecen las especies nuevas (encina, plátano, jacaranda…). Elija una y colóquela.
6. Barra inferior → flecha de **Relleno** → Trama: elija «Tarima» viendo la cuadrícula, baje la opacidad a 40 % y pulse **Rectángulo**; dos clics en la planta y queda el relleno hecho. Pruebe Círculo y Polígono.
7. Seleccione el relleno: en Propiedades → Sombreado se ve la trama con su dibujo y la opacidad; cámbielas.
8. Exporte la planta a PDF y mire que el relleno semitransparente y los árboles salen igual que en pantalla.

---

## 2026-10-21 (tarde) · Bloque P: presentación (P1–P4)

Rama `bloque/presentacion` (sobre `bloque/revision-r`), pull request #40 para Antonio. Formato `.archisim` versión 22 (abre las anteriores tal cual).

**Hecho**
- **P1, estilos de presentación** (Vista → Estilos de presentación…, o Propiedades de la vista → Presentación). Cada estilo tiene:
  - papel de color;
  - paleta de tonos de oscuro a claro (cada color del dibujo pasa al tono de su claridad; sin paleta, los colores propios);
  - muros y pilares cortados macizados en un color;
  - grueso de las líneas;
  - sombras.
  - De partida: **AD5** (líneas finas negras, muros negros, colores propios), **Terracota**, **Bosque**, **Azul** y **Monocromo**; «Estilos de partida» los añade a proyectos antiguos. Biblioteca del estudio: «Guardar / Cargar de la biblioteca» (`Estilos.aspres`).
  - **Tramas nuevas** en sombreados y suelos: adoquín, losa, piedra irregular (cada piedra distinta), tarima, veta de madera, grava punteada, césped en franjas, césped punteado y lámina de agua.
  - **Pavimento en planta** de cada local (Propiedades del local). Los sombreados 2D se dibujan debajo de muros, objetos y árboles.
- **P2, vegetación y figuras**: en las vistas con estilo, los árboles se dibujan como copas de lóbulos irregulares, cada uno distinto, transparentes, rellenas o solo contorno (tipo → «Copa en presentación») y del color de su especie. También arbustos, setos, personas y coches rellenos. Especies nuevas en la biblioteca: árbol en flor, otoñal y pino. El PDF dibuja las transparencias.
- **P3, sombras**: el sol del proyecto (Propiedades del proyecto, sin nada seleccionado: «Sol: día» y «Sol: hora solar»), desde la latitud de la georreferencia y el norte. Los estilos con sombras las dibujan sobre el suelo de la planta (no dentro de los forjados) y sobre el terreno de las axonometrías de los planos. Las curvas de nivel ya estaban y toman la paleta.
- **P4, láminas**: **+ Plano de presentación** en el Navegador (Planos) hace una lámina A3 de la planta activa:
  - título del proyecto con emplazamiento, fase y fecha;
  - la planta, la vista 3D y una sección a las escalas que caben;
  - el cuadro de superficies útiles;
  - el recorrido solar con el norte (solsticios, equinoccio, horas y el sol de las sombras);
  - todo en el estilo de la vista. Cada plano puede tener su propio estilo (Propiedades del plano → Presentación: papel, cajetín, tablas y textos). **Exportar plano → PNG** (200 ppp).
- La demo tiene jardín (césped, piscina, grava, árbol en flor y pino), suelos de tarima y gres, y la lámina **A-03 Presentación** en estilo Bosque, también en `out/demo-plano-a-03.png`.

**Pendiente**
- En el DXF no hay transparencias: las sombras no salen y las copas solo con su contorno.
- La paleta cambia todos los colores por su claridad (el agua pasa al tono de su claridad, no queda azul); si hace falta, se puede añadir que ciertos colores se respeten.
- Las sombras de los árboles salen escalonadas (su 3D son cajas), y solo caen sobre el suelo, no sobre fachadas ni cubiertas. Mejorará con la librería 3D (L1–L3).
- Secciones con fondo de vegetación y diagramas de concurso más elaborados, si Antonio los quiere.

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- demo out/`: abre `out/demo-planos.pdf` (tercera hoja) y `out/demo-plano-a-03.png`.
2. `cargo run --release -p archisim-app -- out/demo.archisim`. Con la planta baja y nada seleccionado, en Propiedades → **Presentación → Estilo** elige AD5, Terracota o Bosque: muros macizados, copas de colores y sombras.
3. En las mismas propiedades del proyecto, cambia **Sol: día** (21/12) y **Sol: hora solar** (16:00): las sombras se alargan y giran.
4. **Vista → Estilos de presentación…**: crea uno, cámbiale papel, tonos, macizado, sombras y grueso; **Usar en la vista activa**.
5. Selecciona un árbol y, en su tipo, «Copa en presentación»: transparente, rellena o contorno.
6. Selecciona un local y, en **Pavimento en planta**, prueba Tarima, Piedra irregular o Losa.
7. Navegador → Planos → **+ Plano de presentación**; después Archivo → Exportar plano en **PNG**.

---

## 2026-10-21 (tarde) · Bloque R, segunda vuelta (R17–R21)

Misma rama `bloque/revision-r` y mismo pull request (#39). El formato sigue en la versión 21 (aún no estaba en `main`): las caras pintadas guardan ahora el elemento y la cara, y hay zonas pintadas y aristas con altura por punto.

**Hecho**
- **R17**: la **Spline** de la Línea (dibujo 2D) curva como la de Arista: el mismo trazado, que pasa por los puntos con curvas suaves.
- **R18, Pintar**: la pintura se ve siempre con su color (antes la atenuación de la disciplina la apagaba, y por eso apenas cambiaba). En Propiedades de Pintar hay ahora **Pintar / Quitar pintura**: quitar deja a la vista el material del elemento. En planta se pinta el lado del muro donde se pincha; en 3D, la cara que se ve.
- **R19**: en un volumen se pinta **solo la cara** pinchada (la de arriba, la de abajo o un lado). Para el volumen entero, su material en Propiedades.
- **R20, aristas en fachada**: en 3D, Arista se apoya en las caras: con **Mayús** el segundo punto sube en vertical. Una arista dibujada de abajo arriba en una fachada la divide, y **Pintar** pinta solo la zona entre esas aristas (y los bordes del muro). Así se pinta una fachada con dos o más materiales.
- **R21, vista previa en 3D**: antes del clic se ve, transparente y con sus colores, lo que se va a hacer: muro (con sus capas y uniones), puerta y ventana en su muro, pilar, viga, forjado y objeto.

**Pendiente**
- Las zonas pintadas son por cara de muro (no siguen a una arista que cruce dos muros) y las aristas inclinadas no dividen zonas (solo las que van por la cara).
- La vista previa en 3D se dibuja por encima de todo (se ve también si queda detrás de otro elemento).
- Bloque P (presentación), siguiente en su propia rama.

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- demo out/` y `cargo run --release -p archisim-app -- out/demo.archisim`.
2. **Línea** de la barra inferior → **Spline**, cuatro clics e Intro: la curva es como la de Arista.
3. **F3**, **Concepto → Pintar** con Ladrillo perforado: clic en la fachada sur. Cambia a ladrillo solo esa cara. En Propiedades, **Quitar pintura** y clic en la misma cara: vuelve el material del muro.
4. Dibuja un volumen (Arista, Rectángulo, y Empujar) y píntale un lado: solo ese lado cambia.
5. En 3D, **Arista**: clic abajo en la fachada, **Mayús** y clic arriba, Intro. **Pintar** con Piedra natural a un lado de la arista: solo esa zona.
6. En 3D, **Muro**: un clic y mueve el ratón: el muro se ve antes del segundo clic. **Ventana**: pasa el ratón por un muro y se ve dónde queda.

---

## 2026-10-21 (mediodía) · Bloque R: la revisión de Antonio (R12–R16)

Rama `bloque/revision-r` (pull request para Antonio). Formato `.archisim` versión 21 (abre las anteriores tal cual).

**Hecho**
- **R12, Arista**: la Línea de Concepto se llama ahora **Arista** y es una línea del modelo, no del dibujo:
  - abierta (Intro, doble clic o clic derecho), queda como arista suelta, dibujada en planta con un punto en cada extremo y en 3D como línea;
  - al cerrar el contorno en su primer punto, se hace una cara;
  - si cierra un contorno con otras aristas que ya están, también se hace la cara, y esas aristas desaparecen dentro de ella (como en SketchUp);
  - se selecciona, mueve, copia, gira y borra como lo demás, y en Propiedades tiene su altura y su longitud.
- **R13**: fuera las fichas Rectángulo y Círculo de Concepto. Son métodos de Arista en la barra superior, y sus huecos quedan libres.
- **R14, la ventana 3D**: las herramientas funcionan también ahí (al pasar de la planta al 3D, la herramienta sigue puesta):
  - el cursor cae sobre lo que hay debajo (la cara de un muro, un volumen, el terreno) o, si no hay nada, sobre el plano de la planta activa;
  - fuerza a las esquinas y puntos medios de las aristas del elemento bajo el cursor, y a los mismos puntos que en planta;
  - se dibujan muros, forjados, locales, volúmenes y aristas, y se colocan pilares, objetos, puertas, ventanas y aparatos, con las mismas teclas (Intro, Esc, longitudes escritas, Espacio para girar);
  - **Empujar**: clic en la cara y sube o baja el ratón (o escribe la altura); se ve el volumen creciendo con su altura;
  - **Pintar**: clic en la cara de un muro y se pinta ese lado (exterior o interior) con el material elegido; también en planta, por el lado del muro donde se pincha; en un volumen, el volumen entero;
  - arrastrar sigue girando la cámara.
- **R15**: las órdenes de dibujo de la barra inferior (Línea, Relleno, Texto, Cota) muestran sus variantes en la barra superior mientras se dibuja (Línea, Polilínea, **Spline**, Rectángulo, Polígono, Arco, Círculo, Elipse), y después el paso de la orden. Con dibujo 2D seleccionado, la barra Modificar de siempre (copiar, mover, desfase, recortar…).
- **R16, Spline**:
  - abierto por defecto en todas las herramientas, y se cierra con un clic en su primer punto;
  - en Concepto ya no sale un círculo ni hace falta pasar por Camino;
  - orden nueva **Spline** (SPL) en el dibujo 2D: una polilínea de arcos que pasa por los puntos (C para cerrarla).
- Al borrar una planta se borran también las cimentaciones, módulos, volúmenes, aristas, parcelas, viales e instalaciones que había en ella (antes se quedaban huérfanos).

**Pendiente**
- En 3D, los objetos se colocan siempre sobre la planta (no encima de una mesa o de otro forjado). Las aristas no se pueden seleccionar en 3D (sí en planta).
- Pintar solo pinta caras de muros y volúmenes enteros; no forjados, cubiertas ni objetos. La pintura no va al IFC: es para ver y presentar.
- Las previsualizaciones en 3D son la línea de lo que se dibuja; la del muro con su grosor solo se ve en planta.

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- demo out/` y `cargo run --release -p archisim-app -- out/demo.archisim`.
2. **Concepto → Arista**: tres clics en planta e Intro (queda una arista abierta); después, desde su último punto, dos clics más hasta su primer punto e Intro: se hace la cara.
3. **F3** (3D) con **Arista** puesta, método **Rectángulo**: dos clics sobre el terreno. **Empujar**: clic en la cara, sube el ratón y clic (o escribe 9000 e Intro).
4. En 3D, **Arquitectura → Muro**: dos clics en el suelo. **Puerta**: clic en ese muro.
5. **Concepto → Pintar**, elige en Propiedades un material (Ladrillo) y, en 3D, clic en la cara de un muro: solo ese lado cambia de color.
6. **Línea** de la barra inferior: arriba salen Polilínea, Spline, Rectángulo…; elige **Spline**, cuatro clics e Intro.

---

## 2026-10-21 (mañana) · Unión de los siete bloques y revisión de Antonio

Unidos a `main`, por orden, los pull requests #32 a #38 (I3, ejes y cimentación, módulos, concepto, urbanismo, métodos e instalaciones), todos en verde. Antonio los ha probado: funcionan, con cinco correcciones (R12–R16 en `docs/HOJA_DE_RUTA.md` §6.1): línea de Concepto como arista, fuera las fichas Rectángulo y Círculo de Concepto, herramientas en la ventana 3D, barra contextual para el dibujo 2D de la barra inferior y Spline abierto por defecto (también en el dibujo 2D).

Decididas D23 (librería 3D: modelos de uso libre, básica integrada y ampliada como descarga, varios modelos por objeto) y D24 (estilos de presentación, con láminas de AD5 y de otros estudios como referencia). Bloques nuevos apuntados en §6: P1–P4 (presentación), L1–L3 (librería 3D e importar glTF/OBJ/Collada de SketchUp) y M1–M3 (modelado de formas). Las láminas de referencia no se suben al repositorio (son proyectos reales y trabajos de otros).

**Siguiente**: bloque R (R12–R16), en su rama y pull request.

---

## 2026-10-21 (madrugada) · Instalaciones

Rama `bloque/instalaciones` (sale de la de Spline y Elegir línea; pull request para Antonio). Formato `.archisim` versión 20 (abre las anteriores tal cual, sin instalaciones).

**Hecho** (las fichas de Instalaciones dejan de estar apagadas)
- **Tubería** (tecla H) y **Conducto** (tecla D): clic en cada punto del recorrido; doble clic, Intro o clic derecho terminan. En Propiedades, el **sistema** (agua fría, agua caliente, saneamiento, calefacción; impulsión, retorno, extracción de aire), el **diámetro** o el **ancho y alto** del conducto y la **altura del eje** sobre la planta. Valen Spline, Elegir línea y los campos L y ∠.
- **Aparato**, **Iluminación**, **Enchufe** e **Interruptor**: un clic los coloca, cada uno a su altura habitual (luminaria a 2,60 m, enchufe a 0,30, interruptor a 1,10, equipo a 1,20), que se cambia en Propiedades; Espacio los gira 90°.
- **En planta**: cada sistema con su color (fría azul, caliente roja, saneamiento marrón…); las tuberías gruesas y los conductos, con sus dos caras; los conductos, a trazos. El sistema y el tamaño se rotulan a lo largo del tramo más largo, sin pisar otros rótulos, otras tuberías ni muros. Símbolos: luminaria (círculo con aspa), enchufe, interruptor y equipo (caja con aspa).
- **En 3D**, su volumen con el color del sistema; en Mediciones (y BC3), un capítulo **Instalaciones**: metros por sistema y tamaño, y unidades por aparato.
- Se seleccionan, mueven, copian, giran, cambian de planta y borran como lo demás; son de la disciplina Instalaciones (con ella activa, el resto se ve en gris).
- **IFC**: cada tramo es un `IfcPipeSegment` o `IfcDuctSegment` con su perfil circular o rectangular; los aparatos, `IfcLightFixture`, `IfcOutlet`, `IfcSwitchingDevice` e `IfcUnitaryEquipment`. Todo va en el `IfcDistributionSystem` de su sistema (agua fría, agua caliente, saneamiento, calefacción, ventilación…, más «Alumbrado» y «Fuerza»), que sirve al edificio. En IFC4, las mismas clases. Se lee de vuelta al importar.
- La **demo** lleva agua fría, caliente y saneamiento desde la caldera hasta la cocina, la extracción de la campana, una luminaria por zona, enchufes y un interruptor.

**Pendiente**
- Sin uniones (codos, tes) ni accesorios: cada tramo es recto y se tocan en sus extremos. Sin pendientes en el saneamiento, sin cálculo de caudales ni secciones.
- Los aparatos son cajas con su clase IFC; aún no hay familias de aparatos (sanitarios conectados, radiadores, rejillas y difusores).
- En sección y alzado no se dibujan todavía.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim` (antes `cargo run -p archisim-cli -- demo out/`). Disciplina **Instalaciones** (la barra de la izquierda): las tuberías de colores a lo largo del muro este y norte de la cocina, con su rótulo; las luminarias en cada zona.
2. **Tubería**: clic, clic, clic e Intro. En Propiedades cambia el sistema a **Agua caliente** y el diámetro a 20: cambia el color y el rótulo.
3. **Conducto** → sistema **Impulsión**, 400 × 250, altura 2700: dibújalo por el pasillo; se ve a trazos.
4. **Iluminación**: clic en el centro de un local; **Enchufe**: Espacio para girarlo y clic junto a un muro.
5. **F3** (3D) → Caja de sección activa → **Planta activa** y baja **Z máx.** a 2800: las tuberías y las luminarias dentro de la casa.
6. **Exportar IFC** y ábrelo en tu visor: las tuberías como segmentos de su sistema (en BIMcollab o Solibri, en el árbol de sistemas).
7. Pestaña **Mediciones**: el capítulo 09 Instalaciones con los metros de cada tubería.

---

## 2026-10-20 (noche, 7) · Spline, Elegir línea y campos de longitud y ángulo

Rama `bloque/metodos` (sale de la de Urbanismo; pull request para Antonio). Sin cambios de formato ni de IFC.

**Hecho** (los dos métodos que faltaban en la barra contextual, y sus campos)
- **Spline**: con Muro, Forjado (también sus huecos), Local, Barandilla, Vial, Parcela y los volúmenes de Concepto, los clics son los puntos de una **curva libre** que pasa por ellos (se ve mientras se dibuja). Doble clic, Intro o clic derecho terminan; en un contorno, también un clic en el primer punto. Los **muros** salen como **muros curvos** de verdad (un arco entre cada dos puntos, con su IFC exacto), no como tramitos rectos; los contornos, como polígonos finos.
- **Elegir línea**: clic en una **línea, polilínea, arco o círculo del dibujo 2D** (también lo que viene de un **DXF** importado) y la herramienta lo sigue: muros con sus arcos, forjados, locales, parcelas, cubiertas y volúmenes sobre una línea cerrada; barandillas, viales y bandas de Seguir a lo largo; vigas, muros cortina, zapatas corridas o vigas de atado y ejes, uno por cada tramo recto.
- **Campos L y ∠** en la barra contextual mientras se dibuja: enseñan la longitud y el ángulo desde el último punto hasta el cursor; escribe una longitud (mm, o 1,2m · 120cm) o un ángulo (grados) y **Intro** pone el punto ahí, con cualquier herramienta de dibujo.
- La pastilla de abajo explica cada método mientras está en uso; Esc quita el último punto de la curva o vuelve al método de antes.

**Pendiente**
- Elegir línea no toma aún aristas de otros elementos (el borde de un forjado o la cara de un muro); solo el dibujo 2D.
- Los terrenos, las escaleras y las secciones no tienen Spline.

**Qué debe probar Antonio**
1. Herramienta **Muro** → en la barra contextual, **Spline**. Haz tres o cuatro clics haciendo una ola y Intro: muros curvos. Míralos en 3D.
2. **Forjado** → Spline: cuatro clics y clic en el primero: un forjado de bordes redondeados.
3. Importa un DXF con una polilínea cerrada (o dibújala con Línea → Polilínea) y, con **Local** → **Elegir línea**, pincha en ella: el local con ese contorno.
4. Con **Muro**, haz el primer clic; en el campo **L** escribe 4500 e Intro; en **∠** escribe 90 e Intro: el siguiente tramo va recto hacia arriba.

---

## 2026-10-20 (noche, 6) · Urbanismo: parcela, vial y forma

Rama `bloque/urbanismo` (sale de la de Concepto; pull request para Antonio). Formato `.archisim` **versión 19**: parcelas y viales. Los proyectos anteriores se abren igual.

**Hecho**
- **Parcela** (Urbanismo → Parcela, tecla **Y**): la linde por sus esquinas (o rectángulo, en la barra contextual), con su **retranqueo** (3 m por defecto). En planta, la linde en trazo y dos puntos, el retranqueo discontinuo dentro y, en el centro, nombre, superficie y referencia catastral. En Propiedades: nombre, referencia catastral, retranqueo, superficie, perímetro, área edificable y la edificabilidad de las masas que tiene encima.
- **Las masas toman la superficie de las parcelas**: sin escribirla a mano, la edificabilidad y la ocupación salen de las parcelas dibujadas. Propiedades de la masa dice si queda **dentro del retranqueo** o se sale.
- **Vial** (tecla **W**): el eje por puntos (doble clic o Enter para terminar) con una **sección tipo** en Propiedades: calzada (6 m), aparcamiento (2,20 m a cada lado; 0 para quitarlo), bordillo y acera; altura del bordillo, firme y rasante; materiales de calzada, bordillo y acera. En planta: calzada y aparcamiento con sus plazas cada 2,50 m, bordillos, aceras y el eje; en 3D, la calzada con su firme y las aceras subidas sobre el bordillo. Propiedades mide la longitud y los m² de calzada, aparcamiento y acera.
- **Forma** (ya en la entrega anterior): volúmenes del entorno con la herramienta Volumen.
- **IFC**: cada parcela es un `IfcSite` dentro del emplazamiento con su linde, la referencia catastral (`LandTitleNumber`) y su superficie; cada vial, en IFC 4.3, un `IfcRoad` con `IfcPavement` (calzada, aparcamiento y aceras) e `IfcKerb`; en IFC4 (que no tiene esas clases) van como objetos genéricos en el emplazamiento. Las parcelas y los viales se leen de vuelta al importar (las parcelas, de cualquier programa).
- La urbanización de la demo trae dos parcelas con su referencia catastral y la «Calle de la Huerta» entre ellas.

**Pendiente**
- Los viales no tienen aún curvas ni cruces (cada tramo es recto y los encuentros se solapan) ni pendiente longitudinal.
- La parcela no sale todavía en las mediciones ni en un capítulo «Urbanización» del BC3; tampoco los viales.
- Zonas verdes y pavimentos exteriores por contorno, mobiliario urbano.

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- demo out/` y abre `out/demo-masterplan.archisim`: dos parcelas (A y B) con su linde, retranqueo y referencia, y la calle entre ellas.
2. Pincha la masa «Bloque de viviendas»: en Propiedades, la edificabilidad sale ahora de las parcelas y dice si está dentro del retranqueo.
3. Pulsa **Y** y dibuja una parcela; cambia su retranqueo y su referencia catastral en Propiedades.
4. Pulsa **W**, pon el aparcamiento a 0 en Propiedades y dibuja un vial con dos tramos; míralo en 3D (F3).
5. Abre `out/demo-masterplan.ifc` en ArchiCAD o Revit: las parcelas como emplazamientos y la calle como vial con su pavimento y bordillos.

---

## 2026-10-20 (noche, 5) · Interfaz por disciplinas, bloque I4: Concepto

Rama `bloque/concepto` (sale de la de módulos; pull request para Antonio). Formato `.archisim` **versión 18**: volúmenes de concepto y superficie de la parcela. Los proyectos anteriores se abren igual. Sin cambios en el IFC (los volúmenes no se exportan, como las masas de Revit).

**Hecho** (todas las fichas de Concepto funcionan)
- **Línea, Rectángulo y Círculo** dibujan **caras** planas (un volumen de altura cero) para empujarlas. En la barra contextual se cambia el contorno: polígono, rectángulo, círculo o camino.
- **Empujar**: clic en una cara o un volumen y el ratón hacia arriba lo sube (o se escribe la altura y Enter). Junto al cursor, la altura y, en una masa, sus plantas, la superficie construida y la edificabilidad.
- **Volumen**: un prisma de la altura de Propiedades. **Masa**: un volumen por plantas (3 × 3 m por defecto); al empujarlo va de planta en planta.
- **Seguir**: un perfil (ancho × alto) a lo largo de un camino (doble clic o Enter para terminar): pérgolas, muros de parcela, marquesinas.
- **Equidistancia**: clic en un volumen y se dibuja un contorno paralelo dentro o fuera, encima de él, para empujarlo (áticos retranqueados).
- **Cinta**: mide entre dos puntos y deja una **guía** en la capa «Guías» (discontinua, no se imprime).
- **Pintar**: da a un volumen el material elegido en Propiedades. La plantilla trae «Volumen de concepto» (azul claro).
- **Convertir** (o «Convertir en edificio» en Propiedades del volumen): muros exteriores en sus caras (la cara exterior en el contorno), un forjado en cada planta (solera en la baja) y una cubierta plana arriba, creando las plantas que falten. Se acuerda de lo que hizo: si cambias el volumen, Propiedades avisa y **Actualizar el edificio** lo rehace. Convertido, el volumen solo se ve como contorno discontinuo en planta.
- **Superficies** de cada volumen en Propiedades: huella, construida, edificabilidad (m²/m²) y ocupación (%), con la **superficie de la parcela** que se escribe en las propiedades de las herramientas de Concepto.
- Los volúmenes se ven en planta (relleno claro de su material, con nombre, plantas y m²), en sección y en 3D; se mueven, copian, giran, escalan y reflejan; la ficha **Forma** de Urbanismo hace también volúmenes (edificios vecinos).
- La urbanización de la demo trae una masa de tres plantas (1.008 m², edificabilidad 0,56) en una parcela de 1.800 m².

**Pendiente**
- Empujar se hace desde la planta; en el 3D aún no se arrastran las caras.
- Las caras no se pegan entre sí como en SketchUp (cada volumen es un prisma propio) ni se empujan caras laterales.
- Convertir solo hace muros, forjados y cubierta plana (ni huecos ni cubiertas inclinadas).
- La parcela es una superficie escrita a mano; con el bloque de Urbanismo saldrá de la parcela dibujada.

**Qué debe probar Antonio**
1. Proyecto nuevo, disciplina **Concepto** (la barra de la izquierda). **Rectángulo**: dos clics. **Empujar**: clic en él y sube el ratón; clic para dejarlo.
2. **Masa**: dibuja un contorno; luego Empujar y escribe 12000 + Enter: cuatro plantas. Mira en Propiedades la superficie construida; escribe la superficie de la parcela en las propiedades de la herramienta y mira la edificabilidad.
3. **Equidistancia** sobre la masa con −2000 + Enter y empuja esa cara 3000: un ático retranqueado.
4. Selecciona la masa y pulsa **Convertir**: muros, forjados y cubierta. Cambia sus plantas a 5 y pulsa **Actualizar el edificio**.
5. Abre `out/demo-masterplan.archisim` (tras `cargo run -p archisim-cli -- demo out/`): la masa «Bloque de viviendas» con sus cifras.

---

## 2026-10-20 (noche, 4) · Interfaz por disciplinas, bloque I5: módulos

Rama `bloque/modulos` (sale de la de ejes y cimentación; pull request para Antonio). Formato `.archisim` **versión 17**: módulos. Los proyectos anteriores se abren igual.

**Hecho**
- **Módulo** (Coordinación → Módulo, tecla **K**): otro proyecto de ArchiSim (una vivienda tipo) se coloca en este tantas veces como haga falta.
  - En Propiedades, **Cargar módulo…** elige el fichero. Sus tipos y materiales pasan al proyecto (los que ya hay iguales, de la misma plantilla, no se repiten).
  - Cada clic coloca una copia con su origen (0,0) en el punto; **Espacio** gira la siguiente 90°; **Simetría** la refleja (pareadas, adosadas).
  - Si el módulo tiene más plantas que las que hay encima, se crean con su altura.
- **Una copia se maneja entera**: se selecciona con un clic dentro, se mueve, copia y gira como cualquier elemento, y en Propiedades se cambian planta, X, Y, giro y simetría. No se edita por dentro: se cambia el proyecto del módulo.
- **Navegador → Proyecto → Módulos**: cada módulo con su número de copias. Si su fichero ha cambiado lo dice («ha cambiado») con un botón **Actualizar**: todas las copias cambian a la vez. Clic derecho: actualizar o quitar el módulo con sus copias.
- **El proyecto guarda una copia de cada módulo**: se abre igual en otro ordenador aunque falte el fichero («sin fichero»).
- **Plantas, secciones, 3D, planos, tablas, mediciones, BC3, CTE e IFC** cuentan las copias como elementos: las mediciones multiplican solas por el número de copias. Los locales de cada copia llevan delante su número de copia («2-0.01»).
- **IFC**: cada elemento de cada copia sale con un `GlobalId` propio calculado del de la copia y el del elemento: no chocan entre copias y son los mismos en cada exportación (comprobado: la urbanización exportada dos veces da el mismo IFC).
- La demo escribe ahora además `out/demo-masterplan.archisim` y su IFC: la vivienda de la demo tres veces, una reflejada y otra girada 180°.

**Pendiente**
- Al seleccionar una copia no se resalta en el 3D (sí en planta).
- Del módulo no pasan sus cotas, textos, secciones, ejes ni terreno: en la urbanización mandan los suyos.
- Las mediciones no separan aún la urbanización en su propio capítulo.
- En el IFC las copias no van agrupadas (cada copia podría ser un `IfcElementAssembly`).

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- demo out/` y abre `out/demo-masterplan.archisim`: tres viviendas, la segunda reflejada (las entradas enfrentadas) y la tercera girada.
2. Pincha dentro de una vivienda: se selecciona entera. Cambia Giro o marca Simetría en Propiedades. Arrástrala.
3. Pulsa **K** y haz clic en un sitio libre: otra copia. Espacio antes de hacer clic la gira.
4. Abre `out/demo.archisim`, cambia algo (mueve un tabique) y guarda. Vuelve a la urbanización: en el navegador, Módulos → «ha cambiado» → **Actualizar**. Las tres copias cambian.
5. Exporta el IFC de la urbanización y ábrelo en ArchiCAD o Revit: 33 muros y 12 puertas, todos con identificadores distintos.

---

## 2026-10-20 (noche, 3) · Ejes y cimentación

Rama `bloque/ejes-cimentacion` (sale de la de I3; pull request para Antonio). Formato `.archisim` **versión 16**: ejes y cimentación. Los proyectos anteriores se abren igual. El IFC lleva ahora `IfcGrid` e `IfcFooting`.

**Hecho**
- **Ejes** (ficha Ejes en Concepto, Arquitectura y Estructura; tecla **X**): dos clics por eje. Se nombran solos: los que suben, **1, 2, 3…**; los que cruzan, **A, B, C…**. Se ven en todas las plantas, con su burbuja en cada extremo y trazo y punto, y en las secciones que los cortan, en vertical con la burbuja arriba. El nombre y la longitud se cambian en Propiedades. Se mueven, copian y giran como lo demás.
- **Cimentación** (ficha Zapata en Estructura; tecla **A**), con tres métodos en la barra contextual:
  - **Aislada**: clic en un pilar y la zapata queda **bajo él y lo sigue** si se mueve o gira; clic en otro sitio, zapata suelta en ese punto. Por defecto 1200 × 1200 × 600 mm.
  - **Corrida**: clic en un muro y la zapata queda **bajo su eje y lo sigue**; clic fuera, se dibuja por dos puntos. Por defecto 600 × 500 mm.
  - **Viga de atado**: por dos puntos, encadenadas. Por defecto 400 × 400 mm.
  - **Cimentar planta**: zapatas bajo todos los pilares y muros rectos de la planta que aún no la tengan.
  - Cara superior por defecto a −350 mm (bajo la solera), en hormigón. Todo se cambia en Propiedades, también después.
- **Losa** (ficha en Estructura): la herramienta Forjado con el tipo nuevo de la plantilla **«Losa de cimentación HA 50»** (50 cm + 10 cm de limpieza).
- En planta, la cimentación se dibuja **a trazos** (está bajo el suelo); en sección se ve cortada; en 3D, con su volumen. Es de Estructura: se resalta al trabajar en esa disciplina.
- **IFC**: cada zapata es un `IfcFooting` (`PAD_FOOTING`, `STRIP_FOOTING`, `FOOTING_BEAM`) con su material, `Pset_FootingCommon` y cantidades (longitud, ancho, canto, volumen); los ejes, un `IfcGrid` con sus `IfcGridAxis`. Al importar un IFC de otro programa se leen sus zapatas rectangulares y sus ejes. La demo lleva ejes 1–2 y A–C, corridas bajo la fachada, zapatas bajo los pilares del porche y una viga de atado entre ellas.

**Pendiente**
- Prioridad de la cimentación sobre muros y forjados en los encuentros (hoy se solapan con la solera si se ponen a la misma cota).
- Zapatas bajo muros curvos, encepados y pilotes; cotas atadas a los ejes.
- Las mediciones y el BC3 aún no tienen capítulo de cimentación.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim`: en la planta baja verás los ejes 1, 2, A, B y C con sus burbujas y, a trazos, las zapatas.
2. Abre la **Sección A**: los ejes 1 y 2 suben con su burbuja y las zapatas corridas aparecen cortadas bajo los muros.
3. Pincha **Estructura → Zapata**. Con **Aislada**, clic en un pilar del porche que no tenga zapata (o pon uno nuevo con Pilar); mueve el pilar: la zapata va con él.
4. Elige **Corrida** y pincha un tabique: queda la zapata bajo su eje. Luego **Cimentar planta**.
5. Pulsa **X** y dibuja un eje vertical y otro horizontal: deben llamarse 3 y D. Cambia el nombre en Propiedades.
6. Exporta el IFC y ábrelo en ArchiCAD o Revit: deberían salir como zapatas (cimentación estructural) y como rejilla de ejes.

---

## 2026-10-20 (noche, 2) · Interfaz por disciplinas, bloque I3

Rama `bloque/interfaz-i3` (pull request para Antonio). Formato `.archisim` **versión 15**: disciplina dada a mano y atenuación de cada vista. Los proyectos anteriores se abren igual. Sin cambios en el IFC.

**Hecho**
- **Cada elemento tiene su disciplina.** Sin tocar nada:
  - pilares y vigas son Estructura;
  - muros y forjados son Estructura si tienen una capa estructural de **hormigón, acero o madera**;
  - un muro de ladrillo es Arquitectura, porque en un edificio con estructura de pórticos cierra y no carga;
  - terreno, vegetación y vehículos son Urbanismo;
  - lo demás es Arquitectura.
- **Disciplina a mano:** en Propiedades → **Disciplina**, «Automática (…)» o la que quieras (por ejemplo, un muro de carga de ladrillo).
- **Atenuación**: al trabajar en **Estructura**, **Instalaciones** o **Urbanismo**, lo que no es de esa disciplina se ve en **gris**; en **Concepto**, todo el edificio en gris.
  - Vale en planta, sección y 3D.
  - Es un ajuste de la vista: en Propiedades → Visibilidad → **Atenuación** se elige también para cada vista colocada en un plano, y sale en el PDF y el DXF.
  - **Vista → Atenuar por disciplina** la apaga.
- **Navegador → Modelo → Disciplinas**: cada disciplina con su número de elementos, un **ojo**, que la oculta en todas las vistas, y un **candado**, que hace que se vea pero no se pueda seleccionar.

**Pendiente**
- El ojo y el candado no se guardan en el proyecto: duran la sesión.
- Los planos no copian solos la atenuación de la pestaña al colocar una vista: se elige en la vista colocada.

**Qué debe probar Antonio**
1. Abre la demo y pincha **Estructura** en la barra de la izquierda: los tabiques y la fachada de ladrillo se ven en gris; forjados, pilares y vigas, a su color. Pulsa F3: el 3D igual.
2. Pincha **Concepto**: todo en gris. Vuelve a **Arquitectura**: todo normal.
3. Selecciona un muro de fachada: Propiedades → Disciplina → Estructura. Vuelve a Estructura y míralo resaltado.
4. Navegador → **Modelo** → Disciplinas: apaga el ojo de Urbanismo (desaparecen terreno y árboles) y pon el candado a Arquitectura (los muros ya no se seleccionan).
5. En el plano A-01, selecciona la planta y en Visibilidad → Atenuación elige «Resaltar estructura»; exporta el PDF.

---

## 2026-10-20 (noche) · Interfaz por disciplinas, bloque I2 (v0.35)

Bloque I2 de `docs/INTERFAZ.md` y lo que pidió Antonio al probar I1, en la rama `bloque/interfaz-i2` (pull request para Antonio). Formato `.archisim` **versión 14** (vistas 3D en planos); los proyectos anteriores se abren igual. Sin cambios en el IFC.

**Hecho**
- **Línea de órdenes oculta por defecto.** Lo que se escribe sale junto al cursor y el paso de la orden en marcha, en la barra contextual. Se deja fija en **Vista → Línea de órdenes fija**; «Teclas de AutoCAD» pasa también a Vista.
- **Barra contextual fija bajo las pestañas**:
  - con una herramienta, sus **métodos**: Recta, Cadena, Rectángulo, Polígono, Arco, Círculo, Varita (Edificio en cubiertas, Recinto en locales), Spline y Elegir línea. Los que no valen se ven apagados, no desaparecen; Spline y Elegir línea llegarán más adelante. Con la Cota: lineal, huecos de muro, cota de nivel, angular, radio y longitud de arco;
  - con algo seleccionado, **Modificar · Muro (1)**: Mover, Copiar, Girar, Simetría, Escala y Matriz | Desfase, Alinear, Recortar, Alargar, Partir y Unir. Lo que no vale para la selección sale apagado (escalar una puerta). Si no caben con su nombre, se quedan en dibujos con su nombre y tecla al pasar el ratón;
  - con una orden en marcha, lo que pregunta, sus opciones como botones y «Terminar».
  Los métodos salen de Propiedades: allí quedan los ajustes de cada uno (contorno, hueco de forjado, dirección de la cota).
- **Barra inferior por segmentos**:
  - escala y zoom;
  - **Línea**, **Relleno**, **Texto** y **Cota**. El clic lanza su orden; la flecha abre las demás formas (polilínea, rectángulo, arco, círculo, elipse; directriz, nube, etiqueta; cota de nivel, angular…) y sus ajustes (capa, grosor, tipo de línea, trama, escala, ángulo, altura del texto);
  - los **forzados como dibujos**: extremos, medios, aristas, rastreo y orto;
  - las coordenadas.
  Rejilla, líneas de referencia, líneas finas, calco y fases siguen en las propiedades de la vista y en Vista.
- **Tablas y mediciones en pestañas**, no en ventana flotante. Cada tabla del navegador se abre como una vista más. La pestaña **Mediciones** pone todas las de cantidades seguidas, con su planta y la exportación CSV y BC3. En Análisis, la ficha Mediciones la abre.
- **Arrastrar a un plano**: con un plano abierto, se arrastran desde el navegador plantas, secciones, alzados, tablas y la **Vista 3D**, y quedan donde se sueltan, a la escala de su pestaña.
  - La vista 3D se coloca como **axonometría** desde donde la estés mirando, a la escala que quepa en el papel (1:200 en la demo).
  - Se dibuja con vectores: caras con el color del material, sombreadas, y aristas donde la superficie gira. Sale igual en el PDF y en el DXF.
  - En Propiedades, «Tomar el punto de vista de la vista 3D» la actualiza.
  - La demo trae una en el plano A-02.
- Versión 0.35.0.

**Pendiente**
- I3: atenuación por disciplina, ojo y candado por disciplina en el navegador.
- En la barra contextual faltan los campos de longitud y ángulo tecleables (hoy se teclean en las cotas azules temporales) y los métodos Spline y Elegir línea.
- La axonometría usa el orden de pintor: en encuentros complicados (petos, aleros) puede verse alguna cara mal tapada. Si molesta, la paso a líneas ocultas exactas.
- Vistas 3D en perspectiva en los planos: hoy solo axonometría, porque la perspectiva no tiene escala.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim`. Abajo ya no está la línea de órdenes. Con «Teclas de AutoCAD» (menú Vista) escribe `L` e Intro: la L sale junto al cursor y el paso de la orden, en la barra bajo las pestañas.
2. Pincha Muro: arriba, Recta, Cadena, Rectángulo, Arco y Círculo encendidos y el resto apagados. Pasa a Forjado: Polígono, Rectángulo y Varita.
3. Selecciona un muro: «Modificar · Muro (1)»; pulsa Girar y sigue los pasos de la barra.
4. Abajo, pincha la flecha de **Línea** y elige Círculo; cambia la capa. Prueba los forzados.
5. Navegador → Tablas → **Mediciones**: se abre una pestaña con todo y los botones CSV y BC3.
6. Abre el plano A-01 y arrastra desde el navegador «Planta baja», «Muros» y «Vista 3D» al papel. Mira el plano A-02, que ya trae la axonometría, y expórtalo a PDF.

---

## 2026-10-20 (tarde) · Interfaz por disciplinas, bloque I1

Primer bloque de `docs/INTERFAZ.md`, en la rama `bloque/interfaz-i1` (pull request para Antonio). Sin cambios de formato ni de IFC.

**Hecho**
- **Barra de disciplinas** a la izquierda del todo: la Flecha arriba y, debajo, Concepto · Arquitectura · Estructura · Instalaciones · Urbanismo · Documentación · Análisis · Coordinación. La elegida se marca en azul.
- **Fichas de tamaño fijo**: cuatro por fila, 54 px, siempre el sitio de tres filas, con los **iconos nuevos** de `docs/interfaz/iconos.svg` (ventana y pilar en alzado, barandilla con su pasamanos, cubierta a dos aguas…). Sin borde en reposo, fondo suave al pasar el ratón, borde azul en la que está en uso. La tecla y para qué sirve salen al pasar el ratón.
- **Propiedades debajo de las fichas**, en la misma columna; al cambiar de disciplina no se mueven. La columna se ensancha arrastrando su borde y el navegador la sigue para que el dibujo quede centrado.
- Cada disciplina con sus herramientas: las que ya existen funcionan (Abertura dibuja huecos en forjados; Vegetación es Objeto con la librería de árboles; Alzado, Plano, Tabla, CTE, Mediciones, Vincular, Versiones, Interferencias, Incidencias y Requisitos abren lo que ya había); las que faltan (todo Concepto, Ejes, Zapata, Losa, Instalaciones, Parcela, Vial, Módulo, Equipo, Publicar) se ven apagadas y dicen qué bloque las trae.
- **Las teclas cambian de disciplina** (D18): I lleva a Estructura, N a Documentación; F en Estructura se queda en Estructura, porque el forjado está en las dos.
- **Buscador de órdenes**: Ctrl+Espacio o el campo «Buscar herramienta…» de la barra superior. Se escribe «viga», «cota», «simetría» (con o sin tilde) o la tecla («EQ»), flechas para elegir e Intro. Dice en qué disciplina está cada cosa y su tecla. Encuentra también las órdenes de dibujo y edición 2D (línea, polilínea, sombreado, desplazar, recortar, empalme…), que ya no tienen ficha: hasta el bloque I2 se usan desde aquí o desde la línea de órdenes.
- **Navegador con dos pestañas**: Modelo (lo construido por tipos, con su número) y Proyecto (plantas, vistas, secciones, alzados, planos y tablas).
- Quitados la caja antigua por secciones y el modo «solo iconos». En el diseño, el buscador pasa a **Ctrl+Espacio** (Espacio solo ya hace la varita y gira puertas) y la rejilla de ventilación sale de Instalaciones (la «rejilla» que pidió Antonio son los ejes).

**Pendiente**
- I2: barra contextual bajo las pestañas (métodos de inserción y Modificar) y barra inferior segmentada con línea, relleno, texto y cota; ahí vuelven a tener botón el dibujo y la edición 2D.
- Inicio y Preferencias al pie de la barra de disciplinas; recordar la disciplina entre sesiones.

**Qué debe probar Antonio**
1. `cargo run --release -p archisim-app -- out/demo.archisim`. Pasa por las ocho disciplinas: las fichas no cambian de tamaño y Propiedades se queda en su sitio.
2. En Arquitectura, pincha Muro: la ficha se marca y debajo sale el muro que vas a dibujar. Pincha «Teclas: AutoCAD» (a la derecha de la línea de órdenes) para que diga «Teclas: ArchiCAD» y pulsa I: salta a Estructura con el pilar.
3. Ctrl+Espacio, escribe «zapata» (sale apagada, todavía no), luego «girar» e Intro.
4. En Coordinación, Interferencias abre la ventana de coordinación; en Análisis, CTE abre la comprobación.
5. Navegador: cambia entre Modelo y Proyecto.
6. Dime si los iconos de la barra de disciplinas te parecen bien (he usado volumen, muro, pilar, tubería, árbol, cota, escudo y vínculo).

---

## 2026-10-20 (noche) · Familias: parámetros del proyecto y compartidos (v0.34)

Tanda 3 de las cinco pedidas el 20/10 (rama `bloque/parametros`, encima de la de las tandas 1–2).

**Hecho**
- **Parámetros del proyecto** (como los de proyecto y compartidos de Revit o el gestor de propiedades de ArchiCAD): **Vista → Parámetros del proyecto…**. Cada uno con nombre, clase (texto, número, entero, longitud, superficie, sí/no, lista de opciones), grupo (el conjunto de propiedades del IFC), categorías, si es del tipo o de cada elemento, valor por defecto y descripción.
- Se rellenan en **Propiedades → Parámetros del proyecto** (cualquier elemento seleccionado solo) y, los del tipo, en **Tipos y materiales**; en Propiedades se ven con «(tipo)».
- Salen como **columnas en las tablas** de su categoría y en el **IFC** en cada elemento, en el conjunto de su grupo; reimportando el IFC vuelven las definiciones y los valores.
- **Compartidos**: cada parámetro tiene identidad fija (`GlobalId`). «Guardar como compartidos» escribe `Parámetros.asparam` en la carpeta de la biblioteca; «Cargar los compartidos…» los lleva a otro proyecto.
- Las recetas pueden poner un parámetro en un conjunto estándar del IFC (`ifc "Pset_DoorCommon.FireRating"`): la puerta abatible tiene ya **Resistencia al fuego** (EI2 30-C5…), que sale en `Pset_DoorCommon` y en la tabla de carpinterías.
- La demo trae dos de ejemplo: «Acabado de suelo» de los locales (`AD5_Acabados`) y «Código de medición» de los tipos de muro (`AD5_Mediciones`, FAB01…).
- De paso: el IFC de los muros con huecos tenía una representación «CSG» mal declarada (IfcOpenShell la aceptaba, otros podrían no): ahora es un `IfcCsgSolid` como manda la norma, y el importador la lee.
- Formato `.archisim` **versión 13** (los proyectos anteriores se abren sin parámetros). Versión 0.34.0.

**Pendiente**
- Tandas 4 (familias de anotación: etiquetas como recetas, que muestran valores de parámetros) y 5 (importar objetos de otros programas por IFC y editor gráfico de recetas).
- Los parámetros del tipo van en el IFC en cada elemento (con el valor de su tipo), no en el `IfcWallType`…: así los ve cualquier programa en el elemento. Si preferís en el tipo, como Revit, es un cambio pequeño.

**Qué debe probar Antonio**
1. Abre la demo y selecciona el **Dormitorio**: al final de Propiedades, «Parámetros del proyecto → Acabado de suelo: Tarima». Cámbialo a Microcemento.
2. **Vista → Parámetros del proyecto…** → «＋ Nuevo»: crea «Resistencia al fuego» para Muros, del tipo, lista «—, EI 60, EI 120». Abre Tipos y materiales → Muros → Fachada: ponle EI 120.
3. Navegador → Tablas → Muros: aparecen las columnas «Código de medición» y «Resistencia al fuego».
4. Exporta el IFC y ábrelo en otro visor (BIMcollab, Solibri, Revit): en un muro, el conjunto `AD5_Mediciones`; en un local, `AD5_Acabados`; en una puerta, `Pset_DoorCommon.FireRating`.
5. «Guardar como compartidos», abre un proyecto nuevo y «Cargar los compartidos…»: están los mismos.

---

## 2026-10-20 (tarde) · Familias: lo que faltaba del configurador, tipos multicapa en la biblioteca y familias nuevas (v0.33)

Tandas 1 y 2 de las cinco pedidas el 20/10 a las 11:31 (pendientes de familias y familias nuevas); siguen parámetros compartidos, familias de anotación, importación de objetos y editor gráfico de recetas.

**Hecho**
- **Símbolo 1:20 en las recetas**: la puerta abatible dibuja a 1:20 el cerco con el **galce** donde cierra la hoja; la ventana practicable, el perfil de **cada hoja**, los montantes y el **doble vidrio**. Se ven en la planta a 1:20 y en la vista previa de Tipos y materiales (que es 1:20). El resto de familias usan a 1:20 su símbolo de 1:50, como hasta ahora.
- **Alzado en las recetas** (bloque `elevation`, descrito en `docs/FAMILIAS.md`) con las **líneas de apertura**: el vértice del triángulo señala las bisagras; oscilobatiente con los dos triángulos; abatible y proyectante con el vértice abajo o arriba; basculante y pivotante con un rombo y su eje en trazo y punto; correderas con una flecha; plegable con el zigzag. Salen en la vista previa «Alzado» de los tipos y en **los alzados y secciones del proyecto**: continuas vistas desde el lado al que abren las hojas, **discontinuas** desde el otro (así se ven por fuera las ventanas que abren hacia dentro).
- **Hoja pivotante** (eje vertical) en la ventana practicable, junto a las seis que había: en planta, la hoja girada atravesando el marco; en IFC, `PIVOTVERTICAL` (también al importar).
- **Puntos de control de puertas y ventanas** (los *hotspots* de ArchiCAD): con una puerta o ventana seleccionada aparecen dos en sus jambas, en la cara del muro contraria a la que abre (en la otra están las cotas temporales). Arrastrando uno, el hueco se ensancha o se estrecha con la otra jamba quieta. Si el tipo lo usan otras puertas, se hace un tipo propio (con marca nueva) para no cambiarlas.
- **Seleccionar los ejemplares de todo el proyecto**: Navegador → clic derecho sobre un tipo → «Seleccionar los N de todo el proyecto» (todas las plantas); lo que cambies en Propiedades se aplica a todos.
- **Tipos de muro y de forjado en la biblioteca**: ficheros `Muros.astipos` y `Forjados.astipos` (texto legible: cada tipo con su `GlobalId`, función y capas, y los materiales con su color y trama). Navegador → clic derecho sobre un tipo de muro o forjado → «Guardar en la biblioteca»; ventana Biblioteca → «Cargar», con la misma regla del `GlobalId` que las puertas (igual: no hace nada; distinto: sustituir o cargar como otro tipo). `archisim biblioteca` los escribe también, en la carpeta `Multicapas`.
- **Familias nuevas** (tanda 2):
  - **Puerta de garaje**: seccional (con su nº de paneles), basculante o enrollable (con tambor), puerta peatonal en la hoja si se quiere. En planta, en discontinua, por dónde va al abrir (las guías bajo el techo, el vuelo de la basculante o el tambor). IFC: `ROLLINGUP` la enrollable; las otras, `USERDEFINED` con `OVERHEAD` (IFC no tiene un funcionamiento propio para ellas).
  - **Puerta pivotante**: una hoja con el eje separado de la jamba («Eje: distancia a la jamba»); en planta la hoja atraviesa el hueco con sus dos giros. IFC `USERDEFINED` con `PIVOT`.
  - **Ventana de guillotina**: dos hojas que deslizan en vertical en dos planos; se mueve la de abajo o las dos; altura del encuentro. IFC `DOUBLE_PANEL_HORIZONTAL` con `SLIDINGVERTICAL`.
  - **Fijos laterales** en la puerta abatible: izquierdo, derecho o los dos, con su ancho y zócalo ciego, separados de la hoja por un montante. Para el CTE cuenta el paso libre de la hoja, no el hueco entero (las familias pueden dar ahora la salida `clear_width`).
  - **Ventana en esquina**: en la ventana practicable, el parámetro del ejemplar «Ventana en esquina» (izquierda o derecha, vista desde donde abre) quita la jamba de ese lado, la lleva al encuentro con el muro contiguo (donde se cruzan los ejes de los dos muros) y abre el muro a través de la esquina, para que se encuentre con la ventana del otro muro sin machón. Sigue a la esquina al mover los muros o cambiar el ancho. Se cambia en **Propiedades → Parámetros del ejemplar**, un grupo nuevo que sale con cualquier familia que tenga parámetros de ejemplar.
  - Hojas **pivotante** y basculante en la ventana practicable (la basculante ya estaba como opción de hoja).
  - Siete tipos nuevos en la plantilla: puerta de entrada con fijo lateral 140×215, puerta pivotante 120×240, puertas de garaje seccional 250×220 y enrollable 300×250, ventana de guillotina 90×150, ventana pivotante 80×100 y ventana basculante 100×60. `archisim muestrario` los pone todos en un muro.
- Familias de sistema: puerta abatible v6, ventana practicable v6, ventana corredera v4, puertas correderas y plegable una versión más (los proyectos anteriores las actualizan desde la ventana Biblioteca).
- Versión 0.33.0. Sin cambios de formato `.archisim` ni de IFC (demo validada en IFC 4.3 e IFC4; ida y vuelta idéntica salvo la fecha; DXF y PDF validados).

**Pendiente**
- Tandas 3 a 5 (parámetros compartidos, anotación, importación de objetos y editor gráfico de recetas).
- La ventana en esquina está en la practicable; la corredera en esquina, si la usáis, sería igual.
- El símbolo 1:20 de correderas, plegable y huecos (usan el de 1:50).

**Qué debe probar Antonio**
1. Abre la demo. En la barra inferior pon la planta a **1:20** y acércate a una puerta y a una ventana: el cerco con su galce y las hojas con doble vidrio.
2. Abre **Alzado Sur** (Navegador → Secciones y alzados): las ventanas tienen sus líneas de apertura **discontinuas** (abren hacia dentro y las ves desde fuera), con el vértice hacia las bisagras. Dime si es la convención que usáis.
3. **Tipos y materiales → Ventanas → V-01 → Alzado**: líneas de apertura continuas. Cambia la hoja 1 a «oscilobatiente», «proyectante» y «pivotante» y mira el alzado y la planta.
4. Selecciona una puerta en planta: arrastra el punto de control de una de sus jambas 20 cm. La puerta se ensancha con la otra jamba quieta; si había más puertas de ese tipo, aparece un tipo nuevo («… (2)»).
5. Navegador → MODELO → Muros → clic derecho sobre «Fachada doble hoja 26,5» → **Guardar en la biblioteca**. Archivo → Nuevo, Vista → Biblioteca…: en «Muros · tipos multicapa» pulsa **Cargar**.
6. Navegador → Puertas → clic derecho sobre un tipo → «Seleccionar los N de todo el proyecto».
7. `cargo run -p archisim-cli -- muestrario out/` y abre `out/muestrario.archisim`: puertas de garaje (seccional y enrollable), pivotante, puerta con fijo lateral, guillotina, ventanas pivotante y basculante, en planta, en 3D (F3) y en alzado. Abre `out/muestrario.ifc` en ArchiCAD o Revit y mira cómo leen la puerta de garaje y la pivotante.
8. **Ventana en esquina**: dibuja dos muros en L, pon una ventana practicable cerca de la esquina en cada uno; selecciona la primera y en **Propiedades → Parámetros del ejemplar → Ventana en esquina** elige el lado de la esquina (si eliges el otro, se va a la otra punta del muro); haz lo mismo con la otra. Mira en planta y en 3D que se encuentran sin machón.

---

## 2026-10-20 (mediodía) · Diseño de la interfaz por disciplinas (sin código)

**Hecho**
- Diseño, en conversación con Antonio y a partir de su boceto de hace unos años, de la nueva interfaz: **`docs/INTERFAZ.md`**. Bocetos interactivos revisados con él en varias vueltas.
- **Barra de disciplinas** como modo de trabajo (cambia las herramientas y atenúa la vista de lo que no es de la disciplina): Concepto · Arquitectura · Estructura · Instalaciones · Urbanismo · Documentación · Análisis · Coordinación.
- **Fichas de herramientas en formato fijo** (cuatro columnas con icono y nombre, variante B elegida por Antonio) y **Propiedades** debajo, siempre con sitio.
- **Iconos propios** en lenguaje de dibujo de arquitectura, revisados uno a uno con Antonio (ventana, pilar y cubierta en alzado; barandilla con pasamanos; zapata en sección…): **`docs/interfaz/iconos.svg`**.
- **Barra contextual fija** bajo las pestañas: métodos de inserción con la herramienta activa (recta, cadena, rectángulo, arco, círculo, spline, elegir línea) y **Modificar** con la selección (mover, copiar, girar, simetría, escala, matriz; desfase, alinear, recortar, alargar, partir, unir), con la forma rápida (arrastrar) y la precisa de Revit (punto base y destino). Los ajustes de cada método, en Propiedades.
- Pestañas de vistas y **barra inferior segmentada** como en el boceto de Antonio (escala, línea, relleno, texto, cota, con forzados y coordenadas). Tema claro por defecto.
- Disciplina **Concepto** al estilo SketchUp (aristas y caras, empujar, seguir, volumen, masa con edificabilidad, convertir a edificio) y **Coordinación** (vínculos, **módulos** para viviendas tipo de un masterplan, versiones, interferencias, incidencias, requisitos, equipo, publicar), con las buenas prácticas de ficheros separados frente a un solo proyecto y la propuesta de trabajo en equipo con reservas.
- Plan por bloques I1–I6 y decisiones D17–D22 en la hoja de ruta. Sin cambios en el programa, el formato `.archisim` ni el IFC.

**Pendiente**
- Que Antonio decida D17–D22; después, bloque I1.

**Antonio debe revisar**
1. `docs/INTERFAZ.md` entero, sobre todo §2.6 (barra contextual), §4 (herramientas por disciplina) y §9 (módulos y equipo).
2. `docs/interfaz/iconos.svg` (se abre con el navegador): ¿algún icono que cambiar?
3. Las decisiones D17 a D22 del §11.

---

## 2026-10-20 (tarde) · Librería de AD5, primera vuelta (2.2, v0.32)

Quinto y último bloque de los pedidos el 19/10. La v0.31 (CTE) quedó fusionada en `main` con la integración continua en verde.

**Qué se hizo** (detalle en `docs/FAMILIAS.md`, «Librería de AD5»)
- **Puerta abatible**: dos hojas **desiguales** con hoja activa, **tarja** acristalada y **premarco**.
- **Ventana practicable**: **tarja** fija, **premarco** y **vierteaguas** en 3D.
- **Ventana corredera**: de **2 a 4 hojas**, con premarco y vierteaguas.
- **Nueve tipos habituales** en la plantilla, como propuesta para el catálogo de AD5 (puertas de paso de 72,5 y 82,5 —esta cumple la vivienda accesible—, entrada con tarja, dos hojas desiguales, oscilobatiente, practicable con persiana y vierteaguas, balconera con persiana, corredera de 3 hojas, practicable con tarja).
- `archisim biblioteca [carpeta]`: escribe los tipos de la plantilla como ficheros de biblioteca (Puertas, Ventanas, Mobiliario…), listos para la ventana Biblioteca. `archisim muestrario [carpeta]`: un muro con todas las puertas y ventanas (IFC validado).
- Un material de un parámetro oculto (el vidrio de la tarja en una puerta sin tarja) ya no cuenta como «en uso».
- Sin cambios de formato: los proyectos antiguos ofrecen «Actualizar» de estas familias en la ventana Biblioteca.

**Pendiente**
- El **catálogo real de AD5**: dime qué puertas y ventanas usáis de verdad (medidas, materiales, marcas) y lo cargo.
- Puerta de garaje, ventana pivotante y basculante, fijos laterales en puertas.

**Qué debe probar Antonio**
1. `cargo run -p archisim-cli -- muestrario out/` y abre `out/muestrario.archisim`: en la planta y en 3D (F3) mira las puertas con tarja y premarco, la de dos hojas desiguales, la corredera de 3 hojas y los vierteaguas. Abre también `out/muestrario.ifc` en ArchiCAD.
2. En **Tipos y materiales → Puertas**, elige «Puerta de 2 hojas desiguales» y cambia «Hoja activa: ancho» y la mano de una puerta colocada: la hoja grande cambia de lado.
3. `cargo run -p archisim-cli -- biblioteca` y, en la app, **Vista → Biblioteca… → Cambiar carpeta…** a `out/biblioteca`: salen todas las familias con sus tipos para cargarlas en otro proyecto.
4. Revisa la lista de nueve tipos: ¿son los que usaríais? ¿Qué cambiarías?

---

## 2026-10-20 (mediodía) · Comprobación del Código Técnico (4.7, v0.31)

Cuarto bloque de los pedidos el 19/10. La v0.30 (biblioteca de tipos) quedó fusionada en `main` con la integración continua en verde.

**Qué se hizo** (detalle en `docs/CTE.md`)
- **Datos del edificio** en el proyecto: uso (Residencial Vivienda, Administrativo, Docente…), accesibilidad exigida (ninguna, itinerarios accesibles o vivienda accesible para silla de ruedas) y extinción automática. Cada local puede fijar su **densidad de ocupación** (Propiedades → Ocupación (CTE)). Formato `.archisim` versión 12; los proyectos anteriores se abren como viviendas.
- **Ocupación** (SI 3, tabla 2.1) desde el uso de cada local.
- **Evacuación** (SI 3): salidas (puertas al exterior en la planta de acceso, escaleras en las demás), **recorrido más largo** de cada planta andando por dentro de los locales y por sus puertas, con su límite (25/35/50 m, +25 % con rociadores) y el máximo de ocupantes con una salida; **anchura de puertas y pasillos** por las personas que pasan (P/200); hojas de 0,60–1,23 m; puertas abatibles y que **abren hacia la salida** cuando toca. En viviendas, desde la puerta de cada vivienda por las zonas comunes.
- **Accesibilidad** (SUA 9 y Anejo A): puertas (0,80 y 0,78 m), pasillos (1,20 / 1,10 m) y **círculos de giro** de Ø 1,50 que **descuentan los muebles** colocados, en vestíbulos, aseos accesibles o, en vivienda accesible, estar, dormitorios, cocina, un baño y terrazas (Ø 1,20).
- **Escaleras y rampas** (SUA 1): la comprobación de cada escalera y la pendiente de los forjados inclinados (12 %, o 10/8/6 % accesibles, tramos de 9 m).
- **Superficies**: útil por local, uso y planta; construida por planta y del edificio.
- **Ventana Colaboración → Comprobación CTE…**: los datos del edificio arriba, los resultados por apartado (✖ no cumple, ! aviso, ✔ cumple), «Solo lo que falla», exportar CSV. Un clic en un resultado selecciona el elemento en su planta y, si es un recorrido, lo **dibuja en naranja** hasta la salida.
- **Orden** `archisim cte proyecto.archisim [informe.csv]`; la demo deja `out/demo-cte.txt` y ahora es «vivienda accesible», para que se vea algo: las P-02 de 80 cm dejan 70 cm libres y no cumplen, y su rampa del 10 % tampoco.
- Pruebas: oficina de 3 despachos con una salida (recorrido de más de 25 m que no cumple) y con dos (cumple), puertas y pasillo, local sin puerta, sala de más de 50 personas con la puerta en un sentido y en otro, escalera como salida de la planta alta, cama en un dormitorio que quita el círculo de giro, ventana en la app.

**Pendiente**
- Lo que lista `docs/CTE.md` al final (escaleras protegidas y sectores, anchura de escaleras por ocupación, recorridos alternativos, barandillas por altura de caída, habitabilidad autonómica).
- Llevar la ocupación al IFC (`Pset_SpaceOccupancyRequirements`).
- Siguiente bloque: librería de AD5 (2.2). D4 (nombre) sigue pendiente de Antonio.

**Qué debe probar Antonio**
1. Abre la demo y **Colaboración → Comprobación CTE…**. Con «vivienda accesible» deben salir en rojo las puertas P-02 (0,70 m libres) y la rampa del 10 %; en verde los giros de dormitorios, cocina y estar.
2. Cambia el **uso** a «Administrativo»: aparece el recorrido de evacuación más largo; púlsalo y mira en la planta el recorrido naranja hasta la salida. ¿Te parece que mide lo que mediría un técnico?
3. Pon una **cama** (herramienta Objeto) en medio de un dormitorio con «vivienda accesible»: su círculo de giro debe pasar a no cumplir.
4. Selecciona un local y en **Propiedades → Ocupación (CTE)** escribe otra densidad (p. ej. 2): cambia la ocupación de la planta en la ventana.
5. Desde la terminal: `cargo run -p archisim-cli -- cte out/demo.archisim out/cte.csv` y abre el CSV en Excel.
6. Dime qué reglas faltan o qué interpretación no compartes (por ejemplo, qué usos de local debería reconocer o cómo medir la anchura libre de las puertas).

---

## 2026-10-20 (mañana) · Bloque E de familias: biblioteca de tipos (v0.30)

Tercer bloque de los pedidos el 19/10. La v0.29 (IFC 4.3) quedó fusionada en `main` con la integración continua en verde.

**Qué se hizo**
- **Ficheros de familia con catálogo**: un `.asfam` de la biblioteca es la receta seguida de su catálogo de tipos (nombre, marca, `GlobalId`, descripción, valores) y de los materiales que usan, por nombre, con categoría y color. Formato descrito en `docs/FAMILIAS.md`, «La biblioteca».
- **Guardar en la biblioteca**: Navegador → clic derecho sobre un tipo de puerta, ventana u objeto. Va al fichero de su familia en la carpeta de la biblioteca (por defecto `Documentos/ArchiSim/Biblioteca`); guardar otra vez el mismo tipo sustituye su entrada, no la duplica.
- **Ventana Biblioteca** (Vista → Biblioteca…, o el botón al pie del Navegador): lista las familias de la carpeta y sus tipos con buscador; «Cargar» trae el tipo con su familia y sus materiales (los crea si faltan) y **con el mismo `GlobalId`**. Si el proyecto ya lo tiene igual, no hace nada; si lo tiene con otros valores, pregunta: sustituir el del proyecto o cargarlo como otro tipo.
- **Actualizar familias**: en la misma ventana, cada familia del proyecto con versión más nueva en ArchiSim o en la biblioteca ofrece «Actualizar a vN». Tipos y ejemplares conservan sus valores y toman por defecto los parámetros nuevos; si algo no cabe con la receta nueva, no cambia nada. Así los proyectos antiguos pueden recibir, por ejemplo, la línea del giro de las puertas.
- **Purgar tipos sin usar** (puertas, ventanas, objetos, muros y forjados; siempre queda uno de muro y uno de forjado), con confirmación y deshacer.
- **Navegador**: puertas, ventanas y objetos agrupados por familia, con marca y número de ejemplares.
- Sin cambios de formato `.archisim` ni de IFC: el tipo cargado exporta su `IfcDoorType`/`IfcWindowType` con el mismo `GlobalId` en los dos proyectos.
- Pruebas: un tipo creado en un proyecto se carga en otro igual y con el mismo `GlobalId` (también pasando por la carpeta), cargar dos veces no duplica, conflicto/sustituir/renombrar, material que falta creado con su color, actualización de familia y receta ajena rechazada, purga, y la ventana dibujada en la app. Validación IFC (4.3 e IFC4), ida y vuelta, DXF y PDF como siempre.

**Pendiente**
- «Seleccionar todos los ejemplares del proyecto» desde el Navegador: hoy selecciona los de la planta activa.
- Tipos de muro y forjado en la biblioteca (hoy solo puertas, ventanas y objetos, que son los de familia).
- Siguiente bloque: 4.7, comprobaciones CTE (superficies útiles, evacuación DB-SI, accesibilidad DB-SUA). D4 (nombre) sigue pendiente de Antonio.

**Qué debe probar Antonio**
1. Abre la demo (`cargo run --release -p archisim-app -- out/demo.archisim` o la v0.30 instalada). En el Navegador, abre **MODELO → Puertas**: salen agrupadas por familia (Puerta abatible, Puerta corredera…).
2. Clic derecho sobre «P-02 Puerta de paso 1 hoja 80×205» → **Guardar en la biblioteca**. El aviso dice el fichero (`Puerta abatible.asfam` en `Documentos/ArchiSim/Biblioteca`).
3. **Archivo → Nuevo** y **Vista → Biblioteca…**: despliega «Puerta abatible» y pulsa **Cargar** en la P-02. Colócala con la herramienta Puerta y exporta el IFC de los dos proyectos: el `IfcDoorType` de la P-02 debe tener el **mismo GlobalId** en ambos.
4. En el proyecto nuevo, cambia el ancho de la P-02 en Tipos y materiales y vuelve a cargarla: debe preguntarte si sustituir o cargarla como otro tipo.
5. **Purgar tipos sin usar…** en la ventana Biblioteca: dice cuántos tipos se van; acepta y comprueba con Ctrl+Z que se deshace.
6. Si tienes un proyecto guardado con una versión antigua, mira en «Familias del proyecto» si alguna ofrece «Actualizar a vN» y prueba a actualizarla.

---

## 2026-10-20 (madrugada) · IFC 4.3 por defecto, georreferencia y entorno (v0.29)

Segundo bloque. **D3 decidida por Antonio: IFC 4.3**, «para poder aprovechar el tema de entorno».

**Hecho**
- **El IFC sale en IFC 4.3** (`IFC4X3_ADD2`, la versión de la norma ISO 16739-1:2024). Todo lo que ya exportaba ArchiSim valida igual en 4.3 con IfcOpenShell, reglas EXPRESS incluidas.
- **IFC4 sigue disponible** para los programas que aún no leen 4.3: Archivo → «Exportar IFC4 (compatibilidad)…»; `archisim demo`/`exportar` escriben los dos (`demo.ifc` en 4.3 y `demo-ifc4.ifc`).
- **Georreferencia del proyecto** (propiedades del proyecto, sin nada seleccionado → «Emplazamiento (georreferencia)»): sistema de coordenadas (ETRS89 UTM 29N, 30N y 31N; REGCAN95 para Canarias; WGS 84; EPSG), X e Y UTM del punto 0,0 de la planta y cota del ±0,00 sobre el nivel del mar. Muestra la latitud y longitud y la **convergencia de la cuadrícula**. En el IFC: `IfcProjectedCRS` + `IfcMapConversion` (el eje X del modelo girado con el norte real más la convergencia, para que el norte de la cuadrícula UTM quede bien) y la latitud, longitud y altitud del `IfcSite`. Se lee de vuelta al importar.
- **Entorno con las clases de 4.3**: árboles, arbustos y setos como `IfcGeographicElement` de tipo **`VEGETATION`**; el coche y la bicicleta como **`IfcVehicle`** (`VEHICLEWHEELED`). Solo la persona sigue como elemento genérico (4.3 no tiene clase para personas). Los de antes se importan igual, y al importar se reconocen también vehículos, firmes, bordillos y rellenos de 4.3 en el informe.
- Importación probada con un IFC 4.3 escrito por IfcOpenShell (el mismo edificio que el de IFC4: mismas plantas, muros, forjados, puertas y ventanas).
- Demo georreferenciada (calle Mayor 1, Madrid, ETRS89 UTM 30N, 650 m).
- Formato `.archisim` **versión 11** (la georreferencia); los de la 10 se abren tal cual. Familias de sistema Árbol, Arbusto, Seto, Turismo y Bicicleta en su versión 2 (solo cambia la clase IFC; los proyectos que ya las tienen guardan su copia anterior). Versión 0.29.0.

**Pendiente / limitaciones conocidas**
- Altura ortométrica: se escribe la cota que pongas, sin datum vertical (en España sería el de Alicante); dime si quieres que se elija.
- El terreno no se coloca aún desde coordenadas UTM de un levantamiento: sigue en coordenadas de la planta. Con la georreferencia, el paso siguiente natural es importar el levantamiento en UTM y llevarlo al 0,0 del proyecto.
- Revit y ArchiCAD: comprobar qué versión de cada uno abre bien el 4.3; si alguno falla, el de compatibilidad.

**Antonio debe probar**
1. Instala la v0.29.
2. Propiedades del proyecto (clic en vacío) → «Emplazamiento»: marca «Georreferenciado», sistema ETRS89 UTM 29N y pon las coordenadas de un solar tuyo de Punta Umbría (del catastro o del levantamiento), y su cota. ¿Salen la latitud y la longitud que esperas?
3. Exporta el IFC (4.3) y ábrelo en tu ArchiCAD y en Revit: ¿lo abren? ¿Aparece en su sitio (en ArchiCAD, «Ubicación del proyecto»; en Revit, «Ubicación»)? Si alguno no lo abre, prueba «Exportar IFC4 (compatibilidad)» y dime cuál y qué versión.
4. Si tienes BIMcollab Zoom, Solibri o un visor web (por ejemplo, el de That Open o xeokit), ábrelo ahí también: los árboles deben salir como vegetación y el coche como vehículo.

## 2026-10-20 (madrugada) · Planos completos: secciones y alzados en planos, tablas y mediciones de todo, alturas en sección (v0.28)

Primer bloque de los cinco que Antonio pidió en orden (planos completos, IFC 4.3, bloque E, CTE, librería AD5). Decisiones suyas: **D3 → IFC 4.3**; **D4** (nombre) pendiente, con una propuesta de nombres (Alarife, Tapial, Odiel…) enviada en el chat.

**Hecho**
- **Secciones y alzados en los planos.** En el panel del plano, «Añadir vista» ofrece las plantas y también cada sección y alzado. Al colocarla se calcula una vez lo que ocupa (recorte), con las cotas de nivel de la derecha enteras; luego se arrastra, se recorta y se titula como una planta («SECCIÓN A», «ALZADO SUR»). Doble clic en la vista abre la sección. Borrar una sección quita sus vistas de los planos. PDF y DXF de los planos las llevan.
- **Exportar una sección o un alzado** a PDF, DXF o SVG (Archivo → «Exportar sección o alzado», con la pestaña de la sección delante), con las fases que muestra la vista.
- **Alturas en sección**, automáticas (se apagan con «Acotar alturas» en las propiedades de la sección): la cadena de alturas entre plantas a la izquierda y, en las secciones, la **altura libre de cada local cortado**, medida en el propio corte: de la cara superior del suelo a la cara inferior de lo que haya encima (o hasta la altura propia del local, si la tiene, como un falso techo).
- **Tablas nuevas**: Pilares y vigas (nº, longitud, volumen), Cubiertas (pendientes, alero, superficie en planta e inclinada), Escaleras (tabicas, huella, ancho y si cumple el DB-SUA) y Muros cortina. En el navegador y para colocar en los planos.
- **Mediciones BC3**: capítulo **00 Demoliciones** en las reformas (muros y forjados a derribar en m², carpinterías a desmontar, pilares y vigas en m³), y lo existente que se conserva ya no se mide; capítulos nuevos de **Estructura** (hormigón y madera en m³, acero en kg), **Cubiertas** (m² inclinados), **Escaleras y barandillas** y **Muros cortina**.
- Demo: plano **A-02 «Alzado sur y sección A»** a 1:100.
- Recuperadas dos pruebas del formato que se habían perdido al juntar las ramas (capas y dibujo 2D en ficheros antiguos; planos, vistas y cajetín).
- Formato `.archisim` **versión 10** (vistas de secciones, «acotar alturas»); los de la 9 se abren tal cual. Sin cambios en el IFC. Versión 0.28.0.

**Pendiente / limitaciones conocidas**
- Acotar a mano sobre una sección (cotas propias, textos): la línea de órdenes todavía no dibuja en las secciones.
- Una vista de sección en un plano no tiene fase de reforma propia (muestra todo).
- El recorte de una sección en un plano se calcula al colocarla: si el edificio crece, quita y vuelve a poner «Recorte propio».

**Antonio debe probar**
1. Instala la v0.28 (se publica sola).
2. Abre la demo y el plano **A-02**: alzado sur y sección A a 1:100. ¿Grosores, rótulos y cotas como los pondrías en un plano de proyecto?
3. En un plano tuyo: panel «Añadir vista» → elige «Sección A» o un alzado, escala 1:50, «Colocar en el plano». Arrástrala y recórtala. Exporta el plano a PDF y a DXF.
4. Abre la Sección A: a la izquierda la altura entre plantas; en cada local, su **altura libre**. ¿Es la que medirías tú? Pon a un local una altura propia de 2,50 (falso techo) y mira cómo cambia.
5. Navegador → Tablas → **Escaleras** y **Pilares y vigas**; Archivo → Exportar mediciones (BC3) y ábrelo en Presto o Arquímedes. En un proyecto con fases, marca un tabique «A derribar»: debe salir en el capítulo 00 y no en el 01.

## 2026-10-19 (noche) · Las cuatro ramas juntas en `main`, con un solo local (v0.27)

Antonio dio luz verde para unificar los locales y fusionar en `main` las PR #19 (fase 2), #20 (revisión R1–R11), #21 (fase 3, documentación) y #22 (fase 4, colaboración). Se hizo en la rama `bloque/fusion` y, con todo comprobado, se subió a `main`.

**Hecho**
- **Un solo local.** Las ramas de la fase 2 y de la fase 3 habían hecho cada una su local (`Space` y `Room`) y las dos guardaban «versión 7». Queda el de la fase 3 (`Room`: huecos para pilares y patinillos, sigue a sus muros, acabados, etiquetas, cuadro de superficies, BC3) con lo que solo tenía el de la fase 2:
  - la **herramienta Local (Z)** de la caja, con sus tres métodos (recinto, polígono, rectángulo) y nombre, uso y altura elegidos antes de hacer clic; la orden **LOCAL** de la línea de órdenes sigue igual;
  - la **lista de usos del proyecto** (R3) en las propiedades del proyecto y el desplegable «Uso» del local;
  - **superficie construida** (a ejes de los muros que lo rodean) junto a la útil, el GlobalId, cambiar de planta, y **«Rótulo al centro»**;
  - número **único en su planta** (como pedía la fase 2) y «ese recinto ya tiene un local» al repetir clic;
  - el rótulo se arrastra por su asa, y no puede salir del local (de él se vuelve a buscar el recinto cuando cambian los muros).
- **Formato `.archisim` versión 9.** Abre los ficheros de la versión 7 de las dos ramas y los de la 8: los locales de la fase 2 pasan a ser locales sin seguir a los muros, con su altura y su rótulo, y `space_usages` pasa a `room_usages`. Comprobado con ficheros de verdad, generados con el programa de cada rama (fase 2, v7; fase 3, v7; revisión, v8): los tres se abren con sus 4 locales y su IFC valida.
- **IfcSpace unificado:** huecos, acabados (`Pset_SpaceCoveringRequirements`), altura propia o hasta la planta superior, superficies útil y construida, y `ArchiSim_Space` (rótulo, si sigue a los muros, si la altura es propia) para que la ida y vuelta salga idéntica.
- **Encajes entre fases** que ninguna rama podía ver sola:
  - las secciones y alzados usan las plumillas de su escala (a 1:100, las finas) y rotulan el título con el trazo técnico, como las plantas;
  - pilares y vigas, mobiliario, muros cortina, barandillas, marcas de sección y norte van en el DXF en capas propias (`A-ESTRUCTURA`, `A-MOBILIARIO`, `A-MURO-CORTINA`, `A-BARANDILLA`, `A-SECCION`, `A-NORTE`), no en `A-OTROS`;
  - **Visibilidad** de cada vista (y de cada vista en un plano): además de muros, cotas…, ahora se pueden ocultar pilares y vigas, cubiertas, escaleras, muros cortina, barandillas, objetos y mobiliario, terreno y marcas de sección;
  - las órdenes de edición 2D (`D` desplazar, `CP` copiar, `GI` girar) mueven, copian y giran también pilares, vigas, cubiertas, escaleras, muros cortina, barandillas, objetos, terreno y secciones (escalar y simetría siguen siendo solo para muros, forjados y dibujo 2D); un forjado inclinado se lleva su flecha de pendiente;
  - con las teclas de ArchiCAD, las letras de las herramientas nuevas (I, G, Z, S, T, E, R, U, B, O) cambian de herramienta; mientras se dibuja una viga, escalera, barandilla, muro cortina o sección, lo tecleado son medidas, no órdenes;
  - en 3D, la caja de sección (fase 2) recorta también los modelos vinculados (fase 4) a la hora de elegir;
  - soltar un DXF en la ventana lo importa como dibujo 2D (fase 3); con la herramienta Terreno activa o un terreno seleccionado, como topografía (fase 2). Un DWG, siempre como topografía (avisa de que hay que pasarlo a DXF).
- **Demo:** los locales de la fase 3 con los nombres de la fase 2 (que casan con el mobiliario: estar-comedor y cocina al norte, dormitorios al sur) y sus acabados; el texto «PLANTA BAJA» apartado de las cotas del terreno.
- El IDS de ejemplo admite mesetas de escalera como forjados. La persona y el coche del jardín salen como elementos genéricos (`IfcBuildingElementProxy`), que ese IDS prohíbe: es un hallazgo real, y la prueba lo espera.
- Versión **0.27.0**. Comprobado: `cargo fmt`, `clippy -D warnings`, todas las pruebas; demo validada con IfcOpenShell (también las reglas EXPRESS); ida y vuelta idéntica salvo la fecha; importación; DXF con ezdxf; PDF con qpdf; la casa dibujada con la app y su IFC; ventana real abierta con Xvfb.

**Decisiones tomadas por mí (cámbialas si no te convencen)**
- Un clic **dentro** de un local selecciona el local (después de los muros, antes del forjado), como en la fase 3; en la fase 2 seleccionaba el forjado. Al forjado se llega por su borde.
- Un local nuevo sin altura propia llega **hasta la planta superior**; en la última planta, 2,50 m (la fase 2 usaba 3,00 m).
- El tipo predefinido del IfcSpace es `SPACE` (la fase 3 escribía `INTERNAL`).

**Pendiente / limitaciones conocidas**
- Las **secciones y alzados no se pueden colocar en los planos** todavía (los planos solo admiten plantas); tampoco se exportan a PDF/DXF desde la app (sí a SVG desde la línea de órdenes).
- Las **tablas y el BC3** no cuentan pilares, vigas, cubiertas, escaleras ni muros cortina.
- Las vistas colocadas en un plano no tienen fase de reforma propia (muestran todo).
- Lo pendiente de cada rama sigue igual (ver sus entradas): bloque E de familias, cotas de altura en sección, holguras y reglas por disciplina en interferencias, bSDD, 4.5–4.7.

**Antonio debe probar**
1. Instala la v0.27.0 (se publica sola al subir a `main`): en el Mac, `curl -fsSL https://github.com/stronkel/archisim/releases/latest/download/instalar-mac.sh | bash`; en Windows, `ArchiSim-Windows.exe` de la página de versiones.
2. **Tus ficheros de antes:** abre cualquier `.archisim` que guardaras con las versiones de prueba de las PR #19, #20, #21 o #22. Deben abrirse con sus locales. Guárdalo y vuelve a abrirlo.
3. **Locales:** herramienta **Local (Z)**, «Recinto», elige el uso «Cocina» antes de hacer clic y pincha dentro de una habitación: sale con nombre y uso; repite el clic: «ese recinto ya tiene un local». Prueba «Rectángulo». Con un local seleccionado mira Propiedades: superficie útil y construida, acabados, «Sigue a los muros», «Rótulo al centro». Escribe `LOCAL` en la línea de órdenes y haz clic en otra habitación: debe salir el mismo tipo de local.
4. **Usos:** sin nada seleccionado, «Usos de los locales» → añade el conjunto «Oficinas»: el desplegable «Uso» de la herramienta y de cada local los ofrece.
5. **Visibilidad:** en las propiedades de la vista, quita «Objetos y mobiliario» y «Terreno»: la planta debe quedar limpia. Haz lo mismo en la vista del plano A-01 y exporta el plano a PDF.
6. **DXF:** exporta la planta baja a DXF y ábrela en AutoCAD: ¿pilares, mobiliario, barandilla y muro cortina en sus capas?
7. **Órdenes sobre elementos nuevos:** selecciona los dos pilares del porche y escribe `GI` (girar) 90: deben girar con su sección.
8. Repasa la decisión del clic dentro del local (arriba): ¿prefieres que dentro se elija el forjado, como en la fase 2?

## 2026-10-19 (mañana) · Revisión de Antonio sobre v0.25 (R1 a R11, rama `bloque/revision-19oct`)

Antonio revisó la fase 2 nocturna y pidió once cambios (apuntados en `docs/HOJA_DE_RUTA.md` como R1 a R11). Están todos hechos, en la PR #20 (sobre la rama de la PR #19).

**Hecho**
- **R1 · Líneas de ayuda de alineación** (como las guías de ArchiCAD y Revit): al dibujar cualquier cosa por puntos (muros, forjados, cubiertas, locales, cotas, escaleras, barandillas…), los puntos ya dibujados y los últimos puntos de los elementos que el cursor ha tocado (extremos, esquinas, puntos medios, el punto 0; recuerda ocho) prestan su línea horizontal y vertical. Si el cursor pasa cerca, se engancha y aparece la guía azul discontinua desde ese punto (con un circulito en él). Si además va por la línea de rastreo del tramo, se engancha justo donde se cruzan: así el último muro de una vivienda termina en línea con la primera esquina. Libre, se engancha al cruce de una guía horizontal y otra vertical. Los forzados a objeto mandan sobre las guías; se apagan con «Rastreo» en la barra inferior o manteniendo Mayúsculas. El cursor muestra «Alineado con un punto».
- **R2 · Cotas re-anclables**: con una cota seleccionada, cada punto medido es un asa (como los extremos de muro): se arrastra a otro punto (esquina, cara, extremo, punto 0…, con los forzados) y la cota pasa a medir hasta él, sin borrarla; su línea se queda donde estaba. Mientras se acota, el elemento bajo el cursor enseña con puntos azules sus vértices, los sitios donde la cota puede anclarse.
- **R3 · Usos de local propios del proyecto**: en las propiedades del proyecto (sin nada seleccionado), grupo «Usos de los locales»: la lista de usos que ofrece el desplegable del local. Se quitan con ✕, se añaden escribiendo uno nuevo e Intro, y con «Añadir conjunto» se suman de golpe los habituales de Oficinas, Docente, Sanitario, Comercial, Hostelería o Industrial (y Vivienda, la de siempre). Se guarda con el proyecto (`.archisim`, campo `space_usages`).
- **R4 · Terreno editable en planta** (sin la lista de puntos en Propiedades):
  - Herramienta Terreno con dos modos: **Puntos** (un clic, un punto a la cota escrita) y **Línea de nivel** (una curva de varios clics, Intro o doble clic para terminarla; todos sus puntos a la cota escrita, uno cada metro como mucho). Si la planta ya tiene terreno, lo que dibujas se le añade; un clic sobre uno de sus puntos le pone la cota escrita. Si no hay terreno, se crea en cuanto hay superficie: Intro con tres puntos, o al terminar una segunda línea a otra cota.
  - Con la flecha y el terreno seleccionado se ven sus puntos con su cota y las líneas dibujadas (en marrón). Clic justo sobre un punto lo elige (Mayús: añadir o quitar); clic sobre una línea elige todos sus puntos. En Propiedades, «Puntos elegidos» con **una sola casilla de cota** para todos; Supr o «Quitar del terreno» los borra (las líneas se acortan con ellos). Los puntos se siguen arrastrando para moverlos.
  - Las líneas se guardan en el `.archisim` (campo opcional `lines` del terreno) y en el IFC (`ArchiSim_Terrain.Lines`), y vuelven al importar. La demo lleva una línea a −0,05 al norte.
  - Pendiente (con R9): crear las líneas con la varita sobre un dibujo CAD importado.
- **R5 · Seleccionar en secciones y alzados**: en la pestaña de una sección o un alzado, el elemento bajo el cursor se tiñe de azul (y el cursor pasa a mano); clic lo selecciona (lo cortado manda sobre lo que se ve detrás; Mayús añade o quita; clic en vacío o Esc deselecciona) y sus propiedades salen a la izquierda como en planta, para cambiarlas desde ahí. Lo seleccionado se ve con su corte perfilado en azul y sus caras vistas teñidas. Supr lo borra. Aún no se mueve ni se estira arrastrando en la sección (eso, si lo quieres, es otro paso).
- **R6 · Encuentro de muros con forjados** (como ArchiCAD, por prioridad de capa): donde un muro y un forjado ocuparían el mismo sitio, cada capa del muro se compara con cada capa del forjado que pisa; se queda el sitio la de más prioridad (la del material o, si no tiene, la de su función: estructura 900, soporte 700, aislante 500, lámina/cámara 300, acabado 100) y, a igualdad, el forjado. La capa del muro entra en el forjado desde donde está el muro (desde abajo si está debajo, desde arriba si sigue por encima), capa a capa mientras gane, y se para en la primera que pierde. Así:
  - Un tabique hasta la cota de la planta de arriba llega a la cara inferior del hormigón: su ladrillo atraviesa el enlucido del techo (que se corta contra él) y su yeso para debajo del enlucido. No asoma por encima del forjado.
  - Un muro de dos plantas pasa por el forjado intermedio: el hormigón lo corta, y por arriba su ladrillo baja atravesando solado y mortero hasta el hormigón (el solado se corta contra el muro).
  - Si el muro no cubre todo el grueso de una capa (acaba a media capa), esa capa es del forjado.
  - Se ve en 3D, secciones y alzados, y en el IFC: el muro y el forjado llevan restado lo que pierden (`IfcBooleanResult` con prismas exactos) y sus volúmenes netos lo descuentan; IfcOpenShell da los mismos volúmenes. Al importar un IFC propio, los encuentros se recalculan (sin avisos).
  - La demo ahora sube fachadas y tabiques hasta la cota de Cubierta (como se haría en ArchiCAD) y el forjado de cubierta los recorta: en la Sección A el tabique central llega al hormigón.
  - Límites: solo muros rectos y forjados horizontales (los muros curvos y los forjados inclinados se siguen solapando); un borde de forjado oblicuo al muro corta el muro en escuadra; la cubierta inclinada sigue con «Bajo cubierta» (recorta el muro bajo toda la cubierta, sin comparar capas). El cuadro de prioridades con barras (R7) permite ajustarlas de forma visual.
- **R7 · Cuadro de prioridades con barras** (como el de ArchiCAD): en las propiedades del proyecto (sin nada seleccionado), grupo «Encuentros» → **«Prioridades de intersección…»** (también desde el material, en «Tipos y materiales»: «Ver todas las prioridades…»). Una fila por material de los muros y forjados, ordenadas de más a menos prioridad, con su color y una **barra de 0 a 999**: arrastrar o hacer clic sobre ella le da prioridad propia (de 10 en 10, barra azul); sin prioridad propia la barra es gris y llega a la de la función de sus capas (si está en capas de funciones distintas, «según capa»). En la escala de arriba, las marcas de cada función (acabado 100, lámina 300, aislante 500, soporte 700, estructura 900). «↺» devuelve un material a su función; «Todas según la función de la capa» quita todas las propias de una vez (un solo deshacer). Al pasar el ratón por el nombre, dónde se usa. Todo cambio rehace al momento las uniones en T y los encuentros con forjados en planta, 3D, secciones e IFC.
- **R8 · Galería de objetos con carpetas y vista previa** (como la biblioteca de ArchiCAD):
  - En la herramienta Objeto (y en las propiedades de un objeto), una tarjeta con el **dibujo en planta** del tipo, su ruta («Mobiliario › Camas») y un botón que abre la **galería**: a la izquierda las categorías **Mobiliario, Sanitarios, Entorno, Gente y Vehículos** con sus carpetas (Camas, Sofás y sillones, Mesas, Sillas, Armarios, Estanterías, Cocina, Electrodomésticos; Inodoros y bidés, Lavabos, Duchas y bañeras; Vegetación, Mobiliario urbano; Personas; Turismos, Bicicletas), a la derecha los dibujos, y arriba un buscador. Recuerda la carpeta abierta.
  - La galería ofrece los tipos del proyecto **y los de la biblioteca de ArchiSim que el proyecto aún no tiene** («biblioteca» en la nota): al elegir uno se carga en el proyecto (un solo deshacer). Así los proyectos antiguos o importados también tienen árboles, gente y coches.
  - Familias nuevas (recetas propias): **Estantería**, **Mueble alto de cocina** (discontinuo en planta), **Árbol** (copa y tronco; tipos de 6 m, 12 m y palmera), **Arbusto**, **Seto**, **Banco**, **Persona** (adulto y niño), **Turismo** (y furgoneta) y **Bicicleta**; además, «Sillón» y «Librería 160» como tipos nuevos de familias que ya había. Las familias llevan una línea nueva `folder` con su carpeta.
  - Árboles, personas y vehículos colocados con la herramienta **se apoyan en el terreno** que haya debajo.
  - IFC: la vegetación sale como `IfcGeographicElement` y gente y vehículos como `IfcBuildingElementProxy`, con su tipo y su familia; se leen de vuelta. El validador los comprueba como objetos.
  - La demo tiene ahora jardín: dos árboles, dos arbustos junto a la entrada, una persona entrando, un coche en la parcela y muebles altos en la cocina.
  - Límite: el 3D de las familias solo sabe hacer cajas, así que árboles y personas son «de bloques»; para copas redondas y ruedas haría falta enseñar al lenguaje cilindros y esferas (lo propongo para el bloque de familias).
- **R9 · Importar la topografía desde DXF (y CSV/TXT)**: Archivo → **«Importar topografía (DXF, CSV)…»** (o soltar el DXF en la ventana). Se abre una ventana con las **capas del dibujo** (puntos con cota, curvas, textos de cota y rango de cotas de cada una) y se marcan solas las que parecen del levantamiento; lo dibujado a cota 0 (edificios, viales) queda fuera. Lee puntos (`POINT`), bloques de punto con la cota en la inserción o en un atributo (`COTA`, `Z`…), caras 3D (TIN), polilíneas 2D con elevación y 3D (sus vértices; si están todas a una cota, son además **curvas de nivel**), líneas, y textos con número para dar cota a puntos dibujados planos («643,25» a menos de 2 m). Opciones: unidades del dibujo (si el fichero no las dice), distancia mínima entre puntos para aligerar, **qué cota del levantamiento es el ±0,00** (propone el metro entero por debajo del punto más bajo), equidistancia (propone la de las curvas del dibujo) y centrar el levantamiento en el origen del proyecto (las coordenadas UTM se quedan en un número redondo que se muestra). Crea el terreno de la planta (o lo añade al que hay), con las curvas como líneas de nivel editables (R4). Las listas de puntos CSV/TXT (con número de punto y código, coma decimal, cabecera) se leen igual, con la opción de norte primero.
  - El **DWG** es un formato cerrado: el programa explica que hay que guardarlo como DXF (o pasarlo por el ODA File Converter, gratuito). Leer DWG directamente pediría una biblioteca externa (LibreDWG, GPL); queda como propuesta.
  - De paso, la triangulación del terreno es ahora mucho más rápida (20 000 puntos en 0,02 s; antes 3 s) y completa siempre el contorno convexo (la anterior podía perder triángulos finos del borde).
  - Crate nuevo `archisim-dxf` (sin dependencias), con ficheros de prueba generados por `scripts/make_dxf_fixtures.py` (formatos R12 y R2018).
- **R10 · Una sola cubierta en L (y en T, U, cruz…) con limahoyas**, como pediste:
  - La herramienta Cubierta (Edificio, Polígono o Rectángulo) acepta ya contornos con esquinas entrantes. Los faldones se calculan con el **esqueleto recto ponderado**: cada lado avanza hacia dentro según su pendiente (los piñones no se mueven) y barre su faldón; salen **limatesas** en las esquinas salientes, **limahoyas** en las entrantes y las cumbreras donde se encuentran, con pendientes distintas por lado si las pones. El alero y el vuelo sobre los piñones siguen al faldón que llega (en esquina saliente el más bajo, en entrante el más alto). Las cubiertas convexas siguen calculándose como antes (no cambian los proyectos hechos).
  - **Mover limatesas y limahoyas a mano**: con la cubierta seleccionada, en la planta salen puntos azules donde se juntan limatesas, limahoyas y cumbrera; al arrastrar uno, los faldones que llegan a él cambian de pendiente para pasar por el punto nuevo a la misma altura (por ejemplo, alargar una cumbrera haciendo más empinado el faldón del testero, o descentrarla). Un deshacer.
  - Planta de cubiertas, 3D, secciones, IFC (un `IfcSlab` por faldón) e importación funcionan igual. «Bajo cubierta» recorta cada muro solo con los faldones que tiene encima (validado con IfcOpenShell en una casa en L).
  - Límite: un muro que pasa por debajo de una limahoya (cruzando de un faldón a otro de alas distintas) se recorta con el más bajo de los dos, no siguiendo la V; los muros de fachada y los que acaban en la esquina entrante quedan bien.

- **R11 · Tipos de muro cortina y su editor** (como el de ArchiCAD, más sencillo y legible):
  - Un muro cortina es ahora una línea con su pie y su coronación, y **todo lo demás es de su tipo**, que se guarda en el proyecto y se elige en Propiedades con su alzado (como los tipos de muro). La biblioteca trae cinco: «Montante y travesaño 120 × 150», «Fachada con antepecho opaco», «Con tapajuntas 150», «Ventanal corrido» y «Con lamas horizontales». Los proyectos de la v0.25 se abren con un tipo por cada combinación de medidas que tenían (misma geometría).
  - Ventana **Vista → «Tipos de muro cortina…»** (o «Editar tipo» desde la herramienta o el muro seleccionado, que abre con su largo y alto como muestra). A la izquierda los tipos con su miniatura y cuántos muros los usan (Nuevo, Duplicar, Borrar si no se usa); en medio el tipo, de arriba abajo:
    1. **Esquema: columnas y filas** — a lo largo y en altura, paños fijos desde el inicio o desde abajo (un módulo de puerta, un antepecho de 1,00…) y el resto «iguales, sin pasar de» una medida o «en N partes iguales».
    2. **Marcos** — marco perimetral, montantes y travesaños, cada uno con ancho visto × fondo y material.
    3. **Uniones** — montantes corridos (los travesaños van entre ellos) o travesaños corridos (ventanal corrido).
    4. **Paneles** — los tipos de panel (vidrio, antepecho…: nombre, espesor, material) y, si hay más de uno, qué panel lleva cada fila de la muestra (las de más arriba repiten la última).
    5. **Accesorios** — tapajuntas exteriores sobre cada perfil y lamas horizontales de sombra (vuelo, espesor, separación, distancia al marco, material).
  - A la derecha, **siempre al día**: alzado exterior con las medidas de paños y filas, detalle en planta, sección vertical y 3D, sobre una muestra cuyo largo y alto se pueden cambiar. Cada cambio es un paso de deshacer y lo siguen todos los muros del tipo; si alguno se quedara sin sitio entre marcos, el cambio no se hace y se avisa.
  - Planta (corta lo que atraviesa el plano de corte: marcos y tapajuntas con su trama, panel opaco con la suya, vidrio en línea; lamas vistas por debajo), 3D, secciones e IFC: `IfcCurtainWallType` con sus propiedades `ArchiSim_CurtainWallType` (se leen de vuelta, materiales por nombre, se usen o no), `IfcMember` (marcos y tapajuntas), `IfcPlate` (paneles, con el nombre de su tipo de panel) e `IfcShadingDevice` (`LOUVER`) para las lamas. Validado con IfcOpenShell (volúmenes de cada pieza).
  - Formato `.archisim` versión 8 (`curtain_types`; los muros cortina llevan `type`).
  - Límites: los paneles van todos centrados en el fondo del marco; el panel se elige por filas (no por paño suelto) y las divisiones no se repiten en patrón (fijos + resto). Si echas en falta paneles por paño, puertas en el muro cortina o esquinas entre dos muros cortina, es el siguiente paso.
**Antonio debe probar**
1. **Guías**: herramienta Muro, dibuja tres lados de un rectángulo y, en el cuarto tramo, acércate a la vertical de la primera esquina: el cursor se engancha y sale la guía azul. Pasa antes el cursor por una esquina de otro muro y luego aléjate: su línea horizontal y vertical también guían. ¿Es como lo esperabas? ¿Las quieres también a 45°?
2. **Cotas**: en la demo selecciona la cota de 12,00 de la fachada sur y arrastra su extremo derecho a la esquina interior del muro: debe pasar a medir 11,735 sin moverse la línea. Con la herramienta Cota, pasa el cursor por un muro o una ventana: ¿se ven bien los puntos donde puede anclar?
3. **Usos**: sin nada seleccionado, baja en Propiedades a «Usos de los locales», añade el conjunto «Oficinas» y escribe un uso propio («Sala de lactancia», por ejemplo). Selecciona un local: el desplegable «Uso» ofrece los nuevos. ¿Qué conjuntos echas en falta?
4. **Terreno**: en la demo, haz clic en el terreno (fuera de la casa) para seleccionarlo y luego sobre la línea marrón del norte: se eligen sus 25 puntos; escribe −200 en «Cota» y mira el 3D. Haz clic justo en un punto de la malla y dale otra cota. En un proyecto nuevo, herramienta Terreno, modo «Línea de nivel»: cota 0 y dibuja una curva, Intro; cota 1000 y otra curva más arriba, Intro: el terreno aparece con sus curvas cada 500. ¿Te sirve así para pasar un levantamiento a mano?
5. **Sección**: abre «Sección A» en el navegador, pasa el cursor por la casa (se tiñe lo que hay debajo) y haz clic en el muro cortado de la derecha: salen sus propiedades; cambia el «Desfase superior» y mira cómo se redibuja la sección. Haz clic en la ventana del fondo: se selecciona la ventana. ¿Echas en falta poder arrastrar en la sección (cambiar alturas con el ratón)?
6. **Encuentros**: abre la demo, «Sección A»: el tabique central llega al hormigón de la cubierta y el enlucido del techo se corta contra él. Prueba en un proyecto tuyo: muro de dos plantas atravesando un forjado (dibújalo en planta baja con restricción superior a la planta de arriba de la de arriba) y mira la sección: ¿se resuelve como lo haría ArchiCAD con esas prioridades? Exporta el IFC y ábrelo en ArchiCAD/Revit: los muros y forjados llevan su recorte.
7. **Prioridades**: sin nada seleccionado, Propiedades → «Encuentros» → «Prioridades de intersección…». Arrastra la barra del «Hormigón armado» a 500 (por debajo del ladrillo) y mira la Sección A: ahora el tabique atraviesa el hormigón de la cubierta. Vuelve con «↺». ¿Echas en falta algo del cuadro de ArchiCAD (por ejemplo, ordenar por nombre o filtrar por tipo)?
8. **Galería de objetos**: herramienta Objeto (tecla O): en Propiedades, pulsa el nombre del objeto y recorre Mobiliario, Entorno, Gente y Vehículos con sus carpetas; elige «Palmera» y colócala en el jardín (se apoya en el terreno). Abre un IFC importado o un proyecto antiguo: la galería ofrece igualmente toda la biblioteca. ¿Qué carpetas y objetos echas en falta para tus proyectos?
9. **Topografía**: Archivo → «Importar topografía (DXF, CSV)…» con un levantamiento tuyo en DXF (o el CSV que preparas para ArchiCAD). Revisa qué capas marca, pon la cota del ±0,00 que quieras y pulsa Importar. Mira la planta, el 3D y una sección. ¿Lee bien tus levantamientos (bloques de punto, textos de cota, curvas)? Si alguno falla, mándame el DXF (o uno parecido sin datos del cliente) y lo ajusto.
10. **Cubierta en L**: dibuja con Muro una vivienda en L, crea la planta de encima y, en planta baja, herramienta Cubierta (T) → Edificio → clic dentro: una sola cubierta con su limahoya. Mira la planta de cubiertas y el 3D. Pon a «piñón» los testeros de las alas en Propiedades. Selecciona la cubierta y arrastra el punto azul donde la limahoya llega a la cumbrera: ¿se comporta como esperabas para las geometrías especiales? Pulsa «Recortar los muros de debajo».
11. **Muros cortina**: herramienta Cortina (U): en Propiedades elige «Fachada con antepecho opaco» en la galería de tipos y dibuja un muro de 6 m; selecciónalo y pulsa «Editar tipo». En la ventana: cambia los paños a «en 5 partes iguales», añade un paño fijo de 900 al inicio, pon los travesaños corridos, activa tapajuntas y lamas, y en Paneles cambia la fila 2 a «Antepecho»; mira cada vez el alzado, la sección y el 3D. Duplica el tipo, renómbralo y dáselo a otro muro. ¿Es lo bastante claro comparado con ArchiCAD? ¿Qué echas en falta (paneles por paño, puertas en el muro cortina, esquinas)?

---

## 2026-10-19 (noche) · Fase 2 sin supervisión: pilares y vigas (2.5), locales (2.9), secciones y alzados (2.10), forjados inclinados (2.7), cubiertas inclinadas (2.4), escaleras y barandillas (2.6), terreno y norte (2.12), muros cortina (2.8), perfiles de acero (2.5), prioridades por material (2.3), puerta plegable, corredera empotrada, persiana y mobiliario (2.2), fases de reforma (2.11) y las cuatro mejoras de Antonio (v0.25, rama `bloque/fase2-noche`)

Antonio pidió avanzar «todo lo posible» en la fase 2 a partir del 2.2 mientras dormía, más cuatro mejoras pequeñas. Todo va en la rama `bloque/fase2-noche` (pull request para revisar), con commit y push tras cada avance. Esta entrada se completa conforme avanza la noche.

**Hecho**
- **Pilares y vigas (2.5)**, de punta a punta:
  - Modelo: tipos de pilar y de viga (nombre, material y sección rectangular, circular o perfil I/H), pilares (centro, giro, desfase de base y restricción superior como los muros: siguen las cotas de las plantas) y vigas (eje por dos puntos y cara superior sobre su planta; la sección cuelga). Se rechaza lo que no cabe (un pilar unido a una planta que quedaría sin altura, un alma más gruesa que el perfil…).
  - Plantilla: pilares HA 25×25, 30×30, 40×40, Ø30, HEB 160 y madera GL24h 20×20; vigas HA 30×50, plana HA 60×30, IPE 300 y madera GL24h 16×32 (materiales nuevos: «Acero S275» y «Madera laminada GL24h»). Al importar un IFC sin tipos de pilar y viga se añaden.
  - Formato `.archisim` **versión 7** (`member_types`, `columns`, `beams`); los ficheros anteriores se abren igual.
  - Planta: el pilar cortado por el plano de corte se dibuja con el relleno y la trama de su material y línea gruesa, **encima de los muros** (el hormigón atraviesa la fábrica); también los de otras plantas que el plano de corte atraviesa. Las vigas de la planta y las de la planta de encima (las del techo) se dibujan discontinuas; cortadas, rellenas.
  - 3D: pilares y vigas con el color de su material.
  - IFC: `IfcColumnType`/`IfcBeamType` con `IfcMaterialProfileSet` (perfil paramétrico `IfcRectangleProfileDef`, `IfcCircleProfileDef` o `IfcIShapeProfileDef`, compartido por el tipo), `IfcColumn`/`IfcBeam` extruidos de ese perfil, `Pset_ColumnCommon`/`Pset_BeamCommon` (`LoadBearing` = sí) y `Qto_ColumnBaseQuantities`/`Qto_BeamBaseQuantities` (longitud, área de la sección, volumen). Validado con IfcOpenShell (volúmenes incluidos).
  - Importación: pilares y vigas de cualquier programa (sección del perfil del material o de la extrusión; si no, la caja del sólido, con aviso); la ida y vuelta de ArchiSim sale idéntica.
  - Aplicación: herramientas **Pilar (I)** y **Viga (G)** en la caja. Pilar: clic en el centro; Espacio gira 90° el siguiente; por defecto llega hasta la planta superior. Viga: clic inicio, clic final, y sigue encadenando; Esc o clic derecho termina; dibujada en una planta, por defecto pertenece a la de encima (lleva su forjado, como en Revit). Fuerzan al centro y esquinas de los pilares y a extremos y punto medio de las vigas. Seleccionados: mover, copiar (Ctrl), estirar los extremos de una viga, borrar, Espacio (gira el pilar 90° / invierte la viga), cambiar de planta, y en Propiedades sus restricciones, giro, longitud, volumen y el grupo **Tipo** (nombre, material, forma y medidas de la sección, duplicar y borrar tipo), que cambia todos los elementos del tipo. En el navegador, categorías Pilares y Vigas con su número.
  - Demo: porche al sur con dos pilares HA 30×30 y una viga HA 30×50 bajo un forjado de cubierta.
- **Locales (2.9)**, como las zonas de ArchiCAD y las habitaciones de Revit:
  - Herramienta **Local (Z)**: por defecto, clic dentro de un recinto de muros y se crea el local por sus caras interiores (superficie útil); también por polígono o rectángulo. Número automático (el siguiente libre de la planta: 1, 2… o 0.01 → 0.02), nombre y uso (lista de usos habituales: Estar, Cocina, Dormitorio, Baño…; al elegir uso, el nombre lo sigue si no se había cambiado) y altura (por defecto, de la planta a la de encima). No deja crear dos locales en el mismo recinto.
  - En planta, el **sello** del local: número y nombre, y debajo «Su 12,45 m²», centrado (en un local en L, dentro de él). Se selecciona haciendo clic en el sello o en su borde (dentro del recinto sigue seleccionándose el forjado); el sello se arrastra por su asa, y «Rótulo al centro» lo devuelve. Mover, copiar (con número nuevo) y borrar como el resto.
  - Propiedades: número (único en la planta), nombre, uso, planta, altura, **superficie útil**, **superficie construida** (hasta los ejes de los muros que lo rodean), perímetro y volumen. En el navegador, «Locales (planta)» con cada local y su superficie.
  - **Rotulación técnica con letras**: el trazo propio de las cotas (UNE-EN ISO 3098) tiene ahora el alfabeto completo con ñ, tildes, ² y signos, para los nombres de locales (y las futuras etiquetas), igual en pantalla, en el SVG y en el futuro PDF.
  - IFC: `IfcSpace` agregado a su planta (número en `Name`, nombre en `LongName`, uso en `ObjectType`), extruido por su altura, con `Pset_SpaceCommon` y `Qto_SpaceBaseQuantities` (superficie útil y construida, perímetros, volumen); validado con IfcOpenShell. Se importan los `IfcSpace` de cualquier programa; la ida y vuelta de ArchiSim sale idéntica (también el sitio del sello).
  - Demo: cuatro locales (Estar-comedor, Dormitorio, Cocina, Dormitorio 2), numerados 0.01 a 0.04; las cotas de nivel se han apartado de los sellos.
- **Fases de reforma (2.11)**, como las de Revit o el estado de reforma de ArchiCAD, con la convención española de color:
  - Cada muro, forjado, puerta, ventana, pilar y viga es **Nuevo** (por defecto), **Existente** o **A derribar** (Propiedades → «Fases (reforma)», también con varios seleccionados). Las puertas y ventanas siguen a su muro al cambiarle la fase, y luego se les puede dar otra (una puerta nueva en un muro existente).
  - **Dibujar como**: en las propiedades de la vista, «Dibujar como: Existente» para levantar el estado actual; lo que se dibuje desde entonces nace existente (deshacer no lo cambia).
  - **Qué muestra la planta** (propiedades de la vista y, si el proyecto tiene fases, un desplegable «Fase» en la barra inferior): **Todo**; **Estado actual** (lo existente y lo que se derriba, sin lo nuevo); **Demoliciones** (lo que se conserva normal y lo que se derriba en **amarillo**); **Estado reformado** (lo que se conserva normal y lo nuevo en **rojo**, sin lo derribado). El 3D y la planta exportada siguen la misma elección.
  - IFC: la propiedad estándar `Status` de `Pset_WallCommon`, `Pset_SlabCommon`, `Pset_DoorCommon`… (`EXISTING`, `DEMOLISH`; sin ella, nuevo), que es como la leen Revit y ArchiCAD; se importa igual. Formato `.archisim`: lista `phases` (versión 7).
- **Secciones y alzados (2.10)**, dibujados de los mismos sólidos que el 3D y el IFC (nada se dibuja aparte):
  - Herramienta **Sección (S)** en la caja (grupo Vistas): dos clics, inicio y final; la sección **mira hacia la izquierda del trazo** (una flecha azul lo enseña mientras se dibuja) y recibe la siguiente letra libre (A, B…). Profundidad de vista elegible (2, 4, 8, 15 o 30 m; luego, cualquiera en Propiedades).
  - **Alzados**: botón «Alzados» en la caja o «Crear alzados» en el navegador: los cuatro (Norte, Sur, Este y Oeste) a 3 m del edificio, mirándolo, con la anchura y la profundidad justas para verlo entero (solo crea los que falten).
  - En planta, las **marcas**: la sección con línea de trazo y punto, tramos gruesos en los extremos y en cada extremo un círculo con su letra y la flecha hacia donde mira; el alzado, línea fina discontinua y un círculo con su inicial y su flecha. Se ven en todas las plantas; se seleccionan con un clic, se mueven, copian (Ctrl), estiran por sus extremos y borran como el resto; **doble clic abre su vista**. Propiedades: nombre, profundidad, longitud, «Abrir vista» e «Invertir» (que mire al otro lado).
  - **La vista**, en una pestaña propia (navegador → «Secciones y alzados», o el «+» de las pestañas), a 1:100 por defecto, con zoom, encuadre (Inicio), escala y «Líneas finas»: lo **cortado** con el relleno y la trama de cada material y línea gruesa, y línea fina entre capas (como en planta); lo que se ve **más allá**, hasta la profundidad, en blanco con sus aristas, y **sin líneas ocultas** (lo de delante tapa lo de detrás); el vidrio en azul claro; las **plantas** con línea de trazo y punto, su cota y su nombre. Sigue la fase elegida («Demoliciones», «Estado reformado»). En Propiedades, la altura del cursor respecto al ±0,00.
  - La línea de comandos `archisim demo` / `exportar` escribe también cada sección y alzado en SVG a 1:100 (`demo-seccion-a.svg`, `demo-alzado-norte.svg`…).
  - Formato `.archisim`: lista `sections` (versión 7). No van al IFC (son vistas, no edificio).
  - Demo: Sección A (estar y cocina, mirando al norte), Sección B (por el porche, mirando al oeste) y los cuatro alzados.
- **Forjados inclinados (2.7)**, para rampas y suelos en pendiente, con la flecha de pendiente de Revit:
  - Propiedades del forjado → grupo **Pendiente**: «Inclinado», **Pendiente (%)** (negativa: baja), **Sube hacia** (este, norte, oeste, sur) y, a título informativo, el ángulo y la cota más baja y más alta de la cara superior. «Cara superior» es la altura en el arranque de la flecha.
  - En planta, la **flecha de pendiente** con su porcentaje («10 %»), que sube en el sentido de la flecha; con el forjado seleccionado, sus dos extremos se arrastran para darle cualquier dirección (el porcentaje se mantiene). Mover y copiar el forjado se lleva la flecha.
  - Las capas mantienen su espesor perpendicular a la cara; los cantos quedan verticales, así que la planta sigue siendo el contorno. 3D, secciones y alzados, cota de nivel sobre la rampa (da la altura del punto) y el plano de corte (si corta la rampa, se ve cortada).
  - IFC: `IfcSlab` extruido verticalmente desde un perfil en ejes inclinados (lo que leen bien Revit y ArchiCAD), con superficies y volúmenes reales; validado con IfcOpenShell (volumen incluido). **Importación**: los forjados inclinados de otros programas (cara superior plana inclinada, por extrusión o por caras) entran inclinados con su flecha; antes se descartaban.
  - Demo: **rampa de acceso** a la puerta oeste, de −0,30 al ±0,00 con un 10 %.
- **Cubiertas inclinadas (2.4)**, por faldones, como la cubierta de varios faldones de ArchiCAD o la cubierta por contorno de Revit:
  - Herramienta **Cubierta (T)**: por defecto, clic dentro del edificio y la cubierta sale por las **caras exteriores de sus muros**, con 50 cm de alero, en la **planta de encima** (cubre los muros de la planta en la que se dibuja, como las vigas); también por polígono o rectángulo. Forma **a cuatro aguas**, **a dos aguas** (faldones en los lados largos, piñones en los cortos) o **a un agua**; pendiente en % (30 % por defecto); arranque (altura de la cara superior en el contorno). Tipo nuevo en la plantilla: «Cubierta inclinada de teja sobre losa HA».
  - Cada lado del contorno es **faldón** (con su pendiente) o **piñón**; los faldones se cortan entre sí en cumbreras y limatesas, y el alero y los vuelos de los piñones bajan con la pendiente. Las capas mantienen su espesor perpendicular al faldón; los cantos son verticales.
  - Propiedades: forma, pendiente de todos los faldones, alero, **cada lado** («30» o «piñón»), planta, arranque, tipo, superficie inclinada y en planta, cota de cumbrera y de alero, fase. Seleccionada: mover, copiar, arrastrar las esquinas del contorno, borrar, cambiar de planta. Navegador: «Cubiertas».
  - **Planta de cubiertas**: en la planta de la cubierta, cada faldón en tono claro con sus aristas, el alero algo más grueso, los muros bajo el alero discontinuos y en cada faldón una flecha hacia donde vierte el agua con su pendiente.
  - 3D, secciones y alzados la muestran (corte con sus capas). IFC: `IfcRoof` (tipo `HIP_ROOF`, `GABLE_ROOF` o `SHED_ROOF`) con un `IfcSlab` `ROOF` por faldón, cada uno con las capas del tipo, `Pset_RoofCommon` y `Qto_RoofBaseQuantities` (superficie inclinada y en proyección); validado con IfcOpenShell. ArchiSim la lee de vuelta como cubierta (`ArchiSim_Roof`); las cubiertas de otros programas entran como sus faldones (forjados inclinados).
  - Demo: el **porche** pasa a ser una cubierta de teja **a un agua** al 10 % que vierte hacia el sur, apoyada en la viga (que ahora sigue su cara inferior).
  - **Muros bajo cubierta** (recorte de 2.3/2.4): un muro recto puede ir «Bajo cubierta» (Propiedades → Restricciones): sube hasta la cara inferior de la cubierta y se recorta con sus faldones, así que los **piñones salen solos**. En la cubierta, botón **«Recortar los muros de debajo»** (los muros rectos de su planta y de la de debajo que quedan bajo ella). 3D, planta, secciones y alzados lo muestran; en el IFC, el cuerpo del muro recortado por un semiespacio por faldón (`IfcBooleanClippingResult`, como Revit), con su volumen exacto; validado con IfcOpenShell y leído de vuelta.
  - Demo: además del porche, una **caseta** en el jardín (cuatro tabiques bajo una cubierta de teja a dos aguas al 35 %, recortados: se ven los piñones en el Alzado Oeste).
  - Limitación: el contorno no puede tener esquinas entrantes (una casa en L lleva dos cubiertas, que se solapan en la limahoya); los muros curvos no se recortan.
- **Escaleras (2.6)**, por su **línea de huella**, con la comprobación del **CTE DB-SUA 1**:
  - Herramienta **Escalera (E)**: clic en el pie, clic en cada giro y doble clic, Intro o clic derecho en la llegada. Cada tramo de la línea es un **tramo** de la escalera; en cada giro, una **meseta** del ancho de la escalera (en L, cuadrada; en U, el trozo corto entre tramos forma parte de la meseta; en recta, una meseta intermedia si la línea tiene un punto en medio). Mientras se dibuja se ven los peldaños y una etiqueta «20 tabicas de 17,8 cm · 18 huellas de 28,0 cm ✓ CTE» (o el primer incumplimiento).
  - Llega por defecto a la **planta de encima** (sigue sus cambios de cota) o a una altura propia. **Todas las tabicas iguales**; cada tramo reparte sus huellas para llenarlo, lo más cerca posible de la huella pedida (28 cm por defecto). Losa de hormigón de 15 cm medida desde la garganta de los peldaños.
  - **CTE**: huella ≥ 28 cm, tabica 13–18,5 cm, 54 ≤ 2T+H ≤ 70 cm, ancho ≥ 1,00 m, ≥ 3 peldaños por tramo y ≤ 3,20 m por tramo (uso general); en **uso restringido** (vivienda) huella ≥ 22 cm, tabica ≤ 20 cm, ancho ≥ 0,80 m. Propiedades lo muestra con ✓/✗ y el porqué.
  - Propiedades: ancho, huella, losa, uso, planta, llegada, tabicas, huellas por tramo, mesetas, fase. Seleccionada: mover, copiar, arrastrar los puntos de su línea de huella, borrar. Navegador: «Escaleras».
  - **Planta**: contorno de tramos y mesetas, una línea en cada tabica, lo que queda por encima del plano de corte discontinuo tras la **línea de corte en zigzag**, y la línea de huella con un punto en el pie y flecha en la llegada.
  - 3D, secciones y alzados (con sus peldaños y losa). IFC: `IfcStair` (recta, de cuarto o media vuelta) con un `IfcStairFlight` por tramo (número de tabicas y huellas, tabica y huella) y un `IfcSlab` `LANDING` por meseta, `Pset_StairCommon`, `Pset_StairFlightCommon`, cantidades; validado con IfcOpenShell (volumen de cada tramo incluido). ArchiSim la lee de vuelta (`ArchiSim_Stair`).
  - Demo: **escalera exterior de acceso a la cubierta** por la fachada este: dos tramos (10 y 8 huellas) con meseta, 20 tabicas de 17,75 cm. Con un solo tramo el CTE no se cumplía (salvaba 3,55 m > 3,20 m): por eso la meseta.
  - **Barandillas** de acero a 90 cm sobre la línea de peldaños (CTE), por defecto a los dos lados (Propiedades: a los dos, izquierda, derecha o ninguna): pasamanos que sigue la pendiente de cada tramo, montantes cada metro como mucho, y en las mesetas un pasamanos horizontal en los bordes donde no llega ningún tramo. El CTE avisa si falta pasamanos (al salvar 55 cm o más) o si con 1,20 m de ancho solo hay en un lado. IFC: `IfcRailing` (`HANDRAIL`) dentro de la escalera, con `Pset_RailingCommon`.
  - Las **rampas** ya se dibujan con forjados inclinados (2.7). Pendiente: barandillas sueltas (de terraza o balcón) y de vidrio o con barrotes, peldaños compensados y de caracol, zancas de acero o madera, y ver la escalera desde la planta de llegada.
- **Terreno y norte (2.12)**:
  - Herramienta **Terreno (R)**: se escribe la cota del punto en Propiedades y se hace clic en su sitio, punto a punto (como un levantamiento); Intro o doble clic crea el terreno (tres puntos como mínimo). Los puntos se unen en triángulos (Delaunay) y forman la superficie; el terreno llega 1 m por debajo de su punto más bajo (para que las secciones lo corten con su trama).
  - **Planta topográfica**: curvas de nivel cada equidistancia (por defecto 0,50 m), acotadas («-0,30»; si son muchas, una de cada cinco más gruesa y acotada), los puntos con su cota y el borde del terreno discontinuo. En Propiedades: equidistancia, profundidad, cotas más baja y más alta y la **cota de cada punto** (editable); con el terreno seleccionado, sus puntos se arrastran.
  - Secciones y alzados lo cortan (tierra con su trama de puntos), el 3D lo muestra. IFC: `IfcGeographicElement` `TERRAIN` con superficie triangulada, validado; ArchiSim lo lee de vuelta.
  - **Norte real**: Propiedades → Proyecto → «Norte (°)», en sentido horario desde el arriba de la planta. Se dibuja la **flecha de norte** en las plantas exportadas, la brújula del 3D lo sigue y va al IFC (`TrueNorth`; también se lee al importar de otro programa).
  - Demo: parcela con 25 puntos que cae suavemente hacia el sureste (de -0,01 a -0,49) y norte a 12°.
- **Muros cortina (2.8)**:
  - Herramienta **Cortina** (tecla U): dos clics, inicio y final; el exterior queda a la izquierda del trazo, como en los muros. Mientras se dibuja se ven los montantes que tendrá.
  - El muro cortina reparte su largo en **módulos iguales** no mayores que el «módulo máximo» y su altura en **filas** no mayores que la «fila máxima» (como la retícula de Revit con «distancia máxima»). Montantes en cada línea (los de los extremos, enrasados con los extremos), travesaños entre montantes en cada fila (abajo y arriba enrasados) y un **vidrio** en cada paño, centrado en el fondo del perfil.
  - Propiedades: altura, desfase de base, módulo y fila máximos, ancho y fondo del perfil, espesor del vidrio, y la retícula resultante («4 × 2 (1.200 × 1.350 mm)»). Puede llegar **hasta una planta** («Llega a» en Propiedades), como los muros: sigue sus cambios de cota (la de la demo sigue a la planta Cubierta, con desfase hasta la viga). Se estira por sus extremos, se mueve, copia, borra y cambia de planta como lo demás.
  - Planta: montantes cortados con el color de su material y los vidrios como rectángulo fino; si el plano de corte no lo corta, su contorno visto (discontinuo si está por encima). 3D, secciones y alzados desde las mismas piezas.
  - IFC: `IfcCurtainWall` con sus `IfcMember` (`MULLION`) y `IfcPlate` (`CURTAIN_PANEL`), cada pieza con su material y cantidades (volúmenes comprobados con IfcOpenShell), `Pset_CurtainWallCommon` y `Qto_CurtainWallQuantities`; `ArchiSim_CurtainWall` para leerlo de vuelta como uno. Formato `.archisim` versión 7 (campo `curtain_walls`).
  - Demo: una mampara de vidrio cierra el lado este del porche, de la fachada al pilar y hasta la viga.
- **Perfiles de acero U, T, L y tubos (2.5)**: las secciones de pilares y vigas admiten además **UPN** (alma a un lado, alas hacia el otro), **T** (ala arriba), **angular L** de alas iguales o distintas y **tubos** rectangulares y circulares (huecos por dentro en planta, 3D e IFC: `IfcRectangleHollowProfileDef`, `IfcCircleHollowProfileDef`). Se eligen en el tipo (Sección: «Perfil U (UPN)», «Perfil T», «Angular L») con sus espesores; planta, 3D y secciones desde el contorno. IFC con sus definiciones paramétricas (`IfcUShapeProfileDef`, `IfcTShapeProfileDef`, `IfcLShapeProfileDef`, volúmenes comprobados) y lectura de vuelta, también de otros programas. Tipos nuevos en la plantilla: «Viga UPN 200», «Viga T 100», «Angular L 80×8», «Pilar tubo 100×100×5» y «Pilar tubo Ø114,3×5».
- **Prioridad de intersección por material (2.3)**, como la de ArchiCAD: en *Tipos y materiales… → Materiales*, cada material tiene «Prioridad de intersección» de 0 a 999. Vacía, manda la función de la capa (estructura 900, soporte 700, aislante 500, lámina o cámara 300, acabado 100), como hasta ahora; con número, manda el material: en las uniones en T una capa atraviesa las del otro muro de menor prioridad. Se guarda en el `.archisim` y en el IFC (`ArchiSim_Material`), y vuelve al importar.
- **La escalera en la planta de llegada (2.6)**: una escalera cuyo final está atado a una planta se dibuja también en esa planta, vista desde arriba (todos sus peldaños en continua, con su línea de huella y barandillas). En la demo, la escalera exterior aparece en la planta Cubierta.
- **Barandillas sueltas (2.6)**: herramienta **Barandilla** (tecla B): clic en cada punto, Intro/doble clic/clic derecho para terminar. Montantes en cada esquina y repartidos sin pasar de la separación pedida (1,50 m por defecto), pasamanos arriba, barra inferior a 10 cm y **barrotes que nunca dejan más de 10 cm libres** (CTE DB-SUA 1). Altura por defecto 1,10 m. Con «Vidrio» marcado (en la herramienta o en Propiedades), paneles de vidrio laminado entre montantes en vez de barrotes. En planta, el pasamanos visto y los montantes (rellenos si el plano de corte los corta); 3D, secciones y alzados desde las mismas barras. Se estira por sus puntos, se mueve, copia y cambia de planta. IFC: `IfcRailing` `GUARDRAIL` con su material, `Pset_RailingCommon` y `ArchiSim_Railing` para leerla de vuelta. Demo: barandilla alrededor de la cubierta plana, abierta donde llega la escalera exterior.
- **Objetos: mobiliario, sanitarios y cocina (2.2)**: herramienta **Objeto** (tecla O). Trece familias de sistema sin muro (`host none`), recetas de texto como las de puertas y ventanas: mesa (con 0 a 16 sillas alrededor), silla, sofá (1 a 5 plazas), cama (con almohadas y embozo en planta), armario (puertas y barra de colgar), muebles de cocina (con fregadero y placa opcionales), frigorífico, lavadora, inodoro, bidé, lavabo, plato de ducha y bañera, cada una con su símbolo en planta y su 3D. La plantilla trae 15 tipos («Mesa de comedor 160×90», «Cama doble 150×200», «Cama individual 90×190», «Muebles de cocina 240», «Plato de ducha 120×80»…). Se colocan con un clic (el lado de atrás en el punto, la flecha marca hacia dónde mira; Espacio gira 90°); se mueven, copian, giran (Espacio con la flecha) y cambian de planta; seleccionados, tienen dos **puntos de control** (como los de ArchiCAD): el del lado derecho estira el ancho y el del frente el fondo (si el tipo lo comparten otros objetos, se hace un tipo propio para no cambiarlos). En Propiedades, el tipo y sus medidas (cambian todos los objetos del tipo; «Tipo propio para este objeto» lo separa para cambiarlo solo). IFC: `IfcFurniture` (`TABLE`, `CHAIR`, `SOFA`, `BED`, `SHELF`) o `IfcSanitaryTerminal` (`TOILETPAN`, `BIDET`, `WASHHANDBASIN`, `SHOWER`, `BATH`) con su tipo, que lleva la receta, y vuelven al importar. Demo: muebles de cocina y frigorífico, sofá, mesa, una cama en cada dormitorio y un armario.
- **Puerta plegable (2.2, primera pieza de la librería)**: nueva familia de sistema «Puerta plegable» (de librillo), de 2 a 8 hojas iguales que se recogen hacia el lado de la mano; en planta, las hojas a medio plegar en zigzag con una flecha hacia donde se recogen (1:50 con cerco cortado, 1:100 solo las hojas); en 3D, las hojas cerradas. Nuevo tipo en la plantilla: «Puerta plegable 4 hojas 160×205» (marca P-05). IFC: `IfcDoor` con `FOLDING_TO_LEFT` / `FOLDING_TO_RIGHT` (y al importar, también `DOUBLE_DOOR_FOLDING`). Pasa la prueba de todas las combinaciones de opciones de las familias.
- **Puerta corredera empotrada (2.2)**: nueva familia de sistema: la hoja se esconde dentro del muro, en un armazón junto al hueco, hacia el lado de la mano. En planta, la hoja a medio meter y el armazón en discontinua; en 3D, la hoja cerrada. Tipo en la plantilla: «Puerta corredera empotrada 80×205». IFC como corredera (`SLIDING_TO_LEFT/RIGHT`). El muro aún no se aligera donde va el armazón.
- **Persiana enrollable con capialzado (2.2)**: la familia «Ventana practicable» (versión 4) tiene una sección «Persiana»: con ella marcada, el capialzado ocupa lo alto del hueco de obra (alto editable, 25 cm por defecto) y la ventana queda debajo; en planta, la persiana en discontinua por fuera del marco. Nuevo tipo en la plantilla: «Ventana practicable 2 hojas con persiana 120×150». Los proyectos ya hechos conservan su copia de la familia (sin persiana) hasta que se actualice.
- **Punto 0 del proyecto forzable** (mejora 1 de Antonio): el origen (0, 0) se dibuja como un hito (círculo con dos cuartos rellenos) y es un punto de forzado propio, «Punto 0 del proyecto», que alcanza desde algo más lejos que los demás, para empezar muros, líneas o cotas desde él.
- **Cotas azules con extremos arrastrables** (mejora 2), como los de Revit: cada cota temporal tiene dos círculos en sus extremos. El de la **referencia** se arrastra a cualquier punto que fuerce (esquina, cara, extremo de muro, punto 0…) y la cota pasa a medir hasta él; el del **elemento** salta a otra línea del propio elemento: en puertas y ventanas, la otra jamba o el **centro** del hueco; en muros, la otra cara o el **eje**. Después se escribe el valor como siempre. Las asas del elemento seleccionado (extremos de muro, esquinas) tienen preferencia sobre estos círculos. Lo elegido se mantiene mientras el elemento sigue seleccionado.
- **Líneas finas** (mejora 3): botón «Líneas finas» en la barra inferior (también en Vista y en las propiedades de la vista): todas las líneas de la planta a un píxel, sin grosor; apagado, cada línea con su grosor real a la escala de la pestaña. Para cuando haya grosores por pluma (D5), este mismo botón los alternará.
- **Caja de sección en 3D** (mejora 4), como la de Revit: botón «Caja de sección» en la barra inferior del 3D (y en las propiedades de la vista 3D). Todo lo que queda fuera de la caja se recorta; lo cortado se ve **macizo**, con la tapa del corte del color de cada material (no hueco), y con sus aristas. Cada cara tiene una **flecha azul** que se arrastra para moverla; en Propiedades, las seis caras en mm y atajos: **Todo el modelo**, **Selección** (la caja alrededor de lo seleccionado), **Planta activa** (de su cota a la de la planta de encima) y **Planta en 3D** (corta la planta activa por su plano de corte: una planta en perspectiva). Lo que queda fuera de la caja no se puede seleccionar. Al apagarla y volver a encenderla, vuelve donde estaba.
- Versión 0.25.0.

**Pendiente / limitaciones conocidas**
- Librería (2.2): falta el resto (premarco, tarjas, guías de persiana en 3D, puerta de dos hojas desiguales, corredera de hasta 4 hojas) más familias de objetos (mesas redondas, sillones, escritorio…) y crear tipos de objeto nuevos desde el diálogo de tipos.
- Muros cortina: solo rectos y con retícula regular; aún sin puertas o paneles opacos por paño, sin perfiles de distinta sección, sin unión con los muros de fábrica (se dibujan encima) y sin leer muros cortina de otros programas (se cuentan en el informe).
- Secciones: sin cotas ni textos propios todavía (3.2), sin línea de terreno, sin sombras; las secciones quebradas (con saltos) llegarán más adelante. Un alzado de un modelo grande pesa (cada cara se dibuja aparte): si la vista va lenta, se optimizará uniendo caras.
- Pilares y vigas aún no recortan muros ni forjados (en planta el pilar tapa el muro; en 3D y en el IFC se solapan) ni se unen entre sí.
- Cubiertas: solo sobre contornos convexos (una casa en L lleva dos cubiertas que se solapan; la limahoya de verdad, con una sola cubierta en L, espera a que Antonio diga cómo la quiere). Los muros curvos no se recortan bajo cubierta.
- Escaleras: falta la de caracol, el peldañeado compensado y las zancas metálicas o de madera.
- Terreno: falta importar levantamientos (DXF de curvas, CSV de puntos), según cómo le lleguen a Antonio.
- Objetos de otros programas (IfcFurniture sin la receta de ArchiSim) aún no se importan: se cuentan en el informe.
- Pilares y vigas inclinados: más adelante. Al importar de otro programa un perfil U o L, su giro de 180° (hacia qué lado mira el alma) no se distingue todavía.

**Antonio debe probar**
0. Fases (piensa en Poetas Andaluces): abre `demo.archisim`, selecciona todos los muros (ventana de selección) y ponlos en **Existente**; pon la tabiquería de un dormitorio **A derribar**; dibuja un tabique nuevo. En la barra inferior, «Fase»: mira **Demoliciones** (amarillo) y **Estado reformado** (rojo), en planta y en 3D. ¿Los colores y lo que aparece en cada estado son los que usáis en AD5? Exporta el IFC y comprueba en Revit/ArchiCAD si leen el estado (Status).
0. Locales: herramienta **Local** (tecla Z), clic dentro de cada recinto de una planta: ¿el sello (número, nombre, superficie útil) se lee bien a 1:50 y a 1:100? Cambia el uso en Propiedades y compara la superficie construida con la que medirías tú. Exporta el IFC y mira en Revit/ArchiCAD si salen como habitaciones/zonas con su número y nombre.
1. Descarga la versión de la rama (pull request «Fase 2 nocturna…», *Artifacts*) y abre `demo.archisim`: abajo, el porche con dos pilares cortados y la viga discontinua. En el navegador, Pilares (2) y Vigas (1).
2. Herramienta **Pilar** (tecla I): coloca pilares; Espacio los gira; cambia en Propiedades el tipo (galería con su sección). En la planta superior el pilar llega hasta ella: cambia la cota de esa planta en *Plantas…* y mira que el pilar la sigue (Propiedades → Altura).
3. Herramienta **Viga** (tecla G) en planta baja: une los centros de dos pilares. La viga sale discontinua (es de la planta de encima). Abre la Vista 3D.
4. Selecciona un pilar: en Propiedades → **Tipo**, cambia el ancho a 350: cambian todos los pilares de ese tipo. Prueba «Duplicar tipo» y «Perfil I / H».
5. *Exportar IFC* y ábrelo en **ArchiCAD y Revit**: ¿se ven pilares y vigas con su perfil, como pilares y vigas (no como objetos genéricos), con su material y el tipo con su nombre?
6. Pasa el cursor cerca del punto 0 (el hito de la esquina suroeste de la demo) con la herramienta Muro: debe engancharse a él («Punto 0 del proyecto» abajo a la derecha).
7. Selecciona una puerta: arrastra el círculo del extremo lejano de una cota azul hasta el punto 0 (o hasta la esquina exterior de la fachada) y el otro círculo hasta el centro de la puerta; escribe 2000 en la cota: el centro de la puerta debe quedar a 2 m de ese punto. Con un muro: arrastra su extremo propio al eje y el otro a cualquier punto.
8. Barra inferior → **Líneas finas**: la planta pasa a líneas de un píxel; otra vez, grosores reales. Prueba a 1:20 y a 1:100.
9. Vista 3D → barra inferior → **Caja de sección**: arrastra la flecha azul de la cara superior hacia abajo hasta ver el interior; gira la cámara. Prueba en Propiedades «Planta en 3D» y «Selección» (con un muro o un pilar seleccionado). ¿Las tapas del corte se leen bien como sección?
10. **Secciones**: en el navegador, «Secciones y alzados» → **Sección B** (pasa por el porche): ¿se lee como una sección vuestra? Mira el forjado de cubierta cortado con sus capas, la viga del porche cortada, el tabique y la puerta del fondo en vista. Abre **Alzado Sur**: fachada con sus dos ventanas. Cambia la escala a 1:50 y prueba «Líneas finas».
11. Herramienta **Sección** (tecla S): dibuja una línea de izquierda a derecha por tu casa (la flecha azul indica hacia dónde mira); doble clic en su marca abre la vista. Selecciónala, arrastra un extremo y vuelve a la pestaña: la sección se actualiza. Prueba «Invertir» en Propiedades.
12. **Rampa**: en `demo.archisim`, la rampa de la puerta oeste con su flecha «10 %». Selecciónala: en Propiedades → Pendiente, cambia a 8 y luego «Sube hacia: Norte»; arrastra la punta de la flecha en diagonal. Mírala en 3D y en «Alzado Oeste». Pon una cota de nivel encima (tecla N) a media rampa. Exporta el IFC: ¿Revit y ArchiCAD la leen como forjado inclinado?
13. **Cubierta**: abre un proyecto nuevo, dibuja cuatro muros en rectángulo y crea la planta de encima (*Plantas…*). En Planta baja, herramienta **Cubierta** (tecla T), clic dentro: cubierta a cuatro aguas en la planta de encima. En Propiedades cambia **Forma: a dos aguas**, la pendiente a 40 y el alero a 800; pon un lado concreto en «piñón». Pulsa **«Recortar los muros de debajo»**: los muros suben hasta la cubierta y aparecen los piñones (mira el 3D). Mira la **planta de cubiertas** (pestaña de la planta de encima), el 3D y una sección. Exporta el IFC: ¿Revit y ArchiCAD la leen como cubierta con sus faldones? ¿Cómo quieres resolver las casas en L (limahoyas): cubierta única con contorno en L, o dos cubiertas que se unen?
14. **Escalera**: en un proyecto con dos plantas, herramienta **Escalera** (tecla E) en la de abajo: clic, clic (gira 90°), clic e Intro: escalera en L con meseta. Mira la etiqueta mientras dibujas y, al acabar, el grupo «CTE DB-SUA 1» de Propiedades; prueba a acortar el tramo hasta que salte el aviso, y cambia el **Uso** a restringido. Mira la planta (línea de corte, flecha), el 3D y una sección por la escalera. En la demo, la escalera exterior de la fachada este; en la planta **Cubierta** se ve llegar (todos sus peldaños, desde arriba). Exporta el IFC: ¿Revit y ArchiCAD la leen como escalera con sus tramos y meseta?
15. **Terreno y norte**: en la demo, planta baja: curvas de nivel acotadas, puntos con su cota y la flecha de norte en la planta exportada (`demo.svg`, arriba a la derecha). Selecciona el terreno (clic en una zona vacía de la parcela) y cambia la cota de un punto: las curvas se mueven. Mira la **Sección A**: el terreno cortado bajo la casa. Prueba la herramienta **Terreno** (tecla R) en un proyecto nuevo con 5 o 6 puntos. Dime cómo te llegan normalmente los levantamientos (DXF con curvas, CSV de puntos…) para importarlos.
16. **Muro cortina**: en la demo, planta baja, la mampara del porche junto al pilar del sureste; mira el **Alzado Este** (retícula de 3 × 2) y el 3D. Selecciónala y cambia el módulo máximo a 600: la retícula se rehace. En un proyecto nuevo, herramienta **Cortina** (tecla U), dos clics. Exporta el IFC: ¿Revit y ArchiCAD lo leen como muro cortina con montantes y paneles? Dime qué modulaciones y perfiles usáis normalmente (anchos, fondos) para afinar los valores por defecto.
17. **Puerta plegable**: en un tabique, herramienta **Puerta** y en el selector de tipo «Puerta plegable 4 hojas 160×205». Mira el símbolo a 1:50 y 1:100 y cambia la mano con Espacio (las hojas se recogen al otro lado). En *Tipos y materiales…* cambia el nº de hojas (2 a 8). ¿El símbolo es el que usáis en AD5? Exporta el IFC y mira si Revit/ArchiCAD la reconocen como plegable.
18. **Persiana**: herramienta **Ventana**, tipo «Ventana practicable 2 hojas con persiana 120×150»; mira la planta (persiana en discontinua al exterior), el alzado y el 3D (capialzado arriba). En *Tipos y materiales…*, en cualquier ventana practicable, marca «Persiana enrollable con capialzado» y cambia su alto. ¿Cómo lo dibujáis en AD5 (capialzado visto en planta, guías)? ¿El capialzado debe ir dentro del hueco de obra, como ahora, o encima?
19. **Corredera empotrada**: en un tabique, tipo «Puerta corredera empotrada 80×205»; mira la planta a 1:50 (hoja a medio meter, armazón en discontinua) y cambia la mano con Espacio: el armazón pasa al otro lado. ¿Comprobamos que haya muro libre para el armazón y avisamos si no?
20. **Barandilla**: en la demo, planta Cubierta: la barandilla del perímetro con su hueco hacia la escalera; mira el Alzado Sur y el 3D. Selecciónala y cambia la altura a 900 o la separación de montantes. Herramienta **Barandilla** (tecla B) en un proyecto nuevo. Marca «Vidrio» y mira el 3D. ¿Qué otros rellenos usáis (chapa perforada, barrotes horizontales…)?
21. **Perfiles U, T, L y tubos** (también «Pilar tubo 100×100×5», hueco por dentro en planta): herramienta **Viga** con el tipo «Viga UPN 200», «Viga T 100» o «Angular L 80×8»; mira la sección transversal en una Sección y el 3D. En un tipo de pilar, cambia la Sección a «Angular L» y ajusta las alas. Exporta el IFC: ¿Revit/ArchiCAD reconocen los perfiles por su forma (UPN, T, L)?
22. **Prioridad de intersección**: en la demo, *Tipos y materiales… → Materiales*, pon al material del enlucido de la fachada prioridad 950: el ladrillo de los tabiques deja de entrar en la fachada (se queda en su cara). Bórrala y vuelve a entrar. ¿Qué valores usáis en ArchiCAD para hormigón, fábrica, aislante y acabados? Los pondría como prioridades de la plantilla.
23. **Mobiliario**: en la demo, planta baja: cocina, sofá, mesa y camas. Selecciona la mesa y cambia su largo a 2000 en Propiedades (grupo «Tipo»), o arrastra su punto de control derecho. Herramienta **Objeto** (tecla O): elige «Inodoro» o «Plato de ducha 120×80», Espacio para girarlo y clic contra la cara de un muro. Mira los símbolos a 1:50 y 1:100 y el 3D. ¿Son los símbolos que usáis? ¿Qué piezas echas en falta para un proyecto de vivienda? Exporta el IFC: ¿salen en Revit/ArchiCAD como mobiliario y aparatos sanitarios?

## 2026-10-19 · Fase 3 — documentación completa, con dibujo 2D al estilo AutoCAD (v0.25)

**Hecho** (bloques 3A a 3I de `docs/DOCUMENTACION.md`, rama `bloque/documentacion`)
- **Dibujo 2D y línea de órdenes al estilo AutoCAD**: línea de órdenes bajo el dibujo con alias en español e inglés (`L`, `PL`, `REC`, `C`, `A`, `EL`, `TX`, `SB`, `D`, `CP`, `GI`, `ES`, `SI`, `EQ`, `RR`, `AL`, `EM`, `CHA`, `MA`, `PA`, `JUN`, `DES`, `EST`, `LO`, `B`, `IP`, `DIV`, `DI`, `AA`, `LI`…), coordenadas tecleadas (`3000,2000`, `@1500,0`, `@2000<45`, distancia directa), Intro/Espacio para repetir, Esc, opciones clicables, orto (F8). Líneas, polilíneas con arcos y grosor, rectángulos, polígonos, arcos, círculos, elipses, puntos, textos de varias líneas, sombreados por recinto con tramas propias, directrices y nubes. Edición completa: desplazar, copiar, girar, escalar, simetría, alinear, desfase, recortar/alargar, empalme y chaflán, matriz rectangular y polar, partir, juntar, descomponer, estirar, longitud, igualar propiedades, dividir; distancia, área y lista. Forzados a objeto (final, medio, centro, cuadrante, nodo, intersección, perpendicular, tangente) sobre el dibujo y sobre muros y forjados. Pinzamientos para estirar. Las transformaciones valen también para muros, forjados, cotas y locales.
- **Capas de dibujo** (diálogo `CAPA`: color, grosor, tipo de línea, visible, bloqueada, imprimible) y estilo propio por elemento («PorCapa» por defecto).
- **Normas gráficas** (plumillas finas y gruesas por escala) y **visibilidad por vista**: categorías, capas y nivel de detalle de cada planta.
- **Cotas asociativas**: siguen a esquinas de muro, jambas y esquinas de forjado al mover o estirar. **Cotas angulares, de radio, de diámetro y de longitud de arco** (`ACOANGULO`/`DAN`, `ACORADIO`/`DRA`, `ACODIAMETRO`/`DDI`, `ACOARCO`/`DAR`).
- **Locales** (`LOCAL`, ficha «Local»): clic dentro de los muros; siguen a los muros; número, nombre, uso, superficies útil y construida, perímetro, altura, volumen y acabados; **IfcSpace** con cantidades y acabados, también al importar. **Etiquetas** (`ETIQUETA`, opción «Todas»): carpinterías (marca y medida), muros y locales; acompañan a su elemento.
- **Planos**: A4 a A0 con cajetín propio y datos del proyecto, vistas a escala con recorte, título y visibilidad propia, que se arrastran; dibujo y tablas sobre el papel; pestaña propia y lista en el Navegador.
- **Salida**: planta o plano en **PDF vectorial**, **DXF** (con capas, colores, grosores y tipos de línea; dibujo 2D nativo) o SVG; todos los planos en un PDF; **importar DXF** en la vista (o soltándolo en la ventana).
- **Tablas de planificación** (Navegador → Tablas): carpinterías, muros, forjados y cuadro de superficies, por planta o del edificio; CSV y en planos. **Mediciones BC3** (Archivo → Exportar mediciones).
- Arreglado de paso: en `ESCALA` y `GIRA` un número tecleado es el factor o el ángulo (antes se tomaba como distancia).
- La demo trae capas, ejes, terraza sombreada, cuatro locales con acabados, etiquetas y el plano A-01 con su cuadro de superficies; `archisim demo` escribe además DXF, PDF, CSV y BC3.
- Formato `.archisim` **versión 7** (los de la 6 se abren tal cual). IFC validado con IfcOpenShell (también las reglas EXPRESS); ida y vuelta idéntica salvo la fecha; DXF auditados con ezdxf (`scripts/validate_dxf.py`); PDF comprobado con qpdf y mirado. Versión 0.25.0.

**Pendiente / limitaciones conocidas**
- Cotas de altura en sección (llegan con las secciones, 2.10); plantillas de vista con nombre; desglose por capas en las tablas.
- En el DXF de un plano, las vistas van como líneas recortadas en espacio modelo (en mm de papel), no como ventanas de espacio papel; los textos de cotas y etiquetas van como trazos. No se ha podido abrir en AutoCAD aquí: lo valida ezdxf.
- Al importar DXF, las tramas no sólidas pasan a «Diagonal» y los sólidos 3D se dejan fuera (lo dice el aviso).
- La tabla se ve en una ventana (no en pestaña).

**Antonio debe probar**
1. Descarga la versión de esta rama (pull request «Fase 3: documentación…», *Artifacts*) y abre `demo.archisim` (`archisim demo` o la que viene).
2. **Línea de órdenes**: con el cursor sobre la planta escribe `L` Intro, clic, `@3000,0` Intro, `@0,2000` Intro, `C` (cerrar). Prueba `REC`, `C` (círculo), `EQ` sobre una línea, `RR` para recortar dos líneas que se cruzan, `EM` con radio, `MA` matriz. ¿Te resulta natural viniendo de AutoCAD? ¿Qué alias o qué comportamiento echas en falta?
3. **Capas**: escribe `CAPA`, crea una capa roja discontinua, hazla actual y dibuja; apágala y bloquéala.
4. **Cotas**: acota la fachada con la herramienta Cota y luego arrastra un muro: la cota debe seguirle. Prueba `DAN` entre dos caras de muro y `DRA` sobre un círculo.
5. **Locales**: ficha «Local» y clic dentro de una habitación; mueve un tabique y mira cómo cambia la superficie. Rellena acabados en Propiedades. `ETIQUETA` → `T` etiqueta todas las carpinterías.
6. **Planos**: Navegador → Planos → «A-01». Mueve la vista y la tabla arrastrándolas; cambia la escala de la vista; rellena los datos del cajetín en Propiedades. Crea un plano nuevo y coloca la planta a 1:100.
7. **Salida**: Archivo → «Exportar todos los planos (PDF)» y ábrelo; «Exportar este plano» en DXF y ábrelo en **AutoCAD** (capas, grosores, textos); «Exportar planta → 1:50» en DXF. Importa un DXF tuyo (un topográfico o un plano antiguo) con «Importar DXF en la vista».
8. **Tablas y BC3**: Navegador → Tablas → Cuadro de superficies → «Exportar CSV…» y ábrelo en Excel; Archivo → «Exportar mediciones (BC3)» y ábrelo en Presto o Arquímedes: ¿capítulos, partidas y líneas de medición como esperas?
9. Exporta el IFC y ábrelo en ArchiCAD y Revit: ¿aparecen los locales como zonas / habitaciones con su nombre, número, superficie y acabados?

## 2026-10-19 · Fase 4 — colaboración e ingenierías: vínculos, interferencias, BCF e IDS (v0.26)

Rama `bloque/colaboracion`, desde `main` (v0.24). Pedida por Antonio el 19/10/2026: «ve desarrollando la fase 4». Diseño y uso en `docs/COLABORACION.md`.

**Hecho**
- **Requisitos IDS 1.0** (4.4, crate `archisim-ids`): comprueba cualquier IFC2X3, IFC4 o IFC4.3 —el del proyecto o el de otro programa— contra los requisitos del cliente: clase y tipo predefinido, atributos, propiedades y cantidades (con tipo de dato, unidades y herencia del tipo), materiales, clasificaciones y pertenencia (planta, conjunto, grupo, hueco). Pasa los **334 casos oficiales de buildingSMART** y da lo mismo que ifctester (IfcOpenShell) con la vivienda de prueba.
- **Incidencias BCF 2.1 y 3.0** (4.3, crate `archisim-bcf`): temas con tipo, estado, prioridad, etiquetas, fechas, asignación, fase, enlaces, comentarios y vistas (cámara, selección, visibilidad, colores, planos de corte, líneas, imagen). Lee y reescribe idénticos los 38 BCF de prueba de buildingSMART; lo que escribe valida contra sus esquemas.
- **Vínculos IFC con versiones** (4.1, crate `archisim-coord`): cualquier IFC leído como elementos con su malla (perfiles metálicos, tubos, mallas, geometría compartida…), sus huecos y una huella de sus datos. Los volúmenes coinciden con IfcOpenShell en los **21 modelos de ejemplo de buildingSMART** y en la vivienda. Comparación de versiones por GlobalId: nuevos, borrados, movidos, cambian de forma o de datos.
- **Interferencias** (4.2): con tolerancia (10 mm), sin contar contactos ni lo que pasa por un hueco; a BCF con historial (las que siguen reciben un comentario, las que desaparecen pasan a «Resuelta»).
- **En la aplicación**: menú **Colaboración** y ventana **Coordinación** con cuatro pestañas. Vínculos en planta (cortados por el plano de corte) y en 3D con color por disciplina, transparentes u ocultos, recarga automática con los cambios en verde y naranja; clic en un elemento vinculado en 3D dice qué es. Interferencias: lista, clic para verlas en 3D **aisladas** (el resto del modelo en fantasma), pasar a incidencias. Incidencias: abrir y guardar BCF (3.0 o 2.1), aplicar la vista de cada una, estado, asignación, comentarios y **nueva incidencia desde la vista 3D** con imagen. Requisitos: abrir un IDS, ver qué cumple, clic en un fallo para seleccionar el elemento, pasar a incidencias.
- Vínculos, fichero de incidencias y tolerancia se guardan **junto al proyecto** en `<proyecto>.coordinacion.txt`: **sin cambios en el formato `.archisim` ni en el IFC** (demo validada con IfcOpenShell; ida y vuelta idéntica salvo la fecha).
- Órdenes nuevas: `comprobar-ids` (con BCF de salida), `comparar`, `interferencias`, `bcf` y `demo-coordinacion` (la vivienda con una estructura y unas instalaciones con interferencias a propósito, y requisitos IDS de ejemplo).
- Ventana real revisada con capturas (Xvfb y Vulkan por software): cortes de pilares y bajante en planta, lista de interferencias, pilar metido en la puerta aislado en 3D, incidencias abiertas con su vista. Encontrado y corregido así: con dos vínculos, pasar a incidencias daba por resueltas las del primero.
- Versión 0.26.0.

**Pendiente / limitaciones conocidas**
- `main` no se ha movido durante la sesión. Al fusionar con `bloque/documentacion` habrá conflictos pequeños en `app.rs`, `main.rs` de la app y de la línea de órdenes; con `bloque/revision-19oct`, en `app.rs`, `view3d_ui.rs` y `scene.rs` (los he probado). Los resuelvo yo cuando lleguen a `main`.
- Faltan: holguras, reglas por disciplina e interferencias entre vínculos (4.2); bSDD (4.4); BCF API con servidores; planos de corte y líneas de las vistas BCF (se guardan, no se dibujan); caja de sección en 3D. 4.5 (puente con Revit), 4.6 (trabajo en equipo) y 4.7 (CTE, espera a los locales) siguen por hacer.
- Pilares y vigas de ArchiSim (fase 2, en otra rama) entrarán solos en las interferencias en cuanto se exporten a IFC.
- Decisiones nuevas D13 a D16 en `docs/COLABORACION.md` (dónde guardar los vínculos, versión de BCF, tolerancia, orden de lo que queda).

**Antonio debe probar**
1. Descarga la versión de esta rama (pull request «Fase 4: colaboración…», *Artifacts*) o, con Rust, `cargo run --release -p archisim-cli -- demo-coordinacion out/` (deja `out/demo.archisim`, `demo-estructura.ifc`, `demo-instalaciones.ifc` y `demo-requisitos.ids`).
2. Abre `demo.archisim` → *Colaboración → Vincular IFC…* y elige los dos IFC. En planta deben verse los pilares (uno, por error, dentro de la puerta del pasillo) y el círculo de la bajante; en 3D, la estructura azul y las instalaciones celestes.
3. *Colaboración → Comprobar interferencias*: deben salir 15. Pincha la de la puerta con el pilar P-3: el 3D va allí con lo demás en fantasma. *Ver todo* lo devuelve.
4. *Pasar a incidencias* → pestaña *Incidencias*: cambia el estado de una a «En curso», asígnala, comenta, y *Guardar como…* un `.bcf`. **Ábrelo en BIMcollab, Solibri o ArchiCAD** (y en Revit con el BCF Manager guardándolo como 2.1): ¿ves las incidencias, sus vistas y los elementos seleccionados?
5. Guarda el proyecto y vuelve a abrirlo: los vínculos y el BCF deben volver solos. Cambia el IFC de estructura (o expórtalo de nuevo desde Revit con algo movido): ArchiSim debe avisar y colorear lo nuevo y lo modificado.
6. *Comprobar requisitos (IDS)…* con `demo-requisitos.ids`: debe cumplir 6 de 7 (falta la transmitancia de las fachadas). Si tienes un IDS de algún cliente o de BIMcollab, pruébalo y dime qué falla.
7. Lo más útil: **un IFC de estructura y otro de instalaciones de un proyecto real de AD5** (en local, no se suben) vinculados a su arquitectura. ¿Las interferencias que salen son las que un coordinador marcaría? ¿Sobran o faltan?

## 2026-10-19 · Familias, bloque D — diálogo de tipos al estilo ArchiCAD y tipos de línea (v0.24)

**Hecho**
- **Paletas laterales más estrechas y simétricas**: caja de herramientas y propiedades ocupan juntas lo mismo que el navegador (340 puntos por lado, ajustable arrastrando el borde de propiedades; el navegador lo sigue), así que el área de dibujo queda centrada aunque estén las tres abiertas. Iconos y rótulos de la caja algo más pequeños.
- **Diálogo «Tipos y materiales» rehecho**, al estilo de los ajustes de objeto de ArchiCAD:
  - A la izquierda, **carpetas** con los tipos agrupados por lo que no puede cambiar entre ellos: puertas y ventanas por **familia** (abatible, corredera; practicable, corredera, hueco), muros por **función** (exteriores, interiores), forjados por función (de planta, soleras, cubiertas) y materiales por **categoría**. Cada tipo con su **dibujo** (alzado de la carpintería, sección de las capas, muestra del material), su marca, medidas y nº de colocados. Buscador por nombre o marca, y un **«＋» en cada carpeta de familia** para crear un tipo nuevo de esa familia (aunque la carpeta esté vacía).
  - A la derecha, primero la **vista previa** con selector: **Alzado, Planta, Sección y 3D** en puertas y ventanas; Planta, Sección y 3D en muros; Sección y 3D en forjados. El alzado y la sección salen de las mismas piezas de la receta que el 3D y el IFC; la sección corta por la primera hoja con el muro anfitrión cortado capa a capa (con su trama) sobre el dintel y bajo el antepecho. El 3D se gira arrastrando, se acerca con la rueda y se encuadra con doble clic.
  - Debajo, **todas las opciones en grupos plegables** como la paleta de propiedades: Identidad, una por cada sección de la receta (Dimensiones, Hojas, Marco, Materiales, Representación…) y Datos.
- **Tipos de línea en las recetas**: continua, discontinua, de puntos, trazo y punto, trazo y dos puntos, trazos largos (patrones en mm de papel, escalados con el plano). Cualquier línea, polígono o arco de un símbolo puede llevarlos, y hay un tipo de parámetro nuevo, `linestyle`. La **puerta abatible** y la **ventana practicable** (versión 3) tienen «Línea del giro» en la sección Representación; en el diálogo se elige con una muestra de cada línea. Por defecto, continua (la planta sale igual que antes).
- Los huecos sin carpintería aparecen con las ventanas también al crear tipos nuevos.
- Versión 0.24.0. **Sin cambios en el formato `.archisim` ni en el IFC** (demo validada con IfcOpenShell; ida y vuelta idéntica salvo la fecha).
- **Comprobado por Antonio** (19/10/2026, 02:23): «funciona todo perfecto».

**Pendiente / limitaciones conocidas**
- Los proyectos anteriores guardan su copia de la puerta abatible y la ventana practicable versión 2, sin «Línea del giro»: la tendrán al actualizar familias (bloque E) o en proyectos nuevos.
- Del bloque D falta: símbolo 1:20 y líneas de apertura en el alzado desde la receta, y puntos de control (tiradores) en planta.
- Los nombres largos de la paleta de propiedades se recortan («Plano de corte (…»); se ven enteros al pasar el ratón.

**Antonio debe probar**
1. Descarga la versión de esta rama (pull request «Familias: diálogo de tipos al estilo ArchiCAD…», *Artifacts*).
2. Abre `demo.archisim` con las tres paletas abiertas: ¿te queda espacio cómodo para dibujar y el dibujo centrado? Arrastra el borde derecho de Propiedades: el navegador debe cambiar igual.
3. Navegador → *Tipos y materiales…* → **Puertas**: carpetas «Puerta abatible» y «Puerta corredera» con el dibujo de cada tipo. Cambia entre **Alzado, Planta, Sección y 3D**; en 3D, gíralo arrastrando.
4. En **Ventanas**, elige V-01, baja hasta **Representación → Línea del giro** y pon «Discontinua»: la vista Planta y el plano deben mostrar el giro discontinuo. Prueba el resto de tipos de línea.
5. Pulsa el **«＋»** de la carpeta «Hueco» y de «Ventana corredera»: debe crearse un tipo nuevo dentro de esa carpeta, seleccionado.
6. Revisa **Muros** (Planta/Sección/3D), **Forjados** (Sección/3D) y **Materiales** (carpetas por categoría). Dime qué opciones echas de menos respecto a ArchiCAD y qué agruparías distinto.

## 2026-10-19 · Familias, bloque C — IFC desde las familias (v0.23)

**Hecho**
- **El cuerpo IFC de cada puerta y ventana son las piezas de su receta** (las mismas cajas que ve la vista 3D), cada una con el estilo de su material. Volúmenes comprobados con el motor de geometría de IfcOpenShell (puerta de paso 80×205: 0,0168 m³ de cerco + 0,056 m³ de hoja = 0,0728 m³, igual que en ArchiSim).
- **Marca de tipo en el IFC**: en el atributo `Tag` del `IfcDoorType`/`IfcWindowType` y en la propiedad `Reference` de `Pset_DoorCommon`/`Pset_WindowCommon`, que es donde IFC pide la marca («A-1»). El tipo lleva también la **descripción** y el nombre de la **familia** (`ElementType`).
- **Los parámetros viajan en el IFC**: el tipo lleva `ArchiSim_Family` (familia, versión y la receta entera) y `ArchiSim_FamilyValues` (cada parámetro con su valor: longitudes en metros, sí/no, opciones, materiales por su nombre). Los parámetros de ejemplar, si la familia los tiene, van en la propia puerta o ventana. Cualquier programa que lea IFC los ve como propiedades.
- **Importación**: un IFC de ArchiSim rehace cada tipo con su familia (aunque sea una familia propia que el proyecto no tenía), sus valores, su marca y su descripción. Los IFC de otros programas se importan como antes, por medidas.
- La comparación de ida y vuelta comprueba ahora también marcas, descripciones, recetas, valores de tipo y de ejemplar y el funcionamiento de cada hoja. Prueba nueva con una familia inventada («Puerta de prueba», con mirilla, acabado y un parámetro de ejemplar), marca puesta a mano y descripción con comillas: vuelve idéntica, y su IFC valida con IfcOpenShell.
- Corregido de paso: importar un hueco sin carpintería creaba un material «Carpintería metálica» que no estaba en el fichero.
- Versión 0.23.0. Sin cambios en el formato `.archisim`.

**Pendiente / limitaciones conocidas**
- La geometría va en cada puerta y ventana, no compartida por tipo (`RepresentationMaps`): se probará cuando Antonio confirme cómo lo leen ArchiCAD y Revit.
- Un IFC de ArchiSim con otra versión de una familia que el proyecto ya tiene (al importar en un proyecto existente) se importa por medidas, con aviso.

**Antonio debe probar**
1. Descarga la versión de esta rama (pull request «Familias: IFC desde las recetas…», *Artifacts*) o espera a que se publique.
2. Abre `demo.archisim`, *Exportar IFC* y ábrelo en **ArchiCAD** y en **Revit**. Mira una puerta y una ventana: ¿se ven igual que antes (cerco, hoja, vidrio, montantes)? En sus propiedades de tipo: ¿aparece la **marca** (P-01, V-03…) donde la esperas? (En Revit suele salir como «Marca de tipo» o en `Reference`; en ArchiCAD, en la información IFC del tipo.)
3. Busca en las propiedades IFC del tipo `ArchiSim_FamilyValues`: ancho, alto, hojas, marco, materiales.
4. Cambia en ArchiSim la marca de un tipo a `P-10`, exporta, e *Importar IFC* ese mismo fichero: el tipo debe volver con `P-10` y la misma familia.

## 2026-10-18 · Mac: Cmd+Q pregunta antes de salir, y versiones publicadas (v0.22.2)

**Hecho**
- Antonio comprueba la v0.22.1: ya cierra sin aviso de fallo, pero **Cmd+Q cerraba sin preguntar** aunque hubiera cambios sin guardar. El menú de aplicación de macOS («Salir», Cmd+Q, «Salir» del Dock, cerrar la sesión) terminaba el programa sin avisar a la ventana. Ahora esa petición se cancela y se pasa a la ventana, que hace lo mismo que con el botón rojo: pregunta si hay cambios y, si no, sale.
- **Versiones publicadas en GitHub** (opción gratuita elegida por Antonio frente a la cuenta de desarrollador de Apple): al subir una etiqueta `vX.Y.Z` se publica la versión con `ArchiSim-Mac.dmg`, `ArchiSim-Windows.exe` e `instalar-mac.sh`. En el Mac se instala y actualiza con una línea en Terminal:
  `curl -fsSL https://github.com/stronkel/archisim/releases/latest/download/instalar-mac.sh | bash`
  Lo que baja `curl` no queda en cuarentena, así que ya no hace falta `xattr`. El script cierra ArchiSim si está abierto (preguntando si hay cambios) y sustituye la aplicación en Aplicaciones.
- La integración continua del Mac instala ahora con ese script desde el `.dmg` recién hecho, comprueba que no queda en cuarentena y que «Salir» cierra la aplicación.
- README y LÉEME del `.dmg` con la nueva forma de instalar. Versión 0.22.2. Sin cambios de formato ni de IFC.

**Pendiente**
- Fusionados en `main` los pull requests #13 a #16 (18/10/2026, a petición de Antonio); cerrados sin fusionar #10 y #11, que ya estaban en `main` por el #12. **Publicación automática**: cada vez que llega a `main` una versión de `Cargo.toml` que no está publicada, se publica sola (también se puede con una etiqueta `vX.Y.Z`). La v0.22.2 se publica así.
- Cerrar la sesión de macOS con ArchiSim abierto se cancela una vez (ArchiSim sale, pero hay que volver a cerrar la sesión). Se puede afinar si molesta.

**Antonio debe probar** (en el MacBook)
1. Instala la versión de esta rama desde Actions (con el `xattr`, por última vez).
2. Dibuja un muro y pulsa **Cmd+Q**: debe preguntar si guardas. Prueba «Cancelar» (sigue abierta) y luego «No guardar» (se cierra sin aviso de fallo).
3. Sin cambios, Cmd+Q cierra directamente. Repite con clic derecho en el icono del Dock → Salir.
4. Cuando esté publicada la versión, pega la línea de `curl` en Terminal y ábrela desde Aplicaciones: no debe pedir nada.

## 2026-10-18 · Mac: cierre sin aviso de fallo (v0.22.1)

**Hecho**
- Antonio informa de que, en su MacBook Pro con Touch Bar (Intel, macOS 15.8), cada vez que cierra ArchiSim macOS muestra el aviso de que la aplicación se ha cerrado inesperadamente. El informe de fallo lo sitúa en la Touch Bar: al destruir la ventana, AppKit intenta quitar un observador de la Touch Bar de una ventana ya cerrada y lanza una excepción. No pasa en Macs sin Touch Bar (por eso no salía en la integración continua) ni se pierde nada: ocurre después de guardar o descartar.
- Arreglo: en macOS, cuando ya se puede cerrar (proyecto guardado o descartado), la aplicación termina en el acto sin desmontar la ventana, así que la Touch Bar no llega a hacer esa limpieza. Windows y Linux, sin cambios.
- Versión 0.22.1. Sin cambios de formato ni de IFC (demo validada con IfcOpenShell).
- **Comprobado por Antonio** en su MacBook (18/10/2026, 22:15): ya cierra sin aviso de fallo.

**Pendiente**
- La cuarentena de macOS (`xattr` en cada versión): solo desaparece de verdad firmando y notarizando con una cuenta de desarrollador de Apple (99 USD al año); la alternativa gratuita es publicar versiones (*Releases*) e instalarlas con una sola orden que no deja cuarentena. Decide Antonio.
- Comprobar en el Mac que Cmd+Q con cambios sin guardar pregunta antes de salir (el menú de aplicación de macOS podría cerrar sin preguntar).

**Antonio debe probar** (en el MacBook)
1. Instala la versión de esta rama (Actions → ArchiSim-Mac) como siempre, con el `xattr` de momento.
2. Abre ArchiSim, dibuja un muro, guarda y ciérrala con el botón rojo: no debe salir ningún aviso de fallo.
3. Ábrela otra vez, dibuja algo y ciérrala sin guardar: debe preguntar; elige «No guardar»: tampoco debe salir aviso.
4. Repite el paso 3 con **Cmd+Q** y dime si pregunta antes de salir.

## 2026-10-18 · Repositorio público con licencia GPL-3.0

**Hecho**
- Antonio hace público el repositorio (los minutos de la integración continua del plan gratuito se habían agotado; en un repositorio público son gratis) y elige la licencia **GPL-3.0 o posterior** (D4, a falta del nombre definitivo).
- Revisado antes todo el historial: sin claves, sin IFC de proyectos reales, sin contenido de Autodesk ni Graphisoft.
- Fichero `LICENSE` (texto oficial de la GPL-3.0), licencia y repositorio en la descripción de cada paquete, `docs/FUNDACIONAL.md` §8 y hoja de ruta (D4).
- README nuevo para la comunidad: qué hace hoy, cómo instalarlo y compilarlo, cómo colaborar (sala limpia incluida) y licencia.
- Se hace directamente en `main`; los pull requests #13, #14 y #15 lo reciben sin conflictos (comprobado).

**Pendiente**
- Nombre definitivo (resto de D4) antes de anunciarlo.
- Publicar versiones (*Releases* de GitHub) para que se pueda descargar sin cuenta.

**Antonio debe probar**
1. Abre la página del repositorio en GitHub: debe salir el README nuevo y, a la derecha, «GPL-3.0 license».

## 2026-10-18 · Bloque 22 — Rendimiento con modelos grandes (1.9); fase 1 cerrada

**Hecho** (petición de Antonio: «termina todo lo que falta de la fase 1»)
- **Medir**: comando nuevo `archisim medir [n] [carpeta]`. Repite la vivienda de prueba en una rejilla de n × n y mide cada trabajo: planta entera, planta en pantalla (una zona y todo a la vista), 3D, geometría de un muro, varita mágica, guardar y abrir, exportar e importar el IFC. Deja `grande.archisim` y `grande.ifc` en la carpeta para abrirlos en la aplicación (con `ARCHISIM_MEDIR_IMAGENES=1`, también lo que se vería en pantalla). Una prueba aparte mide lo que hace la aplicación con el ratón sobre ese modelo.
- **Uniones**: cada muro buscaba sus vecinos entre todos los muros del modelo (el coste crecía con el cuadrado del número de muros). Ahora se buscan en una rejilla de celdas de 4 m: la geometría de un muro cuesta lo mismo en una casa que en una urbanización. Lo usan la planta, el 3D, el IFC y la varita mágica (que ya no recorre todo el modelo: busca en un radio que crece hasta encontrar el recinto).
- **Aplicación**: la geometría de todos los muros se calcula una vez por cambio del modelo y se reutiliza para forzar, seleccionar, el asa bajo el cursor, las cotas temporales y la vista previa de los arrastres (que solo compara lo que está cerca de lo arrastrado). Las puertas y ventanas de cada muro se buscan una sola vez.
- **Planta en pantalla**: solo la zona visible; al alejarse mucho se deja fuera lo que no se distinguiría: tramas y zigzag del aislamiento, las capas (el muro se dibuja como una banda gris, con sus líneas de corte) y el símbolo de las puertas y ventanas pequeñas (queda el hueco en el muro). Al acercarse vuelve todo. **Las plantas exportadas en SVG no cambian** (comprobado: idénticas a las de la v0.21, y el IFC también, salvo los `GlobalId` nuevos de la demo).
- Escritura de números del SVG más rápida (mismo resultado, con prueba).
- Cifras (servidor de pruebas, versión optimizada), rejilla **30 × 30: 6300 muros, 9000 huecos, 1800 forjados**:

  | Trabajo | Tiempo |
  |---|---|
  | Planta en pantalla, zona de 30 × 20 m | 0,07 s |
  | Planta en pantalla, todo a la vista | 0,5 s |
  | Forzado / elemento bajo el cursor | 10 ms / 8 ms |
  | Vista previa de mover un muro | 15 ms |
  | Mover un muro (con la geometría de todo rehecha) | 0,1 s |
  | 3D de todo el modelo (2,8 millones de triángulos) | 0,8 s |
  | Planta entera 1:50 exportada (SVG de 80 MB) | 1,5 s |
  | Guardar / abrir el proyecto (4,3 MB) | 0,09 s / 0,2 s |
  | Exportar el IFC (56 MB) / importarlo | 0,9 s / 3,8 s |

  Antes, en la 20 × 20 (2800 muros), la geometría de un muro tardaba ~9 ms y cada movimiento del ratón la recalculaba para todos los muros de la planta (segundos); la planta con todo a la vista tardaba 1,5 s y ahora 0,4 s.
- El IFC de 56 MB pasa la validación de IfcOpenShell.
- Pruebas nuevas: la geometría guardada coincide con la calculada antes y después de mover y de deshacer; la planta muy alejada dibuja bandas sin capas ni símbolos, y de cerca es idéntica a la de papel.
- Versión 0.22.0. **Con esto la fase 1 (§1 de la hoja de ruta) queda completa.**

**Pendiente / limitaciones conocidas**
- La **integración continua no se ha ejecutado** en los pull requests #13 y #14 (ni en este): GitHub no arranca los trabajos porque la cuenta tiene un **pago fallido o el límite de gasto agotado** (aviso en cada trabajo). Hasta que se resuelva en *Settings → Billing and plans* de GitHub no hay instaladores para descargar ni comprobación en Windows y Mac. Todo lo demás se ha comprobado aquí (Linux).
- En el 3D, cada cambio rehace la escena entera (0,8 s con 6300 muros): suficiente por ahora; si molesta, se rehará solo lo que cambia.
- Al alejarse mucho, todos los muros se ven del mismo gris (no por material).

**Antonio debe probar**
1. Resuelve el aviso de facturación de GitHub y vuelve a lanzar los trabajos de los pull requests (*Actions → Re-run all jobs*); descarga ArchiSim-Windows o ArchiSim-Mac de **Artifacts**.
2. Genera el modelo grande: `archisim medir 20 carpeta` (o `cargo run --release -p archisim-cli -- medir 20 out/medir`) y abre `grande.archisim` con la aplicación.
3. Aléjate del todo (botón de encuadre): debe verse la urbanización entera con muros grises, sin esperas largas. Acércate a una vivienda: capas, tramas y puertas como siempre.
4. Con la flecha, pasa el ratón por encima de muros y puertas (resaltado al momento), selecciona un tabique y arrástralo: la vista previa debe seguir al cursor sin tirones. Dibuja un muro con forzados a otros muros.
5. Exporta el IFC (unos 25 MB con la 20 × 20) y ábrelo en ArchiCAD o Revit; importa un IFC grande de un proyecto tuyo y dime cuánto tarda.

## 2026-10-18 · Bloque 21 — Instalador de Windows (1.8)

**Hecho**
- **Icono e información de versión** dentro de `ArchiSim.exe` (icono `.ico` generado con el resto de iconos por `scripts/make_icon.py`).
- **Instalador** `ArchiSim-<versión>-Windows.exe` (Inno Setup, `scripts/windows_installer.iss`): se instala para el usuario sin pedir permisos de administrador (se puede elegir instalar para todos); entrada en el menú Inicio, icono en el escritorio opcional, carpeta «Ejemplos de ArchiSim» con la vivienda de prueba y los IFC de ejemplo.
- **Tipos de fichero**: los `.archisim` se abren con ArchiSim y llevan su icono; los `.ifc` lo ofrecen en «Abrir con» y, si se marca en el instalador, se abren con él al hacer doble clic.
- El desinstalador quita el programa, los accesos y los tipos de fichero, y no toca los proyectos.
- La integración continua monta el instalador, lo instala en silencio, comprueba los tipos de fichero y lo desinstala.
- Versión 0.21.0.

**Pendiente / limitaciones conocidas**
- Sin firma de código: la primera vez, Windows SmartScreen pide «Más información → Ejecutar de todas formas».
- Pendiente de la primera ejecución en la integración continua (ver bloque 22: la cuenta de GitHub no arranca los trabajos).

**Antonio debe probar**
1. En un Windows: descarga ArchiSim-Windows de **Artifacts** del pull request «Instalación: instalador de Windows…» y ejecuta el instalador.
2. Menú Inicio → ArchiSim abre el programa; «Ejemplos de ArchiSim» tiene la vivienda de prueba.
3. Doble clic en un `.archisim` lo abre en ArchiSim (con su icono); botón derecho en un `.ifc` → «Abrir con» → ArchiSim.
4. Desinstala desde Configuración → Aplicaciones: desaparecen el programa y los accesos, y los proyectos siguen ahí.

## 2026-10-18 · Bloque 20 — Importación IFC, segunda vuelta (1.7), huecos de forjado y huecos sin carpintería

**Hecho** (petición de Antonio: «termina todo lo que falta de la fase 1»)
- **Muros de varios tramos**: un `IfcWall` con eje en polilínea, o en curva compuesta de rectas y arcos, se importa como un muro por tramo, unidos en sus esquinas (un muro en L son dos muros a inglete). El primero conserva el `GlobalId`; los demás reciben uno derivado, el mismo en cada importación. Las puertas y ventanas van al tramo en el que están.
- **Muros circulares cerrados** (eje `IfcCircle`, o un arco que da la vuelta entera): dos medias circunferencias.
- **Muros curvos de otros programas**: también con el arco recortado por ángulos en grados (como Revit) y capas centradas en un eje que no pasa por el origen del muro (corregido de paso: el desfase de las capas se mide desde el eje, esté donde esté).
- **Huecos de forjado** (escaleras, patinillos), nuevos en el modelo:
  - Herramienta Forjado → «**Hueco en un forjado**» (con Polígono o Rectángulo): el contorno se recorta del forjado de la planta que lo contiene. Se rechaza lo que se sale del forjado o pisa otro hueco.
  - Propiedades del forjado: lista de huecos con su superficie y «Quitar». La superficie descuenta los huecos. Mover y copiar el forjado lleva sus huecos. Un clic dentro del hueco no selecciona el forjado.
  - Planta: el hueco vacío con su **aspa** (discontinua si el forjado queda por encima del plano de corte); trama recortada. 3D: el hueco atraviesa todas las capas con sus caras. IFC: huecos del perfil (`IfcArbitraryProfileDefWithVoids`), superficie y volumen brutos y netos.
  - Importación: los huecos del perfil y los `IfcOpeningElement` que vacían el forjado (como exportan Revit y ArchiCAD).
- **Huecos sin carpintería** («hueco», abertura de muro de Revit): familia de sistema **Hueco**, marca H-01…, solo con hueco de obra. Se coloca con la herramienta Ventana (la plantilla trae «Hueco de paso 90×210»). Vacía el muro con sus mochetas; nada dentro. IFC: el `IfcOpeningElement` solo, con su propio `GlobalId` y el tipo en `ArchiSim_Void`; se importa (de ArchiSim, como el mismo tipo; de otros programas, «Hueco 90×200» por tamaño). La vivienda de prueba tiene uno, entre la cocina y el dormitorio.
- **Formato `.archisim` versión 6**: `holes` en los forjados; los ficheros de la versión 5 se abren tal cual.
- **Fichero de prueba nuevo** de IfcOpenShell, `ifcopenshell_formas.ifc`, escrito entidad a entidad como lo hace Revit (IFC2X3, milímetros): muro en L, cuarto de círculo con ángulos en grados, muro redondo, forjado con escalera en el perfil y forjado con patinillo como `IfcOpeningElement`. Se importa sin nada fuera y vuelve igual.
- El validador acepta huecos sin relleno marcados `ArchiSim_Void` (con sus cantidades).
- Pruebas nuevas: núcleo (huecos de forjado: dentro, cruces, solapes, contorno que los deja fuera, guardar), 3D (forjado con dos huecos: volumen y piel cerrada), fichero (huecos y familia Hueco, versión 5), importación (formas de Revit, hueco sin carpintería de la casa de IfcOpenShell) y ventana con clics (hueco de forjado, rechazo, selección, mover, quitar; hueco de paso con la herramienta Ventana, ida y vuelta por IFC).
- Pasan a la fase 2, porque necesitan elementos que aún no existen: **forjados inclinados** (2.7), **pilares y vigas** (2.5) y **locales** `IfcSpace` (2.9). Siguen en el informe de importación.
- Versión 0.20.0.

**Pendiente / limitaciones conocidas**
- Los vértices de un hueco de forjado no se editan con el ratón: se quita y se vuelve a dibujar.
- Los huecos sin carpintería salen en la galería y en el navegador junto a las ventanas.

**Antonio debe probar**
1. Descarga la versión del pull request «Importación IFC, segunda vuelta…» → **Artifacts** → ArchiSim-Windows o ArchiSim-Mac. Abre la vivienda de prueba: el **hueco de paso** entre la cocina y el dormitorio.
2. **F** → Método Rectángulo → marca «Hueco en un forjado» y dibuja un rectángulo dentro de la solera: aspa en planta, agujero en 3D. Selecciona la solera: el hueco está en Propiedades con «Quitar».
3. **V** → en la galería, «Hueco de paso 90×210», antepecho 0, clic en un tabique.
4. Importa un IFC real de ArchiCAD o Revit con una **escalera o un patinillo** y algún **muro en L o curvo**: los huecos deben salir abiertos y los muros, partidos por tramos.
5. Exporta y abre el IFC en ArchiCAD/Revit: el hueco de forjado y el hueco de paso deben verse abiertos.

## 2026-10-18 · Bloque 19 — Modos de construcción y muros curvos

**Hecho** (petición de Antonio al revisar 1.7: «otras formas de modelar muros, no solo de punto a punto: curvos, un cuadrado cerrado o un círculo; y forjados rectangulares por dos esquinas»)
- **Método de la herramienta Muro** (Propiedades → «Método», con iconos, como el método geométrico de ArchiCAD):
  - **Recto**: un muro por cada dos clics. **Cadena**: como hasta ahora (por defecto).
  - **Rectángulo**: dos esquinas opuestas → cuatro muros en sentido horario (la cara exterior queda fuera), unidos a inglete. También primera esquina + `6000x4000` + Intro (hacia el cuadrante del cursor).
  - **Arco**: inicio, fin y un punto por el que pasa (como «inicio-fin-radio» de Revit). En el tercer paso se puede teclear el **radio** (hacia el lado del cursor). Los arcos se encadenan; Esc quita el final del arco, otra vez Esc termina.
  - **Círculo**: centro y un punto de la línea de referencia (o radio tecleado): dos medias circunferencias en sentido horario.
  - Un rectángulo o un círculo es **un solo paso de deshacer** («Crear muros»).
- **Método de la herramienta Forjado**: Polígono · **Rectángulo** (dos esquinas, o `6000x4000`) · Varita mágica.
- **Muros curvos de punta a punta**:
  - Planta: capas, tramas y zigzag del aislamiento siguen el arco; caras con línea de corte; línea de referencia curva.
  - Uniones: inglete con muros rectos o curvos que comparten extremo (tangentes: corte radial, por ejemplo las dos mitades de un círculo); un tabique que acomete a un muro curvo se detiene en su cara (y un muro curvo que acaba dentro de otro, también). Aún no entran por capas.
  - 3D: una piel cerrada por muro, sin caras entre capas. Varita mágica dentro de un recinto curvo (cara interior, eje y cara exterior).
  - Forzado: **centro** (nuevo, círculo verde), extremos, esquinas, punto medio del arco y de cada cara, cualquier punto de las caras.
  - Edición: mover, copiar y estirar conservan la curvatura; un **círculo blanco** en el punto medio del muro seleccionado lo **curva** arrastrándolo (en línea con los extremos queda recto). Propiedades: **Radio** editable (los extremos no se mueven), ángulo y **Enderezar**. Longitud editable (la curva se escala).
  - Se rechaza un arco más cerrado que el espesor del muro, y un tipo que al engordar lo dejaría así.
  - **IFC**: eje `IfcTrimmedCurve` sobre `IfcCircle`; cuerpo extruido de un `IfcIndexedPolyCurve` con **arcos exactos** (`IfcArcIndex`); longitud, superficie y volumen del arco exacto. El validador afina el mallado de IfcOpenShell para comparar volúmenes de curvas.
  - **Importación** (parte de 1.7): muros curvos de un arco desde ArchiSim, ArchiCAD o Revit (`IfcTrimmedCurve`/`IfcCircle` o `IfcIndexedPolyCurve` con arco), con capas medidas en radial. Ida y vuelta idéntica comprobada.
  - **Formato `.archisim` versión 5**: campo `bulge` en los muros curvos (los rectos no lo escriben); los ficheros de la versión 4 se abren tal cual.
- Pruebas nuevas: arcos en el núcleo (comba, radio mínimo, curvar, puertas rechazadas), geometría (habitación redonda: áreas, capas, arcos exactos, volúmenes, varita; tabique contra cara curva; inglete recto-curvo y tangente), planta curva, IFC de ida y vuelta, herramienta Muro por modos, forjado rectangular y la ventana manejada con clics (rectángulo, círculo, arco, rectángulo tecleado, forjado rectangular, curvar con el ratón, puerta rechazada, guardar/exportar/importar). **Ventana real** revisada con capturas (Xvfb): selector de método, vista previa del arco con radio y longitud, círculo con radio tecleado, Propiedades de un muro curvo y curvarlo arrastrando.
- La demo da **el mismo IFC y las mismas plantas SVG** que la v0.18 (muros rectos sin cambios). IFC validados con IfcOpenShell (demo, sesiones de la app y `modos.ifc` con curvos).
- Versión 0.19.0.

**Pendiente / limitaciones conocidas**
- Puertas y ventanas en muros curvos (y su símbolo curvo); cotas temporales de muros curvos.
- Uniones en T por capas contra muros curvos (ahora el que acomete se detiene en la cara); tabiques que siguen a un muro curvo al moverlo (sí, por su cara); un muro curvo no «resbala» como seguidor.
- Forjados con bordes curvos o circulares (la varita da un polígono fino que sigue la curva); rectángulo girado, arco tangente, polígono regular.
- Resto de 1.7: muros de varios tramos, forjados inclinados y con huecos, huecos sin carpintería, `IfcSpace`.

**Antonio debe probar**
1. Descarga la versión del pull request «Modos de construcción…» (rama `bloque/modos-construccion`) → **Actions** → última ejecución en verde → **Artifacts** → ArchiSim-Windows o ArchiSim-Mac. Proyecto nuevo.
2. **M** → Propiedades → Método **Rectángulo**: clic en una esquina y en la opuesta. Cuatro muros cerrados; Ctrl+Z los quita de una vez. Repite con la primera esquina y escribe `8000x6000` + Intro.
3. Método **Círculo**: clic en el centro, escribe `3000` + Intro (radio de la línea de referencia). Mira la planta a 1:50 y en 3D (F3).
4. Método **Arco**: clic en el inicio, clic en el final y mueve el ratón: verás radio y longitud; clic para fijarlo (o escribe un radio + Intro).
5. **F** → Método **Rectángulo**: forjado por dos esquinas. Prueba también la varita dentro del círculo.
6. Selecciona un muro curvo: arrastra el **círculo blanco** del centro para curvarlo más o menos; en Propiedades cambia el **Radio** y prueba **Enderezar**.
7. Dibuja un tabique recto desde dentro del círculo hasta su cara: debe acabar contra la cara interior.
8. Exporta el IFC y ábrelo en **ArchiCAD y Revit**: ¿los reconocen como muros curvos (con su multicapa) o como objetos? Es lo que más me interesa saber de esta versión.
9. Dime qué método echas en falta (rectángulo girado, arco tangente, polígono regular, forjado circular) y si quieres puertas en muros curvos antes del bloque C.

## 2026-10-18 · Bloque 17 — Ayudas al dibujo (cotas temporales, rastreo, giros, otras plantas)

**Hecho** (petición de Antonio: «funciones de calidad de vida antes de las herramientas del bloque 2»; las seis, en este orden)
1. **Cotas temporales azules** (como Revit). Al seleccionar un muro o una puerta o ventana —y también el último muro dibujado y la puerta o ventana recién colocada, que quedan seleccionados— aparecen cotas azules:
   - **Puerta o ventana**: de cada jamba (hueco de obra) a la referencia más cercana de ese lado, medida en la cara hacia la que abre: la cara de un muro que la cruza o acomete (tabique), el final del muro (esquina interior) o la jamba del hueco vecino.
   - **Muro**: su longitud (línea de referencia) y la **luz libre de cara a cara** hasta el muro paralelo más próximo a cada lado.
   - **Clic en el número** → se escribe la medida (mm, o `1,2m`, `120cm`; el valor sale seleccionado y se sustituye al teclear) → **Intro**: el elemento se recoloca para que la cota sea exacta. La puerta se desliza por el muro; el muro se desplaza en perpendicular (los muros unidos le siguen, como al moverlo) o se alarga desde su final (la esquina le acompaña). Un paso de deshacer («Mover» / «Estirar»). **Esc** deja la cota como estaba. Lo que no cabe se rechaza con el motivo.
   - Solo con la flecha o con la herramienta que acaba de dibujar el elemento (las demás herramientas conservan sus clics).
2. **Puntos medios**: además del centro de la línea de referencia, ahora fuerzan el punto medio de **cada cara de muro** (también el centro del canto en los extremos) y de **cada arista de forjado**, con su triángulo verde.
3. **Muros rectos por defecto**: dibujando (muros, forjados, cotas) o arrastrando, la línea queda **horizontal o vertical** mientras el cursor no se aparte más de **8°**, y una **línea azul discontinua** a lo ancho de la vista lo indica; cerca de 45° también se bloquea. Si el punto cae sobre una **cara**, se desliza por ella hasta quedar **en escuadra**: un tabique dibujado hasta una cara acaba recto aunque el clic no sea exacto. Para inclinar un muro basta apartar el cursor más de 8°; Mayús sigue forzando múltiplos de 45°.
4. **Girar puertas y ventanas** (como Revit): con una seleccionada, **Espacio** recorre sus cuatro posiciones (bisagras a la otra jamba, luego la hoja al otro lado…). Dos **flechas azules** junto a ella (en el lado al que no abre): ⇅ la pasa **al otro lado del muro** con las bisagras en la misma jamba (la mano UNE cambia de nombre, porque se mira desde el otro lado) y ⇄ **cambia la mano**. Con la herramienta Puerta o Ventana, Espacio cambia la mano de la que vas a colocar. De regalo, como en Revit: Espacio con muros seleccionados los **invierte**.
5. **Cambiar de planta**: en Propiedades, «**Restricción de base**» del muro y «**Planta**» del forjado son ahora una lista de plantas (también con varios elementos seleccionados). El elemento pasa a esa planta con sus desfases; las puertas y ventanas van con su muro (en sus Propiedades se ve en qué planta están). Un muro que llegaba **a la planta de encima** sigue llegando a la de encima de la nueva (en la última planta queda con su altura, desconectado); unido a otra planta, la conserva, y se rechaza si no queda por encima. Un paso de deshacer («Cambiar de planta»).
6. **Otras plantas en planta**:
   - Los **muros de otras plantas que atraviesa el plano de corte** se dibujan **cortados**, con sus capas, tramas y huecos (por ejemplo, un muro de la planta baja con un desfase superior de 2 m que sube por la primera), en pantalla y en la planta exportada, como el rango de vista de Revit. También fuerzan.
   - **Calco de la planta inferior** (activado por defecto en pantalla; *Calco* en la barra inferior, en las propiedades de la vista o en *Vista*): los muros de la planta de debajo, rellenos en gris azulado claro con su contorno, y la posición de sus puertas y ventanas. **Sus puntos fuerzan** (extremos, esquinas, puntos medios, caras), para dibujar encima. No se exporta en la planta SVG.
- Ayudas en la pastilla de teclas y en *Ayuda → Ratón y teclado*.
- Pruebas nuevas: forzado (puntos medios de caras y aristas, la cara que lleva el punto, rastreo por ángulo, deslizamiento hasta la escuadra sobre una cara), cotas temporales (puerta a las esquinas interiores, teclear y deslizar, rechazo, longitud y luz libre de un muro, mover y estirar), giros (las cuatro posiciones de Espacio, las flechas conservan jamba o lado), núcleo (cambiar de planta muros y forjados, restricción superior relativa, rechazo sin cambios), planta (muros de otra planta cortados, calco solo si se pide) y la ventana manejada con clics y teclas simulados (muros rectos por defecto, último muro seleccionado, clic en la cota de una puerta + `500` + Intro, Esc, Espacio cuatro veces, las dos flechas, Espacio en un muro, calco que fuerza, muro alto de la planta baja visto desde la primera, cambiar de planta tres muros y volverlos). **Ventana real** revisada con capturas: cotas de una ventana, clic en el valor, `1000` + Intro («Cota fijada en 1000 mm»), Espacio, cotas de un tabique, planta Cubierta con la fachada alta cortada y el calco, forzado a una esquina del calco y la línea azul de rastreo.
- **IFC sin cambios**: la demo da el mismo IFC que la v0.17 (salvo los `GlobalId`, nuevos en cada demo), y las mismas plantas SVG byte a byte; validado con IfcOpenShell (reglas EXPRESS incluidas), también las sesiones de la app. Formato `.archisim` sin cambios (versión 4).
- Versión 0.18.0.

**Pendiente / limitaciones conocidas**
- Cotas temporales de **forjados** y cotas a **ejes** o a **núcleo** (Revit permite elegirlo); de momento: jambas y caras.
- Los muros de otra planta que se ven cortados **no se seleccionan** desde esta planta: se editan en la suya.
- En el calco, los muros de la planta inferior no se unen con los de la activa (son dibujos superpuestos).
- **Copiar a otra planta** (como «Pegar alineado» de Revit): no está; se puede cambiar de planta, no duplicar.
- Las cotas temporales no siguen al cursor mientras se arrastra (aparecen al soltar).

**Antonio debe probar**
1. Descarga la versión del pull request «Ayudas al dibujo…» (rama `bloque/ayudas-dibujo`) → **Actions** → la última ejecución en verde → **Artifacts** → **ArchiSim-Windows** o **ArchiSim-Mac**. Abre `demo.archisim`.
2. **Cotas temporales**: clic en la puerta de un dormitorio. Verás dos cotas azules de cada jamba a la cara del muro más cercano. Clic en un número, escribe `100` e Intro: la puerta queda a 10 cm exactos de esa cara (la mocheta habitual). Ctrl+Z. Prueba también `Esc` mientras escribes.
3. Selecciona un **tabique**: cota de longitud y luz libre hasta los muros paralelos. Escribe una luz libre (por ejemplo `3000`): el tabique se desplaza y los que acometen a él le siguen.
4. **Muros rectos**: tecla M y dibuja moviendo el ratón «a pulso»: deben salir rectos, con la línea azul. Aparta el cursor claramente para hacer un muro inclinado. Dibuja un tabique hasta la cara de una fachada haciendo el último clic un poco torcido: debe acabar en escuadra.
5. **Puntos medios**: con M, acerca el cursor al centro de la cara interior de una fachada o de un lado de la solera: triángulo verde.
6. **Girar**: selecciona una puerta y pulsa **Espacio** varias veces (cuatro posiciones); usa las dos flechas azules. Comprueba que la mano que dice Propiedades es la que esperas según UNE-EN 12519. Con la herramienta P, Espacio antes de colocarla.
7. **Cambiar de planta**: selecciona un tabique → Propiedades → «Restricción de base» → Cubierta: desaparece de la planta baja (el aviso lo dice) y aparece en Cubierta. Ctrl+Z.
8. **Otras plantas**: en una fachada de la planta baja pon «Desfase superior» `+2000` (o súbela de altura) y abre la planta **Cubierta**: esa fachada aparece **cortada**, y el resto de la planta baja en **gris** (calco). Dibuja un muro en Cubierta enganchando a las esquinas grises. Apaga *Calco* en la barra inferior.
9. Exporta el IFC tras estos cambios y ábrelo en ArchiCAD/Revit: los muros cambiados de planta deben salir en su nueva planta (`IfcBuildingStorey`).
10. Dime si las cotas de las puertas deben medir a la cara (como ahora) o al eje de los muros, y si echas en falta cotas temporales en algún otro elemento.

## 2026-10-18 · Bloque 16 — Restricción superior de muros

**Hecho** (petición de Antonio: «restricciones superiores de muro, de Planta baja a Planta 1, que se ajusten si cambia la altura de planta»; decidido hacerlo antes del bloque C)
- **Restricción superior**: un muro tiene altura desconectada (propia) o llega **hasta una planta** con un **desfase superior** (negativo: por debajo, por ejemplo el canto del forjado). Su altura la calcula el modelo y **cambia sola** al cambiar la cota de la planta superior o de la base, o el desfase de base.
- Se rechaza entero, explicando el motivo, lo que no cabe: bajar una planta hasta dejar la coronación en la base, o hasta que una ventana se salga del muro. Escribir una altura desconecta el muro (como en ArchiCAD); desconectarlo conserva la altura; borrar la planta superior lo desconecta con la altura que tenía.
- **Herramienta Muro**: en Propiedades, «Restricción de base», «Desfase de base», «Restricción superior» (Desconectada · **Planta superior** · Hasta cada planta de encima) y «Desfase superior» o «Altura desconectada». Por defecto dibuja **hasta la planta superior** (la de encima de la que dibujas, como «planta inicial + 1» de ArchiCAD); sin planta encima, 3 m propios, y lo avisa.
- **Muro seleccionado** (y varios a la vez, si están en la misma planta): la misma restricción superior; con planta, la altura se ve como «3000 · de las plantas».
- **Vivienda de prueba**: las fachadas llegan hasta la planta Cubierta menos el canto de la cubierta (los mismos 3 m de antes: el IFC sale idéntico). Sube la cota de Cubierta y las fachadas crecen con ella; los tabiques (2,70 m propios) no.
- **Formato `.archisim` versión 4**: los muros unidos a una planta llevan `"top": {"level": …, "offset": …}`. Los proyectos de las versiones anteriores se abren igual (sus muros, con su altura propia). El IFC no cambia (lleva la altura resultante, como Revit).
- **Propiedades a la izquierda** (bloque 15, segunda vuelta): ver la entrada anterior. Columna de nombres un poco más ancha.
- **Propuesta de disciplinas y mediciones** en `docs/DISCIPLINAS.md`: estructura (pilar, viga, cimentación con zapatas aisladas y corridas, losa, vigas de atado), urbanismo (terreno, parcela, viales por sección tipo, paisajismo; IFC 4.3, fuera de las mediciones del edificio) y mediciones con bancos BC3 y presupuesto vivo, en cinco fases (M1–M5). Decisiones D8–D12 para Antonio.
- Pruebas nuevas: núcleo (muro unido a la planta de arriba: sigue sus cotas y las de su base, rechaza lo que no cabe sin cambiar nada, se guarda y se reconstruye desde las cotas, se libera al escribir una altura o al borrar la planta), fichero (versión 4 con `top`, cota cambiada a mano en el fichero, fichero de versión 3 sin `top`) y ventana (dibujar hasta la planta superior, cambiar su cota, propiedades, desconectar y deshacer). Ventana real revisada con capturas.
- Versión 0.17.0.

**Pendiente / limitaciones conocidas**
- La restricción superior no viaja en el IFC (ni Revit la exporta): al importar, los muros quedan con altura propia.
- Los muros no se recortan todavía con el forjado de encima (por eso el desfase superior negativo).
- Pilares con restricción superior, cuando existan (2.5).

**Antonio debe probar**
1. Descarga la versión del pull request «Muros: restricción superior…» (rama `bloque/restriccion-superior`) → **Artifacts** → **ArchiSim-Windows** o **ArchiSim-Mac**. Abre `demo.archisim` **nuevo** (el del paquete).
2. Selecciona una fachada: «Restricción superior: Hasta Cubierta», «Desfase superior −548» (el canto de la cubierta) y «Altura 3000 · de las plantas».
3. Navegador → **Plantas…** → cambia la cota de **Cubierta** de 3548 a 3848. Mira la fachada en 3D: ha crecido 30 cm; los tabiques no. Ctrl+Z lo deshace.
4. Añade una «Planta primera» encima de la baja, vuelve a la planta baja y dibuja un muro: en Propiedades verás «Restricción superior: Planta superior (Planta primera)». Cambia la cota de la planta primera y comprueba que el muro la sigue.
5. Escribe una altura a mano en un muro unido: pasa a «Desconectada». Vuelve a unirlo eligiendo una planta en la lista.
6. Intenta bajar la Cubierta por debajo de la planta baja: debe negarse explicando por qué.
7. Lee `docs/DISCIPLINAS.md` y contesta D8 a D12; si puedes, pásame un presupuesto BC3 de una vivienda de AD5 como referencia de capítulos y criterios.

## 2026-10-18 · Bloque 15 — Interfaz rediseñada (ArchiCAD + propiedades de Revit)

**Hecho** (petición de Antonio: interfaz moderna, minimalista y práctica, «como un juego», parecida a ArchiCAD con las propiedades de Revit)
- **Barra superior** fina: menús, proyecto y fichero («sin guardar» si hay cambios), deshacer y rehacer, guardar, **Exportar IFC**, mostrar u ocultar la columna derecha, **tema claro u oscuro** (el dibujo sigue siendo papel blanco).
- **Caja de herramientas** a la izquierda por secciones (Selección · Modelado · Documentación · Vistas), con iconos propios dibujados como líneas, nombre y tecla. **Cota de nivel** pasa a ser herramienta propia (tecla **N**). Las que aún no existen se ven apagadas y dicen con qué punto de la hoja de ruta llegan. Botón para dejarla solo con iconos.
- **Pestañas de vistas** sobre el dibujo: cada planta y el 3D en su pestaña; cada planta recuerda su encuadre, su **escala** y su plano de corte. «+» abre vistas, × o clic con la rueda cierra, Ctrl+Tab pasa de una a otra, F2/F3 siguen funcionando. Una planta nueva se abre en su pestaña; borrarla la cierra.
- **Navegador**: Vistas (plantas con su cota, 3D), Planos (fase 3) y Modelo, con cada tipo de muro, forjado, puerta y ventana y su **número de ejemplares**. Clic: selecciona los de esa planta; doble clic: Editar tipo.
- **Propiedades al estilo Revit**: selector de tipo arriba (categoría, clase IFC, tipo con espesor o medidas, «✎ Editar tipo», «Seleccionar los N»), y grupos plegables Restricciones · Construcción · Dimensiones · Capas · Datos de identidad. Con una herramienta activa muestra lo que vas a dibujar (sustituye al antiguo cuadro de información de arriba); sin selección, la vista (escala, plano de corte, líneas de referencia, rejilla; nombre y cota de la planta) y el proyecto. El separador entre navegador y propiedades se arrastra.
- **Barra inferior**: escala **1:20 · 1:50 · 1:100 · 1:200** (cambia de verdad grosores, tramas, textos y símbolos de puertas y ventanas en pantalla), zoom en % del papel real, acercar/alejar/ajustar, **forzados activables** (Extremos, Medios, Aristas, Rastreo), Rejilla y Líneas de referencia; a la derecha el punto forzado, X/Y y la planta. En 3D: Perspectiva/Axonometría, ajustar, guardar imagen.
- **Sobre el dibujo**: las teclas del paso siguiente en una pastilla abajo y el resultado de cada acción como aviso que se desvanece arriba a la izquierda (los errores duran más).
- **Segunda vuelta con Antonio (mismo día)**: «las propiedades en el extremo opuesto obligan a cruzar la pantalla al elegir herramienta». **Propiedades pasa a la izquierda, junto a la caja de herramientas**, y el Navegador queda solo a la derecha (como Revit por defecto); cada columna se oculta por separado. El selector de tipo muestra el **dibujo del tipo a 1:20** (corte en planta del muro, capas del forjado, la puerta o ventana en planta) y el tipo se elige en una **galería** de fichas con su dibujo, nombre, medidas y un **buscador**. Ventana inicial de 1440 × 900.
- Tipografía IBM Plex (licencia OFL, incluida). Código de la ventana repartido en módulos (`app/`: barras, caja, pestañas, navegador, propiedades, tema, iconos).
- Pruebas nuevas: pestañas (nivel, encuadre y escala de cada una, F2/F3, Ctrl+Tab, cerrar, planta añadida y borrada), teclas y fichas de la caja, forzados de la barra inferior, la paleta de propiedades en todos sus estados y en los dos temas, elementos del mismo tipo. Todas las pruebas anteriores de la ventana pasan sin cambios. Ventana real revisada con capturas (planta, muro y ventana seleccionados, herramienta muro dibujando, 3D, tema oscuro, navegador, dos plantas a distinta escala, caja compacta, diálogos de tipos y plantas).
- Versión 0.16.0. **Sin cambios** en el modelo, el formato `.archisim` ni el IFC (demo, ida y vuelta y sesiones de la app validadas con IfcOpenShell).

**Pendiente / limitaciones conocidas**
- La disposición, el tema y las pestañas abiertas no se recuerdan al cerrar (se empieza siempre con la planta más baja, tema claro).
- Secciones, alzados y planos aparecen en el navegador como «llegan con…»: no existen todavía.
- No hay todavía paleta de órdenes ni atajos configurables.

**Antonio debe probar**
1. Descarga la versión de esta rama: GitHub → **Actions** → la última ejecución en verde del pull request «Interfaz: …» (rama `bloque/interfaz`) → **Artifacts** → **ArchiSim-Windows** o **ArchiSim-Mac**. Abre `demo.archisim`.
2. **Caja de herramientas**: pulsa M, F, P, V, C y N y mira cómo se ilumina cada ficha; pasa el ratón por «Pilar» o «Escalera»: dicen cuándo llegan. Pulsa la flecha ‹ de arriba: queda solo con iconos.
3. **Propiedades** (ahora a la izquierda): con la herramienta Muro activa, mira el corte del muro arriba; pulsa el nombre del tipo y elige otro en la galería (prueba a escribir «tabique» en el buscador); cambia la altura y dibuja un muro. Lo mismo con Puerta y Ventana. Selecciona un muro: «Seleccionar los 4» selecciona las fachadas; «✎ Editar tipo» abre su multicapa. Pliega y despliega los grupos.
4. **Navegador**: Modelo → Muros → clic en «Tabique LHD 10» (se seleccionan los tabiques), doble clic (se abre su tipo). Clic en «Cubierta» en Vistas: se abre en otra pestaña.
5. **Escala**: en la barra inferior pon **1:100** en la planta baja y luego vuelve a la pestaña de Cubierta y pon 1:20: cada pestaña conserva la suya. ¿Se ven bien los grosores y los símbolos a 1:100 y 1:20?
6. **Forzados**: con la herramienta Muro, apaga «Extremos» y comprueba que ya no se engancha a las esquinas; apaga «Rastreo» y comprueba que ya no se bloquea en horizontal.
7. **Tema oscuro**: botón ◐ arriba a la derecha.
8. Dime qué cambiarías: tamaño de las fichas, qué herramientas futuras sobran o faltan en la caja, si prefieres el navegador a la izquierda (como el Navegador de proyectos de Revit) y si el cuadro de información de ArchiCAD arriba se echa de menos o está bien en Propiedades.

## 2026-10-18 · Fase 2, bloque 14 — Familias: planta por escala y hojas configurables (bloque B)

**Hecho**
- **Las puertas y ventanas se dibujan en planta con el símbolo de su receta**, uno por escala (`plan 1:50`, `plan 1:100`), como ArchiCAD elige el nivel de detalle por escala. La planta ya no tiene dibujo de puertas y ventanas programado: cerco, hoja abierta a 90° y su giro, corredera con flecha, marco, vidrio, montantes, giro de cada hoja, vierteaguas y canto del alféizar salen de las recetas, con piezas comunes de planta (`piezas.asfam`).
- **Misma planta que antes**: la vivienda guardada por la v0.13 da la planta 1:50 idéntica en imagen (0 píxeles distintos a 4 aumentos), el mismo IFC y el mismo 3D. Una prueba nueva dibuja 176 casos (todos los funcionamientos, dos tamaños, los dos lados, las dos manos, con y sin antepecho, con y sin retranqueo, en un muro inclinado) con el dibujo antiguo y con las recetas y compara las imágenes.
- **Planta 1:100**: puertas con la hoja como una línea y su giro, sin cerco; ventanas con marco y vidrio. Se exporta desde *Archivo → Exportar planta 1:100 (SVG)…* y la línea de comandos la genera junto a la 1:50 (`demo-1a100.svg`).
- **Ventana practicable de 1 a 4 hojas, cada una con su funcionamiento** (tu propuesta): fija, practicable, oscilobatiente, abatible, proyectante o basculante. La «Ventana fija» deja de ser familia: es una practicable de una hoja fija (los proyectos anteriores se convierten solos). En planta giran las practicables y oscilobatientes; las hojas de la mitad izquierda giran en su jamba izquierda y las de la derecha en la derecha; una hoja sola, o la central si son tres, según la mano. Montantes entre hojas en planta y en 3D.
- **IFC por hoja**: el tipo de ventana lleva la partición (1, 2 o 3 hojas; 4 como «definida por el usuario») y el funcionamiento IFC de cada hoja (`FIXEDCASEMENT`, `TILTANDTURNLEFTHAND`, `TOPHUNG`…) con su posición. Validado con IfcOpenShell. **La importación lo lee**: una ventana de 3 o 4 hojas de otro programa entra con sus hojas y su funcionamiento (antes se importaba como de dos).
- **Diálogo de tipos generado desde la receta**: en Puertas y Ventanas, debajo de nombre, marca, descripción y familia, aparecen los parámetros de la receta por secciones (Dimensiones, Hojas, Cerco/Marco, Materiales) con el control que toca a cada uno (medida en mm, número de hojas, lista de funcionamiento, material); solo se ven los que aplican (la hoja 3 aparece al elegir 3 hojas). Cada cambio es un paso de deshacer y se aplica a todas las del tipo; la vista previa en planta 1:20 se dibuja con la receta.
- **＋ Nuevo…** en las pestañas de puertas y ventanas: un tipo nuevo de cualquier familia (las del proyecto y las de sistema) con sus valores por defecto. El funcionamiento ya no se cambia en un tipo existente (una corredera no se convierte en abatible): se crea un tipo de la otra familia.
- En Propiedades, «Funcionamiento» dice cómo abre cada hoja («3 hojas: fija · oscilobatiente · fija»).
- Lenguaje: bloques `plan 1:N` con líneas, contornos y arcos, plumas (corte, marco, vista, fina, rayado), nombres que da el programa en planta (`wall_ext`, `wall_int`, `sill_height`) y unión de textos con `+`.
- Pruebas: lenguaje (15), núcleo (36, con las familias recorridas en todas sus opciones de hojas, medidas extremas, lados y manos, también en planta 1:50 y 1:100 y con su IFC por hoja), planta (comparación de imagen), IFC (ida y vuelta con ventanas de 3 y 4 hojas y una proyectante), editor (valores de la receta, hojas fija y oscilobatiente, tipo nuevo), y la ventana real con capturas (diálogo, planta y 3D de una ventana de tres hojas).
- Versión 0.15.0. Sin cambios en la estructura del fichero `.archisim` (versión 3); las familias de sistema pasan a la versión 2 de su receta. Los proyectos guardados con la v0.14 conservan su copia de las familias antiguas y se siguen abriendo igual.

**Pendiente / limitaciones conocidas**
- El símbolo 1:20 y el alzado no están todavía en las recetas: a 1:20 se usa el de 1:50 (bloque D). Los muros a 1:100 se dibujan igual que a 1:50 (con capas y tramas): eso es de las normas de dibujo (D5) y las plantillas de vista (3.1).
- El IFC sigue escribiendo el cuerpo de puertas y ventanas con el código anterior (ya con el número de hojas de la receta); que salga de la receta, con la marca y los parámetros en Psets, es el bloque C.
- Hojas de puerta desiguales, hoja activa, tarjas, corredera empotrada y la **puerta plegable** van en la librería (2.2).
- Las hojas abatibles, proyectantes y basculantes no tienen símbolo en planta (se verán en alzado).

**Validación de Antonio (18/10/2026):** probada la versión de los bloques A y B: «funciona todo perfecto». Integrados en `main` los PR #6 y #7.

**Antonio debe probar**
1. Descarga la versión de esta rama: GitHub → **Actions** → la última ejecución en verde del pull request «Familias: planta por escala…» (rama `bloque/familias-planta`) → **Artifacts** → **ArchiSim-Windows** o **ArchiSim-Mac**. Abre `demo.archisim` (o uno tuyo de antes): la planta debe verse exactamente igual.
2. *Tipos y materiales* → **Ventanas** → «Ventana practicable 2 hojas 180×130»: pon **Nº de hojas = 3**, Hoja 1 **Fija**, Hoja 2 **Oscilobatiente**, Hoja 3 **Fija**. Cierra y mira la fachada sur en planta: dos fijos, montantes y la hoja central con su giro. Mira el 3D (tres paños). Ctrl+Z deshace cada paso.
3. Selecciona esa ventana: en Propiedades, «Funcionamiento: 3 hojas: fija · oscilobatiente · fija». Cambia su **Mano**: la hoja central gira hacia el otro lado.
4. «Ventana fija 60×60»: verás que su familia es «Ventana practicable» con 1 hoja fija. Cámbiala a practicable y mira el giro.
5. **＋ Nuevo…** → «Puerta corredera»: aparece «Puerta corredera (nuevo)» con la marca siguiente; colócala con la herramienta Puerta.
6. *Archivo → Exportar planta 1:100 (SVG)…* y ábrela: ¿te vale como planta 1:100 de puertas y ventanas?
7. Exporta el IFC y ábrelo en ArchiCAD y Revit: la ventana de 3 hojas debe verse con sus tres paños. Si tu programa muestra las propiedades de hoja del tipo (`IfcWindowPanelProperties`), deben decir fija, oscilobatiente y fija.
8. Dime qué sigue: **C** (IFC desde las familias, con marca y parámetros) o **D** (configurador con vista previa en alzado y 3D).

## 2026-10-18 · Fase 2, bloque 13 — Familias: núcleo (bloque A)

**Hecho**
- **Lenguaje de familias** (recetas `.asfam`, crate nuevo `archisim-family`): parámetros de tipo y de ejemplar por secciones, con rango, nombre en español y condición de visibilidad; fórmulas, condiciones (`if / else if / else`), repeticiones, **piezas comunes** reutilizables y reglas `require … else "mensaje"`. Es seguro: no toca ficheros ni red y no puede quedarse colgado (topes de repeticiones y de piezas). La sintaxis real, con un ejemplo que las pruebas comprueban, está en `docs/FAMILIAS.md`.
- **Cinco familias de sistema** escritas como recetas, con sus piezas comunes (`piezas.asfam`: cerco, hoja, marco, acristalamiento con montantes): **Puerta abatible** (1 o 2 hojas), **Puerta corredera**, **Ventana fija**, **Ventana practicable** (1 o 2 hojas) y **Ventana corredera**. Se pueden leer en `crates/archisim-core/families/`.
- **Los tipos de puerta y ventana son ahora tipos de familia**: familia + valores de sus parámetros + **marca de tipo** (P-01, P-02… para puertas, V-01… para ventanas, asignada sola y editable, única en el proyecto) + descripción. Duplicar un tipo copia familia y valores con marca nueva y `GlobalId` nuevo.
- **El 3D de puertas y ventanas sale de las recetas.** La vista 3D de la vivienda de prueba es idéntica, píxel a píxel, a la de la versión anterior; una prueba compara además 112 puertas y ventanas (todos los funcionamientos, dos tamaños, los dos lados y las dos manos, en un muro inclinado) con el cálculo antiguo: coinciden a la billonésima de metro.
- **Formato `.archisim` versión 3**: el proyecto guarda una copia de cada familia que usa (la receta, una línea por renglón, legible) y los tipos como familia + valores + marca. Los proyectos v1 y v2 se abren solos: cada tipo pasa a su familia de sistema con el mismo nombre, `GlobalId`, medidas y materiales, y recibe su marca. Comprobado con la vivienda guardada por la v0.13 (incluida como fichero de prueba): **mismo IFC, salvo la fecha, y mismas plantas byte a byte** que exportaba la v0.13.
- **Aplicación**: en *Tipos y materiales* → Puertas / Ventanas aparecen **Marca de tipo** y **Descripción** (editables, con deshacer) y la **Familia** de la que sale el tipo; la lista muestra la marca delante de las medidas. En Propiedades de una puerta o ventana, su marca y su familia. Los errores de las familias se explican en español con el nombre del parámetro («Hueco de obra: ancho = 25 está fuera de su rango…») o con el mensaje de la propia receta («El marco y el montante no dejan hueco para el vidrio»).
- Pruebas nuevas: lenguaje (12: lectura, fórmulas, piezas, condiciones, errores de sintaxis con su línea, valores fuera de rango, límites), núcleo (familias de sistema recorridas en **más de mil combinaciones** de opciones, medidas extremas, lados y manos: geometría válida y dentro del hueco; conversión exacta de los 7 funcionamientos antiguos; marcas; duplicar y editar), fichero (migración v1 y v2, la vivienda de la v0.13, errores de recetas y valores), editor (marca y deshacer) y la comparación del 3D con el cálculo anterior. Ventana real probada con capturas (Propiedades, diálogo de tipos, 3D). IFC de la demo y de las sesiones de la app validados con IfcOpenShell (reglas EXPRESS incluidas).
- Versión 0.14.0.

**Pendiente / limitaciones conocidas**
- **Planta e IFC siguen dibujando puertas y ventanas como antes**, a partir de las medidas que da la familia (bloques B y C). Por eso, una familia nueva distinta de las cinco de sistema todavía no tendría símbolo en planta propio.
- El diálogo de tipos sigue siendo el de la v0.12 (funcionamiento, medidas, marco, materiales); el configurador generado desde la receta, con vista previa en planta, alzado y 3D, es el bloque D. Cambiar el funcionamiento de abatible a corredera aún se permite desde ese diálogo (cambia de familia); en el configurador no se permitirá, como en ArchiCAD.
- Aún no se pueden cargar familias propias ni guardar tipos en una biblioteca (bloque E). La marca no sale todavía en el IFC (bloque C).

**Antonio debe probar**
1. Descarga la versión de esta rama: GitHub → **Actions** → la última ejecución en verde del pull request «Familias: núcleo…» (rama `bloque/familias-nucleo`) → **Artifacts** → **ArchiSim-Windows** (o **ArchiSim-Mac** en el MacBook).
2. Abre un proyecto **guardado con la versión anterior** (por ejemplo tu `demo.archisim` de antes): debe abrirse igual, en planta y en 3D.
3. Selecciona la puerta de entrada: en Propiedades verás **Marca de tipo P-01** y **Familia Puerta abatible (v1)**. Pulsa ✎ Editar tipo…: en la lista, cada tipo lleva su marca delante. Cambia la marca a `P-10` y escribe una descripción; Ctrl+Z lo deshace. Prueba a poner a otra puerta la misma marca: debe negarse («la marca «P-10» ya la tiene otro tipo»).
4. **Duplicar** un tipo de ventana: la copia recibe la siguiente marca libre (V-05).
5. Ventanas → «Ventana practicable 2 hojas 180×130»: pon «Marco: anchura vista» a `620` mm. Debe negarse con el mensaje de la propia receta: «El marco y el montante no dejan hueco para el vidrio» (dos jambas y el montante central suman 1860 mm, más que el hueco de 1800).
6. Guarda, cierra y abre otra vez; exporta el IFC y ábrelo en ArchiCAD/Revit: puertas y ventanas iguales que con la versión anterior.
7. Abre el `.archisim` guardado con un editor de texto y busca `"families"`: verás las recetas de las familias, línea a línea. Échales un vistazo (por ejemplo «Ventana practicable»): ¿se entiende qué hace cada parte?
8. Dime qué prefieres después: **B** (símbolos de planta de las familias a 1:100, 1:50 y 1:20) o **C** (IFC desde las familias, con la marca y los parámetros).

## 2026-10-18 · Fase 2 — Diseño de las familias paramétricas (decisión D2)

**Hecho**
- Diseño del sistema de familias en `docs/FAMILIAS.md`: qué es una familia (parámetros de tipo y de ejemplar con fórmulas, geometría 3D, símbolo de planta por escala, comportamiento y puntos de control, salida IFC), un ejemplo de receta de una ventana practicable, las reglas del sistema y el plan en cuatro bloques con su criterio de hecho.
- **Decisiones de Antonio**: D2 = **receta de texto** (editor gráfico más adelante sobre el mismo formato); familias **copiadas dentro del proyecto**, como Revit; nivel de detalle **por escala**, como ArchiCAD; se empieza por **puertas y ventanas**.
- **Afinado con Antonio** (misma mañana): el arquitecto crea tipos con un **configurador como el de ArchiCAD** (todas las opciones por secciones, vista previa en planta, alzado y 3D en directo); la receta es el motor de debajo. **Una familia por funcionamiento** (puerta abatible y corredera; ventana practicable, corredera y fija) con hojas, tarjas, subdivisiones, persiana… como opciones y **piezas comunes** compartidas. **Tipos con nombre, marca (P-03) y `GlobalId`**, todo lo que define el producto es del tipo, **guardables en ficheros de familia** con su catálogo para usarlos en otros proyectos, y **navegador de familias y tipos con su número de ejemplares** (el tipo es la unidad de medición). El plan pasa a cinco bloques (A–E).
- Hoja de ruta, fundacional y prioridades de `CLAUDE.md` actualizados. Sin código: ningún cambio en el programa, el formato `.archisim` ni el IFC.

**Pendiente**
- Bloque A (núcleo de familias). Criterio: la demo y los proyectos antiguos dan exactamente el mismo 3D e IFC que hoy, pero con las puertas y ventanas como familias.
- Sigue abierto D5 (normas de dibujo): fija los grosores con los que se dibujarán los símbolos de las familias por escala.

**Antonio debe probar**
1. Lee `docs/FAMILIAS.md`, sobre todo el ejemplo de receta: ¿entiendes qué hace cada línea? ¿Te ves retocando una (cambiar un rango, añadir un parámetro)?
2. Revisa la sección «Tipos: reutilizables y medibles» y la tabla de los cinco bloques: ¿es así como quieres trabajar con tus puertas y ventanas de AD5?
3. Si tienes un objeto de ArchiCAD que uses mucho (ventana con persiana y capialzado, por ejemplo), descríbeme sus parámetros tal como los ves en su diálogo: será la primera de la librería (2.2).

## 2026-10-17 · Cierre de fase 1, bloque 12 — Aplicación de Mac

**Hecho**
- **ArchiSim para Mac** en un `.dmg`: la integración continua compila la aplicación para chip Apple (M1 y posteriores) e Intel en un solo `ArchiSim.app` (universal) y la mete en una imagen de disco con un acceso a Aplicaciones, la vivienda de prueba (`demo.archisim`), los IFC de ejemplo y un `LEEME.txt` con cómo abrirla la primera vez. Se descarga igual que la de Windows: *Actions → Artifacts → **ArchiSim-Mac***.
- **Doble clic** en un `.archisim` en el Finder abre ArchiSim con ese proyecto (los `.archisim` quedan asociados a ArchiSim, con su icono). Los `.ifc` aparecen en *Abrir con → ArchiSim* sin quitarle el doble clic a tu visor IFC habitual. También se puede soltar un fichero sobre el icono del Dock. Si hay cambios sin guardar, pregunta antes.
- En **todos los sistemas**: soltar un `.archisim` o un `.ifc` sobre la ventana lo abre o lo importa; cualquier otro fichero se rechaza con un aviso.
- **Icono** propio (provisional, hasta decidir nombre e imagen): la esquina de un muro de fachada en planta con sus capas y una puerta. También es el icono de la ventana en Windows y Linux.
- La aplicación no está firmada con una cuenta de desarrollador de Apple (99 €/año): va firmada «ad hoc», que basta para usarla tras confirmarla una vez en *Ajustes del Sistema → Privacidad y seguridad → Abrir igualmente*.
- Pruebas: abrir ficheros soltados en la ventana (proyecto, IFC, fichero ajeno, con cambios sin guardar) con la app manejada sin pantalla. En la integración continua, en un Mac real: se monta el `.app`, se comprueba su firma y su `Info.plist`, se crea el `.dmg` y se abre `demo.archisim` «desde el Finder» (orden `open`) comprobando que llega a ArchiSim.
- Versión 0.13.0 (la 0.11 y la 0.12 son las de los PR #2 y #3). Sin cambios en el formato `.archisim` ni en el IFC.

**Pendiente / limitaciones conocidas**
- Sin firma ni notarización de Apple: hace falta la cuenta de desarrollador cuando se distribuya a otros.
- Windows sigue sin instalador, sin icono en el `.exe` y sin asociación de ficheros (resto del punto 1.8).
- Un fichero cada vez: si sueltas varios, se abre el primero y se avisa de los demás.

**Validación de Antonio (18/10/2026):** probada en su MacBook Pro Intel con macOS Sequoia la versión con los bloques 10, 11 y 12 juntos (tras salir del bucle de Gatekeeper con `xattr`): funciona. Integrados en `main` los PR #2, #3 y #4.

**Antonio debe probar**
1. En el MacBook: GitHub → **Actions** → la última ejecución en verde de `main` → **Artifacts** → **ArchiSim-Mac**. Descomprime y abre el `.dmg`.
2. Arrastra **ArchiSim** a **Aplicaciones** y ábrela. Cuando macOS diga que no puede comprobar el desarrollador: *Ajustes del Sistema → Privacidad y seguridad → Abrir igualmente*. En macOS Sequoia puede volver a pedirlo en bucle: entonces, en Terminal, `xattr -dr com.apple.quarantine /Applications/ArchiSim.app` y doble clic (comprobado por Antonio en un MacBook Pro Intel con Sequoia).
3. Copia `demo.archisim` del `.dmg` a tu Mac y haz **doble clic**: debe abrirse en ArchiSim. Navega en planta y en 3D (F3) con el trackpad: ¿va fluido?
4. Clic derecho en un `.ifc` → **Abrir con → ArchiSim**: debe importarse y salir el informe.
5. En Windows y en Mac: arrastra un `.archisim` o un `.ifc` sobre la ventana de ArchiSim abierta.
6. ¿Te vale el icono provisional o prefieres otra idea?
## 2026-10-17 · Cierre de fase 1, bloque 11 — Editor de tipos y materiales

**Hecho**
- Diálogo **Tipos y materiales**: *Vista → Tipos y materiales…*, botón «Tipos y materiales…» arriba a la derecha, o **✎ Editar tipo…** en las Propiedades de un muro, forjado, puerta o ventana (abre el diálogo en su tipo, como «Editar tipo» de Revit). Pestañas **Muros · Forjados · Puertas · Ventanas · Materiales**: a la izquierda la lista (con espesor y cuántos elementos lo usan), a la derecha sus datos.
- **Multicapas** de muro y forjado: nombre, función (muro exterior/interior; forjado de planta, solera o cubierta plana) y tabla de capas — material, espesor (mm) y función de cada una (estructura, soporte, aislamiento, cámara de aire, lámina, acabado), botones para subir y bajar, duplicar y quitar capas. Espesor total al día.
- **Puertas y ventanas**: nombre, funcionamiento (abatible, dos hojas, corredera; fija, practicable de 1 y 2 hojas, corredera), hueco de obra, anchura vista y fondo del marco, material del marco y de la hoja o vidrio.
- **Materiales**: nombre, categoría IFC, color de corte (selector de color o tecleado `232, 196, 178`) y trama de corte (liso, rayado diagonal, rayado cruzado, zigzag de aislamiento, punteado, vacío). Se ve en qué tipos se usa.
- **Vista previa a 1:20** con el mismo motor de dibujo que la planta (no es un dibujo aparte): un trozo de muro del tipo cortado en planta, exterior arriba; las capas del forjado como banda en sección (cara superior arriba); la puerta o ventana colocada en un muro del proyecto, con su mocheta y su giro; el material en un muro de 20 cm.
- **Crear = Duplicar** (como Revit): copia con nombre «… (copia)» y `GlobalId` nuevo, y queda seleccionada para editarla. **Borrar** solo lo que no se usa, diciendo por qué no (p. ej. «lo usan 4 muros», o los tipos que usan un material); siempre queda al menos un tipo de cada clase.
- Cada cambio es **un paso de deshacer** («Modificar tipo de muro», «Modificar material»…; arrastrar en el selector de color es un solo paso) y se aplica al momento a **todos los elementos del tipo**, en planta y en 3D: los muros conservan su línea de referencia y su `GlobalId`; las puertas y ventanas, su centro y antepecho. Lo que no cabe se rechaza entero con el motivo, en la barra de estado y en el propio diálogo (un muro más fino que el marco de sus puertas, una puerta que al ensancharse se sale del muro o pisa una ventana).
- Nombres únicos por lista (vacío o repetido se rechaza): el IFC y la importación reconocen los materiales por su nombre.
- Si se borra (o se deshace) el tipo que tenía una herramienta, la herramienta pasa a otro tipo existente.
- Pruebas: núcleo (editar y borrar materiales, multicapas y tipos de puerta comprobando todos los elementos que los usan, con rechazo y sin cambios), editor (duplicar con nombre libre, nombres repetidos o vacíos, borrar en uso, deshacer, último tipo), vistas previas (todas las puertas y ventanas de la plantilla quedan cortadas por el plano de corte) y la app: casa dibujada con clics simulados, las cinco pestañas con su vista previa, fachada duplicada con 8 cm de aislamiento y un material nuevo, puerta ensanchada y marco demasiado profundo rechazado, deshacer y rehacer. Esa casa se guarda, se reabre igual, se exporta (`out/app/tipos.ifc`, validado con IfcOpenShell con reglas EXPRESS, también en la integración continua) y se reimporta idéntica. Ventana real probada con capturas.
- Versión **0.12.0** (la 0.11 es la del PR #2, uniones en T, pendiente de revisión). Sin cambios en el formato `.archisim` ni en el IFC exportado.

**Pendiente / limitaciones conocidas**
- Sin prioridades de intersección editables por material (el PR #2 las deduce de la función de la capa; editarlas va con el punto 2.3).
- Sin importar o exportar materiales y tipos entre proyectos (bibliotecas o plantillas propias) ni ordenar las listas a mano.
- Los tipos de puerta y ventana siguen siendo los sencillos del MVP: premarco, persiana, capialzado y vierteaguas paramétricos llegarán con las familias (2.1, 2.2).
- La vista previa del forjado es la banda de capas con las tramas de planta: la sección de verdad llega con 2.10.
- Las categorías de material son una lista cerrada en el diálogo; las de otros programas importadas se ven como «Otra (…)» y se conservan.

**Antonio debe probar**
1. Descarga la versión de esta rama: GitHub → **Actions** → la última ejecución en verde del pull request «Tipos: editor de tipos y materiales (v0.12)» (rama `bloque/tipos-y-materiales`) → **Artifacts** → **ArchiSim-Windows**. Abre `demo.archisim`.
2. Selecciona la fachada sur → Propiedades → **✎ Editar tipo…**. Cambia la lana mineral de `50` a `80` + Intro: el espesor pasa a 295 mm y las cuatro fachadas engordan hacia dentro (la cara exterior se queda en su sitio). Ctrl+Z lo deshace.
3. **⧉ Duplicar** la fachada, renómbrala, añade una capa con ⧉, cámbiale el material y súbela con ▲. Aplica el tipo nuevo a un muro desde Propiedades. Mira la vista previa: ¿se lee como tu multicapa a 1:20?
4. Pestaña **Puertas** → «Puerta de entrada 1 hoja 100×215»: pon fondo de marco `400` → debe negarse («el marco no cabe en el espesor del muro»). Ancho `1100` → la puerta de la fachada oeste se ensancha sin moverse de su centro.
5. Pestaña **Materiales** → «Ladrillo perforado»: cámbiale el color con el selector y la trama a «Rayado cruzado». La planta cambia al cerrar el selector. Intenta **Borrar**: dice qué tipos lo usan. Duplica un material y bórralo.
6. Pestaña **Forjados** → cambia el canto del hormigón de la cubierta y mira en 3D (F3) que la cubierta cambia.
7. Guarda, cierra, abre de nuevo: los cambios siguen ahí. Exporta el IFC y ábrelo en ArchiCAD y Revit: tipos con el nombre nuevo, capas con los espesores nuevos y el material con su nombre.
8. Dime si echas en falta algo que uses a diario en ArchiCAD (por ejemplo, prioridades de intersección por material, o guardar tus multicapas para otros proyectos).
## 2026-10-17 · Fase 2, bloque 10 — Uniones en T y prioridades de intersección por capa

**Hecho**
- **Uniones en T** automáticas: un muro cuyo extremo cae dentro de otro (en su cara, en su eje o en cualquier punto de su espesor), lejos de sus esquinas y en ángulo de más de 15°, acomete a él. Da igual si lo dibujaste hasta la cara o hasta el eje: el resultado es el mismo.
- **Prioridad de intersección por capa**, como en ArchiCAD: cada capa del muro que acomete entra en el otro atravesando sus capas de menor prioridad, desde la cara por la que llega, y se detiene en la primera de prioridad igual o mayor. Prioridades por función de capa: **estructura 4 > soporte/hoja interior 3 > aislamiento 2 > cámara y lámina 1 > acabado 0**.
  - Tabique LHD contra fachada: el ladrillo hueco del tabique atraviesa el enlucido de la fachada y llega a su hoja interior de LHD; los enlucidos se detienen en la cara.
  - Muro de carga contra fachada: su ladrillo perforado atraviesa enlucido, hoja interior y aislamiento hasta la hoja exterior.
  - Tabique contra tabique: los dos tienen la misma prioridad, se detiene en la cara.
  - Nunca atraviesa la última capa del otro muro; si el muro que acomete es más alto que el otro o llega muy cerca de una esquina, simplemente se detiene en la cara.
- **Planta**: el muro que recibe pierde esa parte de sus capas; su línea de corte no se dibuja donde acomete el otro, y una línea fina marca dónde se detienen las capas que no entran. La hoja de LHD del tabique se ve continua con la de la fachada.
- **3D y IFC**: el muro que recibe pierde esa parte solo en la altura del que acomete (un tabique de 2,70 bajo una fachada de 3,00 no le quita nada por encima de 2,70). En 3D cada muro sigue siendo una sola piel cerrada; en el IFC el muro se exporta como una extrusión por tramo de altura, y su volumen neto coincide con el sólido (validado con IfcOpenShell). La importación de lo exportado sigue dando el mismo proyecto.
- **Vista 3D en equipos con OpenGL**: en tarjetas o controladores que no permiten ver una textura en otro formato (algunos OpenGL, máquinas virtuales) la pestaña 3D cerraba la aplicación. Ahora copia la imagen para mostrarla y funciona; la prueba de dibujo 3D vuelve a ejecutarse en esos equipos.
- Pruebas: geometría de la T (alcance por capa, pérdida exacta del muro que recibe, trozos de capa, muro más alto o junto a una esquina que solo topa, dibujado hasta el eje), sólidos 3D cerrados con volúmenes que cuadran (T a 90° y a 45°, tabiques más bajos que la fachada), demo exportada y validada con IfcOpenShell (volúmenes incluidos), ida y vuelta IFC. Planta de la demo revisada con zoom en las tres T; ventana real y vista 3D probadas con capturas.
- Versión 0.11.0. Sin cambios en el formato `.archisim`.

**Pendiente / limitaciones conocidas**
- Recorte de muros con forjados y cubiertas (siguiente parte del punto 2.3).
- Prioridades por función de capa, no editables por material (llegará con el editor de materiales, 1.6).
- Las esquinas en L siguen a inglete (sin envolver capas) y no hay cruces en X.
- Las T con muros en ángulo junto a huecos de puertas o ventanas del muro que recibe pueden dar geometría 3D imperfecta (caso raro).
- En 3D aparecen algunos puntos sueltos finos en la junta entre la coronación de una fachada y el canto del forjado de cubierta, donde el muro tiene aristas (jambas y ahora también las T) que el forjado no tiene. Es cosmético; se resolverá con el recorte muro–forjado.

**Antonio debe probar**
1. Descarga la nueva versión (GitHub → **Actions** → última ejecución en verde → **Artifacts** → **ArchiSim-Windows**) y abre `demo.archisim`.
2. Haz zoom fuerte en planta en el encuentro del tabique central con la fachada sur, y en el del tabique este–oeste con la fachada este: el LHD del tabique debe llegar a la hoja interior de la fachada y los enlucidos detenerse. ¿Es así como lo dibujarías a 1:50 y 1:20?
3. Cambia el tipo de un tabique a «Muro de carga ladrillo perforado 1 pie 27» (Propiedades): su ladrillo debe atravesar hasta la hoja exterior de la fachada.
4. Dibuja un tabique hasta el **eje** de una fachada y otro hasta su **cara interior**: deben quedar iguales.
5. Exporta el IFC y ábrelo en ArchiCAD y Revit: los muros deben seguir entrando como muros con sus capas; mira en 3D o en sección el encuentro y las cantidades (volumen) de la fachada.
6. Si tu equipo tenía problemas con la pestaña 3D, vuelve a probarla.
7. Dime si las prioridades por función de capa te sirven o necesitas fijarlas por material (como ArchiCAD).

---

## 2026-10-17 · Cierre de fase 1, bloque 9 — Cotas, cotas de nivel y gestión de plantas

**Hecho**
- **Herramienta Cota** (tecla **C**), con tres métodos en el cuadro de información:
  - **Lineal**: clic en cada punto (con los forzados de siempre), Intro / doble clic / botón derecho, y clic donde va la línea. Dos puntos dan una cota simple; más, una **cadena**. Dirección automática (horizontal o vertical según dónde pongas la línea) o fija: horizontal, vertical o alineada. Vista previa en azul con el valor.
  - **Huecos de muro**: clic en un muro del lado de la cara a acotar → cadena con los extremos de esa cara (esquinas a inglete incluidas) y las jambas de todas sus puertas y ventanas; segundo clic para la línea.
  - **Cota de nivel**: clic → triángulo semirrelleno con la cota del suelo terminado respecto al ±0,00 (`+0,35`, `±0,00`, `-0,35`), leída del forjado más alto de la planta en ese punto. Si cambias el forjado o la cota de la planta, se actualiza sola.
- **Dibujo de las cotas** (planta exportada y pantalla, idénticas): líneas finas, trazo oblicuo a 45°, línea que sobrepasa 2 mm los trazos extremos, líneas auxiliares separadas 1,5 mm del elemento, valor encima de la línea, legible desde abajo o desde la derecha, en **metros con dos decimales** (`3,45`), texto de 2,5 mm.
- **Rotulación técnica propia**: los números se dibujan con trazos (estilo UNE-EN ISO 3098, diseño propio), no con una fuente del sistema: se ven igual en pantalla, en el SVG y se verán igual en PDF.
- Las cotas y cotas de nivel **se seleccionan** (clic sobre la línea o el símbolo), se borran, se copian (Ctrl) y se mueven: arrastradas solas, se desplaza solo la línea de cota; junto con muros, van con ellos. Propiedades: tramos, total, dirección; en la cota de nivel, el valor y la planta.
- La vivienda de prueba trae cotas de huecos y totales en las fachadas sur y oeste y dos cotas de nivel.
- **Plantas** (botón «Plantas…» junto al selector, o *Vista → Plantas…*): lista de arriba abajo con nombre y cota editables, altura hasta la planta de encima y contenido; **añadir planta encima** (con la altura de la última planta) o **debajo**; **borrar** (si tiene elementos, pide confirmación y los borra con ella; la última planta no se puede borrar). Cambiar la cota mueve todo su contenido. Todo se deshace con Ctrl+Z. Las plantas nuevas salen en el IFC como `IfcBuildingStorey`.
- **Formato `.archisim` versión 2** (cotas y cotas de nivel). Los proyectos de versión 1 se abren igual (prueba incluida) y se guardan ya en versión 2. De paso se corrige la lectura de decimales largos del fichero (p. ej. 3,9000000000000004), que podía cambiar en la última cifra al reabrir.
- Al encuadrar (Inicio) se tienen en cuenta las cotas.
- Pruebas: núcleo (cotas, cotas de nivel, plantas, ida y vuelta), fichero (versión 1 → 2), dibujo de cotas, herramienta de cota (cadena, dirección automática, huecos de muro por cada cara, cotas de nivel), arrastres de cotas y la app con clics simulados (acotar, seleccionar, mover la línea, borrar; añadir, renombrar, mover y borrar plantas con deshacer). Ventana real probada con capturas; planta de la demo revisada en SVG.
- Versión 0.10.0. Sin cambios en el IFC exportado.

**Pendiente / limitaciones conocidas**
- Las cotas **no son asociativas**: si mueves un muro, su cota no le sigue (fase 3, punto 3.2). Al moverlas junto con los muros, sí van con ellos.
- Sin estilos de cota por escala ni elección de unidades (m con 2 decimales fijo; decisión D5 pendiente), sin cotas de altura (sección) ni de superficie.
- Las cotas no se exportan al IFC (como Revit y ArchiCAD).
- No se ven otras plantas en gris debajo de la activa.

**Antonio debe probar**
1. Descarga la nueva versión (GitHub → **Actions** → última ejecución en verde → **Artifacts** → **ArchiSim-Windows**) y abre `demo.archisim`: cotas en las fachadas sur y oeste y dos cotas de nivel. Mira de cerca el trazo oblicuo, los números y su posición: ¿es como acotas en el estudio?
2. Exporta la planta (SVG) y ábrela en el navegador con zoom: las cotas deben verse igual que en pantalla.
3. Tecla **C** → Lineal: acota el ancho de una habitación de cara a cara (los forzados «Sobre arista» ayudan), Intro, y coloca la línea dentro. Prueba una cadena de 4 puntos y la dirección Alineada.
4. Método **Huecos de muro**: clic por fuera de la fachada norte y otro clic más afuera para la línea. Repite por dentro: debe acotar la cara interior.
5. Método **Cota de nivel** sobre la solera; cambia la cota de la solera en sus Propiedades (p. ej. 50) y comprueba que la cota de nivel pasa a `+0,05`.
6. Selecciona una cota y arrástrala: se mueve solo la línea. Supr la borra; Ctrl+Z.
7. **Plantas…**: añade una planta encima, renómbrala, cámbiale la cota, dibuja algo en ella y bórrala (debe avisar). Exporta el IFC y comprueba en ArchiCAD/Revit que aparecen las plantas con su cota.
8. Abre un proyecto guardado con la versión anterior: debe abrirse sin problemas.
9. Dime si prefieres las cotas en centímetros o con otro número de decimales (es la decisión D5).

---

## 2026-10-17 · Cierre de fase 1, bloque 8 — Mover, copiar y estirar; varita mágica; vértices de forjado

**Hecho**
- **Mover con el ratón** (herramienta Flecha): se arrastra lo seleccionado, como en ArchiCAD (arrastrar en vacío sigue siendo ventana de selección). Mientras se arrastra se ve en azul cómo quedará, una línea desde el punto agarrado y la distancia; Mayús fuerza ángulos de 45°, se puede teclear la distancia (mm) + Intro, y Esc cancela. Se agarra por el punto especial más cercano (extremo, esquina, cara…) y se suelta con los mismos forzados que al dibujar, sin forzar a lo que se está moviendo.
  - Los muros unidos por sus extremos a uno que se mueve se **estiran** para que la esquina siga cerrada, y los tabiques que **acometen a la cara** de un muro movido se alargan o acortan por su eje para seguir contra esa cara (como Revit).
  - Las puertas y ventanas van con su muro; seleccionadas solas, **se deslizan a lo largo del muro**.
- **Copiar**: Ctrl al soltar. Copia muros con sus puertas y ventanas, forjados y huecos; quedan seleccionadas las copias (como Revit), con `GlobalId` nuevos.
- **Estirar**: los muros seleccionados muestran sus extremos; arrastrar uno mueve esa esquina y la de los muros unidos en ella. Con Ctrl, solo ese muro (sale de la esquina). Las puertas y ventanas se quedan en su sitio en planta (su distancia al inicio se recalcula).
- **Vértices de forjado** (punto 1.3 de la hoja de ruta): arrastrar una esquina la mueve; soltarla sobre la esquina vecina la quita; los rombos blancos del centro de cada arista desplazan la arista paralela a sí misma; con Ctrl, añaden una esquina.
- Lo que no cabe se rechaza entero con el motivo en la barra de estado (p. ej. mover un tabique de forma que otro tabique acometido se acorta y su puerta se saldría).
- **Varita mágica** para forjados (herramienta Forjado → Método: «Varita mágica», o **Espacio + clic** en modo polígono, como ArchiCAD): un clic dentro de un recinto de muros crea el forjado. Contorno: **cara interior** del recinto, **eje de muros** o **cara exterior** de todo el edificio (para la solera o la cubierta de la casa entera, con un solo clic en cualquier habitación). Vista previa del contorno y su superficie al pasar el cursor. Reconoce tabiques acometidos (T), ignora muros sueltos dentro del recinto y avisa si el clic cae en un muro o los muros no cierran.
- Pruebas: núcleo (estirar con huecos), geometría (recintos con tabiques, en L con encuentro en T, abiertos, con muro suelto, a eje y a cara exterior; los cuatro recintos de la vivienda de prueba), arrastres (mover, seguir esquinas y caras, copiar, estirar con y sin Ctrl, huecos que se deslizan o se salen, esquinas y aristas de forjado, vista previa) y la app con clics y teclas simulados (mover 1000 mm tecleados, copiar con Ctrl, estirar una esquina, cancelar con Esc, desplazar una arista de forjado, varita mágica en los tres contornos y con Espacio). La casa editada se exporta y valida con IfcOpenShell (`out/app/edicion.ifc`). Probada la ventana real con capturas (mover un tabique con sus acometidos, mover una fachada, varita mágica).
- La prueba de dibujo 3D se salta (con aviso) en adaptadores gráficos que no admiten vistas de textura en otro formato (algunos OpenGL por software), en vez de fallar.
- Versión 0.9.0. Sin cambios en el formato `.archisim` ni en el IFC exportado.

**Pendiente / limitaciones conocidas**
- Los forjados no siguen a los muros al moverlos (no hay asociación muro–forjado; ArchiCAD tampoco la tiene).
- La varita mágica no hace huecos en el forjado para muros sueltos ni patinillos (llegará con los huecos en forjados, 2.7).
- Sin «multiplicar» (copias en serie), girar ni simetría; sin arrastrar puertas y ventanas a otro muro.
- Soltar fuera de la planta cancela el arrastre.

**Antonio debe probar**
1. Descarga la nueva versión (GitHub → **Actions** → última ejecución en verde → **Artifacts** → **ArchiSim-Windows**) y abre `demo.archisim`.
2. **Mover**: clic en el tabique vertical del centro; arrástralo 30 cm a la derecha y suelta. Los dos tabiques que acometen a él deben seguirle (uno se alarga, otro se acorta). Prueba a arrastrarlo más (1,3 m): debe negarse porque la puerta del tabique de la derecha se saldría. Ctrl+Z.
3. **Distancia exacta**: selecciona la fachada oeste, empieza a arrastrarla, mantén **Mayús**, teclea `1000` e Intro sin soltar el ratón. La casa se ensancha 1 m: fachadas norte y sur estiradas, esquinas a inglete cerradas.
4. **Copiar**: selecciona la puerta de entrada (fachada oeste), arrástrala 1,5 m a lo largo del muro con **Ctrl** pulsado al soltar: aparece una segunda puerta. Selecciona un tabique y cópialo con Ctrl: la copia queda seleccionada.
5. **Estirar**: selecciona la fachada este y arrastra su cuadrado negro de la esquina noreste hacia fuera: la fachada norte la acompaña. Repite con **Ctrl**: solo se mueve la fachada este.
6. **Forjado**: selecciona la solera; arrastra un rombo blanco de una arista hacia fuera (la arista se desplaza paralela), arrastra una esquina, añade una esquina con Ctrl en un rombo y quítala soltándola sobre la vecina.
7. **Varita mágica**: tecla **F**, Método «Varita mágica», pasa el cursor por las habitaciones (se ve el contorno y la superficie) y haz clic. Prueba los tres contornos: cara interior, eje y cara exterior (esta última da toda la casa). También en modo Polígono con **Espacio + clic**.
8. Exporta el IFC tras editar y ábrelo en ArchiCAD/Revit: los muros movidos y estirados conservan su `GlobalId` (compara con el IFC anterior), las copias tienen uno nuevo.
9. Cuéntame si el comportamiento al mover (tabiques que siguen a la cara, esquinas que se estiran) es el que esperas o prefieres el de ArchiCAD (la esquina se rompe al mover un solo muro).

---

## 2026-10-17 · Fase 1, bloque 7 — Importación IFC (MVP terminado) y hoja de ruta

**Hecho**
- **Importar IFC** (*Archivo → Importar IFC…*, o arrastrando un `.ifc` sobre `ArchiSim.exe`, o `archisim importar casa.ifc` en la línea de comandos). Lee **IFC2X3 e IFC4** (también IFC 4.3) de cualquier programa, en metros, milímetros, pies o pulgadas, con un lector STEP propio escrito desde cero.
  - **Plantas** con su nombre y cota.
  - **Muros** por su eje (o, si no lo tienen, por su colocación y su sólido), altura y cota de base desde el sólido, **capas** y **línea de referencia** desde el `IfcMaterialLayerSetUsage` (lado, orden y desfase). Las capas de espesor cero (membranas de Revit) se omiten con aviso. Los muros sin capas entran con una capa de su espesor.
  - **Lado exterior**: en IFC no existe; en los muros marcados como exteriores se toma como exterior el lado contrario al centro de los muros de la planta, y se giran para que la cara exterior quede a la izquierda, como en ArchiSim (un contorno dibujado al revés vuelve con las capas bien puestas).
  - **Forjados** por el contorno de su extrusión o por la cara superior de su sólido (también mallas trianguladas), con su cara superior como referencia, capas de arriba abajo y función (forjado, solera, cubierta).
  - **Puertas y ventanas** alojadas en muros: hueco de obra desde el `IfcOpeningElement`, posición sobre la línea de referencia, antepecho, lado hacia el que abren, mano UNE-EN 12519 (traducida desde la convención IFC), funcionamiento (abatible, dos hojas, corredera; ventana fija, practicable de una o dos hojas, corredera), marco desde las propiedades de cerco y materiales de marco y hoja/vidrio.
  - Se conservan **todos los `GlobalId`** (proyecto, plantas, tipos, muros, forjados, huecos), para poder comparar versiones con los ingenieros.
  - **Informe de importación** en una ventana: qué ha entrado y qué no (pilares, vigas, escaleras, espacios, cubiertas inclinadas, muros curvos, huecos sin carpintería…), con el motivo, y las aproximaciones hechas.
  - Si el fichero no trae tipos de muro, forjado, puerta o ventana, se añade la plantilla de ArchiSim para que todas las herramientas tengan con qué dibujar. El proyecto importado queda «sin guardar» con el nombre del IFC.
- **Ida y vuelta exacta**: lo que exporta ArchiSim se importa idéntico (muros, capas, materiales con color y trama, forjados, huecos con mano, retranqueo y marco, `GlobalId`). Para ello el IFC exportado lleva además las propiedades de cerco de puertas y ventanas (`IfcDoorLiningProperties`, `IfcWindowLiningProperties`), el funcionamiento de cada hoja de ventana (`IfcWindowPanelProperties`), la mano de cada hueco (`ArchiSim_Opening`) y la trama de cada material (`ArchiSim_Material`). Sigue validando con IfcOpenShell.
- Pruebas: ida y vuelta con un modelo que usa todas las opciones y con la vivienda de prueba; un fichero tipo Revit en IFC2X3 y milímetros escrito a mano (muros dibujados al revés, capas desde el exterior a la derecha, membrana sin espesor, puerta con `IfcDoorStyle`, forjado con capas de arriba abajo, un pilar); dos ficheros generados con **IfcOpenShell** (otro programa, no ArchiSim) en IFC4/metros e IFC2X3/milímetros, que también se incluyen para que los pruebes; y la importación desde la aplicación con el informe. Probado además con los ficheros de ejemplo de buildingSMART (SketchUp, IFC2X3, IFC4 e IFC 4.3). Ventana real probada con capturas (informe, planta y 3D).
- Barra de estado: los mensajes largos ya no se montan sobre la ayuda.
- **Hoja de ruta** después del MVP en `docs/HOJA_DE_RUTA.md`: decisiones pendientes, deudas de la fase 1 y fases 2, 3 y 4 con tamaños y dependencias.
- Versión 0.8.0. **MVP terminado**: los 10 puntos de la fase 1 están hechos.

**Pendiente / limitaciones conocidas**
- No se importan: muros curvos o de varios tramos, forjados inclinados (se avisan), huecos en forjados (se cierran, con aviso), huecos sin carpintería, puertas y ventanas en muros cortina, y ninguna otra clase (pilares, vigas, escaleras, cubiertas, mobiliario, espacios…). Todo queda contado en el informe.
- Los muros recortados por una cubierta entran rectos con su altura máxima (aviso).
- Las capas se ordenan por el lado exterior deducido; en muros interiores de otros programas el orden de las caras puede salir al revés (no cambia nada del dibujo, solo qué cara se llama «exterior»).
- Probado con ficheros sintéticos, de IfcOpenShell y de SketchUp; falta probar con exportaciones reales de ArchiCAD y Revit (punto D7 de la hoja de ruta).

**Antonio debe probar**
1. Descarga la nueva versión: GitHub → **Actions** → última ejecución en verde → **Artifacts** → **ArchiSim-Windows**. Ahora trae una carpeta `ejemplos-ifc` con dos IFC escritos por IfcOpenShell.
2. Abre `ArchiSim.exe` → *Archivo → Importar IFC…* → `ejemplos-ifc/ifcopenshell_ifc2x3_mm.ifc`. Lee el informe: 5 muros, 1 forjado, 2 puertas, 1 ventana; un pilar y un hueco vacío sin importar. Mira la planta (F2) y el 3D (F3): las fachadas deben tener el monocapa por fuera aunque el fichero las dibuja al revés.
3. Selecciona un muro de fachada y mira sus Propiedades: tipo «Fachada 4 capas», línea de referencia en la cara exterior. Selecciona la puerta de entrada: mano y lado de apertura.
4. **Ida y vuelta**: abre `demo.archisim`, *Exportar IFC4…*, después *Importar IFC…* ese mismo fichero: debe salir la misma casa.
5. **Lo importante**: exporta un IFC de un proyecto tuyo sencillo desde **ArchiCAD** y otro desde **Revit** (IFC2X3 o IFC4, como lo hagas normalmente) e impórtalos. Mándame el informe (captura) y lo que veas mal: muros girados, capas en el lado equivocado, puertas con la mano cambiada, forjados que faltan. Los ficheros no se suben al repositorio.
6. Lee `docs/HOJA_DE_RUTA.md` y decide: el orden de los próximos bloques (propongo mover/estirar + varita mágica) y, cuando puedas, las decisiones D2 a D5 (lenguaje de familias, IFC4 o IFC 4.3, licencia y nombre, normas de dibujo).

---

## 2026-10-17 · Fase 1, bloque 6 — Vista 3D

**Hecho**
- **Vista 3D** del edificio entero (todas las plantas), en una pestaña junto a la planta: **F2** planta, **F3** 3D (como ArchiCAD), o con las pestañas «Planta · …» / «3D» encima del dibujo.
- **Lo que se ve es lo que recibe el IFC**: muros con sus capas y los huecos de puertas y ventanas, forjados con sus capas colgando de la cara superior, y carpinterías con marco, hojas y vidrio. Comprobado: el volumen de cada muro en 3D coincide exactamente con el `NetVolume` que exporta el IFC.
  - Colores de los materiales de corte, como en la exportación IFC; el vidrio, transparente.
  - Las capas se ven en los cantos de forjado, en la coronación de los muros y en las mochetas; las láminas de 2–3 mm aparecen como una línea fina.
  - Aristas de contorno en tinta (siluetas, cambios de plano y saltos de profundidad), como el sombreado con contornos de ArchiCAD.
  - Cada muro y cada forjado es una sola piel cerrada: las capas y los tramos que se tocan dentro del elemento no tienen caras, y los muros unidos a inglete se cierran el uno al otro. Así no hay parpadeos ni puntos sueltos en las aristas.
- **Navegación** (como Revit y ArchiCAD): arrastrar con el botón izquierdo (o Mayús + rueda) para girar alrededor del modelo; arrastrar con la rueda o el botón derecho para desplazar; rueda para acercar donde está el cursor; doble clic en la rueda o **Inicio** para ajustar. **Perspectiva** o **axonometría** (proyección paralela). Flecha de norte en la esquina, que gira con la vista.
- **Selección en 3D**: clic sobre un elemento (Mayús+clic para añadir o quitar). Lo seleccionado se tiñe de azul y sus propiedades aparecen a la derecha, igual que en planta; Supr lo borra. Las teclas de herramienta (M, F, P, V) vuelven a la planta para dibujar.
- **Guardar imagen 3D** en PNG (botón «Guardar imagen…» o *Archivo → Guardar imagen 3D*), a doble resolución de la pantalla.
- Calidad de imagen: supermuestreo ×2 y multimuestreo ×4. Se dibuja solo cuando algo cambia (cámara, modelo, selección o tamaño).
- Pruebas: cámara (encuadre, zoom en el cursor, rayos), selección por rayo, geometría (pieles cerradas, volúmenes, esquinas a inglete cerradas), y un dibujo real con la tarjeta gráfica (o una por software) que se comprueba píxel a píxel; en la integración continua se guarda como `vista3d.png`. Con clics simulados: F3, seleccionar un muro en 3D, girar, borrar y volver a planta. Probada la ventana real con capturas.
- No cambia nada de lo exportado: IFC, plantas y `.archisim` siguen igual (validados con IfcOpenShell; ida y vuelta idéntica).
- Versión 0.7.0.

**Pendiente / limitaciones conocidas**
- Sin terreno, sombras proyectadas ni texturas; sin secciones 3D ni recorte por plantas (se ve todo el edificio).
- Las puertas se ven cerradas; las vueltas de mocheta y el premarco son de dibujo de planta y no aparecen en 3D (tampoco en el IFC).
- Sin dibujar en 3D: las herramientas trabajan en planta.
- En equipos sin tarjeta gráfica compatible (Vulkan, DirectX 12 o Metal) la pestaña 3D lo indica con un aviso.

**Antonio debe probar**
1. Descarga la nueva versión: GitHub → **Actions** → última ejecución en verde → **Artifacts** → **ArchiSim-Windows**. Arrastra `demo.archisim` sobre `ArchiSim.exe`.
2. Pulsa **F3**. Gira con el botón izquierdo, desplaza con el derecho o la rueda pulsada, acerca con la rueda. Inicio para volver a encuadrar. ¿Se mueve con fluidez en tu equipo?
3. Mira con zoom: esquinas a inglete, mochetas de puertas y ventanas (capas en la mocheta), cantos de la solera y de la cubierta con sus capas, vidrio transparente. ¿Los colores y las aristas se leen bien como maqueta?
4. Cambia a **Axonometría** y compara con una axonometría tuya.
5. Haz clic en una ventana en 3D, cambia su antepecho en Propiedades y comprueba que se mueve en 3D y en planta (F2). Prueba Supr y Ctrl+Z desde la vista 3D.
6. Dibuja algo en planta (M, F, P, V) y vuelve a F3: aparece al momento.
7. «Guardar imagen…» y abre el PNG.
8. Abre `demo.ifc` en ArchiCAD o Revit y compara en 3D con lo que ves en ArchiSim: deberían coincidir.
9. ¿Qué sigue: importar IFC (último punto del MVP), varita mágica para forjados, mover/estirar con el ratón o cotas?

---

## 2026-10-17 · Fase 1, bloque 5 — Herramientas de forjado, puerta y ventana

**Hecho**
- **Forjado** (tecla F): contorno por clics, como el forjado poligonal de ArchiCAD. Cada clic añade una esquina con los mismos forzados que el muro (extremos y esquinas de muros, caras, puntos medios, alineación a 0/45/90°, Mayús para ángulo forzado) y longitud tecleada + Intro. Se cierra con clic en la primera esquina o con Intro; Esc quita la última esquina. Vista previa con el contorno, el lado que cerrará en discontinua, longitud, ángulo y superficie. Se rechazan contornos que se cruzan.
  - Ajustes en el cuadro de información: tipo (con su canto) y cota de la cara superior sobre la planta. Por defecto, la solera.
- **Puerta** (tecla P) y **Ventana** (tecla V): un clic sobre el muro. Se colocan centradas en el cursor (al centímetro, sin salirse del muro) y abren hacia el lado del muro donde está el cursor. Vista previa con el hueco, el marco y, en las puertas, la hoja abierta y su giro; etiqueta con la distancia libre a cada lado y hacia dónde abre. Si no cabe (se solapa, se sale, el marco no entra) se ve en rojo con el motivo y no se coloca.
  - Ajustes: tipo, mano (UNE-EN 12519), antepecho (puertas 0, ventanas 900 mm por defecto) y retranqueo del marco desde la cara exterior (vacío = centrado).
- Cada colocación es un paso de deshacer («Crear forjado», «Colocar puerta», «Colocar ventana»), y lo colocado se edita después en Propiedades como siempre.
- Pruebas: con clics simulados se dibuja la casa, su solera por las cuatro esquinas, una puerta y una ventana; un segundo hueco encima se rechaza. La vista previa coincide exactamente con lo que se dibuja al colocar. El IFC de esa sesión (muros, solera, puerta y ventana) se valida con IfcOpenShell en la integración continua. Probada la ventana real con capturas.
- Versión 0.6.0.

**Pendiente / limitaciones conocidas**
- Forjado por «varita mágica» (clic dentro de un recinto de muros) y edición de vértices de un forjado existente.
- Mover, copiar y estirar con el ratón; acotación.
- La vista previa de puertas correderas y ventanas es esquemática (hueco, marco y vidrio); al colocarlas se dibujan completas.

**Decisión de Antonio (17/10/2026):** al cambiar la línea de referencia de un muro se mantiene el comportamiento actual (la línea se queda en su sitio y el muro se desplaza, para no romper las esquinas).

**Antonio debe probar**
1. Descarga la última versión: GitHub → pestaña **Actions** → última ejecución en verde → **Artifacts** → **ArchiSim-Windows**. Descomprime y abre `ArchiSim.exe` (o arrastra `demo.archisim` encima).
2. **Forjado**: Archivo → Nuevo, dibuja un contorno de muros (tecla M). Tecla **F** y clic en las cuatro esquinas exteriores (aparece el cuadrado verde de «Extremo»); clic otra vez en la primera para cerrar. Prueba también un forjado en L tecleando longitudes, y Esc para quitar una esquina mal puesta.
3. **Puerta**: tecla **P**, pasa el cursor por un muro de un lado y del otro: ¿la hoja abre hacia donde está el cursor? Cambia la mano arriba y comprueba que sigue UNE-EN 12519. Clic para colocarla.
4. **Ventana**: tecla **V**, antepecho 900; prueba a ponerla encima de la puerta (sale en rojo y explica por qué). Prueba un retranqueo de `130` en la fachada.
5. Selecciona lo colocado y cámbialo en Propiedades; Ctrl+Z.
6. Exporta el IFC y ábrelo en ArchiCAD y Revit: solera como forjado/suelo, puertas y ventanas en su hueco.
7. ¿Qué prefieres después: varita mágica para forjados, mover/estirar con el ratón, o la vista 3D?

---

## 2026-10-17 · Fase 1, bloque 4 — Aplicación: ventana, vista de planta, herramienta muro y selección

**Hecho**
- Primera ventana de ArchiSim (`archisim-app`, egui sobre wgpu), con la disposición de ArchiCAD: caja de herramientas a la izquierda (Flecha, Muro), cuadro de información arriba con los ajustes de la herramienta activa y el selector de planta, paleta de **Propiedades** a la derecha (como Revit) y barra de estado con coordenadas, punto de forzado y mensajes. Todo en español y en milímetros (acepta también `2,7m` o `270cm`).
- **Vista de planta = la planta 1:50 que se exporta**: se dibuja el mismo SVG de la zona visible a resolución de pantalla, con grosores de línea reales a 1:50 (como el «grosor de línea real» de ArchiCAD). Lo que ves es lo que exportas: poché por capa, mochetas, puertas y ventanas, solera. Rueda para zoom en el cursor, arrastrar con la rueda o con el botón derecho para encuadre, doble clic en la rueda o tecla Inicio para ajustar. Retícula de 1 m y 5 m de fondo.
- **Herramienta muro** (tecla M): clic de inicio y clic de final, encadenando como el muro poligonal de ArchiCAD; los muros encadenados se unen a inglete. Clic en el primer punto cierra el contorno. Mientras dibujas, escribes la longitud en mm y pulsas Intro (va en la dirección del cursor). Vista previa con las capas del tipo, la línea de referencia y la marca «ext.» en el lado exterior; etiqueta con longitud y ángulo.
  - Forzados: extremos de muro, esquinas de muros y forjados, puntos medios y caras de muro o bordes de forjado (para acometer tabiques a la cara interior de la fachada). Alineación automática a horizontal, vertical y 45° cuando el cursor está cerca; con Mayús, ángulo forzado. Fuera de forzados, las coordenadas se redondean al centímetro.
  - Ajustes en el cuadro de información: tipo, línea de referencia (al elegir un tipo de fachada pasa a «cara exterior»; uno interior, a «eje»), altura y desfase de base.
- **Selección**: clic (prioridad puerta/ventana → muro → forjado), Mayús+clic para añadir o quitar, ventana de selección arrastrando (elementos enteros dentro), Ctrl+A, Esc. Resaltado al pasar por encima; seleccionados en azul con puntos de control y la línea de referencia en rojo discontinuo.
- **Propiedades editables** (cada cambio es un paso de deshacer, se confirma con Intro o al salir del campo; Esc lo anula):
  - Muro: tipo, línea de referencia, longitud (desde el inicio), altura, desfase de base, invertir; espesor, planta, inicio, fin, nº de huecos, capas y GlobalId.
  - Puerta/ventana: tipo (solo del mismo tipo de elemento), posición, antepecho, lado de apertura y mano (UNE-EN 12519); hueco de obra, funcionamiento, muro anfitrión y GlobalId.
  - Forjado: tipo y cota de la cara superior; canto, superficie, vértices y GlobalId.
  - Varios muros: tipo y altura para todos, invertir. Cualquier selección: borrar.
  - Sin selección: nombre del proyecto y resumen.
- Deshacer/rehacer (Ctrl+Z / Ctrl+Y) con el nombre de cada paso en el menú; Supr borra (un muro se lleva sus huecos).
- **Archivos**: Nuevo (plantilla), Abrir, Guardar, Guardar como (`.archisim`), Exportar IFC4 y Exportar planta 1:50 (SVG). Aviso de cambios sin guardar al crear, abrir o cerrar. `archisim-app proyecto.archisim` abre directamente un proyecto.
- **Plantilla de inicio** (`archisim-library`): materiales y tipos de construcción española habitual — fachada doble hoja 26,5, tabique LHD 10, muro de carga de 1 pie 27; solera, forjado de planta HA 30, cubierta plana invertida; puertas de entrada, de paso de 1 y 2 hojas, corredera, y cuatro ventanas. La vivienda de prueba se construye ahora sobre la misma plantilla.
- Núcleo: cambiar tipo, altura, desfase y línea de referencia de un muro, tipo de puerta o ventana y tipo y cota de forjado, conservando el `GlobalId` y rechazando lo que deja huecos fuera del muro o marcos que no caben.
- Planta: el rayado y el zigzag del aislamiento son ahora geometría recortada de verdad a cada capa, sin máscaras SVG. La planta exportada es igual píxel a píxel salvo un detalle a mejor (desaparece una línea de rayado que caía justo sobre el inglete y se veía como una junta), el SVG pesa la mitad y en pantalla se dibuja 7 a 80 veces más rápido (9 ms por vista en vez de hasta 740 ms con mucho zoom).
- Pruebas: la aplicación se maneja sin pantalla con clics y teclas simulados (dibujar la casa con longitudes tecleadas, acometer un tabique a las caras, seleccionar, borrar, deshacer, ventana de selección, zoom, aviso de cambios). La casa dibujada así se guarda, se reabre y su IFC se valida con IfcOpenShell (también en la integración continua). Además se ha probado la ventana real en una pantalla virtual con capturas.
- Versión 0.5.0.

**Pendiente / limitaciones conocidas**
- Herramientas de forjado, puerta y ventana en la app (los forjados y huecos existentes se seleccionan y editan; aún no se dibujan nuevos).
- Mover, copiar y estirar con el ratón (por ahora longitud y posiciones se cambian en Propiedades). Puntos de control arrastrables como en ArchiCAD.
- Encuentros en T siguen cortados a escuadra (fase 2); un tabique acometido a la cara de la fachada no se une a ella.
- La vista no muestra todavía otras plantas en gris ni cotas; no hay crear/borrar plantas.
- El aspecto (claro u oscuro) sigue al del sistema.

**Validación de Antonio (17/10/2026):** probada en su Windows con la descarga de GitHub (*Actions → Artifacts → ArchiSim-Windows*): la demo funciona como se esperaba. Integrado en `main` (PR #1).

**Antonio debe probar**
1. Abrir la app con la vivienda de prueba:
   ```
   cargo run -p archisim-cli -- demo out
   cargo run --release -p archisim-app -- out/demo.archisim
   ```
   (la primera compilación en `--release` tarda varios minutos). Juzga la planta en pantalla: ¿se lee como tu planta 1:50? Haz zoom fuerte en una esquina y en una mocheta.
2. Navegación: rueda (zoom en el cursor), arrastrar con la rueda o el botón derecho, Inicio para ajustar. En un portátil Mac: dos dedos = zoom; clic con dos dedos y arrastrar = encuadre. ¿Se mueve con fluidez?
3. Dibujar: Archivo → Nuevo, tecla **M**. Clic en un punto; mueve el cursor hacia arriba, escribe `8000` e Intro; hacia la derecha `10000` Intro; hacia abajo `8000` Intro; clic en el primer punto para cerrar. Esquinas a inglete y cara exterior hacia fuera (dibujando en sentido horario).
4. Tabique: en el cuadro de información elige «Tabique LHD 10» (pasa solo a «Eje»), clic cerca de la cara interior de la fachada sur (aparece una ✕ verde: «Sobre arista») y otro en la cara norte. Esc dos veces.
5. Seleccionar y editar: clic en un muro, cambia en Propiedades la altura a `2700` + Intro, el tipo, la línea de referencia; «Invertir». Selecciona una puerta de la demo y cambia su mano o el lado de apertura: ¿la planta responde como esperas? Supr, Ctrl+Z, Ctrl+Y.
6. Guardar como `prueba.archisim`, cerrar, volver a abrir; Exportar IFC4 y abrirlo en ArchiCAD y Revit: muros con su tipo, capas y esquinas, como siempre.
7. Dime qué echas en falta primero en la app (forjado, puertas y ventanas, mover/estirar, cotas…) y si la línea de referencia debe quedarse en su sitio al cambiarla (ahora se queda la línea y se desplaza el muro, para no romper las esquinas) o al revés.

---

## 2026-10-17 · Fase 1, bloque 3 — Formato de proyecto `.archisim`

**Hecho**
- Formato de proyecto propio `.archisim`: un único fichero JSON legible, con cabecera (`format`, `version: 1`, `units: "m"`, programa que lo guardó), datos del proyecto y todos los elementos: niveles, materiales, tipos de muro y de forjado con sus capas, muros, forjados, tipos de puerta y ventana y sus ejemplares. Descrito para ti en `docs/FORMATO_ARCHISIM.md`.
- Identidad estable: cada elemento conserva su `id` y su `GlobalId`. Comprobado que **guardar → abrir → exportar da el mismo IFC** byte a byte (salvo la fecha de la cabecera) y las mismas plantas SVG; además, guardar dos veces el mismo proyecto da exactamente el mismo fichero (bueno para comparar versiones).
- Al abrir se comprueba todo como si se volviera a dibujar: referencias que existen, `id` y `GlobalId` sin repetir, números válidos, contornos sin cruces, puertas y ventanas dentro de su muro y sin solaparse, funcionamiento coherente (una puerta no puede ser «fija»). Si falla, no se abre a medias: dice qué elemento y por qué; los campos mal escritos se señalan con línea y columna.
- Versionado: un fichero de un ArchiSim más nuevo se rechaza con aviso; hay sitio preparado para actualizar ficheros antiguos cuando cambie el formato.
- Guardado seguro: se escribe un temporal y se sustituye al final; un fallo al guardar no estropea el proyecto anterior.
- De paso, el núcleo rechaza ahora valores no numéricos (NaN, infinito) en cotas, alturas y posiciones, que antes se colaban.
- Línea de comandos: `demo` guarda también `demo.archisim`; nueva orden `exportar <proyecto.archisim> [carpeta]`. La integración continua comprueba la ida y vuelta y valida los dos IFC con IfcOpenShell (ambos válidos).
- Versión del programa: 0.4.0.

**Pendiente / limitaciones conocidas**
- No se guarda el historial de deshacer (como ArchiCAD y Revit).
- Las unidades del fichero son siempre metros; la interfaz mostrará milímetros.
- Todavía no hay propiedades de usuario (parámetros compartidos / `ArchiSim_` Psets) que guardar: cuando existan, se añaden al formato con su migración.
- Siguiente bloque del MVP: ventana de la aplicación (vista de planta, herramienta muro, selección), que abrirá y guardará `.archisim`.

**Antonio debe probar**
- `cargo run -p archisim-cli -- demo out` → ahora aparece `out/demo.archisim`. Ábrelo con un editor de texto (Bloc de notas, VS Code) y juzga si se entiende: niveles, tipos con sus capas, muros, puertas y ventanas.
- Edición a mano y reexportación:
  1. En `out/demo.archisim` cambia `"name": "Vivienda de prueba"` por otro nombre, y en algún muro `"height": 3.0` por `2.7`. Guarda.
  2. `cargo run -p archisim-cli -- exportar out/demo.archisim`
  3. Abre `out/demo.ifc` en ArchiCAD o Revit: nombre del proyecto y altura del muro cambiados; el resto, igual.
- Identidad estable: ejecuta la demo, abre `out/demo.ifc` en ArchiCAD/Revit y anota el GUID de un muro; ejecuta `exportar` y vuelve a abrirlo (o compáralo con el anterior en Solibri/BIMcollab Zoom): el GUID debe ser el mismo.
- Errores: escribe mal un campo (`"heigth"`) o pon una ventana encima de una puerta (`"along"` igual al de la puerta) y ejecuta `exportar`: debe decirte qué está mal y dónde, sin generar nada.

---

## 2026-10-17 · Fase 1, bloque 2b — Mochetas y giro de ventanas (feedback de Antonio)

**Hecho**
- Mochetas en fachadas de doble hoja: la hoja exterior (ladrillo perforado) vuelve en cada jamba y cierra la cámara hasta la hoja interior; el aislamiento se detiene un espesor de ladrillo (11,5 cm) antes de la jamba. Líneas finas solo donde cambia el material (vuelta contra aislamiento y contra la hoja interior); la vuelta y la hoja exterior se leen como una pieza continua.
- El revestimiento exterior (monocapa) envuelve la mocheta desde la cara de fachada hasta la carpintería. A 1:50 sus 1,5 cm quedan bajo la línea de corte, como corresponde a la escala.
- La regla es automática según el tipo de muro: vuelve la primera hoja (estructura o soporte) seguida de una cámara (aislamiento, cámara de aire o lámina) con algo detrás; envuelve el acabado exterior si el muro es de fachada. Tabiques y muros sin cámara se cortan rectos.
- Ventanas practicables: giro de cada hoja en planta (línea fina a 90° y arco) hacia el lado de apertura; en las de dos hojas, cada hoja llega al eje del montante.
- Correcciones de dibujo: el vierteaguas ya no se mete bajo el muro cortado (solo sobresale de las jambas por fuera de la fachada) y las líneas de corte se dibujan las últimas, para que marcos y vierteaguas no tapen media mocheta.

**Pendiente / limitaciones conocidas**
- Sin premarco ni vuelta del enlucido interior; sin dintel ni capialzado en planta ni en IFC.
- Las vueltas de mocheta son de dibujo: en IFC el muro sigue siendo un sólido con su conjunto de capas (`IfcMaterialLayerSetUsage`), como lo exportan Revit y ArchiCAD.
- Siguiente bloque del MVP: formato de proyecto propio (`.archisim`).

**Antonio debe probar**
- `cargo run -p archisim-cli -- demo out` y abrir `out/demo.svg` con mucho zoom en cualquier jamba de fachada:
  - ¿La vuelta del ladrillo y el corte del aislamiento son como los dibujarías? ¿Ancho de vuelta = espesor del ladrillo te vale, o prefieres otro (p. ej. medio pie fijo)?
  - ¿La carpintería a 13 cm apoya bien contra la vuelta?
  - Giro de ventanas practicables (salón sur, cocina norte, dormitorio sureste): ¿sentido y mano correctos?

---

## 2026-10-17 · Fase 1, bloque 2 — Puertas y ventanas

**Hecho**
- Tipos de puerta (abatible 1 hoja, abatible 2 hojas, corredera) y de ventana (fija, practicable 1 hoja, practicable 2 hojas, corredera 2 hojas) con hueco de obra, perfil de marco (anchura vista y fondo) y materiales de marco y de hoja o vidrio.
- Puertas y ventanas alojadas en muro: posición del centro sobre la línea de referencia, antepecho desde el nivel, lado de apertura, mano (UNE-EN 12519) y retranqueo de la carpintería desde la cara exterior (o centrada). Se rechazan si se salen del muro, se solapan con otro hueco o el marco no cabe en el espesor. Borrar un muro borra sus huecos; acortarlo dejando un hueco fuera se rechaza; invertirlo los deja en su sitio. Mover una ventana conserva su `GlobalId`.
- Planta: el muro y todas sus capas se interrumpen en los huecos cortados, con mochetas en línea de corte. Puertas con cerco, hoja abierta a 90° y arco; correderas con hoja sobre la cara y flecha. Ventanas con marco, vidrio, montante central (dos hojas), hojas desfasadas (corredera), vierteaguas al exterior y borde del antepecho al interior. La ventana alta por encima del plano de corte (1,10 m) sale discontinua sin cortar el muro.
- IFC4: `IfcOpeningElement` que vacía el muro, `IfcDoor` / `IfcWindow` que lo rellenan con su tipo (`IfcDoorType` / `IfcWindowType`), `IfcMaterialConstituentSet` (marco + hoja o vidrio), geometría 3D sencilla con el vidrio transparente, `Pset_DoorCommon` / `Pset_WindowCommon` (`Reference`, `IsExternal`) y cantidades de ancho, alto y superficie. Los muros añaden `NetSideArea` y `NetVolume`, exactos incluso con huecos junto a una esquina a inglete.
- Vivienda de prueba con 4 puertas y 5 ventanas: entrada de 100×215 en fachada oeste, tres puertas de paso de 80×205, balconera corredera de 240×220, ventanas practicables de 1 y 2 hojas y una ventana fija alta (antepecho 1,60) por encima del plano de corte.
- Validador IFC ampliado: cada hueco vacía un muro y tiene un único relleno; cada puerta y ventana tiene tipo, materiales, Pset, cantidades, geometría 3D y planta; el volumen 3D de cada muro (ya perforado) coincide con su volumen neto. Pasa sin errores con reglas EXPRESS activas.

**Pendiente / limitaciones conocidas**
- Mochetas: el muro se corta recto en todo su espesor; no se dibujan la vuelta de la hoja exterior, el premarco ni el cierre de la cámara.
- Sin dinteles, persianas, capialzados ni huecos sin carpintería (paso libre); sin huecos en forjado.
- Ventanas practicables: en planta no se dibuja el giro de las hojas; en IFC no se exporta todavía la operación de cada hoja (`IfcWindowPanelProperties`).
- Mano de puertas en IFC: `OperationType` sigue la convención IFC (vista desde el lado contrario al de apertura), por eso izquierda y derecha se invierten al exportar. Está razonado pero sin contrastar con Revit/ArchiCAD.
- La posición se comprueba sobre la línea de referencia: un hueco pegado a una esquina a inglete puede invadir el triángulo de la esquina por la cara interior.
- Siguiente bloque del MVP: formato de proyecto propio (`.archisim`).

**Antonio debe probar**
- `cargo run -p archisim-cli -- demo out` y abrir `out/demo.svg` en el navegador (con zoom). Juzgar como planta 1:50:
  - Mochetas, cerco y hoja de la entrada (fachada oeste, abre hacia dentro, bisagras al norte).
  - Puertas de paso: ¿abren hacia donde esperas y con la mano correcta?
  - Ventanas: marco retranqueado 13 cm (detrás del ladrillo perforado), vierteaguas, línea de antepecho interior y montante de la de dos hojas.
  - Balconera corredera (fachada norte, salón) y ventana fija alta discontinua (fachada este).
  - ¿Qué nivel de detalle quieres en mochetas y en el giro de hojas de ventana?
- Abrir `out/demo.ifc` en ArchiCAD y Revit y comprobar:
  - Las puertas y ventanas entran como puertas y ventanas (no objetos genéricos), en su hueco y con el muro perforado en 3D.
  - Tipos con sus nombres («Puerta de entrada 1 hoja 100×215», «Ventana practicable 2 hojas 180×130»…), materiales (madera, aluminio, vidrio) y vidrio transparente.
  - Ancho, alto y antepecho correctos; propiedades `IsExternal` (entrada y ventanas sí, puertas de paso no).
  - Mano de las puertas en las propiedades (`OperationType`): ¿coincide con lo que ves? Si sale al revés, dímelo y se corrige.
  - Cantidades del muro: superficie y volumen netos descontando huecos.

---

## 2026-10-17 · Fase 1, bloque 1 — Forjados

**Hecho**
- Tipos de forjado multicapa (capas de arriba abajo) con función: forjado de planta, solera o cubierta plana.
- Forjado por contorno poligonal (cualquier forma sin cruces), con nivel y desfase de la cara superior. Se rechazan contornos que se cruzan, con menos de tres puntos o sin superficie. Mover el contorno conserva el `GlobalId`. Un tipo en uso no se puede borrar.
- Exportación IFC4: `IfcSlabType` (`FLOOR` / `BASESLAB` / `ROOF`), `IfcSlab` extruido desde la cara inferior, `IfcMaterialLayerSetUsage` en vertical (`AXIS3`, capas de abajo arriba), `Pset_SlabCommon` (`IsExternal`, `LoadBearing`, `Reference`) y `Qto_SlabBaseQuantities` (canto, perímetro, superficie y volumen).
- Planta: los forjados se dibujan según el plano de corte (1,10 m): por debajo, trama de cubrición clara y línea fina; cortados, poché de la capa estructural; por encima, discontinuos.
- Vivienda de prueba: solera de 34,7 cm bajo cota 0 y cubierta plana invertida con grava de 54,8 cm apoyada sobre los muros (cara inferior a +3,00). El nivel «Cubierta» pasa a +3,548 (cara superior de la cubierta). Se genera una planta SVG por nivel (`demo.svg`, `demo-cubierta.svg`).
- Validador IFC ampliado: comprueba tipo, capas, Psets, cantidades, volumen 3D, dirección vertical de capas y orden de abajo arriba en cada forjado. Pasa sin errores.

**Pendiente / limitaciones conocidas**
- Huecos en forjado (escaleras, patinillos) → cuando se haga el hueco genérico (bloque 2).
- Recorte muro–forjado: la solera y la cubierta ocupan toda la huella, también bajo y sobre los muros; no hay intersecciones porque los muros acaban justo en la cara del forjado, pero no hay prioridades de intersección → fase 2.
- Forjados inclinados y cubiertas con pendiente → fase 2 (cubiertas).
- Siguiente bloque del MVP: huecos de puertas y ventanas.

**Antonio debe probar**
- Abrir `out/demo.ifc` en ArchiCAD y Revit y comprobar:
  - Solera y cubierta entran como **forjados** (ArchiCAD) / **suelos** y **cubierta o suelo** (Revit), no como objetos genéricos.
  - Tipos «Solera HA 15 con encachado» y «Cubierta plana invertida con grava».
  - En sección: capas en orden, con la baldosa / grava arriba y el encachado / enlucido abajo.
  - La cubierta apoya sobre los muros (cara inferior a +3,00) y la solera queda bajo cota 0 (cara inferior a −0,347).
  - Propiedades `IsExternal` y `LoadBearing`, y cantidades de superficie (108 m²) y volumen.
- Abrir `out/demo.svg` y `out/demo-cubierta.svg` en el navegador y juzgar si la representación de la solera bajo los muros y del forjado de cubierta es la que esperarías en una planta 1:50.

---

## 2026-10-17 · Bloque 0 — Fundación

**Hecho**
- Documento fundacional (`docs/FUNDACIONAL.md`) e instrucciones para Claude (`CLAUDE.md`).
- Workspace Rust con cinco crates: core, geom, ifc, plan, cli.
- Núcleo: niveles, materiales, tipos de muro multicapa, muros, deshacer/rehacer.
- Uniones de muros en esquina (L) a inglete, capa por capa.
- Exportación IFC4: tipos, capas (`IfcMaterialLayerSetUsage`), `Pset_WallCommon`, `Qto_WallBaseQuantities`. Validado con IfcOpenShell (esquema, reglas EXPRESS y volumen de cada muro).
- Planta SVG 1:50 con relleno por material, rayado, zigzag de aislamiento y gruesos de línea.
- Integración continua en GitHub (Windows, macOS, Linux) y validación IFC.

**Pendiente / limitaciones conocidas**
- Encuentros en T a tope (línea de fachada continua) → fase 2.
- Siguiente bloque del MVP: forjados.

**Antonio debe probar**
- Abrir `demo.ifc` en ArchiCAD y Revit: muros reconocidos, tipos, orden de capas (monocapa fuera, yeso dentro), esquinas limpias, propiedades y cantidades.
