# Nombres y medidas de la Biblioteca 2D (escribe scripts/biblioteca_2d_nombres.json:
#   python3 scripts/biblioteca_2d_nombres.py scripts/biblioteca_2d_nombres.json). Formato compacto:
#   id: (nombre, lado mayor en mm o None, pared o None, capa o None)
#   id: "fuera"
N = {}
F = "fuera"

def lam(cod, filas):
    for k, v in filas.items():
        N[f"{cod}-{k}"] = v

lam("1B", {"01": ("Mesa redonda de reuniones con cuatro personas", 1950, None, "personas")})
lam("1C", {
    "01": ("Portátil abierto", 330, None, None),
    "02": ("Monitor de sobremesa", 540, "arriba", None),
    "03": ("Flexo de brazo articulado", 460, None, None),
    "04": ("Teclado", 440, None, None),
    "05": ("Ratón", 115, None, None),
    "06": ("Tubos y rollos de planos", 750, None, None),
    "07": ("Cuaderno de espiral abierto", 430, None, None),
    "08": ("Gafas", 140, None, None),
    "09": ("Teléfono móvil", 150, None, None),
    "10": ("Taza de café con plato", 160, None, None),
    "11": ("Suculenta en maceta pequeña", 120, None, None),
    "12": F,
    "13": ("Lápiz", 180, None, None),
    "C1": ("Monitor con teclado", None, None, None),
    "C2": ("Planos enrollados con lápiz", None, None, None),
    "C3": ("Cuaderno, gafas y móvil", None, None, None),
})
lam("1D", {
    "01": ("Persona en silla de oficina, manos en la mesa", 800, None, None),
    "02": ("Persona escribiendo en silla de oficina", 820, None, None),
    "02+": ["03", "04"], "C1": F,
    "05": ("Persona en silla de oficina, girada", 800, None, None),
    "06": ("Persona con el móvil en silla de oficina", 780, None, None),
})
lam("1E", {
    "01": ("Mesa de trabajo en L con pasacables", 1600, "arriba", None),
    "03": ("Bench de dos puestos con sillas", 2150, None, None),
    "03+": ["02"], "C1": F,
    "04": ("Mesa con archivador de cajón abierto", 1400, "arriba", None),
    "05": ("Planero de cajones", 1350, "arriba", None),
})
lam("1F", {
    "01": ("Silla de oficina con brazos y cabecero", 800, None, None),
    "02": ("Silla de oficina sin brazos", 760, None, None),
    "03": ("Butaca de confidente", 700, None, None),
    "04": ("Taburete giratorio de dibujo", 650, None, None),
    "05": ("Sillón de confidente tapizado", 800, None, None),
    "06": ("Cajonera con ruedas", 560, None, None),
})
lam("1G", {
    "01": ("Maqueta de urbanización sobre tablero", 800, None, None),
    "02": ("Tapete de corte con regla y cúter", 650, None, None),
    "03": ("Tableta gráfica", 450, None, None),
    "04": ("Lápiz de tableta gráfica", 160, None, None),
    "C1": ("Tableta gráfica con lápiz", None, None, None),
    "05": ("Impresora A3", 600, "arriba", None),
    "06": ("Carpeta de anillas abierta con planos", 640, None, None),
    "07": ("Auriculares", 200, None, None),
    "08": ("Taza de café", 120, None, None),
    "09": ("Calendario de sobremesa", 190, None, None),
})
lam("1H", {
    "01": ("Persona de pie con rollos de planos", 900, None, None),
    "02": ("Persona caminando con café y carpeta", 800, None, None),
    "03": ("Persona de pie con tableta", 600, None, None),
    "04": ("Persona sentada en silla de oficina, señalando", 830, None, None),
})
lam("2A", {
    "01": ("Sofá rinconera en U con chaise longue", 2800, "arriba", None),
    "02": ("Sofá de tres plazas", 2200, "arriba", None),
    "03": ("Butaca envolvente", 850, None, None),
    "04": ("Puf cuadrado", 500, None, None),
    "05": ("Butaca redonda", 1000, None, None),
    "06": ("Mesa auxiliar redonda", 450, None, None),
})
lam("2B", {
    "01": ("Mueble de TV (vista frontal)", 1800, None, None),
    "02": ("Mesas de centro nido orgánicas (perspectiva)", 1200, None, None),
    "03": ("Mesa de centro rectangular", 1200, None, None),
    "04": ("Mesa auxiliar redonda", 500, None, None),
    "C1": ("Mesa de centro con auxiliar", None, None, None),
    "05": ("Alfombra con flecos", 2500, None, None),
})
lam("2B-C", {
    "01": ("Mueble de TV con televisor", 1800, "arriba", None),
    "02": ("Mesas de centro nido orgánicas", 1100, None, None),
    "03": ("Alfombra con flecos", 2500, None, None),
    "04": ("Mesa de centro rectangular", 1100, None, None),
    "05": ("Mesa auxiliar redonda", 450, None, None),
})
lam("2C", {
    "01": ("Manta arrugada", 1000, None, None),
    "02": ("Dos cojines", 800, None, None),
    "C1": ("Manta y cojines", None, None, None),
    "03": ("Tablero de juego de mesa", 500, None, None),
    "06": ("Dado", 20, None, None), "07": ("Dado", 20, None, None),
    "08": ("Fichas de juego", 40, None, None),
    "C2": ("Juego de mesa con dados y fichas", None, None, None),
    "04": ("Mando de consola", 160, None, None),
    "09": ("Mando de consola", 160, None, None),
    "05": ("Cuenco de palomitas", 180, None, None),
    "C3": ("Mandos de consola con palomitas", None, None, None),
    "10": ("Vaso", 80, None, None), "11": ("Vaso", 85, None, None),
    "12": ("Álbum de fotos abierto", 450, None, None),
    "13": ("Pila de libros", 300, None, None),
    "14": ("Cámara de fotos", 140, None, None),
    "C4": ("Libros y álbum", None, None, None),
    "15": ("Lámpara de pie de arco", 1800, None, None),
    "16": ("Tocadiscos con vinilos", 740, None, None),
})
lam("2D", {
    "01": ("Persona sentada en el suelo con portátil", 950, None, None),
    "02": ("Persona tumbada leyendo", 1700, None, None),
    "03": ("Pareja tumbada", 1750, None, None),
    "04": ("Persona sentada jugando a la consola", 900, None, None),
})
lam("2E", {
    "01": ("Sofá curvo modular", 3000, None, None),
    "02": ("Sofá de dos plazas", 1600, "arriba", None),
    "03": ("Sofá en U", 3200, "arriba", None),
    "04": ("Sofá chester de tres plazas", 2200, "arriba", None),
})
lam("3A", {
    "01": ("Mesa de comedor rectangular", 1800, None, None),
    "02": ("Mesa de comedor redonda", 1200, None, None),
    "03": ("Mesa de comedor ovalada", 2000, None, None),
    "04": ("Aparador", 1800, "arriba", None),
    "05": ("Banco", 1500, None, None),
})
lam("3B", {
    "01": ("Silla de comedor de varillas", 560, None, None),
    "02": ("Silla de comedor con asiento de cuerda", 560, None, None),
    "03": ("Silla de comedor tapizada envolvente", 600, None, None),
    "04": ("Taburete con respaldo", 520, None, None),
    "05": ("Silla de comedor de madera", 540, None, None),
    "06": ("Silla de comedor tapizada", 520, None, None),
})
lam("3C", {
    "01": ("Servilleta con tenedor", 300, None, None),
    "02": ("Plato llano con carne y verduras", 270, None, None),
    "03": ("Vaso", 80, None, None), "05": ("Copa", 90, None, None),
    "04": ("Cuchillo", 230, None, None), "06": ("Cuchara", 200, None, None),
    "C2": ("Cubierto completo: plato, cubiertos, vaso y copa", None, None, None),
    "07": ("Ensaladera con cubiertos de servir", 430, None, None),
    "08": ("Cesta de pan", 260, None, None),
    "C1": ("Ensalada y cesta de pan", None, None, None),
    "09": ("Pizza en tabla", 440, None, None),
    "10": ("Vaso", 80, None, None), "11": ("Vaso", 80, None, None),
    "C3": ("Pizza con bebidas", None, None, None),
    "12": ("Vaso", 80, None, None), "13": ("Vaso", 75, None, None),
    "14": ("Fuente ovalada de pasta", 380, None, None),
    "15": ("Vela en platillo", 130, None, None),
    "C4": ("Fuente de pasta con vasos", None, None, None),
    "16": ("Tabla de quesos y embutidos", 500, None, None),
    "17": ("Tarta en bandeja", 300, None, None),
    "18": ("Tetera", 230, None, None),
    "19": ("Taza de té con plato", 150, None, None),
    "20": ("Taza de té con plato", 150, None, None),
    "C5": ("Tarta y té", None, None, None),
})
lam("3C-A1", {
    "01": ("Plato de desayuno con cruasán y tostada", 270, None, None),
    "02": ("Vaso de zumo", 75, None, None),
    "03": ("Taza de café con plato", 150, None, None),
    "04": ("Cuchillo de mantequilla", 200, None, None),
    "C1": ("Desayuno", None, None, None),
    "05": ("Plato de espaguetis", 270, None, None),
    "06": ("Tenedor", 200, None, None),
    "07": ("Plato de galletas", 150, None, None),
    "C2": ("Plato de pasta con tenedor y galletas", None, None, None),
    "08": ("Tabla de sushi", 360, None, None),
    "09": ("Palillos", 230, None, None), "11": ("Palillos", 230, None, None),
    "10": ("Cuenco de soja", 80, None, None), "12": ("Cuenco de soja", 80, None, None),
    "C3": ("Sushi para dos", None, None, None),
    "13": ("Cafetera italiana", 180, None, None),
    "14": ("Taza", 120, None, None), "17": ("Taza", 120, None, None),
    "15": ("Plato con rollo de canela", 220, None, None),
    "16": ("Jarrita de leche", 110, None, None),
    "C4": ("Café de cafetera italiana", None, None, None),
    "18": ("Vela", 70, None, None), "20": ("Vela", 70, None, None),
    "19": ("Centro de flores", 300, None, None),
    "C5": ("Centro de flores con velas", None, None, None),
    "21": ("Cuenco de aceitunas", 140, None, None),
    "22": ("Cuenco de pepinillos", 150, None, None),
    "23": ("Vaso con picos de pan", 130, None, None),
    "24": ("Cuenco de frutos secos", 130, None, None),
    "C6": ("Aperitivo", None, None, None),
})
lam("3C-A2", {
    "01": ("Plato usado con servilleta y cubiertos", 480, None, None),
    "02": ("Vaso", 80, None, None), "03": ("Vaso", 75, None, None),
    "04": ("Copa", 90, None, None),
    "C1": ("Sobremesa", None, None, None),
    "05": ("Paellera con paella", 650, None, None),
    "06": ("Jarra de agua", 220, None, None),
    "07": ("Botella de vino", 300, None, None),
    "08": ("Copa de vino", 90, None, None), "10": ("Copa de vino", 90, None, None),
    "09": ("Sacacorchos", 120, None, None),
    "11": ("Vaso", 80, None, None),
    "C2": ("Vino y agua", None, None, None),
    "12": ("Plato de postre", 200, None, None),
    "13": ("Plato pequeño", 180, None, None),
    "14": ("Cazuela con tapa", 500, None, None),
    "15": ("Plato de postre", 200, None, None),
    "16": ("Cucharón", 300, None, None),
    "C3": ("Cazuela con cucharón y platos", None, None, None),
    "17": ("Frutero con uvas y cítricos", 380, None, None),
    "18": ("Bandeja con aceitera y vinagrera", 260, None, None),
    "19": ("Plato", 200, None, None),
    "20": ("Salero", 50, None, None), "21": ("Pimentero", 50, None, None),
    "C4": ("Aceite, vinagre y especias", None, None, None),
})
lam("3D", {
    "01": ("Persona comiendo, sentada a la mesa", 650, None, None),
    "02": ("Persona sirviendo un plato", 850, None, None),
    "03": ("Persona sentada a la mesa con un vaso", 700, None, None),
    "04": ("Persona con una pizza", 800, None, None),
})
lam("3D-AC", {
    "01": ("Persona sentada con un vaso", 750, None, None),
    "02": ("Persona sirviendo vino", 750, None, None),
    "03": ("Persona sentada con las piernas cruzadas", 700, None, None),
    "04": ("Persona sentada pensativa", 700, None, None),
})
lam("3E", {
    "01": ("Persona sentada brindando", 750, None, None),
    "02": ("Persona sentada con una taza", 650, None, None),
    "03": ("Persona sentada con cubiertos", 550, None, None),
    "04": ("Persona con una bandeja", 800, None, None),
})
lam("4A", {
    "01": ("Placa mixta de gas y vitrocerámica", 900, "arriba", None),
    "02": ("Fregadero de dos senos con escurridor", 1160, "arriba", None),
    "03": ("Fregadero de un seno cuadrado", 600, "arriba", None),
    "04": ("Encimera de isla", 2000, None, None),
})
lam("4A-FR", {
    "01": ("Fregadero de un seno con grifo", 800, "arriba", None), "01+": ["02"],
    "03": ("Fregadero de dos senos con grifo", 900, "arriba", None),
    "03+": [f"{i:02d}" for i in range(4, 23)], "C1": F,
    "23": ("Fregadero de un seno con escurridor", 1000, "arriba", None),
    "24": ("Fregadero redondo con grifo", 510, "arriba", None),
})
lam("4B", {
    "01": ("Tabla de cortar con verduras y cuchillo", 500, None, None),
    "02": ("Wok con salteado", 380, None, None),
    "03": ("Sartén", 450, None, None),
    "05": ("Espátula", 300, None, None),
    "C1": ("Wok, sartén y espátula", None, None, None),
    "04": ("Olla con tapa", 550, None, None),
    "06": ("Cucharón", 320, None, None),
    "07": ("Cazo", 350, None, None),
    "C2": ("Olla, cazo y cucharón", None, None, None),
    "08": ("Varillas", 280, None, None),
    "09": ("Espumadera", 330, None, None),
    "10": ("Cuchara de madera", 300, None, None),
    "C5": ("Utensilios de cocina", None, None, None),
    "11": ("Pinzas de cocina", 280, None, None),
    "12": ("Cuchillo de cocina", 300, None, None),
    "C6": ("Pinzas y cuchillo", None, None, None),
    "13": ("Bol con masa", 300, None, None),
    "14": ("Rodillo con harina", 450, None, None),
    "15": ("Bol con varillas", 250, None, None),
    "C3": ("Repostería", None, None, None),
    "16": ("Bote de especias", 80, None, None),
    "17": ("Bote de especias", 70, None, None),
    "18": ("Bote de especias", 50, None, None),
    "19": ("Mortero", 160, None, None),
    "20": ("Bote de especias", 70, None, None),
    "21": ("Salero", 50, None, None),
    "22": ("Molinillo de pimienta", 55, None, None),
    "23": ("Bote de especias", 55, None, None),
    "24": ("Bote de especias", 55, None, None),
    "C4": ("Especias y mortero", None, None, None),
})
lam("4C", {
    "01": ("Cafetera exprés", 380, "arriba", None),
    "02": ("Taza de café", 110, None, None), "07": ("Taza de café", 110, None, None),
    "C1": ("Cafetera exprés con tazas", None, None, None),
    "03": ("Tostadora", 300, None, None),
    "05": ("Mantequillera", 180, None, None),
    "04": ("Cuchillo", 220, None, None),
    "C2": ("Tostadora, mantequillera y cuchillo", None, None, None),
    "06": ("Escurreplatos con vajilla", 500, None, None),
    "08": ("Hervidor de agua", 230, None, None),
    "09": ("Bote con tapa", 120, None, None),
    "C4": ("Hervidor y bote", None, None, None),
    "13": ("Taza", 120, None, None),
    "10": ("Paño de cocina", 450, None, None),
    "11": ("Botella de lavavajillas", 200, None, None),
    "14": ("Estropajo", 120, None, None),
    "C5": ("Paño, lavavajillas y estropajo", None, None, None),
    "12": ("Batidora amasadora", 380, None, None),
    "15": ("Libro de recetas abierto", 380, None, None),
    "C3": ("Amasadora y recetario", None, None, None),
})
lam("4D", {
    "01": ("Persona cocinando con sartén", 800, None, None),
    "02": ("Persona cortando con cuchillo", 650, None, None),
    "03": ("Persona fregando el suelo", 1150, None, None),
    "04": ("Persona con una olla", 870, None, None),
})
lam("4E", {
    "01": ("Hombre fregando con mopa", 1200, None, None),
    "02": ("Hombre barriendo", 1100, None, None),
    "03": ("Mujer limpiando con bayeta", 950, None, None),
    "04": ("Persona con aspiradora escoba", 1300, None, None),
})
lam("5A", {
    "01": ("Cama doble", 2100, "arriba", None),
    "02": ("Cama doble con edredón", 2100, "arriba", None),
    "03": ("Cama individual", 2000, "izquierda", None),
    "04": ("Cuna", 1250, None, None),
})
lam("5B", {
    "01": ("Armario abierto con ropa (vista frontal)", 2000, None, None),
    "02": ("Mesita de noche (vista frontal)", 500, None, None),
    "03": ("Mesita de noche redonda (vista frontal)", 450, None, None),
    "04": ("Cómoda con cajón abierto (vista frontal)", 1200, None, None),
    "05": ("Banco de pie de cama", 1400, None, None),
    "06": ("Puf redondo", 450, None, None),
    "C1": ("Banco de pie de cama con puf", None, None, None),
})
lam("5B-C", {
    "01": ("Armario con barra y ropa colgada", 2000, "arriba", None),
    "02": ("Mesita de noche cuadrada", 450, None, None),
    "03": ("Mesita de noche redonda", 450, None, None),
    "04": ("Cómoda con cajón abierto", 1200, "arriba", None),
    "05": ("Banco de pie de cama", 1400, None, None),
    "06": ("Puf redondo", 450, None, None),
})
lam("5C", {
    "01": ("Chaqueta y bolso", 700, None, None),
    "02": ("Zapatilla", 280, None, None), "03": ("Zapatilla", 280, None, None),
    "04": ("Zapatilla de casa", 270, None, None), "05": ("Zapatilla de casa", 270, None, None),
    "C1": ("Calzado", None, None, None),
    "06": ("Joyero redondo", 220, None, None),
    "07": ("Libro", 240, None, None),
    "08": ("Gafas", 140, None, None),
    "09": ("Teléfono móvil", 150, None, None),
    "C2": ("Mesilla: joyero, libro, gafas y móvil", None, None, None),
    "10": ("Maleta abierta con ropa", 750, None, None),
    "11": ("Cesto de ropa", 550, None, None),
    "12": ("Cepillo de pelo", 230, None, None),
    "13": ("Frasco de perfume", 70, None, None),
    "15": ("Frasco de perfume", 80, None, None),
    "14": ("Platillo con anillos", 100, None, None),
    "16": ("Espejo de mano", 260, None, None),
    "C3": ("Tocador: cepillo, perfumes y espejo", None, None, None),
})
lam("5D", {
    "01": ("Persona dormida de lado", 1600, None, None),
    "02": ("Persona tumbada boca arriba", 1750, None, None),
    "03": ("Persona desperezándose", 1550, None, None),
    "04": ("Persona vistiéndose", 1050, None, None),
})
for c in ("5E", "5E-C"):
    lam(c, {
        "01": ("Cama doble deshecha", 2100, "arriba", None),
        "02": ("Cama doble con faldón y cojines", 2150, "arriba", None),
        "03": ("Cama doble con manta", 2050, "arriba", None),
        "04": ("Cama doble de madera (perspectiva)" if c == "5E" else "Cama doble con bancada", 2150 if c == "5E" else 2100, "arriba", None),
    })
