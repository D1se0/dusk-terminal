//! Prompts personalizables: plantillas con tokens, presets, prompts del usuario y generación
//! del código de arranque para cada shell (sin tocar los archivos de configuración del usuario).
//!
//! Sintaxis de plantilla:
//! * Variables: `{user} {host} {cwd} {cwd_base} {git} {status} {time} {time_s} {date} {symbol} {ip} {vpn}`
//! * Condicionales: `{?git} … {/}` (solo si hay valor), `{?!git} … {/}` (si no lo hay), también `{?root}`
//! * Colores: `{accent} {accent2} {text} {dim} {ok} {err} {warn} {info} {magenta} {cyan} {#rrggbb}`
//! * Estilos: `{bold} {italic} {reset}`; saltos de línea: `{nl}`; llaves literales: `{{` y `}}`

use crate::theme::{Hex, Theme};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const NATIVE: &str = "Predeterminado";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarKind {
    User,
    Host,
    Cwd,
    CwdBase,
    Git,
    Status,
    Time,
    TimeSec,
    Date,
    Symbol,
    Ip,
    Vpn,
    Root,
}

impl VarKind {
    fn from_name(n: &str) -> Option<VarKind> {
        Some(match n {
            "user" => VarKind::User,
            "host" => VarKind::Host,
            "cwd" => VarKind::Cwd,
            "cwd_base" => VarKind::CwdBase,
            "git" => VarKind::Git,
            "status" => VarKind::Status,
            "time" => VarKind::Time,
            "time_s" => VarKind::TimeSec,
            "date" => VarKind::Date,
            "symbol" => VarKind::Symbol,
            "ip" => VarKind::Ip,
            "vpn" => VarKind::Vpn,
            "root" => VarKind::Root,
            _ => return None,
        })
    }
    /// Valores que pueden estar vacíos (el resto siempre tiene valor).
    fn is_dynamic(self) -> bool {
        matches!(self, VarKind::Git | VarKind::Status | VarKind::Ip | VarKind::Vpn | VarKind::Root)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PColor {
    Named(String),
    Rgb([u8; 3]),
}

const COLOR_NAMES: [&str; 10] = ["accent", "accent2", "text", "dim", "ok", "err", "warn", "info", "magenta", "cyan"];

#[derive(Clone, Debug, PartialEq)]
pub enum Seg {
    Text(String),
    Var(VarKind),
    If { kind: VarKind, negate: bool, body: Vec<Seg> },
    Newline,
    Fg(PColor),
    Bold,
    Italic,
    Reset,
}

pub fn resolve_color(c: &PColor, t: &Theme) -> [u8; 3] {
    match c {
        PColor::Rgb(v) => *v,
        PColor::Named(n) => match n.as_str() {
            "accent" => t.accent.0,
            "accent2" => t.accent2.0,
            "text" => t.foreground.0,
            "dim" => t.ansi[8].0,
            "ok" => t.ansi[2].0,
            "err" => t.ansi[1].0,
            "warn" => t.ansi[3].0,
            "info" => t.ansi[4].0,
            "magenta" => t.ansi[5].0,
            "cyan" => t.ansi[6].0,
            _ => t.foreground.0,
        },
    }
}

/// Interpreta una plantilla. Devuelve los segmentos y los avisos (tokens desconocidos, bloques sin cerrar…).
pub fn parse(template: &str) -> (Vec<Seg>, Vec<String>) {
    let mut warnings = vec![];
    // Pila de bloques abiertos: (kind, negate, segmentos acumulados antes del bloque)
    let mut stack: Vec<(VarKind, bool, Vec<Seg>)> = vec![];
    let mut cur: Vec<Seg> = vec![];
    let mut text = String::new();
    let chars: Vec<char> = template.chars().collect();
    let mut i = 0;
    macro_rules! flush {
        () => {
            if !text.is_empty() {
                cur.push(Seg::Text(std::mem::take(&mut text)));
            }
        };
    }
    while i < chars.len() {
        let c = chars[i];
        if c == '{' && chars.get(i + 1) == Some(&'{') {
            text.push('{');
            i += 2;
        } else if c == '}' && chars.get(i + 1) == Some(&'}') {
            text.push('}');
            i += 2;
        } else if c == '{' {
            let Some(rel) = chars[i + 1..].iter().position(|&x| x == '}') else {
                warnings.push("Falta «}» al final de un token".to_string());
                text.extend(&chars[i..]);
                break;
            };
            let tok: String = chars[i + 1..i + 1 + rel].iter().collect();
            i += rel + 2;
            let tok = tok.trim();
            flush!();
            if tok == "nl" {
                cur.push(Seg::Newline);
            } else if tok == "bold" {
                cur.push(Seg::Bold);
            } else if tok == "italic" {
                cur.push(Seg::Italic);
            } else if tok == "reset" {
                cur.push(Seg::Reset);
            } else if tok == "/" {
                match stack.pop() {
                    Some((kind, negate, mut outer)) => {
                        let body = std::mem::take(&mut cur);
                        outer.push(Seg::If { kind, negate, body });
                        cur = outer;
                    }
                    None => warnings.push("«{/}» sin bloque abierto".to_string()),
                }
            } else if let Some(cond) = tok.strip_prefix('?') {
                let (negate, name) = match cond.strip_prefix('!') {
                    Some(n) => (true, n),
                    None => (false, cond),
                };
                match VarKind::from_name(name) {
                    Some(kind) => {
                        stack.push((kind, negate, std::mem::take(&mut cur)));
                    }
                    None => {
                        warnings.push(format!("Condición desconocida: {{{tok}}}"));
                        cur.push(Seg::Text(format!("{{{tok}}}")));
                    }
                }
            } else if let Some(hex) = tok.strip_prefix('#') {
                match Hex::parse(hex) {
                    Some(h) => cur.push(Seg::Fg(PColor::Rgb(h.0))),
                    None => {
                        warnings.push(format!("Color inválido: {{{tok}}}"));
                        cur.push(Seg::Text(format!("{{{tok}}}")));
                    }
                }
            } else if COLOR_NAMES.contains(&tok) {
                cur.push(Seg::Fg(PColor::Named(tok.to_string())));
            } else if let Some(k) = VarKind::from_name(tok) {
                cur.push(Seg::Var(k));
            } else {
                warnings.push(format!("Token desconocido: {{{tok}}}"));
                cur.push(Seg::Text(format!("{{{tok}}}")));
            }
        } else {
            text.push(c);
            i += 1;
        }
    }
    flush!();
    while let Some((kind, negate, mut outer)) = stack.pop() {
        warnings.push("Hay un bloque «{?…}» sin cerrar con «{/}»".to_string());
        let body = std::mem::take(&mut cur);
        outer.push(Seg::If { kind, negate, body });
        cur = outer;
    }
    (cur, warnings)
}

// ---------------------------------------------------------------- Vista previa

#[derive(Clone, Debug)]
pub struct Sample {
    pub user: String,
    pub host: String,
    pub cwd: String,
    pub cwd_base: String,
    pub git: Option<String>,
    pub status: Option<i32>,
    pub ip: Option<String>,
    pub vpn: Option<String>,
    pub root: bool,
}

impl Default for Sample {
    fn default() -> Self {
        Sample {
            user: "operador".into(),
            host: "lab-01".into(),
            cwd: "~/proyectos/auditoria".into(),
            cwd_base: "auditoria".into(),
            git: Some("main".into()),
            status: None,
            ip: Some("192.168.1.24".into()),
            vpn: Some("10.10.14.7".into()),
            root: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub text: String,
    pub color: [u8; 3],
    pub bold: bool,
    pub italic: bool,
}

fn sample_value(k: VarKind, s: &Sample) -> Option<String> {
    Some(match k {
        VarKind::User => s.user.clone(),
        VarKind::Host => s.host.clone(),
        VarKind::Cwd => s.cwd.clone(),
        VarKind::CwdBase => s.cwd_base.clone(),
        VarKind::Git => return s.git.clone(),
        VarKind::Status => return s.status.filter(|c| *c != 0).map(|c| c.to_string()),
        VarKind::Time => "14:32".into(),
        VarKind::TimeSec => "14:32:07".into(),
        VarKind::Date => "2026-12-17".into(),
        VarKind::Symbol => if s.root { "#" } else { "$" }.into(),
        VarKind::Ip => return s.ip.clone(),
        VarKind::Vpn => return s.vpn.clone(),
        VarKind::Root => return s.root.then(|| "root".to_string()),
    })
}

/// Renderiza la plantilla con valores de ejemplo: una lista de líneas, cada una con tramos coloreados.
pub fn preview(segs: &[Seg], theme: &Theme, sample: &Sample) -> Vec<Vec<Span>> {
    struct St {
        color: [u8; 3],
        bold: bool,
        italic: bool,
        lines: Vec<Vec<Span>>,
    }
    fn go(segs: &[Seg], theme: &Theme, sample: &Sample, st: &mut St) {
        let push = |st: &mut St, text: String| {
            if text.is_empty() {
                return;
            }
            let span = Span { text, color: st.color, bold: st.bold, italic: st.italic };
            st.lines.last_mut().unwrap().push(span);
        };
        for s in segs {
            match s {
                Seg::Text(t) => push(st, t.clone()),
                Seg::Var(k) => {
                    if let Some(v) = sample_value(*k, sample) {
                        push(st, v);
                    }
                }
                Seg::If { kind, negate, body } => {
                    let present = sample_value(*kind, sample).is_some();
                    if present != *negate {
                        go(body, theme, sample, st);
                    }
                }
                Seg::Newline => st.lines.push(vec![]),
                Seg::Fg(c) => st.color = resolve_color(c, theme),
                Seg::Bold => st.bold = true,
                Seg::Italic => st.italic = true,
                Seg::Reset => {
                    st.color = theme.foreground.0;
                    st.bold = false;
                    st.italic = false;
                }
            }
        }
    }
    let mut st = St { color: theme.foreground.0, bold: false, italic: false, lines: vec![vec![]] };
    go(segs, theme, sample, &mut st);
    st.lines
}

pub fn count_newlines(segs: &[Seg]) -> usize {
    segs.iter()
        .map(|s| match s {
            Seg::Newline => 1,
            Seg::If { body, .. } => count_newlines(body),
            _ => 0,
        })
        .sum()
}

fn uses(segs: &[Seg], kind: VarKind) -> bool {
    segs.iter().any(|s| match s {
        Seg::Var(k) => *k == kind,
        Seg::If { kind: k, body, .. } => *k == kind || uses(body, kind),
        _ => false,
    })
}

// ---------------------------------------------------------------- Shells

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellKind {
    Bash,
    Zsh,
    Fish,
    PowerShell,
    Cmd,
    Other,
}

pub fn detect_shell(program: &str) -> ShellKind {
    // Se separan ambos tipos de barra para reconocer rutas de Windows también desde otros sistemas.
    let name = program.trim().trim_matches('"').rsplit(['/', '\\']).next().unwrap_or("").to_lowercase();
    let stem = name.strip_suffix(".exe").unwrap_or(&name).to_string();
    match stem.as_str() {
        "bash" => ShellKind::Bash,
        "zsh" => ShellKind::Zsh,
        "fish" => ShellKind::Fish,
        "powershell" | "pwsh" => ShellKind::PowerShell,
        "cmd" => ShellKind::Cmd,
        _ => ShellKind::Other,
    }
}

/// Shell que se usaría por defecto en este sistema.
pub fn default_shell() -> String {
    if cfg!(windows) {
        "powershell.exe".into()
    } else {
        std::env::var("SHELL").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/bin/sh".into())
    }
}

fn sgr_rgb(c: [u8; 3]) -> String {
    format!("38;2;{};{};{}", c[0], c[1], c[2])
}

/// Índices de la paleta de 256 colores reservados para los acentos del tema. El terminal los
/// resuelve con la paleta activa, así el prompt cambia de color al cambiar de tema (incluso en
/// pestañas ya abiertas y en shells de root).
pub const ACCENT_IDX: u8 = 252;
pub const ACCENT2_IDX: u8 = 253;

/// Código SGR de un color: los colores con nombre usan índices (siguen al tema); `#rrggbb` es fijo.
fn color_sgr(c: &PColor) -> String {
    match c {
        PColor::Rgb(v) => sgr_rgb(*v),
        PColor::Named(n) => match n.as_str() {
            "accent" => format!("38;5;{ACCENT_IDX}"),
            "accent2" => format!("38;5;{ACCENT2_IDX}"),
            "dim" => "90".into(),
            "ok" => "32".into(),
            "err" => "31".into(),
            "warn" => "33".into(),
            "info" => "34".into(),
            "magenta" => "35".into(),
            "cyan" => "36".into(),
            _ => "39".into(),
        },
    }
}

/// Secuencia SGR para un segmento de estilo.
fn style_sgr(s: &Seg, _theme: &Theme) -> Option<String> {
    Some(match s {
        Seg::Fg(c) => color_sgr(c),
        Seg::Bold => "1".into(),
        Seg::Italic => "3".into(),
        Seg::Reset => "0".into(),
        _ => return None,
    })
}

fn sq(s: &str) -> String {
    // Comilla simple POSIX: cerrar, comilla escapada, reabrir.
    s.replace('\'', "'\\''")
}

fn zsh_text(t: &str) -> String {
    let mut o = String::new();
    for c in t.chars() {
        match c {
            '%' => o.push_str("%%"),
            '\\' => o.push_str("\\\\"),
            '$' => o.push_str("\\$"),
            '`' => o.push_str("\\`"),
            _ => o.push(c),
        }
    }
    sq(&o)
}

fn posix_var_name(k: VarKind) -> &'static str {
    match k {
        VarKind::Git => "__dusk_git",
        VarKind::Status => "__dusk_st_show",
        VarKind::Ip => "__dusk_ip",
        VarKind::Vpn => "__dusk_vpn",
        VarKind::Root => "__dusk_root",
        _ => "",
    }
}

const POSIX_HELPERS: &str = r#"__dusk_compute() {
  __dusk_git=''; __dusk_ip=''; __dusk_vpn=''; __dusk_root=''
  [ "$(id -u 2>/dev/null)" = 0 ] && __dusk_root=root
  if [ -n "$__dusk_need_git" ]; then
    __dusk_git=$(git symbolic-ref --short -q HEAD 2>/dev/null || git rev-parse --short HEAD 2>/dev/null)
  fi
  if [ -n "$__dusk_need_ip" ]; then
    __dusk_ip=$(hostname -I 2>/dev/null | cut -d' ' -f1)
    [ -z "$__dusk_ip" ] && __dusk_ip=$(ipconfig getifaddr en0 2>/dev/null)
  fi
  if [ -n "$__dusk_need_vpn" ]; then
    for __d in tun0 tun1 tap0 wg0 tailscale0; do
      __dusk_vpn=$(ip -4 -o addr show dev "$__d" 2>/dev/null | awk '{print $4}' | cut -d/ -f1)
      [ -n "$__dusk_vpn" ] && break
    done
  fi
}
"#;

fn need_flags(segs: &[Seg]) -> String {
    let mut s = String::new();
    for (k, n) in [(VarKind::Git, "git"), (VarKind::Ip, "ip"), (VarKind::Vpn, "vpn")] {
        s.push_str(&format!("__dusk_need_{n}={}\n", if uses(segs, k) { "1" } else { "" }));
    }
    s
}

// ---- Bash
//
// `PS1` es una sustitución de comando que imprime el prompt completo (no depende de `PROMPT_COMMAND`,
// que otros scripts, como el de Kali, reescriben). Los bytes 0x01/0x02 marcan texto de ancho cero.

fn emit_bash(segs: &[Seg], theme: &Theme, out: &mut String, ind: usize) {
    let pad = " ".repeat(ind);
    for s in segs {
        match s {
            Seg::Text(t) => out.push_str(&format!("{pad}p+='{}'\n", sq(t))),
            Seg::Newline => out.push_str(&format!("{pad}p+=$'\\n'\n")),
            Seg::Var(k) => {
                let v = match k {
                    VarKind::User => "${USER:-$(id -un)}".to_string(),
                    VarKind::Host => "${HOSTNAME%%.*}".into(),
                    VarKind::Cwd => "${PWD/#$HOME/\\~}".into(),
                    VarKind::CwdBase => "$__dusk_cwdb".into(),
                    VarKind::Time => "$__dusk_time".into(),
                    VarKind::TimeSec => "$__dusk_times".into(),
                    VarKind::Date => "$__dusk_date".into(),
                    VarKind::Symbol => "$__dusk_sym".into(),
                    other => format!("${{{}}}", posix_var_name(*other)),
                };
                out.push_str(&format!("{pad}p+=\"{v}\"\n"));
            }
            Seg::If { kind, negate, body } => {
                if kind.is_dynamic() {
                    let test = if *negate { "-z" } else { "-n" };
                    out.push_str(&format!("{pad}if [ {test} \"${{{}}}\" ]; then\n", posix_var_name(*kind)));
                    emit_bash(body, theme, out, ind + 2);
                    out.push_str(&format!("{pad}fi\n"));
                } else if !*negate {
                    emit_bash(body, theme, out, ind);
                }
            }
            other => {
                if let Some(code) = style_sgr(other, theme) {
                    out.push_str(&format!("{pad}p+=$'\\001\\e[{code}m\\002'\n"));
                }
            }
        }
    }
}

pub fn render_bash(segs: &[Seg], theme: &Theme) -> String {
    let mut body = String::new();
    emit_bash(segs, theme, &mut body, 2);
    format!(
        r#"{helpers}{flags}__dusk_ps1() {{
  local st=$?
  __dusk_st_show=''; [ "$st" != 0 ] && __dusk_st_show=$st
  __dusk_compute
  printf -v __dusk_time '%(%H:%M)T' -1; printf -v __dusk_times '%(%H:%M:%S)T' -1; printf -v __dusk_date '%(%Y-%m-%d)T' -1
  if [ "$PWD" = "$HOME" ]; then __dusk_cwdb='~'; elif [ "$PWD" = / ]; then __dusk_cwdb=/; else __dusk_cwdb=${{PWD##*/}}; fi
  if [ "$(id -u 2>/dev/null)" = 0 ]; then __dusk_sym='#'; else __dusk_sym='$'; fi
  local p=''
{body}  p+=$'\e[0m'
  p+=$'\e]0;'"${{USER:-$(id -un)}}@${{HOSTNAME%%.*}}: ${{PWD/#$HOME/\~}}"$''
  printf '%s' "$p"
}}
PS1='$(__dusk_ps1)'
# Los shells de root (sudo -i, sudo -s, su, su -) conservan el prompt de Dusk.
__dusk_root_shell() {{
  command sudo -H env DUSK_RC="$DUSK_RC" "$(command -v bash)" --rcfile "$DUSK_RC" -i
}}
sudo() {{
  if [ -n "$DUSK_RC" ] && [ -f "$DUSK_RC" ]; then
    case "$*" in
      "-i"|"-s"|"su"|"su -"|"-s -H"|"-H -s"|"-H -i") __dusk_root_shell; return;;
    esac
  fi
  command sudo "$@"
}}
su() {{
  if [ -n "$DUSK_RC" ] && [ -f "$DUSK_RC" ]; then
    case "$*" in
      ""|"-"|"-l") command su ${{1:+-}} -s "$(command -v bash)" -c "exec bash --rcfile '$DUSK_RC' -i"; return;;
    esac
  fi
  command su "$@"
}}
"#,
        helpers = POSIX_HELPERS,
        flags = need_flags(segs),
        body = body
    )
}

