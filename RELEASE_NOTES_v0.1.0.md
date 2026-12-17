# Dusk v0.1.0 — primera versión pública

**La terminal que no cansa la vista.** Emulador de terminal 100 % Rust para Linux, Windows y macOS.

## Novedades
- **Emulación real** con `alacritty_terminal`: xterm-256color, truecolor, ratón SGR, pantalla alterna, bracketed paste, OSC 52.
- **9 paletas** sobrias (Claude Ash por defecto, 7 oscuras y 2 claras) con contraste verificado por test, y editor de paletas propio.
- **Prompts personalizables**: 6 presets + plantillas propias; los colores siguen al tema y los shells root (`sudo -i`, `su -`) conservan el prompt. Compatible con bash, zsh, fish, PowerShell y cmd sin tocar tus archivos.
- **30 atajos reasignables** desde Ajustes, con detección de conflictos y chuleta `F1`.
- Pestañas, paleta de comandos, búsqueda en el historial, enlaces clicables, zoom, menú contextual, cursor animado.
- **Windows**: ConPTY y aplicación de ventana, sin consola de fondo.
- Sitio web interactivo: https://d1se0.github.io/dusk-terminal/

## Descargas
| Sistema | Archivo |
|---|---|
| Linux x86_64 | `dusk-linux-x86_64` (`chmod +x` y ejecutar) |
| Windows x86_64 | `dusk-windows-x86_64.exe` |
| macOS Apple Silicon | `dusk-macos-arm64` |

## Notas
- Los binarios no están firmados: Windows SmartScreen o macOS Gatekeeper pueden avisar la primera vez.
- Verificado en Linux y Windows 11; macOS compila en CI pero no se ha probado en hardware real.
- Linux necesita OpenGL y las librerías habituales de X11/Wayland.

Detalles completos en el [README](https://github.com/D1se0/dusk-terminal#readme).