for c in ("5F", "5F-C"):
    lam(c, {
        "01": ("Cama individual deshecha", 2000, "izquierda", None),
        "02": ("Cama individual con faldón", 2000, "izquierda", None),
        "03": ("Cama king con cabecero capitoné", 2200, "arriba", None),
        "04": ("Daybed con manta", 2000, "arriba", None),
    })
lam("6A", {
    "01": ("Inodoro con cisterna", 650, "arriba", None),
    "02": ("Bidé", 560, "arriba", None),
    "03": ("Bañera exenta ovalada", 1700, "arriba", None),
    "04": ("Plato de ducha con desagüe lineal", 1400, "arriba", None),
})
lam("6B", {
    "01": ("Lavabo encastrado en encimera", 1000, "arriba", None),
    "02": ("Encimera con dos lavabos", 1200, "arriba", None),
    "03": ("Lavadora con la puerta abierta", 850, "arriba", None),
    "04": ("Tendedero plegable", 1200, None, None),
})
lam("6C", {
    "01": ("Alfombrilla de baño con toalla", 900, None, None),
    "02": ("Toalla doblada", 450, None, None),
    "09": ("Toalla enrollada", 250, None, None),
    "C1": ("Alfombrilla y toallas", None, None, None),
    "03": ("Dispensador de gel", 230, None, None),
    "04": ("Dispensador de jabón", 180, None, None),
    "05": ("Vaso con cepillos de dientes", 200, None, None),
    "10": ("Jabonera", 140, None, None),
    "11": ("Maquinilla de afeitar", 150, None, None),
    "C2": ("Aseo: gel, jabón y cepillos", None, None, None),
    "06": ("Secador de pelo", 280, None, None),
    "08": ("Tarro de crema", 90, None, None),
    "C3": ("Secador y crema", None, None, None),
    "07": ("Cepillo de pelo", 230, None, None),
    "12": ("Rollo de papel higiénico", 120, None, None),
    "13": ("Tabla de planchar con plancha", 1300, None, None),
    "14": ("Robot aspirador", 350, None, None),
    "20": ("Mopa de flecos", 300, None, None),
    "26": ("Esponja", 130, None, None),
    "C5": ("Robot, mopa y esponja", None, None, None),
    "15": ("Botella de detergente", 280, None, None),
    "16": ("Botella de suavizante", 260, None, None),
    "21": ("Cacito dosificador", 130, None, None),
    "C4": ("Detergente, suavizante y pinzas", None, None, None),
})
for k in ("17", "18", "19", "22", "23", "24", "25"):
    N[f"6C-{k}"] = ("Pinza de la ropa", 75, None, None)