// ---- Zsh

fn emit_zsh(segs: &[Seg], theme: &Theme, out: &mut String, ind: usize) {
    let pad = " ".repeat(ind);
    for s in segs {
        match s {
            Seg::Text(t) => out.push_str(&format!("{pad}p+='{}'\n", zsh_text(t))),
            Seg::Newline => out.push_str(&format!("{pad}p+=$'\\n'\n")),
            Seg::Var(k) => {
                let v = match k {
                    VarKind::User => "%n".to_string(),
                    VarKind::Host => "%m".into(),
                    VarKind::Cwd => "%~".into(),
                    VarKind::CwdBase => "%1~".into(),
                    VarKind::Time => "%T".into(),
                    VarKind::TimeSec => "%*".into(),
                    VarKind::Date => "%D{%Y-%m-%d}".into(),
                    VarKind::Symbol => "%#".into(),
                    other => format!("${{{}}}", posix_var_name(*other)),
                };
                out.push_str(&format!("{pad}p+='{v}'\n"));
            }
            Seg::If { kind, negate, body } => {
                if kind.is_dynamic() {
                    let test = if *negate { "-z" } else { "-n" };
                    out.push_str(&format!("{pad}if [ {test} \"${{{}}}\" ]; then\n", posix_var_name(*kind)));
                    emit_zsh(body, theme, out, ind + 2);
                    out.push_str(&format!("{pad}fi\n"));
                } else if !*negate {
                    emit_zsh(body, theme, out, ind);
                }
            }
            other => {
                if let Some(code) = style_sgr(other, theme) {
                    out.push_str(&format!("{pad}p+=$'%{{\\e[{code}m%}}'\n"));
                }
            }
        }
    }
}

