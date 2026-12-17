// Contenido de la web. Todo lo que cambia con el proyecto (roadmap, changelog, cifras) vive aquí
// para poder actualizarlo sin tocar los componentes.
export const REPO = 'https://github.com/D1se0/dusk-terminal';
export const RELEASES = `${REPO}/releases/latest`;

export const STATS = { tests: 61, visual: 8, palettes: 9, presets: 6, actions: 30, platforms: 3 };

export const FEATURES = [
  { tag: 'CORE', t: 'Emulación real', p: 'Motor alacritty_terminal: xterm-256color, truecolor, ratón SGR, pantalla alterna, pegado entre corchetes, OSC 52 y títulos de ventana. vim, htop, top y tmux funcionan como en cualquier terminal seria.', i: 'M4 6h16M4 12h10M4 18h16' },
  { tag: 'DISEÑO', t: 'Hecha para muchas horas', p: 'Fondo gris ceniza cálido, un único acento y contraste WCAG medido por test en cada paleta. Sin neón ni degradados multicolor: pensada para quien pasa el día en la terminal.', i: 'M12 3a9 9 0 1 0 9 9c-5 1-10-4-9-9Z' },
  { tag: 'PROMPT', t: 'Prompts a tu medida', p: 'Seis presets y un editor con plantillas ({user} {host} {cwd} {git} {vpn}…), bloques condicionales y colores de la paleta. Funciona en bash, zsh, fish, PowerShell y cmd sin tocar tus archivos de configuración.', i: 'M5 7l5 5-5 5M12 18h7' },
  { tag: 'TECLADO', t: 'Atajos 100 % editables', p: '30 acciones reasignables con captura de teclas, detección de conflictos y guardado en config.toml. El cambio se refleja al instante en la paleta de comandos, los tooltips y la chuleta F1.', i: 'M3 7h18v10H3zM7 11h.01M11 11h.01M15 11h.01M8 14h8' },
  { tag: 'FLUIDEZ', t: 'Cursor que se desliza', p: 'El cursor viaja suavemente entre celdas, parpadea solo en los cambios de fase y no consume CPU en reposo. Bloque, barra o subrayado.', i: 'M4 12h16M14 6l6 6-6 6' },
  { tag: 'PESTAÑAS', t: 'Pestañas y paleta de comandos', p: 'Pestañas con el título de cada shell, Alt+1…9, y una paleta difusa (Ctrl+Shift+P) para todo: acciones, temas, cursor, zoom…', i: 'M3 8h7l2-3h9v14H3z' },
  { tag: 'BÚSQUEDA', t: 'Historial y enlaces', p: 'Búsqueda en el historial con resaltado y navegación (Enter / Shift+Enter), enlaces clicables con Ctrl+clic y hasta 200 000 líneas de scrollback.', i: 'M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14ZM21 21l-5-5' },
  { tag: 'TIPOGRAFÍA', t: 'JetBrains Mono incluida', p: 'Negrita y cursiva reales, cajas y bloques (─│┌█▀) dibujados geométricamente sin huecos entre celdas, y respaldo de fuentes del sistema para símbolos y CJK.', i: 'M6 5h12M12 5v14M8 19h8' },
  { tag: 'PORTABLE', t: 'Linux · Windows · macOS', p: 'Un solo código Rust. En Windows usa ConPTY, se ejecuta como aplicación de ventana (sin consola detrás) y cada plataforma tiene su CI.', i: 'M3 5h18v11H3zM8 20h8M12 16v4' },
];

