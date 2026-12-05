# Biblioteca 2D: láminas de dibujo convertidas en símbolos de planta

## 0. Dentro de ArchiSim

Los 464 dibujos van dentro del programa (`crates/archisim-symbols/data/biblioteca_2d.txt`, leídos por el crate `archisim-symbols`, sin dependencias), sin copiar nada:

- **Son la planta de los muebles de ArchiSim** (v0.134). Cada tipo del catálogo que tiene un dibujo equivalente (camas, sofás, butacas, sillas, mesitas, cómodas, armarios, aparadores, sanitarios, lavadora, isla de cocina, sillas de oficina, escritorios, personas, coches, bicicletas, plantas de interior, tumbonas, sombrillas…) se dibuja en planta con el de AD5 en vez del de la familia, y su 3D sigue siendo el suyo. La tabla está en `archisim_library::symbols2d` (`AS_OBJECTS`: dibujo → tipos del catálogo; el primero que nombra un tipo es su dibujo). Los tipos que llevan sillas dibujadas por la familia (comedores, mesas redondas con sillas) siguen con el suyo.
- **Se estiran sin deformarse**: cada dibujo sabe por dónde se alarga, una franja a lo ancho y otra a lo largo por donde menos líneas cruzan (entre los brazos y el asiento de un sofá, entre las almohadas y el edredón de una cama). Al estirar el objeto en la Maqueta o cambiar su ancho, los extremos guardan su tamaño y lo del medio se alarga o se acorta; si se encoge a menos de una quinta parte, se escala entero. Los dibujos cuyo tamaño no se parece al del objeto (una persona caminando sobre la caja de una persona de pie) se dibujan a su tamaño, centrados.
- **Se giran solos**: las sillas y butacas con el respaldo abajo, las personas mirando hacia delante, como las familias; y si el lado largo del dibujo va de través respecto al del objeto (un coche), se gira un cuarto.
- **Se puede elegir otro**: Propiedades → «Símbolo de planta» → «De la Biblioteca 2D…» abre primero la pestaña «Para este objeto», con los dibujos de los objetos de su familia (todas las camas para una cama, todos los inodoros para un inodoro), y después una por estancia. «Quitar» vuelve al dibujo de la familia.
- **Galería de objetos → «Simbología 2D»**, con una carpeta por estancia. Un dibujo que es un mueble de ArchiSim se coloca como ese mueble (una «Cama doble» de la Simbología es una cama en 3D, con la medida del dibujo si la familia la admite; la mesa de comedor, sin sillas). Los demás (vajilla, utensilios, objetos sueltos, conjuntos) se colocan con las familias «Símbolo 2D» (mobiliario, `IfcFurniture`), «Figura 2D» (personas y mascotas, `IfcBuildingElementProxy`) y «Vehículo 2D» (`IfcVehicle`): en 3D, su caja.
- **En el fichero `.archisim` van por su código** (`"library": "5A-01@1"`: dibujo y cuartos de vuelta), no por sus líneas: se rehacen al abrirlo (formato versión 132). Un proyecto nuevo pesa lo mismo que antes.
- En las plantas de presentación llevan la sombra de los muebles, como los dibujos de las familias.

Antonio tiene una biblioteca de dibujos en planta (mobiliario, personas, objetos de la vida diaria, plantas, mascotas, vehículos) hechos como láminas de imagen: varias piezas por lámina, línea negra sobre blanco, ordenadas en carpetas por estancia. `scripts/biblioteca_2d.py` las convierte, sin pasar por Illustrator, en:

- **DXF de la carpeta «Símbolos de planta»** de la biblioteca de ArchiSim: un fichero por lámina, un bloque por pieza, en milímetros y a tamaño real. ArchiSim ya los lee (`archisim_export::symbol::symbols_from_dxf`, v0.63): en las propiedades de un tipo de objeto, «Símbolo de planta» → elegir de la biblioteca. También se abren en AutoCAD como una biblioteca de bloques normal.
- **Un SVG por pieza**, en mm, con el origen en su punto de inserción.
- **`catalogo.json`** con el nombre, la estancia, la capa, las medidas y dónde está cada pieza.
- **Hojas de control** (`control/<lámina>.png`): cada pieza sobre una trama de suelo, para ver que su máscara la tapa.

## 1. Cómo es cada símbolo

- **Máscara**: la silueta exterior de la pieza rellena de blanco, debajo de todo (capa `MASCARA` del DXF, `<g id="mask">` del SVG). Tapa el pavimento, la trama del local o lo que haya debajo; sin ella, el suelo se ve a través de las personas y los muebles.
- **Líneas por su eje**: el script no calca el contorno de cada trazo (eso da manchas rellenas que no se pueden plumillar), sino su eje, como polilíneas. Cada trazo va a una de dos plumillas según lo grueso que estaba dibujado: `CONTORNO` (0,18 mm) y `DETALLE` (0,09 mm). En ArchiSim cada pieza dibuja con la plumilla de su capa.
- **Tamaño real**: cada pieza tiene su lado mayor en mm (fichero de nombres). Las que no lo tienen toman la escala media de su lámina; los conjuntos, la de sus piezas.
- **Punto de inserción**: el centro, salvo las piezas que van contra la pared (camas, sofás, sanitarios, fregaderos, aparadores…), que se giran para que la pared quede arriba y se insertan por el centro de ese lado. ArchiSim centra el símbolo en la caja del tipo de todas formas.
- **Capa de dibujo** del catálogo: `mobiliario` (orden 10), `objetos` (20: vajilla, utensilios, textiles) y `personas` (30: personas y mascotas), para que lo que va encima quede encima.
- **Piezas y conjuntos**: cada lámina da sus piezas sueltas y, además, los conjuntos tal como están dibujados (la mesa puesta, el puesto de ordenador, la cazuela con su cucharón…).

