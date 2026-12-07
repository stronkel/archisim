# Interfaz centrada en el dibujo

Propuesta trabajada con Antonio el 5 de diciembre de 2026 y dibujada en el lienzo «ArchiSim — propuesta de interfaz centrada en el dibujo» (página **Definitiva**; la página «Cómo se llegó» guarda las vueltas anteriores). Sustituye la disposición de `docs/INTERFAZ.md` §2, §12 y §13 (cinta, fichas, navegador y propiedades fijos) cuando se haga; lo demás de ese documento —disciplinas, disciplina de cada elemento, atenuación, módulos, equipo— sigue valiendo.

Idea: **el dibujo en el centro, tres piezas alrededor y cada cosa en un solo sitio**. Más limpio que Revit y ArchiCAD, sin perder ninguna orden.

---

## 1. Las tres piezas

| Pieza | Dónde | Qué lleva |
|---|---|---|
| **Barra de arriba** | Una sola fila, de lado a lado | Logo (abre Archivo) · nombre del proyecto · **Deshacer y Rehacer** · la planta con sus flechas y su cota · la escala · **Aspecto** · las pestañas de las vistas abiertas y «+» · buscador (Ctrl K) · campana de avisos · modo (Técnica / Maqueta) · **Entregar** |
| **Carril** | Borde izquierdo, estrecho | Las disciplinas (en la Maqueta, las estancias) y, abajo, Vistas, Recursos y Capas, que se abren como panel junto al carril |
| **Barra de herramientas** | Abajo, centrada en el hueco libre | Elegir y Modificar · las herramientas de la disciplina · Pintar, Cota y Más. Encima, cuando hace falta, un **piso** con las opciones |

Nada más flota sobre el dibujo, salvo lo que se abre un momento (una bandeja, un menú, el buscador) o el **inspector**.

## 2. Dónde va cada cosa

- **Antes de dibujar, o con una orden en marcha:** el piso de la barra (tipo, medidas, ubicación, forzados).
- **Lo que se hace con lo elegido:** la barra de abajo. Lo propio del elemento va en el piso (Editar perfil, Cambiar mano…); lo común, en Modificar.
- **Los datos de lo elegido:** el inspector.
- **Dónde estoy (vista, planta, escala):** la barra de arriba.

Ningún dato aparece en dos sitios.

## 3. Las reglas

1. **La barra de abajo no salta.** Elegir algo nunca quita ni mueve herramientas: solo añade el piso con lo propio del elemento y pone en azul, sobre Modificar, cuántas órdenes valen para lo elegido. Cada herramienta está siempre en el mismo sitio.
2. **Grupos con bandeja.** Modificar, Fontanería, Electricidad… abren encima una bandeja con dibujo y nombre. La última orden usada ocupa el sitio del grupo, así que la siguiente vez está a un clic.
3. **Modificar: la orden primero o la selección primero.** Las dos valen. Con nada elegido, Modificar → Esquina y clic en dos muros, otra vez y otra, hasta Esc. Con algo elegido, la orden actúa sobre ello. **Intro repite la última orden.** Todas guardan su atajo (D, CP, GI, ESQ, RR, AL…) y se encuentran con Ctrl K.
4. **Esc, de lo más cercano a lo más lejano:** primero cierra lo abierto (bandeja, menú, buscador, panel suelto), luego termina la orden y luego quita la selección. En el modo boceto, si hay algo dibujado, pregunta antes de tirarlo.
5. **Forzados con cualquier orden que pida puntos.** Extremos, Medios y Rastreo van en el piso con Muro, pero también con Mover, Copiar, Girar, Esquina, Recortar…
6. **Deshacer y Rehacer fijos arriba**, junto al nombre del proyecto. Mantener pulsado Deshacer enseña el historial.
7. **Vistas en pestañas.** «+» y Ctrl K abren cualquier vista: plantas, secciones, 3D, planos o tablas. La planta se cambia con las flechas junto a su nombre o con RePág y AvPág. Para tener **dos vistas en una pestaña**, arrastra una pestaña al borde del dibujo, pulsa Ctrl + Intro en el buscador o usa «Abrir al lado» con el clic derecho.
8. **Aspecto, en un solo sitio.** Estilo · Qué se ve (visible, atenuado, oculto, por categoría y por disciplina) · Escala y corte · Luz. Al pie se dice si el cambio va al estilo (y a cuántas vistas) o solo a esta vista. Las plumillas y tramas van en «Editar el estilo a fondo».
9. **Documentos y tipos son pestañas** a página completa, con su propia barra abajo: Mediciones, Presupuesto, Comprobación del CTE, los cálculos y el editor de tipos. Se pueden partir junto a una planta.
10. **Inspector suelto o fijado.** Suelto, sale junto a lo elegido y se va al soltarlo. Fijado con la chincheta, es un panel de arriba abajo, y el dibujo y la barra se recolocan en lo que queda. Con varios elegidos enseña lo común y «varía» donde no coincide.
11. **Archivo, Entregar y avisos.** El logo abre Archivo. Entregar reúne toda salida: PDF, DWG, IFC, BC3, imagen y modelo 3D. La campana reúne los avisos (CTE, muros solapados, equipo, actualizaciones).
12. **Pantallas pequeñas y tema oscuro.** Por debajo de ~1.400 px de ancho, la barra pasa a iconos (el nombre sale al pasar el ratón), junta herramientas en grupos y las pestañas se pliegan. En oscuro, las piezas son oscuras y el papel sigue blanco.
13. **La Maqueta usa las mismas piezas.** El carril lleva las estancias y la barra, el catálogo (Muebles, Puertas, Ventanas, Suelos, Pintura, Luces, Exterior), con la bandeja de piezas encima.

