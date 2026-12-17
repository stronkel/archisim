# Entramados ligeros: steel frame y madera

Antonio pidió el 05/11/2026 una herramienta de steel frame y de madera para las soluciones constructivas que está desarrollando el estudio: levantar fácilmente y que saque solo el despiece correcto. Decidido con él:
- los dos sistemas a la vez;
- muros, forjados y cubierta en la primera versión;
- el despiece con lista de corte, paneles prefabricados, y Excel y BC3;
- perfiles genéricos, sin catálogo de fabricante.

El mismo día pidió que ArchiSim haga también lo de Tricalc LSF y que el programa publicado no lleve marcas de otras empresas (el estudio trabaja con perfiles de SFSystem, sin estar asociado). Decidido: un predimensionado mientras se dibuja, la salida hacia los programas de cálculo y los catálogos de fabricante como ficheros propios del estudio (§3 ter).

## 1. Cómo se usa

- **El entramado es del tipo.** En Tipos y materiales, cada tipo de muro y de forjado tiene un grupo «Entramado ligero». Las cubiertas usan tipos de forjado.
  - Se activa con un interruptor y se elige:
    - **sistema**: steel frame (acero galvanizado) o madera C24;
    - **perfil de los montantes**, viguetas o cabios;
    - **perfil de los canales**, durmientes o zunchos;
    - **separación**: 300, 400, 488, 600 o 625 mm;
    - **travesaños** a media altura (sí o no);
    - **tablero** de arriostramiento: OSB de 12 o 15 mm, fenólico de 18, yeso o placa de cemento.
  - Al activarlo se proponen los perfiles que caben en la capa de estructura del tipo. Si el perfil tiene más canto que la capa, se avisa.
  - En las listas de perfiles salen los genéricos y, detrás, los de los catálogos del estudio (§3 ter).
- **Se dibuja como siempre.** Los muros, forjados y cubiertas de ese tipo se dibujan con las herramientas de siempre. El entramado sale solo y sigue a cada cambio: mover un muro, abrir una ventana, cambiar la altura.
- **En 3D**, con «Entramado a la vista» (barra de abajo, solo si el proyecto tiene entramados): los elementos con entramado se ven por su esqueleto en lugar de sus capas.
- **El despiece**, en Archivo → Exportar:
  - **Despiece de entramados (PDF)**, en hojas A3:
    - la lista de corte por perfil, pieza y longitud;
    - los totales, con las barras y tableros que hay que comprar y las fijaciones;
    - cada panel de muro dibujado en alzado a 1:50, y cada cajón de forjado y de cubierta visto desde arriba, con su marca, medidas, número de piezas y peso.
  - **Despiece de entramados (Excel)**, con cuatro hojas: lista de corte, totales y compra, paneles y cajones, y cada pieza con sus coordenadas.
  - **Mediciones y presupuesto (BC3)**: el capítulo 15, «Entramados ligeros».
    - Una partida por perfil: kg de acero o m³ de madera, con una línea por pieza.
    - Una partida por tablero, en m².
    - Las claves son `entramado:<perfil>` y `tablero:<nombre>`, y a ellas se les asignan los precios del banco.
  - **Ejes del entramado (DXF 3D)**: cada pieza como una línea 3D por su eje, en metros, con una capa por perfil y papel («C 100×40×10×1 - MONTANTE»), para llevarlo a un programa de cálculo de estructuras.
- **El predimensionado**, en Colaboración → Comprobación CTE, apartado «Entramado ligero (predimensionado)» (también `archisim cte <proyecto>`): §3 ter.

## 2. Qué se coloca

**Muros** (rectos y curvos):
- **Paneles prefabricados**: el muro se parte en paneles de 6 m como mucho (lo que cabe en un camión), lo más iguales posible. Cada corte se hace en un montante que no esté junto a un hueco. Cada panel lleva su marca: «M3-2» es el segundo panel del tercer muro con entramado.
- **Canales**: un canal inferior y uno superior por panel. En madera, además, una carrera de atado de todo el muro encima, que cubre las juntas.
- **Montantes**: a la separación elegida, medida desde el inicio del muro. Se ponen dos en cada extremo del muro y uno en cada borde de panel.
- **En cada puerta y ventana**:
  - un montante de refuerzo de toda la altura a cada lado;
  - un montante de apoyo del dintel;
  - un dintel de dos piezas de canto, una en cada cara, en cajón; su canto crece con la luz (una octava parte de la luz en madera, una décima en acero), hasta lo que cabe bajo la carrera;
  - un canal de antepecho bajo las ventanas;
  - montantes cortos a la separación encima del dintel y debajo del antepecho.