lam("6D", {
    "01": ("Persona afeitándose", 900, None, None),
    "02": ("Persona con el cesto de la ropa", 1200, None, None),
    "03": ("Persona doblando una toalla", 1100, None, None),
    "04": ("Persona planchando", 950, None, None),
})
lam("6E", {
    "01": ("Inodoro suspendido", 550, "arriba", None),
    "02": ("Inodoro compacto con cisterna", 650, "arriba", None),
    "03": ("Inodoro clásico con cisterna", 750, "izquierda", None),
    "04": ("Inodoro accesible con barras de apoyo", 700, "izquierda", None),
})
lam("6F", {
    "01": ("Ducha semicircular de esquina con mampara", 900, "arriba", None),
    "02": ("Ducha cuadrada con puerta abatible", 1200, "arriba", None),
    "03": ("Ducha pentagonal de esquina", 1000, "arriba", None),
    "04": ("Ducha rectangular con banco", 1400, "arriba", None),
})
lam("7A", {
    "01": ("Persona caminando", 850, None, None),
    "02": ("Mujer caminando con el móvil", 850, None, None),
    "03": ("Persona con bolsas de la compra", 850, None, None),
    "04": ("Repartidor con caja y mochila", 850, None, None),
})
lam("7B", {
    "01": ("Mujer conversando", 770, None, None),
    "02": ("Hombre conversando", 780, None, None),
    "C1": ("Dos personas conversando", None, None, None),
    "03": ("Persona esperando con las manos atrás", 790, None, None),
    "04": ("Persona hablando por teléfono", 780, None, None),
    "05": ("Mujer con bolso", 780, None, None),
})
lam("7C", {
    "01": ("Persona en silla de ruedas", 1100, None, None),
    "02": ("Adulto con un niño de la mano", 750, None, None),
    "03": ("Persona con carrito de bebé", 1600, None, None),
    "04": ("Persona mayor con bastón", 750, None, None),
})
lam("8A", {
    "01": ("Perro caminando", 1000, None, None),
    "02": ("Perro dormido en su cama", 900, None, None),
    "03": ("Perro pequeño", 600, None, None),
    "04": ("Gato estirado", 900, None, None),
    "05": ("Gato caminando", 750, None, None),
    "06": ("Gato dormido", 400, None, None),
    "07": ("Comedero", 160, None, None), "08": ("Bebedero", 160, None, None),
    "C1": ("Comedero y bebedero", None, None, None),
})
lam("8B", {
    "01": ("Monstera en maceta", 1000, None, "mobiliario"),
    "02": ("Agave en maceta", 700, None, "mobiliario"),
    "03": ("Planta de hoja redonda en maceta", 700, None, "mobiliario"),
    "04": ("Aloe en maceta", 600, None, "mobiliario"),
    "05": ("Palmera de interior en maceta", 1200, None, "mobiliario"),
    "06": ("Echeveria", 160, None, "objetos"),
    "07": ("Cactus redondo", 160, None, "objetos"),
    "08": ("Suculenta", 160, None, "objetos"),
    "09": ("Suculenta pequeña", 120, None, "objetos"),
    "C1": ("Grupo de suculentas", None, None, "objetos"),
})
lam("8C", {
    "01": ("Árbol de interior en maceta", 1300, None, "mobiliario"),
    "02": ("Jardinera con plantas", 1200, None, "mobiliario"),
    "03": ("Helecho grande en maceta", 1000, None, "mobiliario"),
    "04": ("Potus colgante", 900, None, "mobiliario"),
})
lam("9A", {
    "01": ("Tumbona", 2000, None, None),
    "02": ("Sombrilla abierta", 2500, None, None),
    "03": ("Silla de exterior de lamas", 600, None, None),
    "04": ("Mesa redonda de exterior", 800, None, None),
    "05": ("Silla de exterior de lamas", 600, None, None),
    "C1": ("Mesa redonda de exterior con dos sillas", None, None, None),
    "06": ("Hamaca colgante", 3000, None, None),
})
lam("9B", {
    "01": ("Persona tomando el sol en la toalla", 1900, None, "personas"),
    "02": ("Persona en la barbacoa", 1100, None, "personas"),
    "03": ("Sombrero de paja", 420, None, None),
    "04": ("Flotador", 900, None, None),
    "05": ("Protector solar", 180, None, None),
    "10": ("Chancla", 280, None, None), "11": ("Chancla", 280, None, None),
    "C1": ("Flotador, sombrero, crema y chanclas", None, None, None),
    "06": ("Pala de jardín", 300, None, None),
    "07": ("Regadera", 550, None, None),
    "08": ("Guantes de jardín", 250, None, None),
    "09": ("Maceta pequeña", 150, None, None), "12": ("Maceta pequeña", 150, None, None),
    "C2": ("Pala y guantes de jardín", None, None, None),
    "C3": ("Macetas pequeñas", None, None, None),
})
lam("9B-A1", {
    "02": ("Persona nadando", 2000, None, None),
    "02+": ["01", "03", "04", "05", "06", "07", "09", "10", "11", "12", "13", "14"],
    "C1": F,
    "08": ("Persona estirando en esterilla de yoga", 1800, None, None),
    "15": ("Persona regando", 1100, None, None),
    "16": ("Persona leyendo en la toalla", 1800, None, None),
})
lam("9B-A2", {
    "01": ("Cesta de picnic", 450, None, None),
    "02": ("Vaso", 80, None, None), "07": ("Vaso", 80, None, None),
    "06": ("Plato de fruta", 250, None, None),
    "C1": ("Cesta de picnic con fruta", None, None, None),
    "03": F,
    "04": ("Colchoneta hinchable", 1800, None, None),
    "09": ("Gafas de natación", 170, None, None),
    "C2": F,
    "08": ("Gafas de sol", 140, None, None),
    "05": ("Hoguera en brasero", 900, None, None),
    "10": ("Bandeja con jarra y vasos", 500, None, None),
    "11": ("Vela de exterior", 180, None, None),
    "12": ("Vela de exterior", 180, None, None),
    "13": ("Vela de exterior", 180, None, None),
    "19": ("Vela pequeña", 80, None, None),
    "C3": ("Velas de exterior", None, None, None),
    "14": ("Volante de bádminton", 70, None, None),
    "16": ("Volante de bádminton", 70, None, None),
    "15": ("Balón", 220, None, None),
    "17": ("Raqueta de bádminton", 670, None, None),
    "18": ("Esterilla enrollada", 600, None, None),
    "C4": ("Juegos de exterior", None, None, None),
})
lam("10A", {
    "01": ("Consola de entrada con llaves, cartas y planta", 1200, "arriba", "mobiliario"),
    "02": ("Banco zapatero con mochila y calzado", 1200, "arriba", "mobiliario"),
    "03": ("Perchero de pie con abrigos y paraguas", 750, None, "mobiliario"),
    "04": ("Felpudo", 800, None, "mobiliario"),
    "05": ("Zapato", 280, None, None), "06": ("Zapato", 280, None, None),
    "C1": ("Felpudo con zapatos", None, None, None),
})
lam("11A", {
    "01": ("Turismo compacto", 4300, None, None),
    "02": ("SUV familiar", 4600, None, None),
    "03": ("Utilitario", 3700, None, None),
    "04": ("Scooter", 1900, None, None),
})
lam("11B", {
    "01": ("Bicicleta urbana con cesta", 1800, None, None),
    "02": ("Bicicleta de carretera", 1750, None, None),
    "03": ("Patinete eléctrico", 1100, None, None),
    "04": ("Bicicleta de carga", 2500, None, None),
})