## 4. Herramientas de cada disciplina en la barra

Las de hoy, sin quitar ninguna. Las marcadas con ▸ son grupos con bandeja.

| Disciplina | Barra de abajo (entre Modificar y Pintar · Cota · Más) |
|---|---|
| Concepto | Volumen · Masa · Arista · Empujar · Equidistancia · Dividir · Convertir |
| Arquitectura | Muro · Puerta · Ventana · Forjado · Cubierta · Escalera · Local · Objeto · ▸ Más elementos (Abertura, Techo, Barandilla, Muro cortina) |
| Estructura | Pilar · Viga · Forjado · Muro de carga · Cimentación · Armado · Ejes · Caja · Abertura |
| Instalaciones | Tubería · Conducto · ▸ Fontanería · ▸ Saneamiento · ▸ Electricidad (Aparato, Iluminación, Mecanismo, Cuadro, Montante) · ▸ Ventilación · ▸ Clima · Incendios · Placas solares |
| Urbanismo | Terreno · Parcela · Calle · ▸ Territorio · Redes · Entorno · Piscina · Vegetación · Mobiliario · Pincel · Forma |
| Documentación | Sección · Alzado · Etiqueta · Plano · Tabla · Vista de dibujo · ▸ Dibujo 2D (línea, polilínea, arco, relleno, texto) |
| Presentación | Cámara · Sol · Estilo · Render · Imagen · Pegatina · Recorrido |
| Análisis | CTE · Mediciones · Presupuesto · Superficies (se abren como pestañas) |
| Coordinación | Vincular · Módulo · Versiones · Interferencias · Incidencias · Requisitos · Equipo · Publicar |

**El grupo Modificar** (bandeja en tres bloques): *Transformar* — Mover, Copiar, Girar, Reflejar, Escala, Matriz, Copiar en fila · *Ajustar* — Alinear, Alinear caras, Desfase, Recortar, Alargar, Partir, Unir, Esquina, Hasta límite, Varios al límite · *Borrar*.

**Al clic derecho y en Ctrl K**: Igualar propiedades, Crear similar, Ocultar, Aislar, Mostrar todo, Cortar, Copiar y Pegar. Cuando hay elementos ocultos, sale junto a la vista un aviso fijo «N ocultos».

La tabla completa, orden por orden, está en el tablero 22 del lienzo.

## 5. Plan por fases (bloques ID1–ID8)

Cada fase se publica sola y deja el programa usable. Mientras dure el cambio, **Vista → «Interfaz clásica»** devuelve la disposición de ahora (cinta, fichas, navegador y propiedades), así que el trabajo del estudio no se para.

| Fase | Qué | Qué se toca | Tamaño |
|---|---|---|---|
| **ID1** ✅ 0.137 | Barra de arriba única: proyecto, Deshacer y Rehacer con historial, planta con flechas, escala, Aspecto (de momento, lo que había en la barra inferior), pestañas, buscador (Ctrl K), modo y Entregar. La campana pasa a ID7, con los avisos | `drawing_frame`, `tabs` | M |
| **ID2** ✅ 0.137 | Barra de herramientas abajo, con el piso y el grupo Modificar con bandeja; la regla de Esc; forzados en el piso con cualquier orden de puntos; Intro repite. Sustituye a la cinta y a la barra de opciones | `dock` (sobre `context_bar`, `ribbon`, `bottom_segments`, `toolbox`) | L |
| **ID3** ✅ 0.138 | Carril de disciplinas con Vistas, Recursos y Capas en panel; desaparecen las fichas y el navegador fijo | `inspector` (`RailPanel`, `rail_buttons`, `rail_panel_ui`, sobre las partes de `navigator`) | M |
| **ID4** ✅ 0.138 | Inspector suelto y fijado, también con varios elegidos (en lugar del panel de Propiedades fijo) | `inspector` (`inspector`, `loose_inspector_spot`, `Prefs::inspector_pinned`), `properties::many_properties` | M |
| **ID5** ✅ 0.139 | Vistas: dos vistas en una pestaña y colocar vistas en el plano desde la barra (el cambiador de vistas es el «+» de las pestañas y Vistas del carril) | `split_view`, `dock` (`Tray::Views`) | L |
| **ID6** ✅ | Aspecto en un solo panel: estilos de presentación, Representación (VG), atenuación por disciplina y aspecto del 3D | `presentation_ui`, `views_ui`, `view_cube`, `discipline_ui` | M |
| **ID7** | Documentos y tipos como pestañas, Archivo en el logo, Entregar completo y avisos en la campana | `schedule_ui`, `types_ui`, `cte_ui`, los `*_ui` de cálculo, `chrome` | L |
| **ID8** | Maqueta con las mismas piezas, versión compacta de portátil, tema oscuro repasado; misiones de iniciación (`docs/INICIACION.md`) y atajos apuntando a los sitios nuevos; se quita la interfaz clásica | `maquette_ui`, `theme`, `missions_ui`, `revit_keys` | M |