- **Travesaños** a media altura entre montantes, salvo donde hay un hueco.
- **Encuentros**:
  - en una T, el muro que llega se para en el entramado del otro;
  - en una L, el muro más antiguo pasa hasta la cara exterior del otro y el otro se para en él.
- **Hastiales y muros con perfil**: los montantes llegan hasta la cubierta a la que se recorta el muro, o hasta el borde de su perfil en alzado; la carrera superior se parte donde cambia la pendiente (en la cumbrera).
- **Muros curvos**: los montantes van por el arco a la separación y los canales se cortan en cuerdas de montante a montante.
- El entramado va centrado en la capa de estructura del tipo (o en la más gruesa, si ninguna es de estructura).

**Cómo se montan los montantes** (steel frame, fase 1; en Tipos y materiales, el mismo grupo «Entramado ligero» de los tipos de muro):
- **Canales**: C en canal U (lo de siempre) o C en canal C, en la que el canal es el mismo perfil que los montantes con la pestaña cortada donde entra cada uno (una sola bobina en la perfiladora). Solo en acero.
- **Montantes**: sencillos, o dobles espalda con espalda (alma con alma, abriendo hacia fuera) en los muros más cargados.
- **Extremos del muro**: uno, dos (lo de antes) o tres montantes, o un cajón de dos C cerradas pestaña con pestaña.
- **Encuentros en T**: en el muro al que llega otro de frente, un montante en el centro del otro muro, uno a cada lado (para atornillar su canal y las placas de las dos caras), un cajón o los tres. Los montantes normales que caerían encima se quitan; no se ponen dentro de un hueco.
- **Volteados**: los montantes abren hacia el final del muro en lugar de hacia el inicio. Las jambas y los montantes de apoyo de los huecos abren siempre hacia fuera del hueco.
- **En la rejilla del proyecto**: los montantes se replantean cada separación desde el origen del proyecto, no desde el inicio de cada muro, y quedan uno encima de otro entre plantas y en línea a lo largo de varios muros (muros rectos).

**Arriostramiento y huecos** (steel frame, fase 2; mismo grupo):
- **Filas de travesaños**: de una a cuatro, repartidas a la misma distancia entre el canal de abajo y la altura libre más baja del panel.
- **Bloqueo**: travesaños en línea; alternos (uno sí y otro no, más altos, para atornillarlos de frente); fleje de 50 mm por las dos caras, cortado en los huecos; o travesaños y fleje.
- **Arriostramiento**: cruz de San Andrés de fleje de 60 mm por una cara o por las dos, de esquina a esquina de cada panel sin huecos, con una cartela de 200 mm en cada extremo.
- **Dintel**: cajón de dos C (lo de antes), dos C espalda con espalda, o celosía (dos canales con montantes y diagonales alternas) para las luces grandes.
- **Arriostramiento**: sin cruces (lo arriostran los tableros), cruces de San Andrés de fleje por una o las dos caras, celosía (una diagonal en cada hueco entre montantes, de fila a fila) o **diagonales a las esquinas** (0.150, la de por defecto): en cada tramo sin huecos —el extremo del muro o del panel, una jamba, un encuentro en T, donde iría un pilar— una diagonal del perfil de los montantes desde la esquina de arriba hasta el canal de abajo, a unos 55°, entera; los travesaños se paran en ella. Cada muro puede llevar el suyo («Arriostramiento» en sus propiedades).
- **Dibujado cara a cara** (0.150): «Dibujar el entramado cara a cara…» en las propiedades del muro pone todas sus piezas como líneas sobre su alzado visto desde fuera; se borran, mueven, copian o dibujan nuevas con las órdenes de dibujo y, al aceptar, el muro tiene exactamente ese entramado (una línea inclinada es una diagonal, una tumbada un travesaño, o su canal si está en la base o la coronación). «Volver al entramado del tipo» lo quita.
- **Montantes de apoyo** (de 0 a 3) y **de refuerzo** (de 1 a 3) a cada lado de cada hueco.
- **Holgura del hueco**: lo que el hueco del entramado es mayor que la carpintería por cada lado (0 a 20 mm), también bajo los antepechos.

