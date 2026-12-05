//! Núcleo do GeoLeads Pro: tipos e regras de negócio puras, sem E/S.
//!
//! Tudo aqui é determinístico e testável sem rede, banco ou navegador. Os outros crates
//! (`gl-browser`, `gl-db`, `gl-export`…) dependem deste, nunca o contrário.

pub mod br;
pub mod maps;
pub mod social;
pub mod text;