pub fn render_zsh(segs: &[Seg], theme: &Theme) -> String {
    let mut body = String::new();
    emit_zsh(segs, theme, &mut body, 2);
    format!(
        r#"{helpers}{flags}setopt PROMPT_SUBST
__dusk_cap() {{ __dusk_last=$?; }}
__dusk_build() {{
  local st=$__dusk_last
  __dusk_st_show=''; [ "$st" != 0 ] && __dusk_st_show=$st
  __dusk_compute
  local p=''
{body}  p+=$'%{{\e[0m%}}'
  __dusk_prompt=$p
  PROMPT=$p
  print -Pn '\e]0;%n@%m: %~\a'
}}
precmd_functions=(__dusk_cap $precmd_functions __dusk_build)
# Algunos temas reescriben PROMPT en su propio precmd: se reafirma al empezar a editar la línea.
__dusk_line_init() {{ [[ $PROMPT == "$__dusk_prompt" ]] || {{ PROMPT=$__dusk_prompt; zle reset-prompt; }} }}
zle -N zle-line-init __dusk_line_init
"#,
        helpers = POSIX_HELPERS,
        flags = need_flags(segs),
        body = body
    )
}

// ---- Fish

fn fish_q(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
}

fn emit_fish(segs: &[Seg], theme: &Theme, out: &mut String, ind: usize) {
    let pad = " ".repeat(ind);
    for s in segs {
        match s {
            Seg::Text(t) => out.push_str(&format!("{pad}printf '%s' {}\n", fish_q(t))),
            Seg::Newline => out.push_str(&format!("{pad}printf '\\n'\n")),
            Seg::Var(k) => {
                let v = match k {
                    VarKind::User => "$USER".to_string(),
                    VarKind::Host => "(prompt_hostname)".into(),
                    VarKind::Cwd => "(string replace -r \"^$HOME\" '~' -- $PWD)".into(),
                    VarKind::CwdBase => "(if test \"$PWD\" = \"$HOME\"; echo '~'; else; basename $PWD; end)".into(),
                    VarKind::Time => "(date +%H:%M)".into(),
                    VarKind::TimeSec => "(date +%H:%M:%S)".into(),
                    VarKind::Date => "(date +%Y-%m-%d)".into(),
                    VarKind::Symbol => "(if fish_is_root_user; echo '#'; else; echo '$'; end)".into(),
                    VarKind::Git => "$__dusk_git".into(),
                    VarKind::Status => "$__dusk_st_show".into(),
                    VarKind::Ip => "$__dusk_ip".into(),
                    VarKind::Vpn => "$__dusk_vpn".into(),
                    VarKind::Root => "$__dusk_root".into(),
                };
                out.push_str(&format!("{pad}printf '%s' {v}\n"));
            }
            Seg::If { kind, negate, body } => {
                if kind.is_dynamic() {
                    let name = posix_var_name(*kind);
                    let cond = if *negate { format!("test -z \"${name}\"") } else { format!("test -n \"${name}\"") };
                    out.push_str(&format!("{pad}if {cond}\n"));
                    emit_fish(body, theme, out, ind + 2);
                    out.push_str(&format!("{pad}end\n"));
                } else if !*negate {
                    emit_fish(body, theme, out, ind);
                }
            }
            other => {
                if let Some(code) = style_sgr(other, theme) {
                    out.push_str(&format!("{pad}printf '\\e[{code}m'\n"));
                }
            }
        }
    }
}