export const ANATOMY = [
  { id: 'tabs', t: 'Barra de pestañas', p: 'Pestañas planas con título del shell (OSC 0/2). Clic central o ✕ para cerrar; «+» abre otra con el prompt elegido. Con muchas pestañas se desplazan solas hasta la activa.', box: { top: 3, left: 8, width: '56%', height: 38 } },
  { id: 'accent', t: 'Línea de acento', p: 'La pestaña activa lleva un filete fino de color acento: la única nota de color de la interfaz. Cambia con la paleta (naranja en Claude Ash, verde en Operator…).', box: { top: 0, left: 9, width: 130, height: 10 } },
  { id: 'btns', t: 'Paleta y ajustes', p: 'Dos botones: la paleta de comandos (>_) y el panel de ajustes. Sus tooltips muestran el atajo vigente, incluso si lo has cambiado.', box: { top: 6, right: 8, width: 62, height: 30 } },
  { id: 'term', t: 'Área del terminal', p: 'Rejilla de celdas con selección (arrastre, doble y triple clic), scroll con rueda, Ctrl+rueda para el zoom y menú contextual. Shift+clic selecciona aunque el programa capture el ratón.', box: { top: 52, left: 10, width: '52%', height: 168 } },
  { id: 'panel', t: 'Panel de ajustes', p: 'Redimensionable, con pestañas: Apariencia (paletas y editor), Prompt, Atajos, Terminal y Acerca de. Todo se guarda solo en config.toml.', box: { top: 44, right: 0, width: '37%', bottom: 30 } },
  { id: 'status', t: 'Barra de estado', p: 'Marca, tamaño de la rejilla, posición del historial, modo de pantalla alterna / ratón y, a la derecha, paleta · tamaño de fuente · atajo de la paleta de comandos.', box: { bottom: 0, left: 0, right: 0, height: 28 } },
];

export const MODULES = [
  { f: 'main.rs', p: 'Arranque, CLI (-e, --theme, --list-themes, --config-dir), icono, ventana nativa con OpenGL (glow). En Windows se compila como aplicación de ventana y reutiliza la consola padre si existe.', n: 'ui' },
  { f: 'app.rs', p: 'Estado global: pestañas, acciones, paleta de comandos con puntuación difusa, Keymap, estilo egui derivado de la paleta y lanzamiento del shell con el prompt elegido.', n: 'ui' },
  { f: 'ui.rs', p: 'Interfaz: barras, área de terminal (ratón, teclado, selección, scroll), overlays (paleta, búsqueda, avisos) y ambiente de fondo.', n: 'ui' },
  { f: 'settings.rs', p: 'Panel de ajustes con pestañas, editor de paletas y de prompts, captura de atajos y chuleta F1.', n: 'ui' },
  { f: 'render.rs', p: 'Pinta la rejilla, resuelve colores contra la paleta (índices ANSI y los reservados 252/253), anima el cursor y marca búsquedas y enlaces.', n: 'render' },
  { f: 'boxdraw.rs · fonts.rs', p: 'Cajas y bloques dibujados geométricamente; JetBrains Mono embebida con familias negrita/cursiva y fuentes de respaldo del sistema.', n: 'render' },
  { f: 'session.rs', p: 'Abre el PTY (Unix) o ConPTY (Windows), ejecuta el bucle de eventos de alacritty_terminal y expone escritura, redimensionado, scroll y selección.', n: 'session' },
  { f: 'input.rs', p: 'Convierte teclas y ratón en bytes (CSI/SS3, SGR 1006) y gestiona el pegado entre corchetes.', n: 'session' },
  { f: 'prompt.rs', p: 'Parser de plantillas, vista previa, presets y generación del arranque por shell (bash, zsh, fish, PowerShell, cmd) sin tocar tus rc.', n: 'prompt' },
  { f: 'keys.rs', p: 'Combinaciones, validación, acciones por defecto por sistema operativo y Keymap con detección de conflictos.', n: 'keys' },
  { f: 'theme.rs · config.rs', p: 'Nueve paletas con test de contraste, temas de usuario en TOML y configuración tolerante a errores.', n: 'cfg' },
];