# ── Láminas 12–20 (diciembre de 2026) ──
lam("12A", {
    "01": ("Roble de copa frondosa", 8000, None, None),
    "02": ("Árbol de hoja menuda", 7000, None, None),
    "03": ("Sauce llorón", 7500, None, None),
    "04": ("Castaño de Indias", 8000, None, None),
})
lam("12B", {
    "01": ("Palmera datilera", 7000, None, None),
    "02": ("Abeto", 6000, None, None),
    "03": ("Palmera canaria", 9000, None, None),
    "04": ("Palmeras de abanico en grupo", 6000, None, None),
})
lam("12C", {
    "01": ("Árbol esquemático de copa lisa", 6000, None, None),
    "02": ("Árbol esquemático de ramas", 6000, None, None),
    "03": ("Árbol esquemático de copa en ondas", 6000, None, None),
    "04": ("Bosquete esquemático de tres árboles", 7000, None, None),
})
lam("12D", {
    "01": ("Naranjo con frutos", 4500, None, None),
    "02": ("Arce japonés", 5000, None, None),
    "03": ("Cerezo en flor", 6000, None, None),
    "04": ("Bambú en mata", 4000, None, None), "04+": ["05", "06", "07", "08"],
    "C1": F,
})
lam("12E", {
    "01": ("Árbol urbano de ramas", 7000, None, None),
    "02": ("Árbol geométrico de radios", 7000, None, None),
    "03": ("Árbol de parque en anillos", 7000, None, None),
    "04": ("Bosquete de tres árboles de parque", 7000, None, None),
})
lam("13A", {
    "01": ("Grupo de rocas", 3000, None, None), "01+": ["03", "09", "10", "11"],
    "02": ("Sendero de losas con grava", 3200, None, None),
    "02+": ["04", "05", "06", "07", "08", "12", "13", "14", "15"],
    "16": ("Jardín zen de grava rastrillada", 3000, None, None),
    "17": ("Rocalla con gramíneas", 4000, None, None),
    "C1": F, "C2": F,
})
lam("13B", {
    "01": ("Estanque con nenúfares", 4000, None, None),
    "02": ("Fuente circular con surtidor", 3000, None, None),
    "03": ("Lámina de agua rectangular", 3500, None, None),
    "04": ("Arroyo con cantos rodados", 4500, None, None),
    "04+": [f"{i:02d}" for i in range(5, 41)],
    "C1": F,
})
lam("13C", {
    "01": ("Bancal de huerto", 2400, None, None),
    "02": ("Seto recto", 3000, None, None),
    "03": ("Seto en L", 3000, None, None),
    "04": ("Parterre redondo de flores", 2000, None, None),
})
lam("14A", {
    "01": ("Banco de listones con respaldo", 1800, None, None),
    "02": ("Banco curvo", 2200, None, None),
    "03": ("Banco circular de alcorque", 2000, None, None),
    "04": ("Mesa de pícnic con bancos", 1800, None, None),
})
lam("14B", {
    "01": ("Aparcabicis de cuatro arcos", 1500, None, None),
    "02": ("Farola de brazo", 1200, None, None),
    "03": ("Farola de doble brazo", 2000, None, None),
    "04": ("Papelera circular", 500, None, None),
    "05": ("Papelera doble de reciclaje", 600, None, None),
    "06": ("Bolardo", 300, None, None),
    "07": ("Bolardo de remate", 300, None, None),
    "08": ("Bolardo cuadrado", 300, None, None),
    "09": ("Fuente de beber", 600, None, None),
    "10": ("Rejilla de alcorque", 1200, None, None),
})
lam("14C", {
    "01": ("Marquesina de parada de autobús", 4000, None, None),
    "02": ("Sombrilla poligonal de terraza", 3000, None, None),
    "03": ("Pieza de bordillo", 1000, None, None),
    "04": ("Bordillo curvo", 1000, None, None),
    "05": ("Losa de pavimento", 600, None, None),
    "06": ("Adoquín", 300, None, None),
    "07": ("Rigola", 1000, None, None),
    "08": ("Tapa de registro", 600, None, None),
    "09": ("Rejilla de imbornal", 500, None, None),
    "10": ("Franja podotáctil", 1200, None, None),
    "C1": F,
})
lam("14D", {
    "01": ("Farola de brazo (corregida)", 1200, None, None),
    "02": ("Tapa de registro circular", 600, None, None),
    "03": ("Farola de dos brazos", 2000, None, None),
    "04": ("Farola de cuatro brazos", 1800, None, None),
    "05": ("Marquesina con banco", 4000, None, None), "05+": ["06"],
    "07": ("Parada con cubierta curva", 4500, None, None), "07+": ["08", "09", "10", "11"],
    "C1": F, "C2": F,
})
lam("15A", {
    "01": ("Barra de bar en L", 4000, None, None),
    "02": ("Mesa redonda de cafetería", 700, None, None),
    "03": ("Mesa cuadrada de cafetería", 700, None, None),
    "04": ("Banco corrido de tres plazas", 2400, "arriba", None),
    "05": ("Taburete redondo", 380, None, None),
    "06": ("Taburete cuadrado", 380, None, None),
    "07": ("Silla de bar redonda con respaldo", 450, None, None),
    "08": ("Silla de bar cuadrada con respaldo", 450, None, None),
})
lam("15B", {
    "01": ("Cafetera de dos grupos (vista frontal)", 750, None, None),
    "02": ("Molinillo de café (vista frontal)", 220, None, None),
    "03": ("Vitrina de pastelería (vista frontal)", 1200, None, None),
    "04": ("Caja registradora con datáfono", 700, None, None),
    "05": ("Cubo de posos (vista frontal)", 200, None, None),
    "06": ("Botella", 300, None, None),
    "07": ("Botella de cuello largo", 300, None, None),
    "08": ("Coctelera", 250, None, None),
    "09": ("Salero", 90, None, None),
    "10": ("Vaso de chupito", 70, None, None),
    "11": ("Cubitera con hielo", 280, None, None),
    "12": ("Capuchino con cucharilla", 200, None, None),
    "13": ("Café con leche con dibujo", 160, None, None),
    "14": ("Carta abierta", 320, None, None),
    "15": ("Plato con cruasán", 220, None, None),
    "16": ("Bandeja de servicio con tazas y vasos", 450, None, None),
    "17": ("Tabla con cítricos", 400, None, None),
    "18": ("Copa de cóctel", 120, None, None),
    "19": ("Copa de martini con aceituna", 120, None, None),
    "20": ("Plato con cruasán", 200, None, None),
    "21": ("Teléfono móvil", 150, None, None),
    "C1": ("Cafetera con molinillo", None, None, None),
    "C2": ("Útiles de coctelería", None, None, None),
    "C3": ("Café, cruasán y carta", None, None, None),
})
lam("15B-C", {
    "01": ("Cafetera de dos grupos con tazas", 750, "arriba", None),
    "02": ("Molinillo de café", 220, None, None),
    "03": ("Vitrina de pastelería", 1200, None, None),
    "04": ("Terminal de caja", 400, None, None),
    "05": ("Bote de propinas", 120, None, None),
    "06": ("Teclado de caja", 200, None, None),
    "07": ("Datáfono", 170, None, None),
    "08": ("Platillo", 140, None, None),
    "09": ("Carta abierta", 450, None, None),
    "10": ("Bandeja grande de servicio", 600, None, None),
    "11": ("Taza de espresso con plato", 120, None, None),
    "12": ("Tabla de cortar con cítricos", 450, None, None),
    "13": ("Tartaleta", 80, None, None),
    "14": ("Salero", 100, None, None),
    "15": ("Cubitera con hielo", 280, None, None),
    "16": ("Vaso con pajita", 100, None, None),
    "17": ("Café con leche con dibujo", 160, None, None),
    "18": ("Capuchino", 160, None, None),
    "19": ("Plato con cruasán", 220, None, None),
    "20": ("Vaso con pajita", 100, None, None),
    "21": ("Teléfono móvil", 150, None, None),
    "C1": ("Cafetera con molinillo", None, None, None),
    "C2": ("Puesto de caja", None, None, None),
    "C3": ("Útiles de barra", None, None, None),
    "C4": ("Café, cruasán y carta", None, None, None),
})
lam("15C", {
    "01": ("Camarero con bandeja", 1300, None, None),
    "02": ("Barista sirviendo un café", 900, None, None),
    "03": ("Persona sentada leyendo un libro", 1000, None, None),
    "04": ("Persona con café y móvil", 800, None, None),
})
lam("15C-C", {
    "01": ("Camarera con bandeja", 1300, None, None),
    "02": ("Barista sirviendo un café", 900, None, None),
    "03": ("Persona sentada leyendo la carta", 1000, None, None),
    "04": ("Persona con café y móvil", 800, None, None),
})
lam("15X", {
    "01": ("Mujer sentada con los brazos al frente", 1100, None, None),
    "02": ("Mujer con planos enrollados", 1000, None, None),
    "03": ("Mujer con bolsas de compras", 1000, None, None),
    "04": ("Mujer con tableta", 750, None, None),
})
lam("16A", {
    "01": ("Mostrador de tienda", 2400, None, None),
    "02": ("Burro con perchas", 1500, None, None),
    "03": ("Perchero circular", 1200, None, None),
    "04": ("Mesa expositora con peanas", 2400, None, None),
    "05": ("Probador con cortina", 1500, None, None),
    "06": ("Banqueta de probador", 400, None, None),
    "C1": ("Probador con banqueta", None, None, None),
})
lam("16B", {
    "01": ("Terminal de caja", 400, None, None),
    "02": ("Bolsas de compra", 500, None, None),
    "03": ("Datáfono", 170, None, None),
    "04": ("Camisas dobladas", 350, None, None),
    "05": ("Camisetas dobladas", 330, None, None),
    "06": ("Zapatilla", 300, None, None),
    "07": ("Zapatilla", 300, None, None),
    "08": ("Zapatilla deportiva", 300, None, None),
    "09": ("Zapatilla deportiva", 300, None, None),
    "10": ("Lector de códigos", 180, None, None),
    "11": ("Jerséis doblados", 380, None, None),
    "12": ("Vaqueros doblados", 380, None, None),
    "13": ("Mocasín", 290, None, None),
    "14": ("Mocasín", 290, None, None),
    "15": ("Mocasín", 290, None, None),
    "16": ("Mocasín", 290, None, None),
    "17": ("Joyero redondo", 90, None, None),
    "18": ("Anillo en estuche", 90, None, None),
    "19": ("Pulsera", 70, None, None),
    "20": ("Gafas de sol", 150, None, None),
    "21": ("Reloj en estuche", 80, None, None),
    "22": ("Pañuelo", 600, None, None),
    "23": ("Gafas de sol", 150, None, None),
    "24": ("Caja de regalo con lazo", 300, None, None),
    "25": ("Caja de regalo grande", 400, None, None),
    "26": ("Caja de regalo con lazo", 300, None, None),
    "27": ("Rollo de papel de regalo", 700, None, None),
    "28": ("Libro abierto", 400, None, None),
    "29": ("Taza", 110, None, None),
    "30": ("Revistas", 300, None, None),
    "31": ("Taza con asa", 120, None, None),
    "32": ("Bandeja de anillos", 300, None, None),
    "33": ("Tijeras", 200, None, None),
    "34": ("Libro abierto ilustrado", 400, None, None),
    "C1": ("Ropa doblada", None, None, None),
    "C2": ("Par de zapatillas y mocasines", None, None, None),
    "C3": ("Par de zapatillas deportivas y mocasines", None, None, None),
    "C4": ("Joyería y complementos", None, None, None),
    "C5": ("Regalos y papel", None, None, None),
    "C6": ("Tazas", None, None, None),
    "C7": ("Libros y revistas", None, None, None),
})
lam("16C", {
    "01": ("Persona mirando un expositor", 900, None, None),
    "02": ("Hombre con bolsas de compras", 1000, None, None),
    "03": ("Dependienta doblando ropa", 900, None, None),
    "04": ("Hombre eligiendo una prenda", 900, None, None),
})
lam("17A", {
    "01": ("Cinta de correr", 1900, None, None),
    "02": ("Bicicleta estática", 1100, None, None),
    "03": ("Máquina de remo", 2200, None, None),
    "04": ("Banco de press con barra", 2000, None, None),
    "05": ("Mesa de ping-pong", 2740, None, None),
})
lam("17B", {
    "01": ("Esterilla de yoga", 1800, None, None),
    "02": ("Bloque de yoga", 230, None, None),
    "03": ("Banda elástica", 350, None, None),
    "04": ("Mancuerna", 350, None, None),
    "05": ("Mancuerna", 350, None, None),
    "06": ("Pesa rusa", 250, None, None),
    "07": ("Pesa rusa", 250, None, None),
    "08": ("Fitball", 650, None, None),
    "09": ("Rodillo de masaje", 450, None, None),
    "10": ("Bloque de yoga", 230, None, None),
    "11": ("Pesa rusa grande", 300, None, None),
    "12": ("Comba", 400, None, None),
    "13": ("Bolsa de deporte", 600, None, None),
    "14": ("Pala de ping-pong", 260, None, None),
    "15": ("Pala de ping-pong", 260, None, None),
    "16": ("Pelota de ping-pong", 40, None, None),
    "17": ("Zapatilla de correr", 300, None, None),
    "18": ("Zapatilla de correr", 300, None, None),
    "19": ("Banda de resistencia", 400, None, None),
    "20": ("Toalla de deporte", 400, None, None),
    "21": ("Botella de agua", 90, None, None),
    "22": ("Pelota de ping-pong", 40, None, None),
    "23": ("Cinta del pelo", 220, None, None),
    "24": ("Pelota de masaje", 90, None, None),
    "C1": ("Esterilla, bloques y banda", None, None, None),
    "C2": ("Mancuernas, pesas rusas y comba", None, None, None),
    "C3": ("Bolsa con toalla", None, None, None),
    "C4": ("Palas y pelota de ping-pong", None, None, None),
    "C5": ("Zapatillas con cinta", None, None, None),
    "C6": ("Banda y pelota de masaje", None, None, None),
})
lam("17C", {
    "01": ("Mujer corriendo", 1100, None, None),
    "02": ("Hombre haciendo una plancha", 1800, None, None),
    "03": ("Mujer estirando sentada", 1200, None, None),
    "04": ("Hombre con mancuernas", 800, None, None),
})
lam("18A", {
    "01": ("Piano de cola", 1900, None, None),
    "02": ("Piano vertical", 1500, "arriba", None),
    "03": ("Banqueta de piano", 550, None, None),
    "04": ("Banqueta de piano", 550, None, None),
    "05": ("Estantería de discos y libros", 1800, "derecha", None),
    "06": ("Caballete de pintura", 1000, None, None),
    "07": ("Mesita auxiliar con objetos", 450, None, None),
    "08": ("Escultura sobre peana", 450, None, None),
    "C1": ("Piano de cola con banqueta", None, None, None),
    "C2": ("Piano vertical con banqueta", None, None, None),
    "C3": ("Caballete con mesita", None, None, None),
})
lam("18B", {
    "01": ("Guitarra acústica", 1000, None, None),
    "02": ("Tocadiscos", 450, None, None),
    "03": ("Partitura abierta", 450, None, None),
    "04": ("Paleta de pintor", 350, None, None),
    "05": ("Pincel", 300, None, None),
    "06": ("Pincel", 300, None, None),
    "07": ("Tubo de pintura", 120, None, None),
    "08": ("Tubo de pintura", 120, None, None),
    "09": ("Tubo de pintura", 120, None, None),
    "10": ("Funda de disco con vinilo", 400, None, None),
    "11": ("Disco de vinilo en su funda", 310, None, None),
    "12": ("Pincel", 250, None, None),
    "13": ("Pincel", 250, None, None),
    "14": ("Pincel", 250, None, None),
    "15": ("Pincel", 250, None, None),
    "16": ("Pincel", 250, None, None),
    "17": ("Cuaderno de dibujo", 400, None, None),
    "18": ("Fila de libros", 500, None, None),
    "19": ("Cámara de fotos", 160, None, None),
    "20": ("Fotos instantáneas", 150, None, None),
    "21": ("Tapa de objetivo", 70, None, None),
    "22": ("Plato de torno con pieza de barro", 450, None, None),
    "23": ("Útil de modelar", 200, None, None),
    "24": ("Útil de modelar", 200, None, None),
    "25": ("Libro abierto", 400, None, None),
    "26": ("Gafas", 140, None, None),
    "27": ("Gafas", 140, None, None),
    "28": ("Útil de modelar", 200, None, None),
    "29": ("Útil de modelar", 200, None, None),
    "30": ("Cuenco de barro", 200, None, None),
    "C1": ("Guitarra con partitura", None, None, None),
    "C2": ("Tocadiscos con vinilos", None, None, None),
    "C3": ("Paleta y pinceles", None, None, None),
    "C4": ("Tubos de pintura y cuaderno", None, None, None),
    "C5": ("Pinceles", None, None, None),
    "C6": ("Libros y gafas", None, None, None),
    "C7": ("Torno de alfarero con útiles", None, None, None),
    "C8": ("Cámara con tapa", None, None, None),
})
lam("18C", {
    "01": ("Mujer sentada con los brazos al frente", 1100, None, None),
    "02": ("Hombre sentado de espaldas", 800, None, None),
    "03": ("Pintora con paleta", 1000, None, None),
    "04": ("Guitarrista sentado", 1200, None, None),
})
lam("18D", {
    "01": ("Batería", 1700, None, None),
    "02": ("Teclado electrónico", 1300, None, None),
    "03": ("Charles de batería", 450, None, None),
    "04": ("Banqueta de batería", 400, None, None),
    "05": ("Amplificador", 500, None, None),
    "06": ("Violonchelo", 1250, None, None),
    "07": ("Arco de violonchelo", 720, None, None),
    "08": ("Violín", 600, None, None),
    "09": ("Arco de violín", 750, None, None),
    "10": ("Controlador de DJ", 700, None, None),
    "11": ("Auriculares", 200, None, None),
    "C1": ("Batería con banqueta", None, None, None),
    "C2": ("Violonchelo con arco", None, None, None),
    "C3": ("Violín con arco", None, None, None),
    "C4": ("Mesa de DJ con auriculares", None, None, None),
})
lam("18E", {
    "01": ("Batería tocando", 1100, None, None),
    "02": ("Violinista", 1000, None, None),
    "03": ("Saxofonista", 900, None, None),
    "04": ("Violonchelista", 1100, None, None),
})
lam("19A", {
    "01": ("Pupitre infantil", 600, None, None),
    "02": ("Pupitre infantil", 600, None, None),
    "03": ("Tienda de juegos hexagonal", 1600, None, None),
    "04": ("Tobogán", 2400, None, None),
    "05": ("Arenero", 1800, None, None),
    "06": ("Columpio doble", 2500, None, None),
})
lam("19B", {
    "01": ("Alfombra de juegos con bloques", 1500, None, None),
    "02": ("Circuito de tren de juguete", 1400, None, None),
    "03": ("Cuaderno de espiral", 300, None, None),
    "04": ("Regla", 300, None, None),
    "05": ("Mochila escolar", 400, None, None),
    "06": ("Estuche", 220, None, None),
    "07": ("Lápiz", 180, None, None),
    "08": ("Estuche", 220, None, None),
    "09": ("Lápiz", 180, None, None),
    "10": ("Lápiz", 180, None, None),
    "11": ("Lápiz", 180, None, None),
    "12": ("Dibujos infantiles", 400, None, None),
    "13": ("Cajón de arena con juguetes", 1000, None, None),
    "14": ("Cuento y osito de peluche", 600, None, None),
    "15": ("Cera de colores", 90, None, None),
    "16": ("Cera de colores", 90, None, None),
    "17": ("Cera de colores", 90, None, None),
    "18": ("Cera de colores", 90, None, None),
    "19": ("Cera de colores", 90, None, None),
    "20": ("Tijeras infantiles", 140, None, None),
    "21": ("Cera de colores", 90, None, None),
    "22": ("Cera de colores", 90, None, None),
    "23": ("Cera de colores", 90, None, None),
    "24": ("Cera de colores", 90, None, None),
    "25": ("Cera de colores", 90, None, None),
    "26": ("Caja de acuarelas", 250, None, None),
    "27": ("Cuento abierto", 400, None, None),
    "28": ("Balón de fútbol", 220, None, None),
    "C1": ("Material escolar con mochila", None, None, None),
    "C2": ("Dibujos, ceras y acuarelas", None, None, None),
    "C3": ("Cuentos, peluche y balón", None, None, None),
})
lam("19C", {
    "01": ("Niña jugando con bloques", 900, None, None),
    "02": ("Niño tumbado dibujando", 1300, None, None),
    "03": ("Bloque de juguete", 80, None, None),
    "04": ("Bloque de juguete", 60, None, None),
    "05": ("Bloques de juguete", 120, None, None),
    "06": ("Maestra con cuaderno", 900, None, None),
    "07": ("Niño sentado escribiendo", 800, None, None),
    "C1": ("Niña con bloques", None, None, None),
})
lam("19D", {
    "01": ("Niña corriendo", 800, None, None),
    "02": ("Niño jugando al fútbol", 800, None, None),
    "03": ("Balón de fútbol", 220, None, None),
    "04": ("Niña con mochila", 700, None, None),
    "05": ("Niño con avión de papel", 800, None, None),
    "C1": ("Niño con balón", None, None, None),
})
lam("19E", {
    "01": ("Niña en bicicleta sin pedales", 1000, None, None),
    "02": ("Niño jugando con un coche", 800, None, None),
    "03": ("Mujer leyendo un cuento", 900, None, None),
    "04": ("Niño pequeño andando", 600, None, None),
})
lam("20A", {
    "01": ("Banco de trabajo con tornillo", 1800, "arriba", "mobiliario"),
    "02": ("Estantería metálica", 1000, None, "mobiliario"),
    "03": ("Armario de herramientas de tres cajones", 1000, None, "mobiliario"),
    "04": ("Carro de herramientas", 900, None, "mobiliario"),
    "05": ("Palé", 1200, None, "mobiliario"),
    "06": ("Caja de almacenaje", 600, None, "mobiliario"),
})
lam("20B", {
    "01": ("Tabla de paddle surf", 3200, None, None),
    "02": ("Martillo", 330, None, None),
    "03": ("Llave inglesa", 250, None, None),
    "04": ("Destornillador", 220, None, None),
    "05": ("Cinta métrica", 100, None, None),
    "06": ("Cinta métrica", 100, None, None),
    "07": ("Caja de cartón cerrada (perspectiva)", 500, None, None),
    "08": ("Caja de cartón abierta (perspectiva)", 600, None, None),
    "09": ("Tabla de surf", 1900, None, None),
    "10": ("Remo de paddle surf", 2100, None, None),
    "11": ("Taladro", 250, None, None),
    "12": ("Guantes de trabajo", 280, None, None),
    "13": ("Caja de cartón cerrada", 500, None, None),
    "14": ("Caja de cartón (perspectiva)", 500, None, None),
    "15": ("Esquí", 1700, None, None),
    "16": ("Esquí", 1700, None, None),
    "17": ("Tabla de snowboard", 1550, None, None),
    "18": ("Saco de dormir enrollado", 700, None, None),
    "19": ("Manguera enrollada", 500, None, None),
    "20": ("Bastón de esquí", 1250, None, None),
    "21": ("Bastón de esquí", 1250, None, None),
    "22": ("Esterilla enrollada", 600, None, None),
    "23": ("Mochila de montaña", 700, None, None),
    "24": ("Rueda de coche", 650, None, None),
    "25": ("Caja de herramientas", 500, None, None),
    "C1": ("Cajas de cartón abiertas", None, None, None),
    "C2": ("Tablas de surf y paddle", None, None, None),
    "C3": ("Martillo y llave inglesa", None, None, None),
    "C4": ("Cajas de cartón cerradas", None, None, None),
    "C5": ("Taladro y guantes", None, None, None),
    "C6": ("Esquís y snowboard", None, None, None),
    "C7": ("Acampada", None, None, None),
    "C8": ("Manguera y rueda", None, None, None),
})
lam("20B-C", {
    "01": ("Tabla de paddle surf", 3200, None, None),
    "02": ("Martillo", 330, None, None),
    "03": ("Llave inglesa", 250, None, None),
    "04": ("Destornillador", 220, None, None),
    "05": ("Cinta métrica", 100, None, None),
    "06": ("Cinta métrica", 100, None, None),
    "07": ("Caja de cartón cerrada", 500, None, None),
    "08": ("Caja de cartón abierta", 800, None, None),
    "09": ("Tabla de surf", 1900, None, None),
    "10": ("Remo de paddle surf", 2100, None, None),
    "11": ("Taladro", 250, None, None),
    "12": ("Guantes de trabajo", 280, None, None),
    "13": ("Caja de cartón cerrada", 500, None, None),
    "14": ("Caja de cartón cerrada (otro lado)", 500, None, None),
    "15": ("Esquí", 1700, None, None),
    "16": ("Esquí", 1700, None, None),
    "17": ("Tabla de snowboard", 1550, None, None),
    "18": ("Saco de dormir enrollado", 700, None, None),
    "19": ("Manguera enrollada", 500, None, None),
    "20": ("Bastón de esquí", 1250, None, None),
    "21": ("Bastón de esquí", 1250, None, None),
    "22": ("Esterilla enrollada", 600, None, None),
    "23": ("Mochila de montaña", 700, None, None),
    "24": ("Rueda de coche", 650, None, None),
    "25": ("Caja de herramientas", 500, None, None),
    "C1": ("Cajas de cartón", None, None, None),
    "C2": ("Tablas de surf y paddle", None, None, None),
    "C3": ("Martillo y llave inglesa", None, None, None),
    "C4": ("Taladro y guantes", None, None, None),
    "C5": ("Esquís y snowboard", None, None, None),
    "C6": ("Acampada", None, None, None),
    "C7": ("Manguera y rueda", None, None, None),
})
lam("20C", {
    "01": ("Hombre cargando una caja", 900, None, None),
    "02": ("Mujer con taladro", 900, None, None),
    "03": ("Mujer midiendo con cinta métrica", 1100, None, None),
    "04": ("Hombre agachado con llave", 800, None, None),
})

if __name__ == "__main__":
    import json, sys
    out = {}
    for k, v in N.items():
        if k.endswith("+"):
            out.setdefault(k[:-1], {})["unir"] = v
        elif v == F:
            out.setdefault(k, {})["fuera"] = True
        else:
            n, mm, pared, capa = v
            d = out.setdefault(k, {})
            d["nombre"] = n
            if mm: d["mm"] = mm
            if pared: d["pared"] = pared
            if capa: d["capa"] = capa
    json.dump(out, open(sys.argv[1], "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print(len(out), "entradas")
