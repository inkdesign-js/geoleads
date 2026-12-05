//! GeoLeads Pro 2: a janela Tauri e os comandos que a interface chama.
//!
//! Cada comando é fino: abre o banco, chama o módulo certo (gl-collect, gl-enrich, gl-agenda…)
//! e devolve JSON. Trabalhos longos (coleta, enriquecimento, download dos modelos) rodam em
//! threads próprias e avisam a interface por eventos.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

mod agenda;
mod base;
mod coleta;
#[cfg(test)]
mod contrato;
mod dados;
mod ia;
mod llama;
mod locais;
mod mapa;
mod navegador;
mod state;
mod verificar;

use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        // Mapa híbrido: Brasil do arquivo local, resto do mundo online (ver mapa.rs).
        .register_asynchronous_uri_scheme_protocol("glmapa", |ctx, pedido, resposta| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn(async move {
                resposta.respond(mapa::responder(&app, pedido).await);
            });
        })
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            app.manage(mapa::Mapa::new(dir.join("mapa").join("brasil.pmtiles")));
            let state = state::AppState::open(dir)?;
            app.manage(state);
            agenda::spawn_scheduler(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            state::config,
            state::salvar_config,
            base::base_info,
            base::backup_agora,
            base::consultar,
            base::duplicados,
            base::coletas,
            base::emails_situacao,
            dados::anotar,
            agenda::agendar,
            dados::painel,
            dados::projetos,
            dados::criar_projeto,
            dados::renomear_projeto,
            dados::excluir_projeto,
            dados::leads,
            dados::lead,
            dados::mudar_etapa,
            dados::salvar_notas,
            dados::salvar_etiquetas,
            dados::exportar_planilha,
            dados::legado_encontrado,
            dados::importar_legado,
            coleta::iniciar_coleta,
            coleta::parar,
            coleta::enriquecer,
            verificar::verificar_emails,
            locais::cidades,
            agenda::agenda,
            agenda::planejar_ligacoes,
            agenda::registrar_resultado,
            agenda::exportar_agenda,
            agenda::modelos,
            agenda::salvar_modelo,
            agenda::excluir_modelo,
            agenda::preencher_modelo,
            agenda::automacoes,
            agenda::criar_automacao,
            agenda::alternar_automacao,
            agenda::excluir_automacao,
            ia::ia_estado,
            ia::baixar_modelo,
            ia::triar,
            ia::rascunho,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao abrir o GeoLeads Pro");
}