export const CONFIG_REF = [
  { k: 'theme', ty: 'texto', d: '"Claude Ash"', r: 'nombre de paleta', p: 'Paleta activa. Los nombres antiguos (Synthwave, Aurora…) se traducen a su sustituta.' },
  { k: 'font_size', ty: 'número', d: '15.0', r: '8 – 40', p: 'Tamaño de la fuente en puntos. También con Ctrl +/−/0 y Ctrl+rueda.' },
  { k: 'line_height', ty: 'número', d: '1.15', r: '1.0 – 2.0', p: 'Interlineado relativo al alto de la fuente.' },
  { k: 'padding', ty: 'número', d: '10.0', r: '0 – 48', p: 'Margen interior alrededor de la rejilla, en píxeles.' },
  { k: 'opacity', ty: 'número', d: '1.0', r: '0.3 – 1.0', p: 'Opacidad del fondo. Solo se nota con transparent = true y un compositor.' },
  { k: 'transparent', ty: 'booleano', d: 'false', r: '—', p: 'Crea la ventana translúcida. Requiere reiniciar.' },
  { k: 'scrollback', ty: 'entero', d: '10000', r: '0 – 200000', p: 'Líneas de historial conservadas por pestaña.' },
  { k: 'cursor_shape', ty: 'texto', d: '"block"', r: 'block · beam · underline', p: 'Forma del cursor.' },
  { k: 'cursor_blink', ty: 'booleano', d: 'true', r: '—', p: 'Parpadeo del cursor. Solo repinta en los cambios de fase (0 % CPU en reposo).' },
  { k: 'smooth_cursor', ty: 'booleano', d: 'true', r: '—', p: 'Animación de deslizamiento entre celdas.' },
  { k: 'glow', ty: 'booleano', d: 'true', r: '—', p: 'Luz ambiental de un solo tono (el del acento) en la esquina superior izquierda.' },
  { k: 'glow_strength', ty: 'número', d: '0.5', r: '0 – 1', p: 'Intensidad de esa luz. 0 equivale a apagarla.' },
  { k: 'bold_is_bright', ty: 'booleano', d: 'false', r: '—', p: 'La negrita usa la variante brillante de los colores ANSI 0–7.' },
  { k: 'copy_on_select', ty: 'booleano', d: 'false', r: '—', p: 'Copia al portapapeles al terminar de seleccionar.' },
  { k: 'shell', ty: 'texto', d: '""', r: 'ruta o nombre', p: 'Programa a lanzar. Vacío = $SHELL (Unix) o powershell.exe (Windows).' },
  { k: 'shell_args', ty: 'lista', d: '[]', r: '—', p: 'Argumentos del shell. Si no está vacía, Dusk no inyecta el prompt (respeta tu configuración).' },
  { k: 'working_dir', ty: 'texto', d: '""', r: 'ruta', p: 'Directorio inicial. Vacío = carpeta personal.' },
  { k: 'window_width', ty: 'número', d: '1100', r: '300 – 8000', p: 'Ancho inicial de la ventana (se ajusta al monitor).' },
  { k: 'window_height', ty: 'número', d: '680', r: '200 – 8000', p: 'Alto inicial de la ventana.' },
  { k: 'prompt', ty: 'texto', d: '"Dusk"', r: 'preset · propio · "Predeterminado"', p: 'Prompt que se inyecta en las pestañas nuevas. «Predeterminado» no toca el de tu shell.' },
  { k: '[keys]', ty: 'tabla', d: '{}', r: 'id = "Ctrl+Shift+T, …"', p: 'Atajos personalizados: id de acción → combinaciones separadas por coma. Vacío = sin atajo.' },
];

export const CLI = [
  { o: '-e, --exec <cmd> [args…]', p: 'Ejecuta un programa en vez del shell (debe ir al final). Ejemplo: dusk -e htop' },
  { o: '--theme <nombre>', p: 'Usa una paleta solo en esta sesión, sin modificar la configuración.' },
  { o: '--list-themes', p: 'Lista las paletas disponibles (integradas y de usuario).' },
  { o: '--config-dir', p: 'Muestra la carpeta de configuración y sale.' },
  { o: '-V, --version', p: 'Muestra la versión.' },
  { o: '-h, --help', p: 'Ayuda.' },
];

export const PATHS = [
  { os: 'Linux', v: '~/.config/dusk/' },
  { os: 'Windows', v: '%APPDATA%\\dusk\\' },
  { os: 'macOS', v: '~/Library/Application Support/dusk/' },
];

export const FIXED = [
  ['Ctrl+C', 'Interrumpe el programa (^C). En Windows, copia si hay texto seleccionado.'],
  ['Ctrl+V', 'Pega (con pegado entre corchetes si el programa lo soporta).'],
  ['Ctrl+clic', 'Abre el enlace bajo el cursor.'],
  ['Ctrl+rueda', 'Aumenta o reduce la fuente.'],
  ['Doble / triple clic', 'Selecciona palabra / línea.'],
  ['Shift+clic', 'Selecciona aunque el programa use el ratón (vim, htop…).'],
  ['Rueda', 'Desplaza el historial (o la envía al programa en pantalla alterna).'],
];