pub fn render_fish(segs: &[Seg], theme: &Theme) -> String {
    let mut body = String::new();
    emit_fish(segs, theme, &mut body, 2);
    let git = if uses(segs, VarKind::Git) { "set -g __dusk_git (git symbolic-ref --short -q HEAD 2>/dev/null; or git rev-parse --short HEAD 2>/dev/null)" } else { "set -g __dusk_git ''" };
    let ip = if uses(segs, VarKind::Ip) { "set -g __dusk_ip (hostname -I 2>/dev/null | cut -d' ' -f1)" } else { "set -g __dusk_ip ''" };
    let vpn = if uses(segs, VarKind::Vpn) {
        "set -g __dusk_vpn ''; for d in tun0 tun1 tap0 wg0 tailscale0; set -l a (ip -4 -o addr show dev $d 2>/dev/null | awk '{print $4}' | cut -d/ -f1); if test -n \"$a\"; set -g __dusk_vpn $a; break; end; end"
    } else {
        "set -g __dusk_vpn ''"
    };
    format!(
        "function fish_prompt\n  set -l st $status\n  set -g __dusk_st_show ''\n  test $st -ne 0; and set -g __dusk_st_show $st\n  set -g __dusk_root ''\n  fish_is_root_user; and set -g __dusk_root root\n  {git}\n  {ip}\n  {vpn}\n{body}  printf '\\e[0m'\nend\n"
    )
}

