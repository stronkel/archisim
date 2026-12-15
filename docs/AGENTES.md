# BIM agéntico: ArchiSim manejado por un asistente

ArchiSim tiene un juego de **herramientas** con nombre que cualquier modelo de lenguaje puede usar para leer y cambiar un proyecto: Claude, ChatGPT o un modelo que corra en tu ordenador. Son las mismas por cualquiera de los tres caminos de abajo, así que lo que sabe hacer un asistente lo sabe hacer cualquiera.

| Herramienta | Qué hace |
|---|---|
| `resumen` | Plantas, cuántos elementos y tipos hay. El asistente empieza por aquí. |
| `tipos` | Tipos de muro (con sus capas), forjado, puerta, ventana u objeto. |
| `elementos` | Muros, forjados, huecos, objetos o locales de una planta, con su id y posición. |
| `crear_muro` | Un muro de un tipo entre dos puntos, por su eje; se une solo en los extremos. |
| `crear_forjado` | Un forjado, solera o cubierta plana por su contorno. |
| `colocar_hueco` | Una puerta o ventana en un muro, por su centro y su antepecho. |
| `colocar_objeto` | Un mueble, sanitario, árbol… en un punto, girado. |
| `crear_local` | Un local en el recinto cerrado por muros que contiene un punto. |
| `mover`, `borrar` | Por id. |
| `comprobar_cte` | La comprobación del Código Técnico entera, en texto. |
| `revisar` | Muros solapados o que no llegan, y lo que no cumple el CTE. |
| `tabla` | Cualquier tabla del proyecto (carpinterías, muros, superficies, materiales por tipo…) en CSV. |
| `mediciones` | Las mediciones por capítulos. |
| `exportar_ifc` | El IFC 4.3 en una ruta. |
| `ver` | La planta (con una rejilla de coordenadas en metros), una sección o alzado, o una axonometría, como imagen: el asistente mira lo que dibuja. |
| `materiales`, `crear_tipo_muro`, `editar_tipo_muro` | Materiales del proyecto; tipos de muro capa a capa, de exterior a interior (los materiales que faltan se crean). |
| `cambiar_tipo` | Cambia el tipo de unos muros, forjados o carpinterías, o de todos los de un tipo. |
| `crear_planta`, `crear_cubierta`, `crear_escalera`, `crear_seccion` | Plantas, cubiertas inclinadas por su contorno y pendientes, escaleras rectas, secciones y alzados. |
| `acotar`, `crear_plano` | Cotas en planta (que siguen a lo que miden) y planos con plantas y secciones a escala. |
| `leer_dxf` | Un plano DXF o DWG: capas, textos y una imagen con rejilla. |
| `calcar_dxf` | El plano como líneas de dibujo bajo una planta. |
| `muros_desde_dxf` | Los muros del plano (parejas de líneas paralelas a un grueso de muro) con el tipo de grueso más parecido, y puertas y ventanas en los cortes. |
| `proponer_distribucion`, `distribuir_vivienda` | Tres distribuciones de una vivienda desde un programa de necesidades (imágenes, sin tocar el proyecto) y la construcción de la elegida: fachada, tabiques, puertas, ventanas, entrada y locales. |

Las medidas van en metros, los puntos como `[x, y]` en planta y los ángulos en grados. Las plantas y los tipos se nombran por su id o por su nombre (o parte de él, o la marca de la carpintería).

Con ellas, las cuatro cosas que pediste:

- **Asistente dentro de ArchiSim**: Colaboración → Asistente…
- **Revisar el proyecto solo**: «Revisa el proyecto y dime qué falla y cómo lo arreglarías».
- **Generar desde un programa de necesidades**: «Dibuja una vivienda de una planta, de 90 m², con salón-cocina, dos dormitorios y un baño, con fachada de doble hoja».
- **Claude u otro asistente manejando ArchiSim desde fuera**: el servidor MCP.

## 1. El asistente dentro de ArchiSim

Colaboración → **Asistente…** abre una conversación. En **Ajustes** eliges quién responde:

- **Claude (Anthropic)**: pide una clave en console.anthropic.com y pégala en «Clave».
- **ChatGPT u otro compatible con OpenAI**: una clave de platform.openai.com; o, para un modelo en tu ordenador (Ollama, LM Studio), la dirección `http://localhost:11434/v1/chat/completions` y el nombre del modelo, sin clave.