**Lo de cada muro** (steel frame, fase 4; en las propiedades del muro, grupo «Entramado de este muro», solo si su tipo tiene entramado):
- **Montantes añadidos**: de altura completa, en los puntos que se escriban, medidos desde el inicio del muro y separados por «;» (la coma es la de los decimales). No entran en los huecos.
- **Montantes quitados**: el montante del tipo más cercano a cada punto, a menos de 5 cm.
- **Cortes de panel**: juntas en esos puntos (nunca dentro de un hueco); los trozos más largos que el camión se siguen cortando solos.
- **Filas de refuerzo**: travesaños a esas alturas sobre la base del muro, además de las filas del tipo; para colgar muebles de cocina o un lavabo.
- **Cortes en horizontal**: a esas alturas los montantes se parten y el panel de arriba va aparte, con un canal arriba del de abajo y otro abajo del de arriba (salvo en los huecos que pasan por ahí); para muros altos o paneles que suben en dos. Los paneles se numeran seguidos.
- **Piezas sueltas**: un perfil como los montantes, uno como los canales, un fleje de 50 mm o una placa de 200 mm por la cara de fuera, de un punto a otro del alzado (a lo largo del muro y en altura, en metros). «Añadir pieza» pone una placa a 0,90 m; se cambia de clase y de sitio en su fila.
- **Tabla de los muros…**: todos los muros con entramado en una tabla (tipo y planta, largo, paneles, montantes y sus cambios), para escribir en muchos de una vez; el nombre del muro lo elige.
- Al **dividir** un muro, cada parte se queda con lo suyo; al **copiarlo**, **reflejarlo** o **escalarlo**, sus cambios van con él.
- **Copiar a iguales** (y **… en simetría**): a los muros del mismo tipo, largo y alto. **Como el tipo** quita los cambios. Con varios muros elegidos, lo que se escribe va a todos.

**Cerchas y viguetas** (steel frame, fase 3; en el grupo «Entramado ligero» de los tipos de forjado y de cubierta):
- **Cerchas** (cubiertas a dos aguas): par y tirante (lo de antes); pendolón; Howe, con montantes y diagonales que suben hacia la cumbrera; Pratt, con las diagonales al revés; Fink, la W de cuatro diagonales desde los tercios del tirante; Warren, diagonales a un lado y otro sin montantes; y habitable, con dos montantes en los cuartos (las paredes del bajo cubierta) y un puente a 2,5 m como mucho. Los nudos no se separan más de 1,2 m.
- **Viguetas** (forjados): sencillas; en cajón, dos C cerradas pestaña con pestaña; o cerchas de forjado, con un cordón de canal plano arriba y abajo, un montante en cada apoyo y diagonales tan largas como el canto, por las que pasan conductos y tuberías.
- **Pilares y vigas de entramado** (en las propiedades del tipo de pilar o de viga, grupo «Entramado ligero»): el pilar es un montante, dos espalda con espalda, un cajón de dos C o tres; la viga, una pieza, dos C en cajón o una celosía tan alta como su sección, con cordones planos. Con **Tornapuntas**, cada extremo de la viga que llega a un pilar de entramado lleva una diagonal de hasta 60 cm: un pórtico ligero.

**Forjados**:
- **Viguetas** perpendiculares al lado más largo del contorno, a la separación, recortadas por el contorno y los huecos.
- Un **zuncho** por todo el borde y alrededor de los huecos.
- Una fila de **riostras** a media luz.
- **Cajones prefabricados** de 2,4 m de ancho como mucho: en cada junta la vigueta se dobla (una para cada cajón) y los zunchos se cortan. Se marcan «F1-1», «F1-2»…
- Los forjados inclinados también.

**Cubiertas**:
- **Cabios** en la línea de máxima pendiente de cada faldón.
- Un **zuncho de faldón** por sus bordes: alero, testero, cumbrera y limatesas.
- **Cerchas** en las cubiertas a dos aguas: un tirante al pie de cada pareja de cabios.
- Cada faldón en **cajones** como los forjados («C1-1»…).

