use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Host stand-in for Android's system font configuration. Skia's Android font
/// manager reads `/system/etc/fonts.xml`, which does not exist on the host, so
/// native text rendering finds no typefaces. Generate an equivalent
/// configuration that points at the host's fonts and redirect the parser's
/// open to it.
const SYSTEM_FONT_CONFIG: &str = "/system/etc/fonts.xml";

fn font_config() -> Option<&'static CStr> {
    static CONFIG: OnceLock<Option<CString>> = OnceLock::new();
    CONFIG
        .get_or_init(|| {
            let path = write_font_config()?;
            CString::new(path.to_string_lossy().into_owned()).ok()
        })
        .as_deref()
}

fn prefix_root() -> Option<PathBuf> {
    if let Some(prefix) = std::env::var_os("WINEDROID_PREFIX").filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(prefix));
    }
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".winedroid").join("default"))
}

fn write_font_config() -> Option<PathBuf> {
    let root = prefix_root()?;
    let directory = root.join("system").join("etc");
    std::fs::create_dir_all(&directory).ok()?;
    let path = directory.join("fonts.xml");
    if path.is_file() && std::fs::read_to_string(&path).is_ok() {
        return Some(path);
    }
    let xml = render_font_config();
    std::fs::write(&path, xml).ok()?;
    Some(path)
}

fn host_font(candidates: &'static [&'static str]) -> Option<&'static str> {
    candidates
        .iter()
        .copied()
        .find(|path| Path::new(path).is_file())
}

fn render_font_config() -> String {
    let sans = host_font(&[
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    ]);
    let sans_bold = host_font(&[
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    ]);
    let sans_italic = host_font(&[
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Oblique.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Italic.ttf",
    ]);
    let serif = host_font(&[
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf",
    ]);
    let mono = host_font(&[
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
    ]);

    let mut xml =
        String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<familyset version=\"21\">\n");
    for name in [
        "sans-serif",
        "Roboto",
        "sans-serif-condensed",
        "sans-serif-medium",
    ] {
        push_family(&mut xml, name, sans, sans_bold, sans_italic);
    }
    push_family(&mut xml, "serif", serif, sans_bold, sans_italic);
    push_family(&mut xml, "monospace", mono, mono, mono);
    xml.push_str("</familyset>\n");
    xml
}

fn push_family(
    xml: &mut String,
    name: &str,
    regular: Option<&str>,
    bold: Option<&str>,
    italic: Option<&str>,
) {
    xml.push_str(&format!("  <family name=\"{name}\">\n"));
    for (weight, style, path) in [
        (400, "normal", regular),
        (700, "normal", bold),
        (400, "italic", italic),
    ] {
        let Some(path) = path else {
            continue;
        };
        xml.push_str(&format!(
            "    <font weight=\"{weight}\" style=\"{style}\">{path}</font>\n"
        ));
    }
    xml.push_str("  </family>\n");
}

fn font_redirects() -> &'static Mutex<HashMap<String, &'static CStr>> {
    static REDIRECTS: OnceLock<Mutex<HashMap<String, &'static CStr>>> = OnceLock::new();
    REDIRECTS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The font parser resolves entries against its base path, which the engine
/// sets to `/fonts`; the config lists host-absolute paths, so strip that base
/// again before opening.
fn redirect_font_base(path: &CStr) -> Option<&'static CStr> {
    let rest = path.to_bytes().strip_prefix(b"/fonts/")?;
    let target = rest.strip_prefix(b"/").unwrap_or(rest);
    let target = format!("/{}", String::from_utf8_lossy(target));
    let mut redirects = font_redirects()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(cached) = redirects.get(&target) {
        return Some(cached);
    }
    let owned: &'static CStr = Box::leak(CString::new(target.clone()).ok()?.into_boxed_c_str());
    redirects.insert(target, owned);
    Some(owned)
}

/// Maps Android system paths the font parser probes onto host files.
pub(crate) fn redirect_system_path(path: &CStr) -> Option<&'static CStr> {
    if let Some(redirected) = redirect_font_base(path) {
        return Some(redirected);
    }
    if path.to_bytes() == SYSTEM_FONT_CONFIG.as_bytes() {
        return font_config();
    }
    if path.to_bytes() == b"/system/etc/system_fonts.xml"
        || path.to_bytes() == b"/system/etc/fallback_fonts.xml"
        || path.to_bytes() == b"/vendor/etc/fallback_fonts.xml"
    {
        return font_config();
    }
    None
}
