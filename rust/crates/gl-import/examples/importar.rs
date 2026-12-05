//! Importa os projetos do app anterior deste PC para um banco novo.
//!
//! ```text
//! cargo run -p gl-import --example importar -- geoleads.db [pasta-de-projetos …]
//! ```
//!
//! Sem pastas, usa as do app anterior (%LOCALAPPDATA%\GeoLeadsPro\projects e afins).

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let db_path = args.next().unwrap_or_else(|| "geoleads.db".into());
    let mut roots: Vec<PathBuf> = args.map(PathBuf::from).collect();
    if roots.is_empty() {
        roots = gl_import::default_roots();
    }
    if roots.is_empty() {
        println!("Nenhuma pasta de projetos do app anterior encontrada.");
        return Ok(());
    }
    let db = gl_db::Db::open(&db_path)?;
    let report = gl_import::import_all(&db, &roots, |p| {
        let state = if p.already_imported {
            "já importado"
        } else if p.project_id.is_some() {
            "ok"
        } else {
            "falhou"
        };
        println!("{:<40} {:>5} leads  {state}", p.name, p.leads);
        for (file, why) in &p.problems {
            println!("    ! {}: {why}", file.display());
        }
    });
    println!(
        "\n{} projetos importados, {} leads, {} arquivos com problema.",
        report.imported(),
        report.leads(),
        report.problems()
    );
    Ok(())
}