## 3. El despiece

- **Lista de corte**: por perfil, pieza y longitud al milímetro, con unidades, metros, kg (acero) o m³ (madera).
- **Barras que comprar**: las piezas de cada perfil se colocan, de mayor a menor, en barras comerciales con 3 mm de corte. Las barras miden 6 m en acero y 5,4 m en madera.
- **Tableros**: la superficie de una cara de muros, forjados y faldones, con los huecos descontados, más un 10 % de recortes.
- **Fijaciones** (estimación):
  - tornillos autotaladrantes en acero: 4 por pieza y 20 por m² de tablero;
  - clavos en madera: 4 por pieza y 30 por m² de tablero;
  - anclajes de muro: uno cada 1,2 m y uno en cada extremo.
- **Peso de cada panel y cajón**: el entramado más el tablero, que cuenta a 600 kg/m³.
- **Tableros de los muros**: la cara hasta su coronación real (los hastiales cuentan su triángulo).

## 3 bis. En los planos y en el IFC

- **Planta a 1:25 o más detalle**: los montantes cortados por el plano de corte, cada C o cada pieza de madera en blanco con su contorno.
- **Sección a 1:50 o más detalle**: los montantes, viguetas, cabios y tirantes cortados.
- **IFC**: cada pieza es un `IfcMember` (montantes `STUD`, canales y zunchos `PLATE`, travesaños `STRUT`, cabios `RAFTER`, tirantes `CHORD`, viguetas y dinteles `MEMBER`) con su cuerpo, su material y `ArchiSim_FramePart` (pieza, perfil, longitud y panel), parte de su muro o forjado. Al importar el IFC se quitan: el entramado sale otra vez del tipo.

## 3 ter. Predimensionado y catálogos

**Qué comprueba.** Por cada tipo con entramado, en cada muro, forjado y cubierta de ese tipo, la pieza más cargada:
- **montantes**: compresión con pandeo y, en los muros exteriores, flexión por viento;
- **dinteles**: flexión y flecha con la luz del hueco y lo que baja por el muro;
- **viguetas y cabios**: flexión y flecha (L/300) con su luz libre. Un muro portante debajo cuenta como apoyo intermedio.

Cada línea da el aprovechamiento (1,00 es el límite) y, si no cumple, el perfil más ligero de la lista que cumpliría, o qué hace falta («un apoyo intermedio»). Al pulsar la línea se selecciona el elemento.

**Con qué cargas** (hay que confirmarlas en cada proyecto):
- forjados: 1,5 kN/m² de carga permanente y 2,0 kN/m² de uso (vivienda);
- cubiertas: 1,0 kN/m² de carga permanente y 0,4 kN/m² de nieve;
- muros: 0,5 kN/m² de su cara, y 0,8 kN/m² de viento en los exteriores;
- combinaciones del DB-SE: 1,35 G + 1,5 Q, y con el viento como principal en los exteriores;
- acero S350GD, con los anchos eficaces de las chapas finas (Eurocódigo 3, partes 1-3 y 1-5); madera C24 (Eurocódigo 5).

**Qué no es.** Es un predimensionado para saber, mientras se dibuja, si los perfiles están en su orden. No sustituye al cálculo firmado: no mira las uniones, el arriostramiento de los paneles por sus tableros, las cargas puntuales ni el fuego. Para eso, el DXF de ejes y el IFC van al programa de cálculo.

**El IFC** lleva en cada pieza, además, su perfil: canto, ala, pestaña, espesor y calidad (S350GD o C24).

**Catálogos de fabricante, sin marcas en el programa.** ArchiSim solo trae perfiles genéricos (C y U por medidas, madera C24). Los de un fabricante los pone el estudio en su biblioteca, en la carpeta **«Perfiles de entramado»**, como un fichero de texto (`.csv` o `.txt`) que se puede hacer con Excel. Una línea por perfil, separada por punto y coma:

```
# nombre;material;canto;ala;pestaña;espesor (mm)
C-90-1,0;acero;90;40;12;1,0
U-92-1,0;acero;92;35;0;1,0
Pino 45×145;madera;145;45
```

