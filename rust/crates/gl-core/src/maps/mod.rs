//! Tudo que é específico do Google Maps: leitura do JSON interno, identidade dos lugares e a
//! grade de busca.

pub mod category;
pub mod challenge;
pub mod grid;
pub mod identity;
pub mod parser;

pub use parser::{OpeningDay, Place, Review};
