//! Lightweight UI localization. English strings are the lookup keys; when the
//! active UI language is Spanish the table below supplies the translation.
//! Unknown keys fall back to the English original, so partial coverage never
//! breaks the interface.

use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiLang {
    En,
    Es,
}

impl UiLang {
    #[allow(dead_code)]
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "es" | "es_mx" | "es_es" | "spanish" | "español" | "espanol" => Self::Es,
            _ => Self::En,
        }
    }

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Es => "Español",
        }
    }
}

static UI_LANG: AtomicU8 = AtomicU8::new(0);

pub fn set_ui_language(lang: UiLang) {
    UI_LANG.store(
        match lang {
            UiLang::En => 0,
            UiLang::Es => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn ui_language() -> UiLang {
    if UI_LANG.load(Ordering::Relaxed) == 1 {
        UiLang::Es
    } else {
        UiLang::En
    }
}

pub fn is_spanish() -> bool {
    ui_language() == UiLang::Es
}

/// Resolves the configured UI language setting (`auto`, `en`, `es`).
/// `auto` follows the process locale (`PACE_UI_LANG`, `LC_ALL`, `LC_MESSAGES`, `LANG`).
pub fn resolve_language(setting: &str) -> UiLang {
    match setting.trim().to_ascii_lowercase().as_str() {
        "en" => UiLang::En,
        "es" => UiLang::Es,
        _ => {
            for var in ["PACE_UI_LANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
                if let Ok(val) = std::env::var(var)
                    && !val.trim().is_empty()
                {
                    let code = val.split(['.', '@']).next().unwrap_or("");
                    return UiLang::from_code(code);
                }
            }
            UiLang::En
        }
    }
}

/// English -> Spanish translation table. Keep keys byte-identical to the
/// literals rendered by the UI.
const ES_TABLE: &[(&str, &str)] = &[
    // Shared labels
    ("palette", "paleta"),
    ("stats", "estadísticas"),
    ("settings", "ajustes"),
    ("shortcuts", "atajos"),
    ("english", "inglés"),
    ("spanish", "español"),
    ("restart test", "reiniciar prueba"),
    ("command palette", "paleta de comandos"),
    ("back (esc)", "volver (esc)"),
    ("export csv", "exportar csv"),
    ("clear", "borrar"),
    ("confirm clear?", "¿confirmar borrado?"),
    ("words", "palabras"),
    ("time", "tiempo"),
    ("punctuation", "puntuación"),
    ("numbers", "números"),
    ("practice", "práctica"),
    ("raw", "bruto"),
    ("characters", "caracteres"),
    ("consistency", "consistencia"),
    ("acc", "prec"),
    ("wpm", "ppm"),
    ("acc", "prec"),
    ("test type", "tipo de prueba"),
    (
        "practice missed words  ·  p",
        "practicar palabras falladas  ·  p",
    ),
    ("no missed words", "sin palabras falladas"),
    ("next test  ·  esc", "prueba nueva  ·  esc"),
    ("repeat test  ·  enter", "repetir prueba  ·  enter"),
    ("stats  ·  s", "estadísticas  ·  s"),
    (
        "test failed (wrong word)",
        "prueba fallida (palabra incorrecta)",
    ),
    (
        "test failed (wrong key)",
        "prueba fallida (tecla incorrecta)",
    ),
    (
        "test failed ({wpm} < {} wpm)",
        "prueba fallida ({wpm} < {} ppm)",
    ),
    (
        "test failed ({acc_str} < {}%)",
        "prueba fallida ({acc_str} < {}%)",
    ),
    ("raw", "bruto"),
    ("off", "desactivado"),
    ("on", "activado"),
    ("show", "mostrar"),
    ("hide", "ocultar"),
    ("Normal", "Normal"),
    ("Expert", "Experto"),
    ("Master", "Maestro"),
    ("normal", "normal"),
    ("expert", "experto"),
    ("master", "maestro"),
    // Categories / tabs
    ("Preferences", "Preferencias"),
    ("Appearance", "Apariencia"),
    ("Typing", "Escritura"),
    ("Sound", "Sonido"),
    ("Shortcuts", "Atajos"),
    ("About", "Acerca de"),
    ("General", "General"),
    ("Visual", "Visual"),
    ("Behavior", "Comportamiento"),
    ("Audio", "Audio"),
    ("Navigation", "Navegación"),
    ("Results", "Resultados"),
    ("Application", "Aplicación"),
    ("Updates", "Actualizaciones"),
    ("Mode", "Modo"),
    ("Caret", "Cursor"),
    ("Action", "Acción"),
    ("Stats", "Estadísticas"),
    ("Settings", "Ajustes"),
    // Settings search + header
    ("Search", "Buscar"),
    ("Search settings", "Buscar ajustes"),
    ("Search...", "Buscar..."),
    ("Search commands", "Buscar comandos"),
    ("No matching commands", "Sin comandos coincidentes"),
    ("Clear search", "Limpiar búsqueda"),
    ("Back to app", "Volver a la app"),
    (
        "Filtering settings for \"{}\"",
        "Ajustes filtrados por \"{}\"",
    ),
    (
        "No settings match \"{}\"",
        "Ningún ajuste coincide con \"{}\"",
    ),
    ("Confirm reset?", "¿Confirmar reinicio?"),
    ("Reset defaults", "Restaurar valores"),
    (
        "Theme palette, font scale, alignment, and cursor style",
        "Paleta de tema, escala de fuente, alineación y estilo del cursor",
    ),
    (
        "Test rules, word lists, modifiers, and fail thresholds",
        "Reglas de prueba, listas de palabras, modificadores y umbrales de fallo",
    ),
    (
        "Mechanical key-click packs and audio gain",
        "Paquetes de clics mecánicos y ganancia de audio",
    ),
    (
        "Keyboard controls available anywhere in pace",
        "Controles de teclado disponibles en cualquier parte de pace",
    ),
    (
        "Application version, renderer, and local config details",
        "Versión de la aplicación, renderizador y configuración local",
    ),
    (
        "Customize preferences, theme, and default behavior",
        "Personaliza preferencias, tema y comportamiento predeterminado",
    ),
    // Settings rows
    ("Caret style", "Estilo del cursor"),
    (
        "Choose how the active typing cursor is drawn",
        "Elige cómo se dibuja el cursor de escritura activo",
    ),
    ("Line", "Línea"),
    ("Block", "Bloque"),
    ("Underline", "Subrayado"),
    ("Theme", "Tema"),
    (
        "Color palette across pace (Shift+Tab)",
        "Paleta de colores de pace (Shift+Tab)",
    ),
    ("Font size", "Tamaño de fuente"),
    (
        "Scale typing arena text (Ctrl+= / - / 0)",
        "Escala el texto del área de escritura (Ctrl+= / - / 0)",
    ),
    ("UI scale", "Escala de interfaz"),
    (
        "Follow OS text scaling or lock interface zoom",
        "Sigue la escala de texto del sistema o fija el zoom",
    ),
    ("Font family", "Tipografía"),
    (
        "Choose any installed monospace font from your system",
        "Elige cualquier fuente monoespaciada instalada en el sistema",
    ),
    ("Text align", "Alineación de texto"),
    ("Text alignment", "Alineación de texto"),
    (
        "Horizontal alignment across typing lines",
        "Alineación horizontal de las líneas de escritura",
    ),
    ("Left", "Izquierda"),
    ("Center", "Centro"),
    ("Right", "Derecha"),
    ("Justify", "Justificado"),
    ("Test width", "Ancho de prueba"),
    (
        "Narrower lines reduce eye travel; wider lines show more words",
        "Las líneas estrechas reducen el recorrido visual; las anchas muestran más palabras",
    ),
    ("Normal (960px)", "Normal (960px)"),
    ("Wide (1250px)", "Ancho (1250px)"),
    ("Max (1600px)", "Máximo (1600px)"),
    ("Smooth caret", "Cursor suave"),
    (
        "Glide horizontally between characters while typing",
        "Desliza horizontalmente entre caracteres al escribir",
    ),
    ("Shortcut hints", "Pistas de atajos"),
    (
        "Show esc and tab key hints above the homepage footer",
        "Muestra pistas de teclas esc y tab sobre el pie de la pantalla de inicio",
    ),
    ("Transparent background", "Fondo transparente"),
    (
        "Show the desktop behind Pace. Your compositor controls the blur.",
        "Muestra el escritorio detrás de Pace. Tu compositor controla el desenfoque.",
    ),
    ("Background opacity", "Opacidad del fondo"),
    (
        "Lower values show more of the desktop behind Pace",
        "Valores bajos muestran más del escritorio detrás de Pace",
    ),
    ("Default mode", "Modo predeterminado"),
    (
        "Count completed words or run a countdown timer",
        "Cuenta palabras completadas o corre un temporizador",
    ),
    ("Words", "Palabras"),
    ("Time", "Tiempo"),
    ("Length", "Longitud"),
    (
        "Default word count or duration in seconds",
        "Cantidad de palabras o duración en segundos",
    ),
    ("Language", "Idioma"),
    (
        "Word list used when generating new tests",
        "Lista de palabras para generar pruebas nuevas",
    ),
    ("Punctuation", "Puntuación"),
    (
        "Add capitalization, commas, periods, and quotes",
        "Añade mayúsculas, comas, puntos y comillas",
    ),
    ("Numbers", "Números"),
    (
        "Mix numeric tokens into the typing stream",
        "Mezcla números en el flujo de escritura",
    ),
    ("Difficulty", "Dificultad"),
    (
        "Classic typing test experience",
        "Experiencia clásica de prueba de escritura",
    ),
    (
        "Fail if you submit (Space) an incorrect word",
        "Falla si envías (Espacio) una palabra incorrecta",
    ),
    (
        "Fail on a single incorrect key (100% accuracy)",
        "Falla con una sola tecla incorrecta (100 % de precisión)",
    ),
    ("Min accuracy", "Precisión mínima"),
    ("Minimum accuracy", "Precisión mínima"),
    (
        "Fail the test immediately below this threshold",
        "Falla la prueba al bajar de este umbral",
    ),
    ("Min speed", "Velocidad mínima"),
    ("Minimum speed", "Velocidad mínima"),
    (
        "Fail the test if net WPM drops below this threshold",
        "Falla la prueba si las ppm netas caen bajo este umbral",
    ),
    ("Off", "Desactivado"),
    ("Sound pack", "Paquete de sonido"),
    (
        "Mechanical switch clicks, plays a sample on change",
        "Clics de interruptor mecánico, suena una muestra al cambiar",
    ),
    (
        "Key press sounds, plays a sample on change",
        "Sonidos al pulsar, reproduce una muestra al cambiar",
    ),
    ("Rubber Keys", "Rubber Keys"),
    (
        "Play soft rubber key press sound on key press",
        "Reproduce el sonido suave de tecla de goma al pulsar",
    ),
    ("Audio status", "Estado del audio"),
    ("Volume", "Volumen"),
    (
        "Output gain for keystroke audio feedback",
        "Ganancia de salida para el audio de las pulsaciones",
    ),
    ("Interface language", "Idioma de la interfaz"),
    ("Auto", "Automático"),
    ("Follow system locale", "Sigue el idioma del sistema"),
    ("Español", "Español"),
    ("English", "Inglés"),
    // Dropdown headings / a11y names
    ("Themes", "Temas"),
    ("Alignment", "Alineación"),
    ("Arena width", "Ancho del área"),
    ("Languages", "Idiomas"),
    ("Sound packs", "Paquetes de sonido"),
    // Slider / card meta
    ("Caret style: {label}", "Estilo del cursor: {label}"),
    ("Compact", "Compacto"),
    (
        "Fits more words per line across smaller screens.",
        "Caben más palabras por línea en pantallas pequeñas.",
    ),
    ("Balanced", "Equilibrado"),
    (
        "Default reading scale with comfortable line spacing.",
        "Escala de lectura predeterminada con interlineado cómodo.",
    ),
    ("Large", "Grande"),
    (
        "Generous glyph clarity for relaxed typing sessions.",
        "Glifos claros para sesiones relajadas.",
    ),
    ("Extra large", "Extra grande"),
    (
        "High-visibility text for wide displays.",
        "Texto de alta visibilidad para pantallas anchas.",
    ),
    ("Focus", "Enfoque"),
    (
        "Maximum scale for single-line immersion.",
        "Escala máxima para inmersión en una sola línea.",
    ),
    ("Muted", "Silencio"),
    (
        "Silence keystroke feedback while keeping pack selected.",
        "Silencia el audio de pulsaciones pero mantiene el paquete seleccionado.",
    ),
    ("Quiet", "Suave"),
    (
        "Subtle tactile clicks for low-noise environments.",
        "Clics táctiles sutiles para entornos silenciosos.",
    ),
    ("Medium", "Medio"),
    (
        "Balanced keystroke feedback at half output gain.",
        "Audio equilibrado a la mitad de ganancia.",
    ),
    ("Loud", "Fuerte"),
    (
        "Crisp, forward mechanical switch clicks.",
        "Clics mecánicos nítidos y directos.",
    ),
    ("Full", "Máximo"),
    (
        "Maximum output gain for keystroke audio.",
        "Ganancia máxima para el audio de pulsaciones.",
    ),
    // About / updates
    (
        "Minimalist native typing test",
        "Prueba de escritura nativa minimalista",
    ),
    ("Renderer", "Renderizador"),
    ("GPU-accelerated UI runtime", "Interfaz acelerada por GPU"),
    ("Active theme", "Tema activo"),
    ("Config file", "Archivo de configuración"),
    (
        "Check GitHub Releases for newer versions",
        "Busca versiones nuevas en GitHub Releases",
    ),
    ("Check now", "Comprobar ahora"),
    (
        "Checking GitHub Releases...",
        "Consultando GitHub Releases...",
    ),
    ("Checking", "Comprobando"),
    ("You are up to date (v{})", "Estás al día (v{})"),
    ("Check again", "Comprobar de nuevo"),
    (
        "v{} is available to install in-app (or via `pace update`)",
        "La v{} está disponible para instalar desde la app (o con `pace update`)",
    ),
    ("Release notes", "Notas de versión"),
    ("Could not check ({err})", "No se pudo comprobar ({err})"),
    ("Retry", "Reintentar"),
    ("Checking for updates", "Comprobando actualizaciones"),
    ("Checking for updates...", "Comprobando actualizaciones..."),
    ("What's new", "Novedades"),
    ("Close what's new", "Cerrar novedades"),
    ("Check for updates", "Buscar actualizaciones"),
    ("Check automatically", "Comprobar automáticamente"),
    (
        "Look for new releases in the background at startup",
        "Busca versiones nuevas en segundo plano al iniciar",
    ),
    (
        "Check for updates automatically",
        "Buscar actualizaciones automáticamente",
    ),
    (
        "Show changelog after updates",
        "Mostrar novedades tras actualizar",
    ),
    ("Show after updates", "Mostrar tras actualizar"),
    (
        "Display What's new once on launch after upgrading",
        "Muestra Novedades una vez al abrir tras actualizar",
    ),
    (
        "Hide What's new popup after updates",
        "Oculta el aviso de novedades tras actualizar",
    ),
    (
        "Review changes included in this version",
        "Revisa los cambios de esta versión",
    ),
    ("Got it", "Entendido"),
    ("Dismiss notification", "Descartar notificación"),
    (
        "Dismiss update notification",
        "Descartar aviso de actualización",
    ),
    ("Up to date · v{}", "Al día · v{}"),
    ("Update check failed", "Falló la comprobación"),
    ("v{} available", "v{} disponible"),
    ("Updating to v{}...", "Actualizando a v{}..."),
    ("v{version} ready", "v{version} lista"),
    ("Update failed", "Falló la actualización"),
    ("Installing update", "Instalando actualización"),
    ("Restart", "Reiniciar"),
    ("Update", "Actualizar"),
    // Shortcuts tab
    ("Open command palette", "Abrir paleta de comandos"),
    ("Cycle next theme", "Cambiar al siguiente tema"),
    ("Open or close settings", "Abrir o cerrar ajustes"),
    ("Restart test / go back", "Reiniciar prueba / volver"),
    ("Delete current word", "Borrar la palabra actual"),
    (
        "Scale or reset font size",
        "Escalar o restablecer el tamaño de fuente",
    ),
    ("Open stats dashboard", "Abrir panel de estadísticas"),
    ("Practice missed words", "Practicar palabras falladas"),
    ("Repeat same test", "Repetir la misma prueba"),
    // Stats dashboard
    ("tests", "pruebas"),
    ("time typing", "tiempo escribiendo"),
    ("words typed", "palabras escritas"),
    ("streak", "racha"),
    ("day", "día"),
    ("days", "días"),
    ("best wpm", "mejor ppm"),
    ("best {}", "mejor {}"),
    ("personal bests", "mejores marcas"),
    ("accuracy", "precisión"),
    ("momentum", "impulso"),
    (
        "peak vs lifetime vs last 10",
        "pico vs histórico vs últimas 10",
    ),
    ("metric", "métrica"),
    ("peak", "pico"),
    ("lifetime", "histórico"),
    ("last 10", "últimas 10"),
    ("history", "historial"),
    ("all", "todas"),
    ("date", "fecha"),
    ("mode", "modo"),
    ("con", "cons"),
    ("chars", "caract"),
    ("no tests recorded yet", "aún no hay pruebas registradas"),
    ("punc", "punt"),
    ("num", "núm"),
    // Heatmap
    ("activity", "actividad"),
    ("less", "menos"),
    ("more", "más"),
    (
        "hover a square to inspect",
        "pasa sobre un cuadro para inspeccionar",
    ),
    ("{} · 0 tests", "{} · 0 pruebas"),
    ("{} · 1 test", "{} · 1 prueba"),
    ("{} · {n} tests", "{} · {n} pruebas"),
    ("1 test in the last year", "1 prueba en el último año"),
    (
        "{period_tests} tests in the last year",
        "{period_tests} pruebas en el último año",
    ),
    ("mon", "lun"),
    ("wed", "mié"),
    ("fri", "vie"),
    ("jan", "ene"),
    ("feb", "feb"),
    ("mar", "mar"),
    ("apr", "abr"),
    ("may", "may"),
    ("jun", "jun"),
    ("jul", "jul"),
    ("aug", "ago"),
    ("sep", "sep"),
    ("oct", "oct"),
    ("nov", "nov"),
    ("dec", "dic"),
    // Chart
    ("err", "err"),
    ("not enough data", "datos insuficientes"),
    ("{} second{sec_suffix}", "{} segundo{sec_suffix}"),
    ("{} wpm", "{} ppm"),
    ("raw {}", "bruto {}"),
    ("{} error{suffix}", "{} error{suffix}"),
    // Palette commands
    (
        "200 common English words (Monkeytype)",
        "200 palabras comunes en inglés (Monkeytype)",
    ),
    (
        "1000 common English words (Monkeytype)",
        "1000 palabras comunes en inglés (Monkeytype)",
    ),
    (
        "5000 common English words (Monkeytype)",
        "5000 palabras comunes en inglés (Monkeytype)",
    ),
    (
        "~10,000 common English words (Monkeytype)",
        "~10,000 palabras comunes en inglés (Monkeytype)",
    ),
    (
        "200 common Spanish words (Monkeytype)",
        "200 palabras comunes en español (Monkeytype)",
    ),
    (
        "1000 common Spanish words (Monkeytype)",
        "1000 palabras comunes en español (Monkeytype)",
    ),
    (
        "5000 common Spanish words (Monkeytype)",
        "5000 palabras comunes en español (Monkeytype)",
    ),
    (
        "~10,000 common Spanish words (Monkeytype)",
        "~10,000 palabras comunes en español (Monkeytype)",
    ),
    (
        "Toggle capitalization, periods, commas, and quotes",
        "Activa mayúsculas, puntos, comas y comillas",
    ),
    (
        "Toggle digits and numbers intermixed with words",
        "Activa dígitos y números intercalados con palabras",
    ),
    (
        "Fail test if you submit an incorrect word",
        "Falla si envías una palabra incorrecta",
    ),
    (
        "Fail test on a single wrong key",
        "Falla con una sola tecla incorrecta",
    ),
    (
        "Do not fail test on low accuracy",
        "No falla por baja precisión",
    ),
    (
        "Fail test immediately if accuracy falls below {acc}%",
        "Falla al instante si la precisión baja de {acc}%",
    ),
    (
        "Do not fail test on low typing speed",
        "No falla por velocidad baja",
    ),
    (
        "Fail test if net speed falls below {speed} WPM",
        "Falla si la velocidad neta baja de {speed} ppm",
    ),
    (
        "Glide or snap between characters",
        "Desliza o salta entre caracteres",
    ),
    ("Cursor shape", "Forma del cursor"),
    ("block", "bloque"),
    ("line", "línea"),
    ("underline", "subrayado"),
    (
        "Use bundled default monospace font stack",
        "Usa la fuente monoespaciada predeterminada incluida",
    ),
    (
        "Switch monospace typeface",
        "Cambia la tipografía monoespaciada",
    ),
    (
        "Default (JetBrainsMono NF)",
        "Predeterminada (JetBrainsMono NF)",
    ),
    ("Compact typing text size", "Tamaño de texto compacto"),
    ("Default typing text size", "Tamaño de texto predeterminado"),
    ("1.25 (30px - default)", "1.25 (30px - predeterminada)"),
    ("Large typing text size", "Tamaño de texto grande"),
    (
        "Extra large typing text size",
        "Tamaño de texto extra grande",
    ),
    ("Huge typing text size", "Tamaño de texto enorme"),
    (
        "Follow OS text scaling",
        "Sigue la escala de texto del sistema",
    ),
    (
        "Lock interface zoom to {pct}%",
        "Fija el zoom de la interfaz en {pct}%",
    ),
    (
        "Show or hide esc and tab hints on the homepage",
        "Muestra u oculta las pistas de esc y tab en la pantalla de inicio",
    ),
    (
        "Show the desktop behind Pace with translucent compositor blur",
        "Muestra el escritorio detrás de Pace con desenfoque del compositor",
    ),
    (
        "Use an opaque theme background",
        "Usa el fondo opaco del tema",
    ),
    ("Left (default)", "Izquierda (predeterminada)"),
    (
        "Align typing test text to the left",
        "Alinea el texto a la izquierda",
    ),
    (
        "Center typing test text horizontally",
        "Centra el texto horizontalmente",
    ),
    (
        "Align typing test text to the right",
        "Alinea el texto a la derecha",
    ),
    (
        "Justify typing test text evenly across lines",
        "Justifica el texto en las líneas",
    ),
    (
        "Normal (960px - default)",
        "Normal (960px - predeterminado)",
    ),
    (
        "Standard compact typing text width",
        "Ancho estándar compacto",
    ),
    (
        "Wider typing text area for larger displays",
        "Área más ancha para pantallas grandes",
    ),
    (
        "Maximum typing text width for ultrawide screens",
        "Ancho máximo para pantallas ultrawide",
    ),
    (
        "Play NovelKeys Cream mechanical switch sound on key press",
        "Reproduce el sonido del interruptor NovelKeys Cream al pulsar",
    ),
    (
        "Play Akko Lavender Purple mechanical switch sound on key press",
        "Reproduce el sonido del interruptor Akko Lavender Purple al pulsar",
    ),
    ("Disable key click sounds", "Desactiva los sonidos de clic"),
    (
        "Adjust sound effects volume",
        "Ajusta el volumen de los efectos",
    ),
    (
        "Check GitHub Releases for newer versions",
        "Busca versiones nuevas en GitHub Releases",
    ),
    (
        "Disable automatic background update checks",
        "Desactiva la búsqueda automática de actualizaciones en segundo plano",
    ),
    (
        "Start a new test with shuffled words",
        "Inicia una prueba nueva con palabras aleatorias",
    ),
    ("Repeat the same word test", "Repite la misma prueba"),
    (
        "View all-time metrics, personal bests, and test history",
        "Consulta métricas globales, mejores marcas e historial",
    ),
    (
        "Themes, font size, caret style, alignment, sounds, and shortcuts",
        "Temas, tamaño de fuente, cursor, alineación, sonidos y atajos",
    ),
    // Theme descriptions
    (
        "Uses the active GTK4 system colors",
        "Usa los colores activos de GTK4 del sistema",
    ),
    (
        "Soft matte charcoal and brushed silver grayscale",
        "Carbón mate suave y gris plata cepillado",
    ),
    (
        "Classic Monkeytype yellow gold on charcoal",
        "Dorado clásico de Monkeytype sobre carbón",
    ),
    (
        "Dark indigo theme celebrating downtown Tokyo",
        "Índigo oscuro inspirado en el centro de Tokio",
    ),
    (
        "Soothing pastel dark theme with lavender mauve accent",
        "Tema oscuro pastel con acento lavanda malva",
    ),
    (
        "Atom-inspired iconic developer theme with deep dark and blue tint",
        "Tema de desarrollador inspirado en Atom, oscuro con tinte azul",
    ),
    (
        "Famous dark theme with electric purple and vibrant pink",
        "Famoso tema oscuro con púrpura eléctrico y rosa vivo",
    ),
    (
        "Arctic, north-bluish clean and elegant color palette",
        "Paleta ártica, azulada y elegante del norte",
    ),
    (
        "Retro groove warm colors with sunny gold accent",
        "Colores cálidos retro con acento dorado soleado",
    ),
    (
        "Warm green-tinted forest palette designed for calm readability",
        "Paleta de bosque verde cálida pensada para leer con calma",
    ),
    (
        "All natural pine, faux fur and cozy dark warmth",
        "Pino natural, piel sintética y calidez oscura y acogedora",
    ),
    (
        "GitHub's classic dark theme with vibrant emerald green",
        "Tema oscuro clásico de GitHub con verde esmeralda vivo",
    ),
    (
        "Crisp cold slate with frosty icy blue accent",
        "Pizarra fría nítida con acento azul helado",
    ),
    (
        "Punchy fresh lime green on sleek industrial slate",
        "Verde lima fresco sobre pizarra industrial",
    ),
    (
        "Cyberpunk hacker dark with glowing neon mint accent",
        "Hacker cyberpunk oscuro con neón menta brillante",
    ),
    (
        "Vintage UNIX console with classic phosphor green",
        "Consola UNIX vintage con verde fósforo clásico",
    ),
    // Audio status
    ("Audio output unavailable", "Salida de audio no disponible"),
    (
        "No audio output device available",
        "No hay dispositivo de salida de audio",
    ),
    // Toasts
    ("Result not saved: {err}", "Resultado no guardado: {err}"),
    (
        "Settings reset to defaults",
        "Ajustes restaurados a los valores predeterminados",
    ),
    (
        "✓ Exported {count} tests to {}",
        "✓ {count} pruebas exportadas a {}",
    ),
    (
        "Failed to export CSV: {err}",
        "Error al exportar CSV: {err}",
    ),
    ("History cleared", "Historial borrado"),
    ("Update failed: {err}", "Falló la actualización: {err}"),
    ("Database unavailable", "Base de datos no disponible"),
    // Changelog
    (
        "Minor fixes and improvements.",
        "Correcciones y mejoras menores.",
    ),
    (
        "Added update check",
        "Comprobación de actualizaciones añadida",
    ),
    ("Faster scroll", "Desplazamiento más rápido"),
    ("Initial release", "Lanzamiento inicial"),
    ("min", "mín"),
    ("seconds", "segundos"),
    (
        "Switch to {limit} words typing test",
        "Cambiar a una prueba de {limit} palabras",
    ),
    (
        "Switch to {limit} seconds timed test",
        "Cambiar a prueba cronometrada de {limit} segundos",
    ),
    ("NK Creams (mechanical)", "NK Creams (mecánico)"),
    ("Akko Lavenders (mechanical)", "Akko Lavenders (mecánico)"),
    (
        "Follow system locale or pick the language of pace",
        "Sigue el idioma del sistema o elige el idioma de pace",
    ),
    ("Use Spanish interface", "Usar la interfaz en español"),
    ("Use English interface", "Usar la interfaz en inglés"),
    ("Next test", "Prueba nueva"),
    ("Repeat test", "Repetir prueba"),
    ("View statistics & history", "Ver estadísticas e historial"),
    ("Open settings", "Abrir ajustes"),
    ("Sound Volume", "Volumen de sonido"),
    ("Show changelog", "Mostrar novedades"),
    ("Auto update check", "Búsqueda automática"),
    ("PB: {pb_wpm:.2}", "récord: {pb_wpm:.2}"),
    (
        "Audio output config unavailable: {e}",
        "Configuración de salida de audio no disponible: {e}",
    ),
    (
        "Audio stream error: {err}",
        "Error del flujo de audio: {err}",
    ),
    (
        "Unsupported audio sample format: {other:?}",
        "Formato de muestra de audio no compatible: {other:?}",
    ),
    (
        "Failed to open audio stream: {e}",
        "No se pudo abrir el flujo de audio: {e}",
    ),
    (
        "Failed to start audio stream: {e}",
        "No se pudo iniciar el flujo de audio: {e}",
    ),
    // Window controls
    ("Restore", "Restaurar"),
    ("Maximize", "Maximizar"),
    ("Minimize", "Minimizar"),
    ("Close", "Cerrar"),
];

fn table() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::with_capacity(ES_TABLE.len());
        for &(en, es) in ES_TABLE {
            m.insert(en, es);
        }
        m
    })
}

