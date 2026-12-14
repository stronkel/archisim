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

**ChatGPT** (la aplicación y la web) solo se conecta a servidores MCP publicados en internet, no a programas de tu ordenador. Para usar ChatGPT con ArchiSim, usa el asistente de dentro (apartado 1) con una clave de OpenAI.

## Por dentro

- `crates/archisim-agent`: `tools()` (nombre, descripción y esquema JSON de cada herramienta), `call(model, nombre, argumentos)`, `chat` (las peticiones y respuestas de Anthropic y de OpenAI) y `mcp` (el servidor JSON-RPC por líneas, protocolo 2025-06-18).
- En la app, `app/assistant_ui` (la ventana; las peticiones van en otro hilo y cada herramienta que cambia algo se prueba antes en una copia y luego va en un `transact`).
- `archisim mcp <proyecto>` en la línea de órdenes y `ArchiSim --mcp <proyecto>` en la aplicación.

Siguiente vuelta, si Antonio lo ve útil: más herramientas (cubiertas, escaleras, cambiar tipos y capas, cotas), que el asistente vea una captura de la planta o del 3D, y un servidor MCP por internet para ChatGPT.