**Cómo está hecho (ID1 e ID2).** `app/drawing_frame.rs` (la ventana: el dibujo entero debajo, las piezas como áreas encima, `free_area` para encuadrar; barra de arriba `drawing_top_bar`, teclas `drawing_keys` —Esc cierra primero lo abierto, RePág y AvPág, Ctrl K—, `show_level_here`/`step_level` cambian de planta en la misma pestaña, historial de Deshacer con `Editor::undo_history`) y `app/dock.rs` (`DockState`, `Tray`; la fila `dock_row_ui` de alto fijo y el piso `dock_tier_ui` como pieza aparte encima, para que la fila no se mueva; el piso son los grupos `contextual` de `ribbon_panels`, los forzados con `asks_for_points` y la `options_bar`; la bandeja de Modificar son los grupos fijos de la cinta, con las órdenes que eligen sus elementos activas sin selección, `modify_tray_panels`). `Prefs::interface_classic` (`interfaz_clasica`) devuelve la de antes; las pruebas de siempre la usan y las de `tests::drawing_interface` usan la nueva. **ID5** (`app/split_view.rs`): la vista de al lado es otra pestaña (`Split::tab`) que se dibuja con el estado de su pestaña cambiado un momento (`beside_view`: vista, escala, corte, estilo y planta, y las imágenes propias de la división, `Split::plan`/`section`), con su propio zoom y desplazamiento; un clic la hace activa (`work_beside`, que intercambia también las imágenes). Solo plantas, secciones y alzados (`can_go_beside`); el 3D no, porque hay un solo dibujo 3D. Arrastrar la pestaña al borde, que estaba en el diseño, queda para más adelante: se abre con el botón derecho o Ctrl + clic. En los planos, «Vista» de la barra (`Tray::Views`, `views_tray`, `place_on_sheet_centre`).

**ID3 e ID4** (`app/inspector.rs`): los paneles del carril (`DockState::rail_panel`) no se cierran con Esc, porque se dejan abiertos a propósito mientras se trabaja; el inspector suelto se coloca una vez por selección (`inspector_key`, `inspector_at`) al lado de lo elegido en planta (`selection_on_screen`), o a la derecha en las demás vistas, y se queda donde lo arrastres; cerrado con su X no vuelve hasta que eliges otra cosa (`inspector_closed`).

Las pruebas de la app manejan la ventana con clics simulados: en cada fase se rehacen las que pulsan botones de la cinta o de las fichas, y se añaden las de las reglas (la barra no salta al elegir, el orden de Esc, Intro repite, forzados con Mover).

## 6. Para después

- Llevar un panel fijado a otra ventana, para trabajar con dos monitores.
- «Fijar en la barra» con el clic derecho, para que cada uno tenga sus órdenes a mano.
- Un equivalente táctil de lo que hoy sale al pasar el ratón, para el iPad (`docs/IPAD.md`).

## 7. Decisiones de Antonio (05/12/2026)

- ID1 e ID2 se hacen juntas.
- La interfaz clásica se quita en ID8 si la nueva gusta, funciona y se ve que va mejor.
- Los nombres de los grupos de Instalaciones y Urbanismo de la tabla del §4 valen.

### ID6 hecho (v0.140)

«Aspecto» en la barra de arriba abre un panel bajo el botón (`app/aspect_ui.rs`) con cuatro bloques: **Estilo** (plantilla, presentación y disciplina de la vista; en una sección, su estilo y plantilla), **Qué se ve** (disciplinas a la vista, atenuar, y cada categoría Visible, Atenuado u Oculto —atenuado es el medio tono de Visibilidad y gráficos—), **Escala y corte** (escala, plano de corte y detalle; lo que fija la plantilla sale fijo con su nombre) y **Luz** (sol y sombras, tema). En 3D lleva proyección, caja de sección, muros recortados y navegación. Al pie dice adónde va el cambio: «Va a la plantilla «…»: cambia N vistas», con «Solo esta vista» para dejar de seguirla, o «Cambia solo esta vista»; y «Editar a fondo…» abre Visibilidad y gráficos (plumillas, colores, tramas, capas). Esc lo cierra. Los avisos de abajo suben por encima de la barra de herramientas.