- El material es `acero` o `madera`; la pestaña es 0 en los U; la madera no lleva pestaña ni espesor.
- Los perfiles con pestaña salen primero en Montantes y los U primero en Canales; todos están en las dos listas.
- El fichero no viaja con el programa: es del estudio, como los símbolos de planta. Un proyecto guarda las medidas de los perfiles que usa, así que se abre igual en otro ordenador aunque no tenga el catálogo.

## 4. Pendiente

- **Steel frame como Sketchframer** (pedido de Antonio del 01/12/2026, rama `bloque/steelframe`; las herramientas, no el código, que viene cifrado). Por fases:
  1. Perfiles y montantes como los fabrica la perfiladora: canales C o U, montantes dobles, extremos, encuentros en T, volteados, rejilla. **Hecha** (0.119).
  2. Arriostramiento y huecos: bloqueos por subdivisiones, continuos o alternos; flejes, cruces de San Andrés y cartelas; dinteles en cajón o en celosía, número de montantes de apoyo y de jamba, holguras. **Hecha** (0.120); los pasatubos y taladros de anclaje van con las operaciones de máquina (fase 5).
  3. Cerchas, vigas y pórticos: cerchas de cubierta y de forjado con varios tipos de diagonal, aleros y cerchas habitables; vigas en cajón; pilares sueltos; pórticos ligeros con riostras y alma aligerada; escaleras de steel frame. **Primera parte hecha** (0.121): cerchas de cubierta (pendolón, Howe, Pratt, Fink, Warren y habitable), vigas en cajón y cerchas de forjado. **Segunda parte hecha** (0.122): pilares y vigas de entramado y pórticos ligeros con tornapuntas. **Escaleras hechas** (0.127): estructura «Steel frame (zancas en C)», con una zanca en C bajo cada lado por tramo recto, un canal bajo cada peldaño y canales cada 40 cm en las mesetas; entran en la lista de corte, la compra y el taller.
  4. Edición fina: «Modificadores» en cada elemento (añadir o quitar un montante, un perfil, un refuerzo, una placa), cortar paneles en vertical u horizontal, extender, recortar y esquina, muro entre dos, copiar propiedades y tabla de edición de muchos elementos. **Primera parte hecha** (0.123): en cada muro, montantes añadidos y quitados, cortes de panel y filas de refuerzo propias; copiar a los muros iguales (también en simetría) y cambiar varios muros a la vez. **Segunda parte hecha** (0.124): cortes en horizontal, piezas sueltas (perfil, canal, fleje y placa), tabla de los muros, y los cambios siguen al muro al dividirlo, copiarlo o reflejarlo. Extender, recortar y esquina ya valen con LIMITE y ESQUINA (el entramado sale del muro); «Muro entre dos» y los cambios al estirar el muro **hechos** (0.127): con dos muros paralelos elegidos, «Muro entre los dos» pone uno en escuadra por la mitad de lo que tienen enfrente; al estirar un muro por un extremo, sus montantes, cortes y piezas se quedan donde estaban en planta (lo que cae fuera del muro acortado se quita). Las piezas sueltas se mueven en el alzado **hecho** (0.128): «Mover en el alzado…» las pone como líneas sobre el muro visto desde fuera, con su entramado y sus huecos en gris; se mueven, estiran, copian o dibujan con las órdenes de dibujo y Aceptar las guarda en un paso.
  5. Operaciones de máquina y fichero de la perfiladora: muescas, embutidos, cortes de pestaña, perforaciones y taladros calculados en cada cruce. El estudio trabaja con perfiles de SFsystem y una perfiladora Pinnacle: cada máquina será un fichero de la biblioteca del estudio («Formatos de máquina»: qué operaciones hace, con qué herramientas y cómo escribe su fichero), sin marcas en el programa. **Hecha de forma general** (0.125): muescas en los travesaños, embutidos en C en canal C, cortes de pestaña, tornillos donde se cruzan, pasatubos a alturas fijas y taladros de anclaje en los canales de abajo; cada formato de máquina es un `.asmaq` de la carpeta «Formatos de máquina» (ejemplo inventado en `docs/ejemplos/perfiladora-ejemplo.asmaq`). Falta el fichero de la Pinnacle: con una muestra de su fichero y su lista de punzones se escribe su `.asmaq` sin tocar el programa.
  6. Planos de taller por panel: alzado, planta, cotas, tabla de piezas e imagen 3D; páginas de montaje por planta; lista de compra con precios. **Hecha** (0.126): Archivo → Exportar → «Planos de taller del entramado…» (`archisim taller-entramado`): una hoja A3 por panel (alzado desde fuera con cada pieza numerada, planta, cotas, tabla de piezas con sus operaciones y vista 3D), una hoja de montaje por planta con el orden de los paneles y la lista de compra con los precios de las partidas de entramado y tableros del presupuesto (también en CSV).