// ---- PowerShell

fn ps_q(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

fn emit_ps(segs: &[Seg], theme: &Theme, out: &mut String, ind: usize) {
    let pad = " ".repeat(ind);
    for s in segs {
        match s {
            Seg::Text(t) => out.push_str(&format!("{pad}$p += {}\n", ps_q(t))),
            Seg::Newline => out.push_str(&format!("{pad}$p += \"`n\"\n")),
            Seg::Var(k) => {
                let v = match k {
                    VarKind::User => "[Environment]::UserName".to_string(),
                    VarKind::Host => "[Environment]::MachineName.ToLower()".into(),
                    VarKind::Cwd => "$__cwd".into(),
                    VarKind::CwdBase => "$__cwdb".into(),
                    VarKind::Time => "(Get-Date -Format 'HH:mm')".into(),
                    VarKind::TimeSec => "(Get-Date -Format 'HH:mm:ss')".into(),
                    VarKind::Date => "(Get-Date -Format 'yyyy-MM-dd')".into(),
                    VarKind::Symbol => "$__sym".into(),
                    VarKind::Git => "$__git".into(),
                    VarKind::Status => "$__st".into(),
                    VarKind::Ip => "$__ip".into(),
                    VarKind::Vpn => "$__vpn".into(),
                    VarKind::Root => "$__root".into(),
                };
                out.push_str(&format!("{pad}$p += [string]{v}\n"));
            }
            Seg::If { kind, negate, body } => {
                if kind.is_dynamic() {
                    let var = match kind {
                        VarKind::Git => "$__git",
                        VarKind::Status => "$__st",
                        VarKind::Ip => "$__ip",
                        VarKind::Vpn => "$__vpn",
                        _ => "$__root",
                    };
                    let cond = if *negate { format!("-not {var}") } else { var.to_string() };
                    out.push_str(&format!("{pad}if ({cond}) {{\n"));
                    emit_ps(body, theme, out, ind + 2);
                    out.push_str(&format!("{pad}}}\n"));
                } else if !*negate {
                    emit_ps(body, theme, out, ind);
                }
            }
            other => {
                if let Some(code) = style_sgr(other, theme) {
                    out.push_str(&format!("{pad}$p += $e + '[{code}m'\n"));
                }
            }
        }
    }
}

pub fn render_powershell(segs: &[Seg], theme: &Theme) -> String {
    let mut body = String::new();
    emit_ps(segs, theme, &mut body, 4);
    let extra = count_newlines(segs);
    let need_git = uses(segs, VarKind::Git);
    let need_net = uses(segs, VarKind::Ip) || uses(segs, VarKind::Vpn);
    let need_root = uses(segs, VarKind::Root);
    format!(
        r#"function global:prompt {{
    $__ok = $?
    $__code = $global:LASTEXITCODE
    $e = [char]27
    $__home = [Environment]::GetFolderPath('UserProfile')
    $__loc = (Get-Location).Path
    $__cwd = if ($__loc.StartsWith($__home, [StringComparison]::OrdinalIgnoreCase)) {{ '~' + $__loc.Substring($__home.Length) }} else {{ $__loc }}
    $__cwdb = if ($__loc.TrimEnd('\','/') -ieq $__home.TrimEnd('\','/')) {{ '~' }} else {{ $__l = Split-Path -Leaf $__loc; if ($__l) {{ $__l }} else {{ $__loc }} }}
    $__sym = if ($PSVersionTable.PSVersion.Major -ge 6 -and -not $IsWindows) {{ '$' }} else {{ '>' }}
    $__st = ''
    if (-not $__ok) {{ $__st = if ($__code) {{ [string]$__code }} else {{ '1' }} }}
    $__git = ''
    {git}
    $__ip = ''; $__vpn = ''
    {net}
    $__root = ''
    {root}
    $p = ''
{body}    $p += $e + '[0m'
    $global:LASTEXITCODE = $__code
    return $p
}}
try {{ Set-PSReadLineOption -ExtraPromptLineCount {extra} }} catch {{}}
"#,
        git = if need_git {
            "if (Get-Command git -ErrorAction SilentlyContinue) { $__g = git symbolic-ref --short -q HEAD 2>$null; if (-not $__g) { $__g = git rev-parse --short HEAD 2>$null }; if ($__g) { $__git = [string]$__g } }"
        } else {
            ""
        },
        net = if need_net {
            r#"foreach ($__n in [Net.NetworkInformation.NetworkInterface]::GetAllNetworkInterfaces()) { if ($__n.OperationalStatus -ne 'Up' -or $__n.NetworkInterfaceType -eq 'Loopback') { continue }; foreach ($__a in $__n.GetIPProperties().UnicastAddresses) { if ($__a.Address.AddressFamily -eq 'InterNetwork') { if ($__n.Name -match 'tun|tap|wg|wireguard|vpn|tailscale|zerotier') { if (-not $__vpn) { $__vpn = $__a.Address.ToString() } } elseif (-not $__ip) { $__ip = $__a.Address.ToString() } } } }"#
        } else {
            ""
        },
        root = if need_root {
            "try { if ($IsWindows -or $PSVersionTable.PSVersion.Major -lt 6) { if (([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { $__root = 'root' } } elseif ((id -u) -eq 0) { $__root = 'root' } } catch {}"
        } else {
            ""
        },
        body = body,
        extra = extra
    )
}

// ---- cmd.exe

fn cmd_text(t: &str) -> String {
    let mut o = String::new();
    for c in t.chars() {
        match c {
            '$' => o.push_str("$$"),
            '|' => o.push_str("$B"),
            '<' => o.push_str("$L"),
            '>' => o.push_str("$G"),
            '&' => o.push_str("$A"),
            '^' => o.push_str("^^"),
            '"' => o.push_str("$Q"),
            '\n' => o.push_str("$_"),
            _ => o.push(c),
        }
    }
    o
}

/// Cadena para `prompt` de cmd.exe y los tokens que no se pudieron representar.
pub fn render_cmd(segs: &[Seg], theme: &Theme) -> (String, Vec<VarKind>) {
    fn go(segs: &[Seg], theme: &Theme, out: &mut String, lost: &mut Vec<VarKind>) {
        for s in segs {
            match s {
                Seg::Text(t) => out.push_str(&cmd_text(t)),
                Seg::Newline => out.push_str("$_"),
                Seg::Var(k) => match k {
                    VarKind::User => out.push_str("%USERNAME%"),
                    VarKind::Host => out.push_str("%COMPUTERNAME%"),
                    VarKind::Cwd | VarKind::CwdBase => out.push_str("$P"),
                    VarKind::Time | VarKind::TimeSec => out.push_str("$T"),
                    VarKind::Date => out.push_str("$D"),
                    VarKind::Symbol => out.push_str("$G"),
                    other => lost.push(*other),
                },
                Seg::If { kind, negate, body } => {
                    if kind.is_dynamic() {
                        lost.push(*kind);
                        // Sin valor dinámico: se emite solo el cuerpo de los bloques negados.
                        if *negate {
                            go(body, theme, out, lost);
                        }
                    } else if !*negate {
                        go(body, theme, out, lost);
                    }
                }
                other => {
                    if let Some(code) = style_sgr(other, theme) {
                        out.push_str(&format!("$E[{code}m"));
                    }
                }
            }
        }
    }
    let mut out = String::new();
    let mut lost = vec![];
    go(segs, theme, &mut out, &mut lost);
    out.push_str("$E[0m");
    lost.dedup();
    (out, lost)
}

// ---- Base64 (UTF-16LE) para -EncodedCommand

pub fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for ch in bytes.chunks(3) {
        let b = [ch[0], *ch.get(1).unwrap_or(&0), *ch.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if ch.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if ch.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

pub fn ps_encoded(script: &str) -> String {
    let utf16: Vec<u8> = script.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    base64(&utf16)
}

// ---------------------------------------------------------------- Lanzamiento

#[derive(Clone, Debug, Default)]
pub struct Launch {
    pub program: String,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    /// Windows: pasar los argumentos sin escapar (necesario para `cmd /K prompt …`).
    pub raw_args: bool,
}

pub fn init_dir() -> Option<PathBuf> {
    let d = dirs::cache_dir()?.join("dusk").join("init");
    std::fs::create_dir_all(&d).ok()?;
    Some(d)
}

/// Prepara el arranque del shell con el prompt de Dusk. `None` si no se puede (shell desconocido,
/// argumentos propios del usuario o error al escribir los archivos): se usará el shell tal cual.
pub fn build_launch(shell: &str, user_args: &[String], segs: &[Seg], theme: &Theme, dir: &Path) -> Option<Launch> {
    if !user_args.is_empty() {
        return None;
    }
    let kind = detect_shell(shell);
    let mut env = HashMap::new();
    env.insert("DUSK_PROMPT".to_string(), "1".to_string());
    match kind {
        ShellKind::Bash => {
            let rc = dir.join("bashrc");
            let content = format!(
                "# Generado por Dusk; se sobrescribe en cada arranque.\n[ -f /etc/bash.bashrc ] && . /etc/bash.bashrc\n[ -f /etc/bashrc ] && . /etc/bashrc\n[ -f \"$HOME/.bashrc\" ] && . \"$HOME/.bashrc\"\n{}",
                render_bash(segs, theme)
            );
            std::fs::write(&rc, content).ok()?;
            env.insert("DUSK_RC".into(), rc.to_string_lossy().into());
            Some(Launch { program: shell.into(), args: vec!["--rcfile".into(), rc.to_string_lossy().into(), "-i".into()], env, raw_args: false })
        }
        ShellKind::Zsh => {
            let zd = dir.join("zsh");
            std::fs::create_dir_all(&zd).ok()?;
            std::fs::write(zd.join(".zshenv"), "[ -f \"${DUSK_ORIG_ZDOTDIR:-$HOME}/.zshenv\" ] && source \"${DUSK_ORIG_ZDOTDIR:-$HOME}/.zshenv\"\n").ok()?;
            let rc = format!(
                "# Generado por Dusk.\nZDOTDIR=\"${{DUSK_ORIG_ZDOTDIR:-$HOME}}\"\n[ -f \"$ZDOTDIR/.zshrc\" ] && source \"$ZDOTDIR/.zshrc\"\n{}",
                render_zsh(segs, theme)
            );
            std::fs::write(zd.join(".zshrc"), rc).ok()?;
            if let Ok(orig) = std::env::var("ZDOTDIR") {
                env.insert("DUSK_ORIG_ZDOTDIR".into(), orig);
            }
            env.insert("ZDOTDIR".into(), zd.to_string_lossy().into());
            Some(Launch { program: shell.into(), args: vec![], env, raw_args: false })
        }
        ShellKind::Fish => {
            let script = render_fish(segs, theme);
            Some(Launch { program: shell.into(), args: vec!["--init-command".into(), script], env, raw_args: false })
        }
        ShellKind::PowerShell => {
            let script = render_powershell(segs, theme);
            Some(Launch {
                program: shell.into(),
                args: vec!["-NoLogo".into(), "-NoExit".into(), "-EncodedCommand".into(), ps_encoded(&script)],
                env,
                raw_args: false,
            })
        }
        ShellKind::Cmd => {
            let (p, _) = render_cmd(segs, theme);
            Some(Launch { program: shell.into(), args: vec!["/K".into(), format!("prompt {p}")], env, raw_args: true })
        }
        ShellKind::Other => None,
    }
}

// ---------------------------------------------------------------- Presets y prompts del usuario

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PromptDef {
    pub name: String,
    pub template: String,
    #[serde(skip)]
    pub builtin: bool,
}

pub fn presets() -> Vec<PromptDef> {
    let p = |name: &str, template: &str| PromptDef { name: name.into(), template: template.into(), builtin: true };
    vec![
        p("Dusk", "{dim}╭─{reset}{?root}{err}{/}{?!root}{accent}{/}{bold}{user}{reset}{dim}@{reset}{text}{host}{reset} {accent2}{cwd}{reset}{?git} {dim}en{reset} {ok}{git}{reset}{/}{?status} {err}✘ {status}{reset}{/}{nl}{dim}╰─{reset}{?root}{err}{/}{?!root}{accent}{/}{symbol}{reset} "),
        p("Minimal", "{accent}{cwd_base}{reset}{?git} {dim}{git}{reset}{/}{?status} {err}{status}{reset}{/} {dim}{symbol}{reset} "),
        p("Clásico", "{?root}{err}{/}{?!root}{ok}{/}{bold}{user}@{host}{reset}:{info}{bold}{cwd}{reset}{symbol} "),
        p("Operador", "{dim}┌──({reset}{?root}{err}{/}{?!root}{accent}{/}{bold}{user}@{host}{reset}{dim}){reset}{?vpn}{dim}-[{reset}{warn}{vpn}{reset}{dim}]{reset}{/}{dim}-[{reset}{text}{cwd}{reset}{dim}]{reset}{?status}{dim}-[{reset}{err}{status}{reset}{dim}]{reset}{/}{nl}{dim}└─{reset}{?root}{err}{/}{?!root}{accent}{/}{symbol}{reset} "),
        p("Redes", "{accent}{host}{reset} {dim}│{reset} {text}{ip}{reset}{?vpn} {dim}»{reset} {warn}{vpn}{reset}{/} {dim}│{reset} {accent2}{cwd}{reset}{nl}{dim}{time}{reset} {?root}{err}{/}{?!root}{accent}{/}{symbol}{reset} "),
        p("Desarrollo", "{dim}{time}{reset} {accent}{cwd_base}{reset}{?git} {dim}({reset}{ok}{git}{reset}{dim}){reset}{/}{?status} {err}[{status}]{reset}{/} {accent2}{symbol}{reset} "),
    ]
}

pub fn prompts_dir() -> Option<PathBuf> {
    crate::config::config_dir().map(|d| d.join("prompts"))
}

pub fn load_user_prompts(dir: &Path) -> Vec<PromptDef> {
    let mut out = vec![];
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "toml")
                && let Ok(s) = std::fs::read_to_string(&p)
                    && let Ok(d) = toml::from_str::<PromptDef>(&s)
                        && !d.name.trim().is_empty() {
                            out.push(d);
                        }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn all_prompts() -> Vec<PromptDef> {
    let mut v = presets();
    if let Some(d) = prompts_dir() {
        for u in load_user_prompts(&d) {
            if let Some(slot) = v.iter_mut().find(|x| x.name == u.name) {
                *slot = u;
            } else {
                v.push(u);
            }
        }
    }
    v
}

pub fn is_builtin(name: &str) -> bool {
    name == NATIVE || presets().iter().any(|p| p.name == name)
}

pub fn save_user_prompt(dir: &Path, def: &PromptDef) -> anyhow::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let p = dir.join(crate::theme::file_name_for(&def.name));
    std::fs::write(&p, toml::to_string_pretty(def)?)?;
    Ok(p)
}

pub fn delete_user_prompt(dir: &Path, name: &str) {
    let _ = std::fs::remove_file(dir.join(crate::theme::file_name_for(name)));
}

/// Documentación de tokens para la interfaz: (token, descripción).
pub const TOKEN_HELP: &[(&str, &str)] = &[
    ("{user}", "Usuario"),
    ("{host}", "Nombre del equipo"),
    ("{cwd}", "Carpeta actual (~ para la personal)"),
    ("{cwd_base}", "Solo el nombre de la carpeta"),
    ("{git}", "Rama de git (vacío fuera de un repo)"),
    ("{status}", "Código de salida si el último comando falló"),
    ("{time}", "Hora HH:MM"),
    ("{time_s}", "Hora HH:MM:SS"),
    ("{date}", "Fecha AAAA-MM-DD"),
    ("{symbol}", "$ (o # si eres root; > en Windows)"),
    ("{ip}", "IP local principal"),
    ("{vpn}", "IP de la VPN (tun0/tap0/wg0/tailscale)"),
    ("{nl}", "Salto de línea"),
    ("{?git}…{/}", "Bloque solo si hay valor (git, status, ip, vpn, root)"),
    ("{?!vpn}…{/}", "Bloque solo si NO hay valor"),
    ("{accent} {ok} {err}…", "Colores de la paleta (accent, accent2, text, dim, ok, err, warn, info, magenta, cyan)"),
    ("{#ff8800}", "Color RGB exacto"),
    ("{bold} {italic} {reset}", "Estilos y restablecer"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::default_theme;

    fn plain(lines: &[Vec<Span>]) -> Vec<String> {
        lines.iter().map(|l| l.iter().map(|s| s.text.as_str()).collect()).collect()
    }

    #[test]
    fn parse_basic_tokens_and_literals() {
        let (s, w) = parse("{user}@{host} {{x}} {accent}{cwd}{reset}{nl}{symbol} ");
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(s[0], Seg::Var(VarKind::User));
        assert_eq!(s[1], Seg::Text("@".into()));
        assert!(s.contains(&Seg::Text(" {x} ".into())));
        assert!(s.contains(&Seg::Fg(PColor::Named("accent".into()))));
        assert!(s.contains(&Seg::Newline));
        assert_eq!(s.last(), Some(&Seg::Text(" ".into())));
    }

    #[test]
    fn parse_blocks_nested_and_negated() {
        let (s, w) = parse("{?git}a{?status}b{/}c{/}{?!vpn}d{/}");
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(s.len(), 2);
        let Seg::If { kind, negate, body } = &s[0] else { panic!() };
        assert_eq!((*kind, *negate), (VarKind::Git, false));
        assert_eq!(body.len(), 3); // a, If(status), c
        let Seg::If { kind, negate, .. } = &s[1] else { panic!() };
        assert_eq!((*kind, *negate), (VarKind::Vpn, true));
    }

    #[test]
    fn parse_reports_problems_without_failing() {
        let (s, w) = parse("{nope}{#zzz}{?zzz}x{/}{/}{?git}abierto{cwd");
        assert!(w.len() >= 5, "{w:?}");
        assert!(!s.is_empty());
        let (_, w) = parse("{?git}sin cerrar");
        assert_eq!(w.len(), 1);
    }

    #[test]
    fn all_presets_parse_cleanly_and_preview() {
        let t = default_theme();
        for p in presets() {
            let (segs, w) = parse(&p.template);
            assert!(w.is_empty(), "{}: {w:?}", p.name);
            let lines = plain(&preview(&segs, &t, &Sample::default()));
            assert!(!lines.is_empty() && lines.iter().any(|l| !l.is_empty()), "{}", p.name);
        }
    }

    #[test]
    fn preview_conditionals_follow_sample() {
        let t = default_theme();
        let (segs, _) = parse("{cwd_base}{?git} ({git}){/}{?status} !{status}{/}{?!vpn} sin-vpn{/}");
        let mut s = Sample::default();
        assert_eq!(plain(&preview(&segs, &t, &s))[0], "auditoria (main)");
        s.git = None;
        s.status = Some(2);
        s.vpn = None;
        assert_eq!(plain(&preview(&segs, &t, &s))[0], "auditoria !2 sin-vpn");
        s.status = Some(0);
        assert_eq!(plain(&preview(&segs, &t, &s))[0], "auditoria sin-vpn");
    }

    #[test]
    fn preview_colors_come_from_theme() {
        let t = default_theme();
        let (segs, _) = parse("{accent}A{err}B{#102030}C{reset}D");
        let l = &preview(&segs, &t, &Sample::default())[0];
        assert_eq!(l[0].color, t.accent.0);
        assert_eq!(l[1].color, t.ansi[1].0);
        assert_eq!(l[2].color, [0x10, 0x20, 0x30]);
        assert_eq!(l[3].color, t.foreground.0);
    }

    #[test]
    fn preview_newlines_make_lines() {
        let (segs, _) = parse("a{nl}b{nl}c");
        assert_eq!(plain(&preview(&segs, &default_theme(), &Sample::default())), vec!["a", "b", "c"]);
        assert_eq!(count_newlines(&segs), 2);
    }

    #[test]
    fn base64_known_vectors() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"Man"), "TWFu");
        // "a" en UTF-16LE = 61 00
        assert_eq!(ps_encoded("a"), "YQA=");
    }

    #[test]
    fn detects_shells() {
        assert_eq!(detect_shell("/bin/bash"), ShellKind::Bash);
        assert_eq!(detect_shell("/usr/bin/zsh"), ShellKind::Zsh);
        assert_eq!(detect_shell("fish"), ShellKind::Fish);
        assert_eq!(detect_shell(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe"), ShellKind::PowerShell);
        assert_eq!(detect_shell("pwsh"), ShellKind::PowerShell);
        assert_eq!(detect_shell("CMD.EXE"), ShellKind::Cmd);
        assert_eq!(detect_shell("/bin/dash"), ShellKind::Other);
    }

    #[test]
    fn bash_escaping_is_safe() {
        let (segs, _) = parse("it's $HOME `x` \\n {user}");
        let s = render_bash(&segs, &default_theme());
        // El texto va entre comillas simples (la comilla se cierra/reabre): nada se expande.
        assert!(s.contains(r#"p+='it'\''s $HOME `x` \n '"#), "{s}");
        assert!(s.contains("PS1='$(__dusk_ps1)'"));
    }

    #[test]
    fn cmd_render_maps_tokens_and_reports_lost() {
        let (segs, _) = parse("{accent}{user}@{host}{reset} {cwd}{?git} {git}{/}{nl}{symbol} a|b&c");
        let (p, lost) = render_cmd(&segs, &default_theme());
        assert!(p.starts_with("$E[38;5;"));
        assert!(p.contains("%USERNAME%@%COMPUTERNAME%"));
        assert!(p.contains("$P") && p.contains("$_") && p.contains("$G"));
        assert!(p.contains("a$Bb$Ac"));
        assert!(!p.contains("{git}") && lost.contains(&VarKind::Git));
        assert!(p.ends_with("$E[0m"));
    }

    #[test]
    fn powershell_script_has_prompt_function_and_newline_count() {
        let (segs, _) = parse("{user}{nl}{?git}{git}{/}{symbol} ");
        let s = render_powershell(&segs, &default_theme());
        assert!(s.contains("function global:prompt"));
        assert!(s.contains("-ExtraPromptLineCount 1"));
        assert!(s.contains("git symbolic-ref"));
        assert!(!s.contains("GetAllNetworkInterfaces")); // no se usa ip/vpn
    }

    #[test]
    fn user_prompt_save_load_delete() {
        let dir = std::env::temp_dir().join(format!("dusk-test-prompts-{}", std::process::id()));
        let d = PromptDef { name: "Mi prompt/1".into(), template: "{cwd} {symbol} ".into(), builtin: false };
        let p = save_user_prompt(&dir, &d).unwrap();
        assert!(p.exists());
        std::fs::write(dir.join("roto.toml"), "nada").unwrap();
        let l = load_user_prompts(&dir);
        assert_eq!(l, vec![d.clone()]);
        delete_user_prompt(&dir, &d.name);
        assert!(load_user_prompts(&dir).is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn build_launch_respects_user_args_and_unknown_shells() {
        let (segs, _) = parse("{symbol} ");
        let dir = std::env::temp_dir();
        assert!(build_launch("/bin/bash", &["-l".into()], &segs, &default_theme(), &dir).is_none());
        assert!(build_launch("/bin/dash", &[], &segs, &default_theme(), &dir).is_none());
        let l = build_launch("cmd.exe", &[], &segs, &default_theme(), &dir).unwrap();
        assert!(l.raw_args && l.args[0] == "/K" && l.args[1].starts_with("prompt "));
        let l = build_launch("powershell.exe", &[], &segs, &default_theme(), &dir).unwrap();
        assert!(l.args.contains(&"-EncodedCommand".to_string()));
    }
}
