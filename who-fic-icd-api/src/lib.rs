//! Async client for the World Health Organization (WHO) ICD-API
//! (<https://id.who.int>).
//!
//! Unlike every other crate in this workspace, this crate makes network
//! calls. Hosted access uses OAuth2. Local deployments can use
//! [`IcdApiClient::local`] without credentials. See
//! `specs/who-fic-icd-api.md` in the repository for the full spec, verified
//! directly against WHO's own OpenAPI document at
//! <https://id.who.int/swagger/v2/swagger.json>.
//!
//! This crate does not cache, redistribute, or bundle WHO's classification
//! content. Register for hosted credentials at
//! <https://icd.who.int/icdapi>.
//!
//! See [`IcdApiClient`] for the entry point and a usage example.

#![warn(missing_docs)]

mod client;
mod error;
mod types;

pub use client::{IcdApiClient, IcdApiClientBuilder};
pub use error::IcdApiError;
pub use types::{
    CodeInfo, Entity, GuessWord, Icd10Entity, LangString, Residual, SearchResultEntity,
    SearchResults,
};