## 2. Cómo se usa

```bash
pip install opencv-python numpy scikit-image ezdxf
# 1. Separar las piezas y numerarlas
python3 scripts/biblioteca_2d.py hojas "<carpeta de láminas>" trabajo/
#    → trabajo/hojas/<lámina>.png (cada pieza numerada) y trabajo/piezas.json
# 2. Nombrar y medir: un JSON como scripts/biblioteca_2d_nombres.json
# 3. Construir la biblioteca
python3 scripts/biblioteca_2d.py construir "<carpeta de láminas>" nombres.json salida/
#    → además, salida/biblioteca_2d.txt: cópialo a crates/archisim-symbols/data/
# 4. Rehacer el fregadero de dos senos (la lámina tenía líneas grises que se perdían)
python3 scripts/biblioteca_2d_fregadero.py crates/archisim-symbols/data/biblioteca_2d.txt
```

La carpeta de láminas tiene una subcarpeta por estancia («3. Comedor», «7. Personas»…) con las láminas dentro («3C. Vajilla, comida compartida y sobremesa.jpg»). El código de cada lámina sale de su nombre: «3C», y las versiones entre paréntesis con sus iniciales: «3C (Ampliación 1)» → `3C-A1`, «2B (Corregida)» → `2B-C`. Cada pieza es `<lámina>-<nn>` en orden de lectura y cada conjunto `<lámina>-C<n>`.

El fichero de nombres, por pieza:

```json
"5A-01": {"nombre": "Cama doble", "mm": 2100, "pared": "arriba"},
"1D-02": {"nombre": "Persona escribiendo en silla de oficina", "mm": 820, "unir": ["03", "04"]},
"1D-C1": {"fuera": true}
```

- `mm`: lado mayor real.
- `pared`: lado de la pieza que va contra la pared en la lámina (`arriba`, `abajo`, `izquierda`, `derecha`).
- `capa`: `mobiliario`, `objetos` o `personas`; si falta, la de la lámina según su título.
- `unir`: piezas que la separación partió y son de esta (un bolígrafo suelto en la mano de una persona, un fregadero con líneas cortadas).
- `fuera`: no se escribe (restos); sigue entrando en los conjuntos.

Los rótulos «(1)», «(2)»… de las láminas se borran solos.

Para comprobar que ArchiSim lee la carpeta generada y ver los símbolos en una planta sobre un pavimento rayado:

```bash
cargo run --release -p archisim-export --example biblioteca_2d -- "salida/Símbolos de planta" prueba.svg
```

Dice cuántos símbolos lee de cada DXF, cuántos llevan máscara y su lado mayor en metros.

## 3. La biblioteca de AD5 (4/12/2026)

55 láminas en 11 estancias, 464 símbolos (piezas y conjuntos) en 54 DXF (ampliada el 5/12/2026 con 38 láminas más en 9 estancias, de Árboles a Garaje y taller: 93 láminas, 888 símbolos en 92 DXF): ArchiSim toma un DXF de un solo bloque como un dibujo suelto, así que la lámina de una sola pieza (1B, la mesa de reuniones con cuatro personas) va en el DXF de la siguiente de su estancia («Oficina y Estudio - 1B y 1C.dxf»). Los nombres y medidas están en `scripts/biblioteca_2d_nombres.json`; son medidas razonables puestas a ojo sobre cada dibujo, para revisar. Las láminas de origen no se suben al repositorio; la biblioteca sí, dentro del programa (decisión de Antonio del 4/12/2026: los dibujos son suyos y quedan públicos con el código).

Lo que conviene saber:

- **Láminas 12 a 20** (5/12/2026): árboles, naturaleza, urbano, hostelería, comercio, deporte, cultura y música, infantil y taller. Sus dibujos pasan a ser la planta de los tipos del catálogo que tienen equivalente (árboles, mobiliario urbano, barra y mesas de bar, tienda, gimnasio, pianos, tobogán y columpio; `AS_OBJECTS`). Las láminas 15B y 20B tienen versión «(Corregida)»: se generan las dos. Los nombres están escritos también en `scripts/biblioteca_2d_nombres.py`, de donde sale el JSON. La lámina sin código «Extra de compensación, actores femeninos» entra como 15X.

- Algunas láminas son **vistas frontales**, no plantas (2B, 5B: mueble de TV, armario, mesitas, cómoda). Sus versiones «(Corregida)» sí son plantas. Se han generado las dos, con «(vista frontal)» en el nombre.
- **4A (Fregaderos rehechos)**: el fregadero de dos senos tiene líneas cortadas en la lámina misma; el símbolo las conserva cortadas.
- Las personas de pie (7A, 7B, 1H) están dibujadas en perspectiva desde arriba; su lado mayor (≈ 0,85 m) es el de la figura entera, no el de la huella.

## 4. Lo siguiente

- Usar el `orden` del catálogo para dibujar los objetos de la planta por capas (personas encima de las sillas, platos encima de la mesa).