Con **Adjuntar…** (o soltando los ficheros sobre la ventana mientras está abierta) le mandas planos en PDF, DXF o DWG e imágenes: los PDF y las imágenes los ve el modelo; los DXF y DWG van por su ruta para que las herramientas los lean («Modela la planta de este DXF»). Las imágenes que mira el asistente con `ver` salen en la conversación.

La clave se guarda solo en las preferencias de este ordenador. Cada cambio que hace el asistente es un paso de Deshacer (Ctrl+Z), y lo que no puede hacer no deja nada a medias. Debajo de cada respuesta se ven las herramientas que ha usado (→ hecho, ✗ falló y por qué).

## 2. Claude Desktop, Claude Code y otros programas con MCP

MCP es el protocolo con el que los asistentes usan herramientas de otros programas. ArchiSim lo sirve sin ventana:

```
ArchiSim --mcp "C:\Proyectos\Aljaraque\aljaraque.archisim"
```

(en Mac, `/Applications/ArchiSim.app/Contents/MacOS/ArchiSim --mcp …`; con la línea de órdenes, `archisim mcp …`). Si el fichero no existe, empieza un proyecto nuevo con la plantilla. Guarda el proyecto después de cada cambio.

**Claude Desktop**: Ajustes → Desarrollador → Editar configuración, y en `claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "archisim": {
      "command": "C:\\Program Files\\ArchiSim\\ArchiSim.exe",
      "args": ["--mcp", "C:\\Proyectos\\Aljaraque\\aljaraque.archisim"]
    }
  }
}
```

Reinicia Claude Desktop y verás las herramientas de ArchiSim en la conversación.

**Claude Code**: `claude mcp add archisim -- "C:\Program Files\ArchiSim\ArchiSim.exe" --mcp proyecto.archisim`.

**Otros**: cualquier programa que admita servidores MCP locales (por la entrada y salida estándar) se configura igual: Codex de OpenAI, Cursor, LM Studio y otros.

Mientras un asistente trabaja con el fichero desde fuera, no lo tengas abierto en ArchiSim a la vez: cuando acabe, ábrelo (o vuelve a abrirlo) para ver lo hecho.

## 3. DWG

ArchiSim lee los DWG de AutoCAD R13 a 2018 por sí mismo, con la biblioteca libre `acadrust` (la misma que usa CADCraft): en el asistente, en Importar DXF o DWG en la vista y en el levantamiento topográfico. Si un DWG es más nuevo o no se deja leer, usa el conversor gratuito ODA File Converter si está instalado.

**ChatGPT** (la aplicación y la web) solo se conecta a servidores MCP publicados en internet, no a programas de tu ordenador. Para usar ChatGPT con ArchiSim, usa el asistente de dentro (apartado 1) con una clave de OpenAI.

## Por dentro

- `crates/archisim-agent`: `tools()` (nombre, descripción y esquema JSON de cada herramienta), `call(model, nombre, argumentos)`, `chat` (las peticiones y respuestas de Anthropic y de OpenAI) y `mcp` (el servidor JSON-RPC por líneas, protocolo 2025-06-18).
- En la app, `app/assistant_ui` (la ventana; las peticiones van en otro hilo y cada herramienta que cambia algo se prueba antes en una copia y luego va en un `transact`).
- `archisim mcp <proyecto>` en la línea de órdenes y `ArchiSim --mcp <proyecto>` en la aplicación.

- `see` (imágenes con `archisim_plan` y `archisim_export::png`, `with_grid`), `more` (tipos, cubiertas, escaleras, secciones, cotas, planos), `trace` (`find_walls`: líneas paralelas agrupadas por dirección, de la pareja más ancha a la más estrecha, unidas a lo largo y llevadas a las esquinas; los cortes de 0,6 a 3 m son huecos) y `layout` (bandas de día y de noche con pasillo). Las imágenes van como `Picture` en `Outcome::images`; en `chat::Attachment` los adjuntos.
- DWG en `archisim_export::dwg` (`native` con `acadrust`, `oda` con el conversor, `read_cad`).

Siguiente vuelta, si Antonio lo ve útil: plantas de varias alturas y casas en L en la distribución, calcar un PDF o una imagen a escala bajo la planta, y un servidor MCP por internet para ChatGPT.
