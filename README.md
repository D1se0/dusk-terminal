<div align="center">

<img src="docs/images/banner.png" alt="Dusk — la terminal que no cansa la vista" width="100%">

**La terminal que no cansa la vista.**
Un emulador de terminal escrito 100 % en Rust para Linux, Windows y macOS.

[![CI](https://github.com/D1se0/dusk-terminal/actions/workflows/ci.yml/badge.svg)](https://github.com/D1se0/dusk-terminal/actions/workflows/ci.yml)
[![Web](https://github.com/D1se0/dusk-terminal/actions/workflows/pages.yml/badge.svg)](https://github.com/D1se0/dusk-terminal/actions/workflows/pages.yml)
![Rust](https://img.shields.io/badge/Rust-2024-d97757?logo=rust&logoColor=white)
![Plataformas](https://img.shields.io/badge/Linux%20%C2%B7%20Windows%20%C2%B7%20macOS-444)
![Licencia](https://img.shields.io/badge/licencia-MIT-3a3a3a)

[**Sitio web interactivo**](https://d1se0.github.io/dusk-terminal/) · [Descargas](https://github.com/D1se0/dusk-terminal/releases) · [Roadmap](#roadmap) · [Reportar un problema](https://github.com/D1se0/dusk-terminal/issues)

</div>

---

## Capturas

<p align="center">
  <img src="docs/images/term-claude-ash.png" alt="Dusk con la paleta Claude Ash y el prompt por defecto" width="100%"><br>
  <sub><b>Claude Ash</b> (paleta por defecto): prompt de dos líneas con rama git, colores ANSI y bloques dibujados geométricamente.</sub>
</p>

<table>
  <tr>
    <td width="50%"><img src="docs/images/settings.png" alt="Panel de ajustes con las 9 paletas"><br><sub><b>Ajustes</b> (<code>Ctrl+,</code>): paletas, fuente, prompt, atajos.</sub></td>
    <td width="50%"><img src="docs/images/palette.png" alt="Paleta de comandos"><br><sub><b>Paleta de comandos</b> (<code>Ctrl+Shift+P</code>) con búsqueda difusa.</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/shortcuts.png" alt="Chuleta de atajos F1"><br><sub><b>Chuleta de atajos</b> (<code>F1</code>) con tus valores actuales.</sub></td>
    <td width="50%"><img src="docs/images/term-parchment.png" alt="Paleta clara Parchment"><br><sub>Paleta clara <b>Parchment</b>: el prompt se recolorea con el tema.</sub></td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/images/term-operator.png" alt="Paleta Operator" width="100%"><br><sub><b>Operator</b>: verde sobrio pensado para pentesting.</sub></td>
  </tr>
</table>

## Índice

1. [Qué es Dusk](#qué-es-dusk)
2. [Características](#características)
3. [Instalación y compilación](#instalación-y-compilación)
4. [Uso y línea de comandos](#uso-y-línea-de-comandos)
5. [Configuración (`config.toml`)](#configuración-configtoml)
6. [Paletas de colores](#paletas-de-colores)
7. [Prompts personalizables](#prompts-personalizables)
8. [Atajos de teclado](#atajos-de-teclado)
9. [Arquitectura](#arquitectura)
10. [Pruebas y calidad](#pruebas-y-calidad)
11. [Sitio web](#sitio-web)
12. [Roadmap](#roadmap)
13. [Preguntas frecuentes](#preguntas-frecuentes)
14. [Licencia](#licencia)

## Qué es Dusk

Dusk nace de una idea sencilla: quien pasa ocho horas al día en una consola merece **colores que no cansen**, un **prompt a su gusto** y **atajos que pueda cambiar**. Está pensada para desarrollo, administración de redes y auditorías, y usa un único acento sobre un gris ceniza cálido en lugar del habitual neón multicolor. Los contrastes de cada paleta se comprueban con tests (WCAG).

## Características

| Área | Qué incluye |
|---|---|
| **Emulación** | Basada en [`alacritty_terminal`](https://crates.io/crates/alacritty_terminal): xterm-256color, truecolor, ratón SGR, pantalla alterna, *bracketed paste*, OSC 52, títulos de ventana, historial de hasta 200 000 líneas. |
| **Interfaz** | Pestañas, paleta de comandos con búsqueda difusa, búsqueda en el historial, enlaces clicables (`Ctrl+clic`), menú contextual, zoom (`Ctrl +/-/0`, `Ctrl+rueda`), pantalla completa. |
| **Paletas** | 9 integradas + editor propio con vista previa en vivo. Se guardan como TOML y se pueden compartir. |
| **Prompts** | 6 presets + prompts propios con plantillas, condicionales y colores que **siguen al tema**. Compatible con bash, zsh, fish, PowerShell y cmd **sin tocar tus archivos de configuración**. Los shells root (`sudo -i`, `su -`) conservan el prompt. |
| **Atajos** | 30 acciones reasignables desde Ajustes, con detección de conflictos y chuleta (`F1`). |
| **Detalles** | Cursor con animación suave, destello de campana, cajas y bloques (`─│┌█▀`) dibujados geométricamente (sin huecos), JetBrains Mono incluida con negrita/cursiva reales, respaldo de fuentes para símbolos y CJK, luz ambiental de un solo tono (desactivable). |
| **Windows** | ConPTY (Windows 10 1809+), aplicación de ventana sin consola de fondo. |
| **Render** | OpenGL (`glow`), sin wgpu: arranca incluso con drivers modestos o en máquinas virtuales. |

## Instalación y compilación

Necesitas [Rust](https://rustup.rs) estable reciente (edición 2024).

**Linux**

```bash
sudo apt install libxkbcommon-dev libwayland-dev libgl1-mesa-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev
git clone https://github.com/D1se0/dusk-terminal.git
cd dusk-terminal
cargo build --release
./target/release/dusk
```

**Windows** (PowerShell, con las *Build Tools* de Visual Studio o MSVC instalados)

```powershell
git clone https://github.com/D1se0/dusk-terminal.git
cd dusk-terminal
cargo build --release
.\target\release\dusk.exe
```

**macOS**

```bash
git clone https://github.com/D1se0/dusk-terminal.git
cd dusk-terminal
cargo build --release
./target/release/dusk
```

Cuando existan versiones etiquetadas (`vX.Y.Z`), el workflow *Release* adjunta los binarios a [Releases](https://github.com/D1se0/dusk-terminal/releases).

> En equipos con poca RAM (≈4 GB) limita los trabajos de compilación: `cargo build --release -j2`.

## Uso y línea de comandos

```text
dusk [OPCIONES]

  -e, --exec <CMD> [ARGS…]   ejecuta un comando en lugar del shell
      --theme <NOMBRE>       usa una paleta concreta (no la guarda)
      --list-themes          lista las paletas disponibles y sale
      --config-dir <RUTA>    usa otra carpeta de configuración
  -V, --version              muestra la versión
  -h, --help                 muestra la ayuda
```

```bash
dusk --list-themes
dusk --theme Parchment
dusk -e htop
```

Dónde se guarda todo (`<config>`):

| Sistema | Ruta |
|---|---|
| Linux | `~/.config/dusk/` |
| Windows | `%APPDATA%\dusk\` |
| macOS | `~/Library/Application Support/dusk/` |

Dentro: `config.toml`, `themes/*.toml` y `prompts/*.toml`. La variable de entorno `DUSK_CONFIG_DIR` (o `--config-dir`) cambia la carpeta. Dusk anuncia `TERM=xterm-256color`, `COLORTERM=truecolor` y `TERM_PROGRAM=Dusk`.

## Configuración (`config.toml`)

Se actualiza sola desde Ajustes (`Ctrl+,`) y puedes editarla a mano. Las claves inválidas se ignoran una a una sin perder el resto y los números se limitan a rangos seguros.

```toml
theme = "Claude Ash"
font_size = 15            # 8 – 40
line_height = 1.15        # 1.0 – 2.0
padding = 10              # 0 – 48 px
opacity = 1.0             # 0.3 – 1.0
transparent = false
scrollback = 10000        # hasta 200000
cursor_shape = "block"    # block | beam | underline
cursor_blink = true
smooth_cursor = true
glow = true               # luz ambiental
glow_strength = 0.5       # 0 – 1
bold_is_bright = false
copy_on_select = false
shell = ""                # vacío = el predeterminado del sistema
shell_args = []
working_dir = ""
window_width = 1100
window_height = 680
prompt = "Dusk"           # "Predeterminado" no inyecta nada

[keys]
new_tab = "Ctrl+Alt+N"    # solo se guarda lo que cambias
```

## Paletas de colores

| Nombre | Tipo | Fondo | Texto | Acentos |
|---|---|---|---|---|
| **Claude Ash** | oscura | `#252422` | `#e9e5dc` | `#d97757` / `#a99bd3` |
| **Dusk** | oscura | `#1e1c28` | `#dedbea` | `#9684d6` / `#d9965f` |
| **Graphite** | oscura | `#1f2125` | `#d9dce1` | `#6ea4d8` / `#d4a05a` |
| **Obsidian** | oscura | `#111214` | `#d0d3d8` | `#e08a5b` / `#7f93c9` |
| **Arctic** | oscura | `#242933` | `#d6dce8` | `#86b4d0` / `#d49670` |
| **Operator** | oscura | `#0f1512` | `#c8d6cc` | `#5fb98a` / `#d2a24c` |
| **Rosewood** | oscura | `#221d20` | `#e6dde0` | `#c9788a` / `#c9a66b` |
| **Parchment** | clara | `#f5f1e8` | `#34302a` | `#c4592f` / `#6c60b0` |
| **Porcelain** | clara | `#f6f7f9` | `#2a2f38` | `#2f6fb5` / `#b8651f` |

Una paleta propia es un TOML en `<config>/dusk/themes/` con `name`, `light`, `background`, `foreground`, `cursor`, `selection`, `accent`, `accent2`, `surface` y `ansi` (16 colores). El editor de Ajustes lo crea con vista previa en vivo. Puedes probar los contrastes de todas en el [sitio web](https://d1se0.github.io/dusk-terminal/#paletas).

## Prompts personalizables

Dusk inyecta el prompt al abrir cada pestaña sin modificar tus archivos:

| Shell | Mecanismo |
|---|---|
| bash | `--rcfile` temporal que carga primero tu `~/.bashrc` |
| zsh | `ZDOTDIR` temporal que carga primero tu `.zshrc` |
| fish | `--init-command` |
| PowerShell | `-EncodedCommand` (Base64) |
| cmd | `/K prompt …` |

Los shells root lanzados desde la pestaña (`sudo -i`, `sudo -s`, `su`, `su -`) conservan el prompt mediante funciones envoltorio.

**Presets:** Dusk (por defecto), Minimal, Clásico, Operador, Redes y Desarrollo. Los tuyos son TOML en `<config>/dusk/prompts/`:

```toml
name = "Mi prompt"
template = "{accent}{user}{reset}@{host} {accent2}{cwd}{reset}{?git} ({git}){/} {symbol} "
```

**Los colores siguen al tema.** Los colores con nombre usan la paleta ANSI y dos índices reservados (252 y 253) para `{accent}` / `{accent2}`, que Dusk resuelve al dibujar; por eso cambian al instante al cambiar de paleta. Solo `{#rrggbb}` es un color fijo.

| Token | Descripción |
|---|---|
| `{user}` | Usuario |
| `{host}` | Nombre del equipo |
| `{cwd}` | Carpeta actual (~ para la personal) |
| `{cwd_base}` | Solo el nombre de la carpeta |
| `{git}` | Rama de git (vacío fuera de un repo) |
| `{status}` | Código de salida si el último comando falló |
| `{time}` | Hora HH:MM |
| `{time_s}` | Hora HH:MM:SS |
| `{date}` | Fecha AAAA-MM-DD |
| `{symbol}` | $ (o # si eres root; > en Windows) |
| `{ip}` | IP local principal |
| `{vpn}` | IP de la VPN (tun0/tap0/wg0/tailscale) |
| `{nl}` | Salto de línea |
| `{?git}…{/}` | Bloque solo si hay valor (git, status, ip, vpn, root) |
| `{?!vpn}…{/}` | Bloque solo si NO hay valor |
| `{accent} {ok} {err}…` | Colores de la paleta (accent, accent2, text, dim, ok, err, warn, info, magenta, cyan) |
| `{#ff8800}` | Color RGB exacto |
| `{bold} {italic} {reset}` | Estilos y restablecer |

## Atajos de teclado

En macOS `Ctrl+Shift` pasa a `Cmd`. Todos se pueden cambiar en Ajustes → Atajos; `F1` muestra la chuleta con tus valores actuales.

| Grupo | Acción | Id en `[keys]` |
|---|---|---|
| Pestañas | Nueva pestaña | `new_tab` |
| Pestañas | Cerrar pestaña | `close_tab` |
| Pestañas | Pestaña siguiente | `next_tab` |
| Pestañas | Pestaña anterior | `prev_tab` |
| Pestañas | Ir a la pestaña 1 | `goto_tab_1` |
| Pestañas | Ir a la pestaña 2 | `goto_tab_2` |
| Pestañas | Ir a la pestaña 3 | `goto_tab_3` |
| Pestañas | Ir a la pestaña 4 | `goto_tab_4` |
| Pestañas | Ir a la pestaña 5 | `goto_tab_5` |
| Pestañas | Ir a la pestaña 6 | `goto_tab_6` |
| Pestañas | Ir a la pestaña 7 | `goto_tab_7` |
| Pestañas | Ir a la pestaña 8 | `goto_tab_8` |
| Pestañas | Ir a la pestaña 9 | `goto_tab_9` |
| Edición | Copiar selección | `copy` |
| Edición | Pegar | `paste` |
| Edición | Buscar en el historial | `search` |
| Edición | Borrar historial | `clear_history` |
| Historial | Historial: página arriba | `scroll_page_up` |
| Historial | Historial: página abajo | `scroll_page_down` |
| Historial | Historial: ir al principio | `scroll_top` |
| Historial | Historial: ir al final | `scroll_bottom` |
| Vista | Aumentar fuente | `zoom_in` |
| Vista | Reducir fuente | `zoom_out` |
| Vista | Restablecer fuente | `zoom_reset` |
| Vista | Pantalla completa | `fullscreen` |
| Vista | Siguiente paleta | `next_theme` |
| Vista | Paleta anterior | `prev_theme` |
| Aplicación | Paleta de comandos | `palette` |
| Aplicación | Abrir ajustes | `settings` |
| Aplicación | Mostrar chuleta de atajos | `shortcuts_help` |

Fijos: `Ctrl+C` envía `^C` (en Windows copia si hay texto seleccionado), `Ctrl+V` pega, `Ctrl+clic` abre enlaces, `Shift+clic` selecciona aunque el programa capture el ratón. Las teclas sin Ctrl/Alt/Cmd no pueden ser atajos (se escriben en el terminal) y `Ctrl+C/X/V` están reservados.

## Arquitectura

```text
Shell ⇄ PTY / ConPTY ⇄ alacritty_terminal (hilo) ⇄ Session ⇄ App/UI (egui) → Render → OpenGL (glow)
```

| Módulo | Responsabilidad |
|---|---|
| `main.rs` | Arranque, CLI, icono, ventana nativa |
| `app.rs` | Estado global, pestañas, acciones, paleta de comandos, lanzamiento del shell |
| `ui.rs` | Barras, área de terminal (ratón, teclado, selección), overlays |
| `settings.rs` | Ajustes con pestañas, editores de paletas y prompts, captura de atajos |
| `render.rs` · `boxdraw.rs` | Pintado de la rejilla, colores, cursor, cajas geométricas |
| `session.rs` · `input.rs` | PTY, eventos y traducción teclado/ratón → bytes |
| `theme.rs` · `config.rs` | Paletas y configuración TOML tolerante |
| `keys.rs` · `prompt.rs` | Mapa de atajos y motor de plantillas del prompt |
| `fonts.rs` | JetBrains Mono embebida y respaldo del sistema |

Stack: [`eframe`/`egui`](https://github.com/emilk/egui) 0.38 (OpenGL), `alacritty_terminal` 0.26, `serde` + `toml`.

## Pruebas y calidad

- `cargo test --release` — **61 tests**: paletas (contraste WCAG), configuración, atajos, prompts (parser, vista previa, escapado por shell), teclado→bytes, ratón, URLs, búsqueda, y pruebas con **PTY real** y con **shells reales** (bash, zsh, PowerShell; incluido `sudo -i`).
- `cargo clippy` — sin avisos.
- `scripts/visual_smoke.sh` — prueba visual con Xvfb (8 comprobaciones).
- Verificación manual en Windows 11 (ConPTY, PowerShell, cmd, cambio de tema en vivo).
- CI en Linux, Windows y macOS (`.github/workflows/ci.yml`).

Lo no verificado hasta ahora: macOS en hardware real y Wayland puro.

## Sitio web

La carpeta [`website/`](website) contiene la web (Vite + React) con demostraciones interactivas (laboratorio de prompts, atajos y configuración), arquitectura animada, pruebas y roadmap. Se despliega automáticamente a GitHub Pages con `.github/workflows/pages.yml`.

```bash
cd website
npm install
npm run dev      # desarrollo
npm test         # tests de lógica (paletas, prompts, atajos)
npm run build    # producción en website/dist
```

## Roadmap

Seguimiento detallado y siempre actualizado en el [sitio web](https://d1se0.github.io/dusk-terminal/#roadmap). Resumen:

- ✅ **Hito 1 · Cimientos:** emulación, pestañas, búsqueda, paletas, TOML, ConPTY.
- ✅ **Hito 2 · Sobria y personal:** rediseño, prompts, atajos editables, ajustes, prompt que sigue al tema, root, sin consola en Windows.
- 🛠 **Hito 3 · propuesto:** divisiones de panel, perfiles de shell, sesiones guardadas.
- 💡 **Ideas:** integración de shell (marcas de prompt), imágenes en línea, ligaduras, instaladores.

## Preguntas frecuentes

**¿Por qué Ctrl+C no copia?** Porque envía `^C` al programa; usa `Ctrl+Shift+C` o `Ctrl+Insert`.
**¿Y si config.toml tiene un error?** Se ignora la clave afectada y se mantiene el resto.
**¿Puedo usar mi propio prompt?** Sí; con «Predeterminado» Dusk no inyecta nada.

## Licencia

[MIT](LICENSE) © 2026 D1se0