- **Pilares de la estructura dentro del muro** (0.130): el entramado de un muro se para a cada lado de los pilares que lo atraviesan (`pillar_spans`): un panel a cada lado, cerrado como en el extremo del muro; una fachada de steel frame entre pilares sale así en los planos de taller, la compra y la perfiladora.
- **La compra de una obra in situ** (0.130): `archisim compra` saca también lo que no va en cajas (bloque «Obra»), y con `--tipo «…»` la de un tipo de muro solo (la fachada de una oferta). Las placas de las capas de dentro del entramado se paran bajo el forjado o la cubierta que llega al muro (`slab_under_side`: un peto no lleva yeso por dentro), y los enlucidos, revocos y pinturas no se cuentan como placas.
- **Cálculo de celosías** (0.130): las cerchas de cubierta y las viguetas en celosía se calculan como celosías (`archisim_struct::trusses`: cordones continuos, montantes y diagonales articulados, apoyos en los extremos del cordón inferior o del tirante y en los muros y vigas de debajo, cargas de su franja en los nudos del cordón superior); cada pieza a axil con pandeo entre nudos y los cordones también a flexión, y la flecha a L/300. Los cabios de las dos aguas se replantean desde el mismo lado para formar pares. Los pilares y vigas de entramado se comprueban por sus perfiles (`frame_members::framed_checks`).
- **Ficheros para centros de corte de madera**: cuando se sepa qué máquina usa el taller, porque cada una lee su formato.
- **Cálculo completo**: uniones, arriostramiento por tableros, sismo y fuego quedan para el programa de cálculo.
- **El entramado del tipo en el IFC**: se escriben las piezas, pero aún no la definición del entramado en el tipo, así que un IFC importado no recupera el entramado.
- **Dinteles calculados**: el canto sale de una regla de proporción (luz/8 en madera, luz/10 en acero); no es un cálculo estructural.

## 5. Para el programador

- **Modelo**: `archisim-core::model::framing`.
  - `FrameMaterial`, `FrameSection` (`steel`, `timber`, `kg_per_m`), `steel_studs`, `steel_tracks`, `timber_sections`, `Sheathing`, `Framing` (`for_depth`).
  - En `Model`: `framings`, `type_framing`, `set_type_framing`, `frame_layer`, `frame_member_material`.
  - Los materiales de las piezas, con `archisim_library::frame_material`.
  - Formato versión 80: `framings` (`FramingOf`).
  - Cómo se montan los montantes: `Framing::layout` (`FrameLayout`: `TrackFamily`, `StudMode`, `PostKind` para `ends` y `tees`, `flipped`, `on_grid`; y de la fase 2 `rows` con `block_rows`, `BlockKind`, `Bracing`, `HeaderKind`, `jacks`, `kings`, `gap`; y de la fase 3 `truss` con `TrussKind` y `joists` con `JoistKind`, y `knees`; los tipos de pilar y viga también pueden tener entramado, `framable`) y `Framing::track_section` (en C en canal C, el canal es el montante); `FrameSection::plate` y `is_flat` para flejes y cartelas. Formato versión 127 (`LayoutOf`). Lo de cada muro: `FrameEdits` (`added`, `removed`, `cuts`, `rows`, `splits` y `pieces` con `LoosePiece`/`LooseKind`; `transformed`, `part`, que usan `xform::transform` y `split_wall`) en `Model::frame_edits`/`set_frame_edits`/`copy_frame_edits`, aplicado en `wall_members`; formato versiones 128 y 129 (`FrameEditsOf`, `LoosePieceOf`); los paneles sobre un corte en horizontal van desde `SPLIT_PANELS`; en la app `framing_ui::wall_frame_group` en las propiedades del muro y `frame_table_dialog` (`ArchiSimApp::frame_table`).