export const SHELLS = [
  { n: 'bash', m: '--rcfile', p: 'Genera un rcfile que carga /etc/bash.bashrc y tu ~/.bashrc y después define PS1. sudo -i, sudo -s, su y su - conservan el prompt.' },
  { n: 'zsh', m: 'ZDOTDIR', p: 'Un ZDOTDIR temporal carga tu .zshrc y se reafirma en zle-line-init (compatible con oh-my-zsh).' },
  { n: 'fish', m: '--init-command', p: 'Define fish_prompt al arrancar, sin tocar config.fish.' },
  { n: 'PowerShell', m: '-EncodedCommand', p: 'Define la función prompt en Base64 UTF-16 y respeta tu perfil. Ajusta PSReadLine para prompts de varias líneas.' },
  { n: 'cmd', m: '/K prompt', p: 'Usa los códigos nativos de prompt ($P, $E[…). Los tokens dinámicos (git, vpn…) no existen en cmd y se omiten.' },
];

export const TESTS = [
  { q: 'Pruebas unitarias (61)', a: (<><p>Se ejecutan con <code>cargo test</code> en Linux, Windows y macOS (CI). Cubren:</p><ul><li>Paletas: contraste WCAG de texto (≥ 7:1), colores ANSI (≥ 4.5:1 en oscuras, ≥ 3.4:1 en claras) y bright-black.</li><li>Configuración: ida y vuelta TOML y lectura tolerante clave a clave.</li><li>Atajos: formato, validación, conflictos, reasignación y valores por defecto.</li><li>Prompts: parser, avisos, vista previa, escapado por shell y base64.</li><li>Entrada: teclas → bytes, ratón SGR, pegado entre corchetes; búsqueda, URLs y cajas.</li></ul></>) },
  { q: 'Integración con PTY real', a: (<><p>Cada prueba abre un pseudo-terminal de verdad y comprueba la pantalla resultante: salida y colores, UTF-8, redimensionado, título, historial y <kbd>Ctrl</kbd>+<kbd>D</kbd>.</p><ul><li>Prompts en <b>bash</b>, <b>zsh</b> y <b>PowerShell 7</b> reales: rama de git, código de error del comando anterior y caracteres especiales.</li><li><code>sudo -i</code> mantiene el prompt de Dusk en el shell de root.</li></ul></>) },
  { q: 'Pruebas visuales (8 comprobaciones)', a: (<><p><code>scripts/visual_smoke.sh</code> arranca Dusk en un Xvfb, teclea, captura y verifica por píxeles: bloque truecolor, fondo gris cálido sin multicolor, acento naranja por defecto, tema Operator tras cambiarlo desde la paleta de comandos, chuleta F1 y panel de ajustes.</p></>) },
  { q: 'Windows 11 real', a: (<><p>Probado en una máquina virtual con PowerShell 5 y cmd: ConPTY, <kbd>Ctrl</kbd>+<kbd>C</kbd> sobre <code>ping -t</code>, pegado, ajustes, pantalla completa, cambio de paleta en vivo, prompts de ambos shells, chuleta F1 y ausencia de consola detrás de la ventana.</p></>) },
  { q: 'Rendimiento', a: (<><p>Volcado de 3 000 000 de líneas en 1,17 s en Linux. En la VM de Windows (OpenGL por software) 4 000 líneas en 2,78 s. En reposo el consumo es mínimo: no se repinta salvo cambios de fase del cursor, entrada o animaciones.</p></>) },
  { q: 'Lo que aún no está verificado', a: (<><p>Transparencia sobre las pruebas pendientes:</p><ul><li><b>macOS</b>: compila en CI, pero no se ha probado a mano.</li><li><b>AltGr real</b> en distribuciones de teclado de Windows.</li><li>Glifos <b>CJK</b> en la máquina Linux de pruebas (sin fuente CJK instalada).</li></ul></>) },
];

