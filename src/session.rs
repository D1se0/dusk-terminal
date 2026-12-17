//! Una sesión de terminal: emulador (alacritty_terminal) + PTY + hilo de E/S.

use crate::config::{Config, CursorShape};
use crate::prompt::Launch;
use alacritty_terminal::event::{Event, EventListener, Notify, OnResize, WindowSize};
use alacritty_terminal::event_loop::{EventLoop, Msg, Notifier};
use alacritty_terminal::grid::{Dimensions, Scroll};
#[cfg(test)]
use alacritty_terminal::index::Line;
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::{self, Term};
use alacritty_terminal::tty;
use alacritty_terminal::vte::ansi::{CursorShape as AShape, CursorStyle};
use eframe::egui;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

#[derive(Clone)]
pub struct Listener {
    tx: Sender<Event>,
    ctx: egui::Context,
}

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        let _ = self.tx.send(event);
        self.ctx.request_repaint();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub cols: usize,
    pub rows: usize,
}

impl Dimensions for Size {
    fn total_lines(&self) -> usize { self.rows }
    fn screen_lines(&self) -> usize { self.rows }
    fn columns(&self) -> usize { self.cols }
}

pub struct Session {
    pub term: Arc<FairMutex<Term<Listener>>>,
    notifier: Notifier,
    rx: Receiver<Event>,
    pub title: String,
    pub size: Size,
    pub exit_code: Option<i32>,
    pub bell: bool,
    pub id: u64,
    /// Texto que una aplicación pidió guardar en el portapapeles (OSC 52).
    pub clipboard_out: Option<String>,
}

fn alacritty_cursor(c: &Config) -> CursorStyle {
    CursorStyle {
        shape: match c.cursor_shape {
            CursorShape::Block => AShape::Block,
            CursorShape::Beam => AShape::Beam,
            CursorShape::Underline => AShape::Underline,
        },
        blinking: c.cursor_blink,
    }
}

pub fn term_config(c: &Config) -> term::Config {
    term::Config {
        scrolling_history: c.scrollback,
        default_cursor_style: alacritty_cursor(c),
        ..term::Config::default()
    }
}

impl Session {
    /// Atajo para ejecutar un programa concreto (sin prompt de Dusk); útil para pruebas y `-e`.
    pub fn spawn_cmd(
        ctx: &egui::Context,
        cfg: &Config,
        size: Size,
        cell: (u16, u16),
        id: u64,
        command: Option<(String, Vec<String>)>,
    ) -> anyhow::Result<Session> {
        let launch = command.map(|(program, args)| Launch { program, args, ..Launch::default() });
        Self::spawn_launch(ctx, cfg, size, cell, id, launch)
    }

    /// `launch` sustituye al shell configurado (con su entorno y argumentos). `None` = shell por defecto.
    pub fn spawn_launch(
        ctx: &egui::Context,
        cfg: &Config,
        size: Size,
        cell: (u16, u16),
        id: u64,
        launch: Option<Launch>,
    ) -> anyhow::Result<Session> {
        let (tx, rx) = channel();
        let listener = Listener { tx, ctx: ctx.clone() };
        let term = Term::new(term_config(cfg), &size, listener.clone());
        let term = Arc::new(FairMutex::new(term));

        let mut env = HashMap::new();
        env.insert("TERM".to_string(), "xterm-256color".to_string());
        env.insert("COLORTERM".to_string(), "truecolor".to_string());
        env.insert("TERM_PROGRAM".to_string(), "Dusk".to_string());
        env.insert("TERM_PROGRAM_VERSION".to_string(), env!("CARGO_PKG_VERSION").to_string());

        #[allow(unused_variables)]
        let raw_args = launch.as_ref().is_some_and(|l| l.raw_args);
        let shell = match launch {
            Some(l) => {
                env.extend(l.env);
                Some(tty::Shell::new(l.program, l.args))
            }
            None if !cfg.shell.trim().is_empty() => Some(tty::Shell::new(cfg.shell.clone(), cfg.shell_args.clone())),
            None => None,
        };
        let working_directory = if cfg.working_dir.trim().is_empty() {
            dirs::home_dir()
        } else {
            Some(cfg.working_dir.clone().into())
        };
        let opts = tty::Options {
            shell,
            working_directory,
            drain_on_exit: true,
            env,
            #[cfg(target_os = "windows")]
            escape_args: !raw_args,
        };
        let ws = WindowSize { num_lines: size.rows as u16, num_cols: size.cols as u16, cell_width: cell.0, cell_height: cell.1 };
        let pty = tty::new(&opts, ws, id)?;
        let el = EventLoop::new(term.clone(), listener, pty, opts.drain_on_exit, false)?;
        let notifier = Notifier(el.channel());
        el.spawn();
        Ok(Session {
            term,
            notifier,
            rx,
            title: String::new(),
            size,
            exit_code: None,
            bell: false,
            id,
            clipboard_out: None,
        })
    }