- **Piezas**: `archisim-geom::framing`.
  - Las piezas: `Member` con su `Role`, `open` (hacia dónde abre la C) y `along` (dónde va a lo largo del muro), y `wall_members` (los postes con `post_studs`, `tee_studs` y `tees_into`) (sobre `WallLine`: recto o curvo, `top_at` con el perfil y los planos de `Model::wall_trim_planes`; `header_section`), `slab_members`, `roof_members` (con los tirantes `Role::Tie`), `all_members`.
  - Paneles, cajones y lista de corte: `wall_panels`, `panel_elevation`, `deck_panels` (`Cassette`, `CASSETTE_MAX`, `plan`, `size`), `cut_list` (`CutLine`, `SectionTotal`, `BoardTotal`).
  - Cortes: `member_cut` (las chapas de una pieza en un plano), que usan la planta (`draw_layers`, clase `frame-cut`) y la sección (`section::frame_detail`).
  - IFC: `archisim-ifc::framing` (`write_frame_members`; el importador quita `ArchiSim_FramePart`).
  - Sólidos: `member_triangles` (C y U de chapa, chapa plana de flejes y cartelas, o madera maciza; papeles `Strap`, `Brace`, `Gusset`, `HeaderWeb`, y de las cerchas `Web`, `Collar` y `Chord`: `truss_webs` y `floor_truss`; de pilares y vigas `Post`, `BeamMember` y `Knee`: `column_members` y `beam_members`) y `frame_solids`.
  - En 3D, con `with_frames_shown`: `model_solids` quita los elementos con entramado (`is_framed`) y pone sus piezas.
- **Máquina**: `archisim_geom::factory` (`Operation` con `Notch`, `Swage`, `Service`, `Anchor`; `MachineFormat` con `open`, `parse`, `tool_for`, `code`, `missing_tools`, `write`; `wall_pieces` por panel de los muros de acero, `box_pieces_for`); en la app `schedule_ui::export_machine_files` (`MACHINE_FOLDER`), en la línea de órdenes `archisim perfiladora`.
- **Piezas en el alzado**: `SketchTarget::FramePieces` (`Sketch::pieces`/`new_kind`, `is_loose`, `sketch::loose_pieces` reparte las clases por cercanía), referencias con `sketch_ui::frame_references`.
- **Escaleras y muro entre dos**: `StairStructure::LightFrame` (formato 130) con `framing::stair_members` (`Role::Stringer`, `Role::Tread`, `LANDING_TRACKS`), dibujadas por `stairs::stair_parts` (`StairPartKind::Frame`; `frame_solids` no las repite); `Model::wall_between`; `Model::stretch_wall` reparte `FrameEdits` con `part`.
- **Taller**: `archisim-plan::frame_shop` (`panel_sheets`, `assembly_sheets` con `assembly_order`, `purchase_list` → `FramePurchase` con el precio de `Model::price_of`, `purchase_csv`, `purchase_sheet`, `shop_pages`); en la app `schedule_ui::export_frame_shop`.
- **Papel**: `archisim-plan::framing::breakdown_pages` (hojas A3) y `breakdown_svg` (una hoja larga).
- **Excel**: `archisim-export::xlsx` (`workbook`, `Sheet`, `Cell`; un zip sin comprimir) y `framing_workbook`.
- **Mediciones**: capítulo 15 en `archisim-plan::schedules::framing`.
- **Predimensionado**: `archisim-cte::framing` (`check`, `resistance`, `wall_loads`, `clear_span`; sección `Section::Framing`, sujetos `Subject::Wall`/`Floor`/`Roof`).
- **Catálogos**: `archisim_core::parse_section_catalogue`; en la app `framing_ui::library_sections` (carpeta `FOLDER`, leída cada 5 s) y `sections_for`.
- **DXF de ejes**: `archisim-export::framing_dxf` (R12, LINE en 3D); en la app `export_framing_dxf`.
- **App**:
  - `app/framing_ui::framing_group` en `types_ui`, con `Action::TypeFraming`;
  - `View3dState::frames` con el chip de la barra de abajo;
  - `Document::Framing` y `export_framing_xlsx`.
- **Ejemplo**: `archisim entramado out/` (con un tabique portante por casa; escribe también `entramado-ejes.dxf`). Para fotos: `ARCHISIM_VISTAS_ENTRAMADO=1` en `project_pictures`.