export const MILESTONES = [
  { id: 'm1', status: 'done', when: 'Hito 1', t: 'Cimientos', d: 'La base funcional.', items: [
    ['Emulación real con alacritty_terminal (256 colores, truecolor, ratón SGR, pantalla alterna)'],
    ['Pestañas, paleta de comandos difusa, búsqueda en historial y enlaces clicables'],
    ['Selección, copiar/pegar, zoom y menú contextual'],
    ['Cursor con animación suave y parpadeo sin coste en reposo'],
    ['JetBrains Mono embebida; cajas y bloques dibujados geométricamente'],
    ['Configuración TOML tolerante y paletas de usuario'],
    ['Linux y Windows 11 (ConPTY) con pruebas PTY reales'],
  ] },
  { id: 'm2', status: 'done', when: 'Hito 2 · actual', t: 'Sobria y personal', d: 'Diseño profesional para largas jornadas y control total del usuario.', items: [
    ['Claude Ash por defecto y 9 paletas con contraste WCAG verificado', 'Se acabó el multicolor: un acento por paleta'],
    ['Luz ambiental de un solo tono, ajustable', 'glow_strength de 0 a 1'],
    ['6 prompts predefinidos + editor propio con vista previa', 'bash, zsh, fish, PowerShell y cmd; sin tocar tus rc'],
    ['El prompt sigue a la paleta en vivo', 'Índices de color reservados 252/253'],
    ['Shells de root (sudo -i / su) con el mismo estilo'],
    ['30 atajos editables con detección de conflictos', 'Guardados en [keys] y reflejados en toda la UI'],
    ['Chuleta de atajos (F1) y ajustes con pestañas'],
    ['Windows: ventana sin consola detrás', 'Subsistema «windows» + AttachConsole para el CLI'],
  ] },
  { id: 'm3', status: 'next', when: 'Hito 3 · propuesto', t: 'Trabajo de campo', d: 'Pensado para administración de redes y auditorías.', items: [
    ['Paneles divididos (splits) horizontales y verticales', 'Varias sesiones visibles a la vez'],
    ['Perfiles por shell', 'Bash, PowerShell, WSL o SSH, cada uno con su paleta y prompt'],
    ['Registro de sesión a archivo con marcas de tiempo', 'Útil como evidencia en pruebas de intrusión autorizadas'],
    ['Difusión de teclado a varias pestañas', 'Administrar varios equipos a la vez'],
    ['Marcadores de comando', 'Saltar entre prompts y copiar la salida de un comando'],
    ['Búsqueda con expresiones regulares'],
    ['Importar paletas de Alacritty, iTerm2 y Windows Terminal'],
    ['IP/VPN y latencia en la barra de estado', 'Reutiliza la lógica de {ip} y {vpn}'],
  ] },
  { id: 'm4', status: 'next', when: 'Hito 4 · propuesto', t: 'Pulido y distribución', d: 'Que cualquiera pueda instalarla en un minuto.', items: [
    ['Binarios firmados en Releases para las tres plataformas'],
    ['Paquetes: winget/MSI, .deb/.rpm, AppImage y Homebrew'],
    ['Verificación manual en macOS'],
    ['AltGr, IME y teclados internacionales'],
    ['Interfaz en español e inglés'],
    ['Modo de alto contraste y mejoras de accesibilidad'],
    ['Ligaduras opcionales de la fuente'],
  ] },
  { id: 'm5', status: 'idea', when: 'Ideas', t: 'Exploración', d: 'Sin fecha: se valorará según el uso.', items: [
    ['Gráficos en terminal (Kitty / Sixel)'],
    ['Restaurar sesión al reabrir'],
    ['Sincronizar ajustes entre equipos'],
    ['Scripting y plugins'],
    ['Grabación de sesiones en formato asciinema'],
  ] },
];

export const CHANGELOG = [
  { v: 'Hito 2 · 2026-12-17', t: 'Prompt, atajos y rediseño', l: [
    'Rediseño completo: Claude Ash por defecto y 9 paletas sobrias con contraste medido.',
    'Prompts: presets, editor con vista previa, soporte de 5 shells y shells de root.',
    'Los colores del prompt siguen a la paleta al instante, también en pestañas abiertas.',
    'Atajos editables, guardados en config.toml y reflejados en toda la interfaz; chuleta F1.',
    'Ajustes rediseñados con pestañas. Icono nuevo.',
    'Windows: la aplicación ya no abre una consola detrás.',
  ] },
  { v: 'Hito 1 · 2026-12', t: 'Primera versión', l: [
    'Terminal funcional para Linux y Windows con pestañas, paleta de comandos y búsqueda.',
    'Paletas editables y configuración TOML.',
    'Pruebas PTY reales y prueba visual automatizada.',
  ] },
];

