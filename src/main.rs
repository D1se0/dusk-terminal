// En Windows se compila como aplicación de ventana: no abre una consola detrás de la terminal.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod boxdraw;
mod config;
mod fonts;
mod input;
mod keys;
mod prompt;
mod render;
mod session;
mod settings;
mod theme;
mod ui;

use eframe::egui;

const HELP: &str = "Dusk — terminal creativa y configurable

USO: dusk [opciones] [-e programa [args…]]

  -e, --exec <cmd> [args…]   Ejecuta un programa en vez del shell (debe ir al final)
      --theme <nombre>       Usa una paleta (solo esta sesión)
      --list-themes          Lista las paletas disponibles
      --config-dir           Muestra la carpeta de configuración
  -V, --version              Versión
  -h, --help                 Esta ayuda

Configuración: <config>/dusk/config.toml   Paletas propias: <config>/dusk/themes/*.toml";

fn icon() -> egui::IconData {
    // Cuadrado redondeado ceniza con un rombo naranja: sobrio y reconocible a cualquier tamaño.
    let n = 64usize;
    let mut rgba = vec![0u8; n * n * 4];
    let half = n as f32 / 2.0;
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = (x as f32 + 0.5 - half, y as f32 + 0.5 - half);
            // Distancia con signo a un cuadrado redondeado.
            let (r, s) = (12.0f32, half - 2.0);
            let (qx, qy) = (fx.abs() - (s - r), fy.abs() - (s - r));
            let sd = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r;
            let cover = (0.5 - sd).clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            let i = (y * n + x) * 4;
            let mut col = [0x2b as f32, 0x29 as f32, 0x27 as f32];
            let d = (fx.abs() + fy.abs()) / (n as f32 * 0.30);
            let diamond = (1.0 - d).mul_add(6.0, 0.0).clamp(0.0, 1.0);
            let orange = [0xd9 as f32, 0x77 as f32, 0x57 as f32];
            for c in 0..3 {
                col[c] += (orange[c] - col[c]) * diamond;
                rgba[i + c] = col[c] as u8;
            }
            rgba[i + 3] = (cover * 255.0) as u8;
        }
    }
    egui::IconData { rgba, width: n as u32, height: n as u32 }
}

/// Si se lanzó desde una consola (cmd/PowerShell), la reutiliza para `--help`, `--list-themes`, etc.
#[cfg(windows)]
fn attach_parent_console() {
    unsafe extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
    }
    // ATTACH_PARENT_PROCESS = u32::MAX; falla sin más si no hay consola padre (doble clic).
    unsafe {
        AttachConsole(u32::MAX);
    }
}

fn main() -> eframe::Result {
    #[cfg(windows)]
    attach_parent_console();
    let mut args = std::env::args().skip(1);
    let mut command: Option<(String, Vec<String>)> = None;
    let mut theme_override: Option<String> = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            "-V" | "--version" => {
                println!("dusk {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--list-themes" => {
                for t in theme::all_themes() {
                    println!("{}", t.name);
                }
                return Ok(());
            }
            "--config-dir" => {
                println!("{}", config::config_dir().map(|p| p.display().to_string()).unwrap_or_default());
                return Ok(());
            }
            "--theme" => theme_override = args.next(),
            "-e" | "--exec" => {
                if let Some(p) = args.next() {
                    command = Some((p, args.by_ref().collect()));
                }
            }
            other => {
                eprintln!("Opción desconocida: {other}\n\n{HELP}");
                std::process::exit(2);
            }
        }
    }

    let mut cfg = config::Config::load();
    if let Some(t) = theme_override {
        cfg.theme = t;
    }
    let viewport = egui::ViewportBuilder::default()
        .with_title("Dusk")
        .with_app_id("dusk")
        .with_inner_size([cfg.window_width, cfg.window_height])
        .with_min_inner_size([420.0, 260.0])
        .with_transparent(cfg.transparent)
        .with_clamp_size_to_monitor_size(true)
        .with_icon(icon());
    let options = eframe::NativeOptions { viewport, renderer: eframe::Renderer::Glow, centered: true, ..Default::default() };
    eframe::run_native("Dusk", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, cfg, command)))))
}