    pub fn write(&self, bytes: impl Into<std::borrow::Cow<'static, [u8]>>) {
        self.notifier.notify(bytes);
    }

    pub fn resize(&mut self, size: Size, cell: (u16, u16)) {
        if size == self.size || size.cols < 2 || size.rows < 1 {
            return;
        }
        self.size = size;
        self.term.lock().resize(size);
        let ws = WindowSize { num_lines: size.rows as u16, num_cols: size.cols as u16, cell_width: cell.0, cell_height: cell.1 };
        self.notifier.on_resize(ws);
    }

    pub fn apply_config(&self, cfg: &Config) {
        self.term.lock().set_options(term_config(cfg));
    }

    pub fn scroll(&self, s: Scroll) {
        self.term.lock().scroll_display(s);
    }

    /// Procesa eventos pendientes del emulador. Devuelve `true` si hay que redibujar.
    pub fn pump(&mut self) -> bool {
        let mut dirty = false;
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                Event::Title(t) => self.title = t,
                Event::ResetTitle => self.title.clear(),
                Event::PtyWrite(s) => self.write(s.into_bytes()),
                Event::Bell => self.bell = true,
                Event::ClipboardStore(_, s) => self.clipboard_out = Some(s),
                Event::ColorRequest(_, f) => {
                    // Respuesta neutra para consultas OSC 10/11/12 (fg/bg/cursor).
                    self.write(f(alacritty_terminal::vte::ansi::Rgb { r: 0, g: 0, b: 0 }).into_bytes());
                }
                Event::TextAreaSizeRequest(f) => {
                    let ws = WindowSize { num_lines: self.size.rows as u16, num_cols: self.size.cols as u16, cell_width: 8, cell_height: 16 };
                    self.write(f(ws).into_bytes());
                }
                Event::ChildExit(st) => self.exit_code = Some(st.code().unwrap_or(-1)),
                Event::Exit
                    if self.exit_code.is_none() => {
                        self.exit_code = Some(0);
                    }
                _ => {}
            }
            dirty = true;
        }
        dirty
    }

    /// Texto visible/seleccionado (para pruebas y copiar).
    pub fn selection_text(&self) -> Option<String> {
        self.term.lock().selection_to_string()
    }

    #[cfg(test)]
    /// Todo el texto de la pantalla visible, línea a línea (sin espacios finales).
    pub fn screen_text(&self) -> String {
        let t = self.term.lock();
        let g = t.grid();
        let mut out = String::new();
        for l in 0..g.screen_lines() {
            let row = &g[alacritty_terminal::index::Line(l as i32)];
            let mut s = String::new();
            for c in 0..g.columns() {
                let cell = &row[alacritty_terminal::index::Column(c)];
                if !cell.flags.contains(alacritty_terminal::term::cell::Flags::WIDE_CHAR_SPACER) {
                    s.push(cell.c);
                }
            }
            out.push_str(s.trim_end());
            out.push('\n');
        }
        out
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.notifier.0.send(Msg::Shutdown);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn spawn(cmd: &str, args: &[&str]) -> Session {
        let ctx = egui::Context::default();
        let cfg = Config::default();
        Session::spawn_cmd(&ctx, &cfg, Size { cols: 80, rows: 24 }, (9, 18), 1, Some((cmd.into(), args.iter().map(|s| s.to_string()).collect()))).unwrap()
    }

    fn wait_for(s: &mut Session, what: &str, f: impl Fn(&Session) -> bool) {
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(10) {
            s.pump();
            if f(s) {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("timeout esperando: {what}\npantalla:\n{}", s.screen_text());
    }

    #[cfg(unix)]
    #[test]
    fn runs_command_and_renders_output() {
        let mut s = spawn("sh", &["-c", "printf 'hola \\033[31mmundo\\033[0m\\n'; echo TERM=$TERM COLORTERM=$COLORTERM; exit 3"]);
        wait_for(&mut s, "salida", |s| s.exit_code.is_some() && s.screen_text().contains("COLORTERM"));
        let text = s.screen_text();
        assert!(text.contains("hola mundo"), "{text}");
        assert!(text.contains("TERM=xterm-256color COLORTERM=truecolor"), "{text}");
        assert_eq!(s.exit_code, Some(3));
        // El texto «mundo» debe tener color rojo (ANSI 1).
        use alacritty_terminal::vte::ansi::{Color, NamedColor};
        let t = s.term.lock();
        let c = &t.grid()[Line(0)][alacritty_terminal::index::Column(5)];
        assert_eq!(c.c, 'm');
        assert_eq!(c.fg, Color::Named(NamedColor::Red));
    }

    #[cfg(unix)]
    #[test]
    fn interactive_input_echo_and_resize() {
        let mut s = spawn("cat", &[]);
        s.write(b"ping-123\n".to_vec());
        wait_for(&mut s, "eco", |s| s.screen_text().matches("ping-123").count() >= 2);
        // Redimensionar no debe romper nada y el contenido se conserva.
        s.resize(Size { cols: 40, rows: 10 }, (9, 18));
        assert_eq!(s.term.lock().columns(), 40);
        assert_eq!(s.term.lock().screen_lines(), 10);
        s.write(b"otra\n".to_vec());
        wait_for(&mut s, "eco tras resize", |s| s.screen_text().contains("otra"));
        // Ctrl+D cierra cat.
        s.write(vec![4u8]);
        wait_for(&mut s, "salida de cat", |s| s.exit_code.is_some());
        assert_eq!(s.exit_code, Some(0));
    }

    #[cfg(unix)]
    #[test]
    fn title_and_scrollback() {
        let mut s = spawn("sh", &["-c", "printf '\\033]0;mi-titulo\\007'; i=0; while [ $i -lt 100 ]; do echo linea$i; i=$((i+1)); done; sleep 0.3"]);
        wait_for(&mut s, "título", |s| s.title == "mi-titulo");
        wait_for(&mut s, "fin", |s| s.exit_code.is_some());
        let t = s.term.lock();
        assert!(t.grid().history_size() >= 70, "historial={}", t.grid().history_size());
        drop(t);
        s.scroll(Scroll::Top);
        assert!(s.term.lock().grid().display_offset() > 0);
        s.scroll(Scroll::Bottom);
        assert_eq!(s.term.lock().grid().display_offset(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn utf8_and_wide_chars() {
        let mut s = spawn("sh", &["-c", "printf 'ñandú 日本 ─│█\\n'; sleep 0.2"]);
        wait_for(&mut s, "utf8", |s| s.exit_code.is_some());
        let text = s.screen_text();
        assert!(text.contains("ñandú 日本 ─│█"), "{text}");
    }

    // ---------- Prompt personalizado en shells reales ----------

    fn have(cmd: &str) -> Option<String> {
        std::env::var_os("PATH").and_then(|p| {
            std::env::split_paths(&p).map(|d| d.join(cmd)).find(|f| f.is_file()).map(|f| f.to_string_lossy().into_owned())
        })
    }

    fn spawn_prompt(shell: &str, template: &str, workdir: Option<&std::path::Path>) -> Session {
        let ctx = egui::Context::default();
        let mut cfg = Config::default();
        if let Some(w) = workdir {
            cfg.working_dir = w.to_string_lossy().into_owned();
        }
        let (segs, warn) = crate::prompt::parse(template);
        assert!(warn.is_empty(), "{warn:?}");
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("dusk-init-test-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let mut launch = crate::prompt::build_launch(shell, &[], &segs, &crate::theme::default_theme(), &dir).expect("launch");
        launch.env.insert("DISABLE_AUTO_UPDATE".into(), "true".into());
        launch.env.insert("DISABLE_UPDATE_PROMPT".into(), "true".into());
        Session::spawn_launch(&ctx, &cfg, Size { cols: 100, rows: 24 }, (9, 18), 1, Some(launch)).unwrap()
    }

    fn prompt_roundtrip(shell: &str) {
        let tmp = std::env::temp_dir().join(format!("dusk-repo-{}-{}", std::process::id(), shell.replace('/', "_")));
        std::fs::create_dir_all(&tmp).unwrap();
        let repo = tmp.join("mi-repo");
        std::fs::create_dir_all(&repo).unwrap();
        let git_ok = have("git").is_some()
            && std::process::Command::new("git").args(["init", "-q", "-b", "rama-x"]).current_dir(&repo).status().map(|s| s.success()).unwrap_or(false);
        let tpl = "<{cwd_base}>{?git} ({git}){/}{?status} !{status}{/}{nl}{?!vpn}sin-vpn {/}{symbol} ";
        let mut s = spawn_prompt(shell, tpl, Some(&repo));
        wait_for(&mut s, "primer prompt", |s| {
            let t = s.screen_text();
            t.contains("<mi-repo>") && t.contains("sin-vpn")
        });
        let t = s.screen_text();
        if git_ok {
            assert!(t.contains("<mi-repo> (rama-x)"), "{t}");
        }
        assert!(!t.contains('!'), "no debe mostrar estado en el primer prompt:\n{t}");
        // Un comando que falla con código 7 debe verse en el siguiente prompt.
        s.write(b"sh -c 'exit 7'\r".to_vec());
        wait_for(&mut s, "estado de error", |s| s.screen_text().contains("!7"));
        s.write(b"exit\n".to_vec());
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[cfg(unix)]
    #[test]
    fn custom_prompt_in_bash() {
        if let Some(p) = have("bash") {
            prompt_roundtrip(&p);
        }
    }

    #[cfg(unix)]
    #[test]
    fn root_shell_keeps_dusk_prompt() {
        let Some(bash) = have("bash") else { return };
        let sudo_ok = std::process::Command::new("sudo").args(["-n", "true"]).status().map(|s| s.success()).unwrap_or(false);
        if !sudo_ok {
            return;
        }
        let mut s = spawn_prompt(&bash, "[{user}|{symbol}] ", None);
        wait_for(&mut s, "prompt normal", |s| s.screen_text().contains("|$]"));
        s.write(b"sudo -i\r".to_vec());
        wait_for(&mut s, "prompt de root con estilo Dusk", |s| s.screen_text().contains("[root|#]"));
        s.write(b"exit\r".to_vec());
        wait_for(&mut s, "vuelta al usuario", |s| s.screen_text().matches("|$]").count() >= 2);
        s.write(b"exit\r".to_vec());
    }

    #[cfg(unix)]
    #[test]
    fn custom_prompt_in_zsh() {
        if let Some(p) = have("zsh") {
            prompt_roundtrip(&p);
        }
    }

    #[cfg(unix)]
    #[test]
    fn custom_prompt_in_powershell_core() {
        if let Some(p) = have("pwsh") {
            // pwsh en Linux: ExitCode de un ejecutable nativo; '$?' falso → se muestra el código.
            prompt_roundtrip(&p);
        }
    }

    #[cfg(unix)]
    #[test]
    fn prompt_with_quotes_and_specials_in_bash() {
        if let Some(p) = have("bash") {
            let mut s = spawn_prompt(&p, "it's $HOME `x` \\n {{ok}} {symbol} ", None);
            wait_for(&mut s, "prompt con especiales", |s| s.screen_text().contains("it's $HOME `x` \\n {ok}"));
            s.write(b"exit\n".to_vec());
        }
    }

    #[cfg(windows)]
    #[test]
    fn windows_runs_command() {
        let mut s = spawn("cmd.exe", &["/c", "echo hola-windows"]);
        wait_for(&mut s, "salida", |s| s.screen_text().contains("hola-windows"));
    }

    #[test]
    fn missing_program_is_an_error_or_exits() {
        let ctx = egui::Context::default();
        let cfg = Config::default();
        let r = Session::spawn_cmd(&ctx, &cfg, Size { cols: 80, rows: 24 }, (9, 18), 1, Some(("/no/existe/xyz".into(), vec![])));
        if let Ok(mut s) = r {
            wait_for(&mut s, "salida", |s| s.exit_code.is_some());
        }
    }
}
