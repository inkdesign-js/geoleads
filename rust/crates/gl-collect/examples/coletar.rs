//! Coleta de verdade pela linha de comando, gravando num banco e numa planilha:
//!
//! `cargo run -p gl-collect --example coletar -- "padaria" "Batel, Curitiba - PR" 40`
//!
//! Abre o navegador visível (use `GL_HEADLESS=1` para esconder).

use gl_browser::{Browser, Options};
use gl_collect::{Collector, DbSink, Flow, Progress, Search};
use gl_db::{Db, NewProject};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let keyword = args.first().cloned().unwrap_or_else(|| "padaria".into());
    let location = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| "Batel, Curitiba - PR".into());
    let max: usize = args.get(2).and_then(|m| m.parse().ok()).unwrap_or(40);
    let headless = std::env::var("GL_HEADLESS").is_ok_and(|v| v == "1");

    let db = Db::open("coleta.db")?;
    let project = db.create_project(&NewProject::new(
        &format!("{keyword} em {location}"),
        &keyword,
        &location,
    ))?;
    let browser = Browser::launch(Options::default().headless(headless)).await?;
    let mut collector = Collector::new(browser.new_tab().await?).await?;
    let mut sink = DbSink::start(&db, project)?;

    let search = Search::new(&keyword, &location).max_places(max);
    let totals = collector
        .run(&search, |p| {
            match &p {
                Progress::Place(f) => {
                    println!(
                        "{:>3}. {} · {}",
                        f.position,
                        f.place.name,
                        f.place.categories.join(", ")
                    );
                    sink.save(f);
                }
                Progress::Skipped { name, reason } => println!("     fora: {name} ({reason:?})"),
                Progress::Scrolled { scrolls, new } => {
                    println!("     rolagem {scrolls}: {new} novos")
                }
                _ => {}
            }
            Flow::Continue
        })
        .await?;
    sink.finish(&totals, None)?;
    browser.close().await?;
    println!(
        "\n{} lugares, {} fora da categoria, {} repetidos. Banco: coleta.db",
        totals.places, totals.skipped, totals.duplicates
    );
    Ok(())
}
