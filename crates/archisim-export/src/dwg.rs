//! DWG drawings. They are read natively with `acadrust` (pure Rust, the
//! reader CADCraft uses; versions R13 to R2018), which turns them into a
//! DXF in memory for [`crate::dxf_read`]. When it cannot (a newer or odd
//! file), the free ODA File Converter is used if it is installed.

use std::path::{Path, PathBuf};

/// Where the converter usually is on each system, newest first.
fn candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(p) = std::env::var("ARCHISIM_ODA") {
        out.push(PathBuf::from(p));
    }
    #[cfg(target_os = "windows")]
    for root in ["C:\\Program Files\\ODA", "C:\\Program Files (x86)\\ODA"] {
        if let Ok(dirs) = std::fs::read_dir(root) {
            let mut found: Vec<PathBuf> = dirs
                .flatten()
                .map(|d| d.path().join("ODAFileConverter.exe"))
                .filter(|p| p.exists())
                .collect();
            found.sort();
            found.reverse();
            out.extend(found);
        }
    }
    #[cfg(target_os = "macos")]
    out.push(PathBuf::from(
        "/Applications/ODAFileConverter.app/Contents/MacOS/ODAFileConverter",
    ));
    #[cfg(target_os = "linux")]
    {
        out.push(PathBuf::from("/usr/bin/ODAFileConverter"));
        out.push(PathBuf::from("/usr/local/bin/ODAFileConverter"));
    }
    out
}

/// The converter, if it is installed.
pub fn converter() -> Option<PathBuf> {
    candidates().into_iter().find(|p| p.exists())
}

/// What to tell the person when the DWG cannot be read.
pub const NO_CONVERTER: &str = "Si es de una versión de AutoCAD posterior a 2018, instala el conversor gratuito de la Open Design Alliance (ODA File Converter, opendesign.com/guestfiles/oda_file_converter) y ArchiSim lo usará; o guarda el plano como DXF desde el programa de CAD.";

/// The DXF of a DWG file: read natively, or else converted by the ODA
/// File Converter.
pub fn dwg_to_dxf(path: &Path) -> Result<Vec<u8>, String> {
    match native(path) {
        Ok(dxf) => Ok(dxf),
        Err(e) => match converter() {
            Some(_) => oda(path),
            None => Err(format!("No se pudo leer el DWG ({e}). {NO_CONVERTER}")),
        },
    }
}

/// The DXF of a DWG read by `acadrust`.
pub fn native(path: &Path) -> Result<Vec<u8>, String> {
    let doc = acadrust::DwgReader::from_file(path)
        .map_err(|e| e.to_string())?
        .read()
        .map_err(|e| e.to_string())?;
    acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .map_err(|e| e.to_string())
}

/// The DXF of a DWG, converted by the ODA File Converter.
pub fn oda(path: &Path) -> Result<Vec<u8>, String> {
    let exe = converter().ok_or(NO_CONVERTER)?;
    let name = path
        .file_name()
        .ok_or("El fichero no tiene nombre.")?
        .to_string_lossy()
        .to_string();
    let base = std::env::temp_dir().join(format!("archisim-dwg-{}", std::process::id()));
    let (inside, outside) = (base.join("dwg"), base.join("dxf"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&inside).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&outside).map_err(|e| e.to_string())?;
    std::fs::copy(path, inside.join(&name)).map_err(|e| e.to_string())?;
    // Input folder, output folder, output version, output type, recurse,
    // audit, and the file filter.
    let status = std::process::Command::new(&exe)
        .arg(&inside)
        .arg(&outside)
        .arg("ACAD2018")
        .arg("DXF")
        .arg("0")
        .arg("1")
        .arg(&name)
        .status()
        .map_err(|e| format!("No se pudo abrir el conversor ({}): {e}", exe.display()))?;
    let dxf = std::fs::read_dir(&outside)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|d| d.path())
        .find(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dxf")));
    let out = match dxf {
        Some(p) => std::fs::read(p).map_err(|e| e.to_string()),
        None => Err(format!(
            "El conversor no ha sacado ningún DXF de «{name}» ({status})."
        )),
    };
    let _ = std::fs::remove_dir_all(&base);
    out
}

/// Whether a path is a DWG.
pub fn is_dwg(path: &Path) -> bool {
    path.extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("dwg"))
}

/// A CAD drawing, DXF or DWG, read from disk.
pub fn read_cad(path: &Path) -> Result<crate::dxf_read::Drawing, String> {
    let bytes = if is_dwg(path) {
        dwg_to_dxf(path)?
    } else {
        std::fs::read(path).map_err(|e| format!("No se pudo leer {}: {e}", path.display()))?
    };
    crate::dxf_read::read(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A DXF written as a DWG (R2018) and read back natively: the same
    /// lines come out.
    #[test]
    fn a_dwg_read_natively() {
        let dir = std::env::temp_dir().join(format!("archisim-dwg-prueba-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut doc = acadrust::CadDocument::new();
        for (a, b) in [
            ((0.0, 0.0), (6000.0, 0.0)),
            ((6000.0, 0.0), (6000.0, 4000.0)),
            ((6000.0, 4000.0), (0.0, 4000.0)),
        ] {
            let line = acadrust::entities::Line::from_coords(a.0, a.1, 0.0, b.0, b.1, 0.0);
            doc.add_entity(acadrust::entities::EntityType::Line(line))
                .unwrap();
        }
        let path = dir.join("prueba.dwg");
        acadrust::DwgWriter::write_to_file(&path, &doc).unwrap();
        let drawing = read_cad(&path).unwrap();
        let lines = drawing
            .items
            .iter()
            .filter(|i| matches!(i.shape, archisim_core::Shape::Line { .. }))
            .count();
        assert_eq!(lines, 3, "{:?}", drawing.items);
        let (lo, hi) = drawing.extent().unwrap();
        assert!(
            ((hi.x - lo.x) * drawing.likely_unit() / drawing.unit - 6.0).abs() < 1e-6
                || (hi.x - lo.x - 6000.0 * drawing.unit).abs() < 1e-6
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