export const FAQ = [
  { q: '¿Funciona en macOS?', a: 'El código es multiplataforma y el CI compila y prueba en macOS, donde los atajos usan Cmd en vez de Ctrl+Shift. Aun así, todavía no se ha verificado a mano en un Mac: es el primer punto del hito de distribución.' },
  { q: '¿Necesita una tarjeta gráfica?', a: 'Dibuja con OpenGL (glow), pero no exige aceleración: funciona con render por software (Mesa llvmpipe), que es como se probó en una VM de Windows y en Xvfb. No usa wgpu.' },
  { q: '¿Modifica mi .bashrc, .zshrc o el perfil de PowerShell?', a: 'No. Dusk arranca el shell con un rcfile/ZDOTDIR/comando temporal en la carpeta de caché, que carga primero tu configuración y después define el prompt. Si pones argumentos propios en shell_args, no se inyecta nada.' },
  { q: '¿Cómo vuelvo a mi prompt original?', a: 'En Ajustes → Prompt elige «Predeterminado», o escribe prompt = "Predeterminado" en config.toml. Solo afecta a las pestañas nuevas.' },
  { q: '¿Por qué Ctrl+C no copia?', a: 'Porque en un terminal Ctrl+C interrumpe el programa. Copia con Ctrl+Shift+C o Ctrl+Insert (en Windows, Ctrl+C también copia cuando hay texto seleccionado).' },
  { q: '¿Cómo creo mi propia paleta?', a: 'Ajustes → Apariencia → «Crear / editar paleta»: cambia los colores con vista previa en vivo y guarda. Se escribe un archivo TOML en la carpeta themes que puedes compartir o versionar.' },
  { q: '¿Qué pasa si config.toml tiene un error?', a: 'La lectura es tolerante: las claves inválidas se ignoran una a una y el resto se conserva. Los valores fuera de rango se limitan a rangos seguros.' },
  { q: '¿Sirve para hacking ético y administración de redes?', a: 'Sí como emulador: pantalla alterna, ratón, 256 colores y truecolor funcionan con vim, htop, tmux o cualquier herramienta de consola, y el prompt puede mostrar tu IP y la de la VPN. Dusk no incluye herramientas de seguridad: ejecuta las que tengas instaladas.' },
  { q: '¿Cómo sigo lo que se va implementando?', a: 'Esta web tiene el roadmap y el changelog; el repositorio publica cada cambio. Las propuestas del roadmap son ideas, no promesas.' },
];

export const INSTALL = {
  linux: {
    req: 'Rust estable ≥ 1.85 (edición 2024) y las bibliotecas de ventana y OpenGL.',
    steps: [
      ['Instala las dependencias (Debian/Ubuntu/Kali)', 'sudo apt-get install -y build-essential pkg-config libxkbcommon-dev libwayland-dev libgl1-mesa-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev'],
      ['Instala Rust (si no lo tienes)', "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"],
      ['Clona y compila', `git clone ${REPO}.git\ncd dusk-terminal\ncargo build --release`],
      ['Ejecuta', './target/release/dusk'],
    ],
  },
  windows: {
    req: 'Rust estable (MSVC o GNU). No necesita nada más: ConPTY viene con Windows 10 1809 o posterior.',
    steps: [
      ['Instala Rust', 'winget install Rustlang.Rustup'],
      ['Clona y compila', `git clone ${REPO}.git\ncd dusk-terminal\ncargo build --release`],
      ['Ejecuta', '.\\target\\release\\dusk.exe'],
      ['O compila desde Linux (cruzado)', 'rustup target add x86_64-pc-windows-gnu\nsudo apt-get install -y mingw-w64\ncargo build --release --target x86_64-pc-windows-gnu'],
    ],
  },
  macos: {
    req: 'Rust estable y las herramientas de línea de comandos de Xcode. Sin verificar a mano todavía (el CI sí compila).',
    steps: [
      ['Instala Rust', "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"],
      ['Clona y compila', `git clone ${REPO}.git\ncd dusk-terminal\ncargo build --release`],
      ['Ejecuta', './target/release/dusk'],
    ],
  },
};

export const DEMO_CONFIG_NOTE = 'Solo se escribe lo que difiere de los valores por defecto.';
