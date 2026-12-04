# Biblioteca 2D: láminas de dibujo convertidas en símbolos de planta

## 0. Dentro de ArchiSim

Los 464 dibujos van dentro del programa (`crates/archisim-library/biblioteca2d/biblioteca_2d.txt`, módulo `archisim_library::symbols2d`), sin copiar nada:

- **Galería de objetos → «Simbología 2D»**, con una carpeta por estancia (Oficina y Estudio, Salón y Ocio, Comedor, Cocina, Dormitorio y Vestidor, Baño y Lavandería, Personas, Mascotas y Plantas, Exterior y Terraza, Recibidor y Entrada, Vehículos). Cada dibujo se coloca como un objeto: en planta su dibujo, a su tamaño real y con su máscara; en 3D, su caja (las personas y mascotas, una lámina en el suelo). Sus familias son «Símbolo 2D» (mobiliario, `IfcFurniture`), «Figura 2D» (personas y mascotas, `IfcBuildingElementProxy`) y «Vehículo 2D» (`IfcVehicle`), y se añaden al proyecto al cargar el primero. Si se estira el objeto, su dibujo se estira con él.
- **Cualquier tipo de objeto puede tomar uno de estos dibujos como su planta**: Propiedades → «Símbolo de planta» → «De la Biblioteca 2D…». Se abre el mismo selector de dibujos que el de los DXF, con una pestaña por estancia (abre en la del tipo: un sanitario, en Baño), y se puede elegir uno o varios (que se alternan entre los objetos del tipo). Así una cama de la biblioteca 3D se dibuja en planta con la cama de AD5 y sigue teniendo su modelo 3D.
- Lo lee también el catálogo de la Maqueta.

Los dibujos que van contra la pared tienen la pared en `y` = 0, como las familias de objetos, así que se colocan como los muebles de siempre.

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
#    → además, salida/biblioteca_2d.txt: cópialo a crates/archisim-library/biblioteca2d/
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

55 láminas en 11 estancias, 464 símbolos (piezas y conjuntos) en 54 DXF: ArchiSim toma un DXF de un solo bloque como un dibujo suelto, así que la lámina de una sola pieza (1B, la mesa de reuniones con cuatro personas) va en el DXF de la siguiente de su estancia («Oficina y Estudio - 1B y 1C.dxf»). Los nombres y medidas están en `scripts/biblioteca_2d_nombres.json`; son medidas razonables puestas a ojo sobre cada dibujo, para revisar. Las láminas de origen no se suben al repositorio; la biblioteca sí, dentro del programa (decisión de Antonio del 4/12/2026: los dibujos son suyos y quedan públicos con el código).

Lo que conviene saber:

- Algunas láminas son **vistas frontales**, no plantas (2B, 5B: mueble de TV, armario, mesitas, cómoda). Sus versiones «(Corregida)» sí son plantas. Se han generado las dos, con «(vista frontal)» en el nombre.
- **4A (Fregaderos rehechos)**: el fregadero de dos senos tiene líneas cortadas en la lámina misma; el símbolo las conserva cortadas.
- Las personas de pie (7A, 7B, 1H) están dibujadas en perspectiva desde arriba; su lado mayor (≈ 0,85 m) es el de la figura entera, no el de la huella.

## 4. Lo siguiente

- Usar el `orden` del catálogo para dibujar los objetos de la planta por capas (personas encima de las sillas, platos encima de la mesa).