/// Looks up a translation for a specific language without reading global state.
#[allow(dead_code)]
pub fn translate(lang: UiLang, en: &str) -> Option<&'static str> {
    match lang {
        UiLang::Es => table().get(en).copied(),
        UiLang::En => None,
    }
}

/// Returns English aliases for a Spanish UI string so search keeps matching
/// the original English keywords (e.g. "Tema" also matches "theme").
pub fn english_aliases(es_text: &str) -> Vec<&'static str> {
    fn reverse() -> &'static HashMap<String, &'static str> {
        static REV: OnceLock<HashMap<String, &'static str>> = OnceLock::new();
        REV.get_or_init(|| {
            let mut map: HashMap<String, &'static str> = HashMap::new();
            for &(en, es) in ES_TABLE {
                if es.contains(' ') || es.contains('{') || es.contains('}') {
                    continue;
                }
                let key = es.to_lowercase();
                map.entry(key).or_insert(en);
            }
            map
        })
    }
    if !is_spanish() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for token in es_text.split(|c: char| !c.is_alphanumeric()) {
        if token.is_empty() {
            continue;
        }
        let lower = token.to_lowercase();
        if let Some(&en) = reverse().get(&lower) {
            out.push(en);
        }
    }
    out
}

/// Translates a static English UI string, keeping the `&'static str` type.
pub fn t(en: &'static str) -> &'static str {
    if !is_spanish() {
        return en;
    }
    table().get(en).copied().unwrap_or(en)
}

/// Translates any English UI string (static or runtime-built).
pub fn tf(en: &str) -> String {
    if !is_spanish() {
        return en.to_owned();
    }
    match table().get(en) {
        Some(&es) => es.to_owned(),
        None => en.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_keys_fall_back_to_english() {
        assert_eq!(translate(UiLang::Es, "algo que no existe"), None);
    }

    #[test]
    fn spanish_lookup_returns_translation() {
        assert_eq!(translate(UiLang::Es, "Theme"), Some("Tema"));
        assert_eq!(translate(UiLang::Es, "Font size"), Some("Tamaño de fuente"));
        assert_eq!(translate(UiLang::En, "Theme"), None);
    }

    #[test]
    fn resolve_language_handles_explicit_and_auto_values() {
        assert_eq!(resolve_language("es"), UiLang::Es);
        assert_eq!(resolve_language("en"), UiLang::En);
        assert_eq!(UiLang::from_code("es_MX"), UiLang::Es);
    }
}
