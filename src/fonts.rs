//! Fuentes: JetBrains Mono incluida (con negrita/cursiva reales) y respaldo del sistema
//! para símbolos, CJK y demás glifos que la fuente principal no cubre.

use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId};
use std::sync::Arc;

pub fn bold_family() -> FontFamily { FontFamily::Name("mono-bold".into()) }
pub fn italic_family() -> FontFamily { FontFamily::Name("mono-italic".into()) }
pub fn bold_italic_family() -> FontFamily { FontFamily::Name("mono-bolditalic".into()) }

pub fn family_for(bold: bool, italic: bool) -> FontFamily {
    match (bold, italic) {
        (false, false) => FontFamily::Monospace,
        (true, false) => bold_family(),
        (false, true) => italic_family(),
        (true, true) => bold_italic_family(),
    }
}

pub fn font_id(size: f32, bold: bool, italic: bool) -> FontId {
    FontId::new(size, family_for(bold, italic))
}

fn system_fallbacks() -> Vec<&'static str> {
    if cfg!(target_os = "windows") {
        vec![
            r"C:\Windows\Fonts\seguisym.ttf",
            r"C:\Windows\Fonts\seguiemj.ttf",
            r"C:\Windows\Fonts\msgothic.ttc",
            r"C:\Windows\Fonts\malgun.ttf",
            r"C:\Windows\Fonts\consola.ttf",
        ]
    } else if cfg!(target_os = "macos") {
        vec![
            "/System/Library/Fonts/Apple Symbols.ttf",
            "/System/Library/Fonts/Menlo.ttc",
            "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
            "/System/Library/Fonts/Hiragino Sans GB.ttc",
            "/System/Library/Fonts/AppleSDGothicNeo.ttc",
        ]
    } else {
        vec![
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
            "/usr/share/fonts/truetype/noto/NotoSansSymbols2-Regular.ttf",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
            "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
            "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
        ]
    }
}

pub fn definitions() -> FontDefinitions {
    let mut fd = FontDefinitions::default();
    let embedded: [(&str, &'static [u8]); 4] = [
        ("jb-regular", include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf")),
        ("jb-bold", include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf")),
        ("jb-italic", include_bytes!("../assets/fonts/JetBrainsMono-Italic.ttf")),
        ("jb-bolditalic", include_bytes!("../assets/fonts/JetBrainsMono-BoldItalic.ttf")),
    ];
    for (name, bytes) in embedded {
        fd.font_data.insert(name.to_string(), Arc::new(FontData::from_static(bytes)));
    }
    let mut fallbacks: Vec<String> = vec![];
    for (i, path) in system_fallbacks().into_iter().enumerate() {
        if let Ok(meta) = std::fs::metadata(path)
            && meta.len() < 40_000_000
                && let Ok(bytes) = std::fs::read(path) {
                    let name = format!("sys-{i}");
                    fd.font_data.insert(name.clone(), Arc::new(FontData::from_owned(bytes)));
                    fallbacks.push(name);
                }
    }
    // Respaldo por defecto de egui (Hack + emoji) al final de cada cadena.
    let defaults: Vec<String> = fd.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
    let chain = |first: &str| -> Vec<String> {
        let mut v = vec![first.to_string()];
        v.extend(defaults.iter().cloned());
        v.extend(fallbacks.iter().cloned());
        v
    };
    fd.families.insert(FontFamily::Monospace, chain("jb-regular"));
    fd.families.insert(bold_family(), chain("jb-bold"));
    fd.families.insert(italic_family(), chain("jb-italic"));
    fd.families.insert(bold_italic_family(), chain("jb-bolditalic"));
    // La interfaz proporcional también recibe los símbolos del sistema como respaldo.
    if let Some(p) = fd.families.get_mut(&FontFamily::Proportional) {
        p.extend(fallbacks.iter().cloned());
    }
    fd
}

pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(definitions());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn families_resolve() {
        let fd = definitions();
        for f in [FontFamily::Monospace, bold_family(), italic_family(), bold_italic_family()] {
            let chain = fd.families.get(&f).expect("familia");
            assert!(chain[0].starts_with("jb-"));
            for name in chain {
                assert!(fd.font_data.contains_key(name), "falta {name}");
            }
        }
        assert_eq!(family_for(true, false), bold_family());
        assert_eq!(family_for(false, false), FontFamily::Monospace);
    }
}
