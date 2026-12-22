//! World Health Organization (WHO) Family of International
//! Classifications (FIC).
//!
//! A thin wrapper with no logic of its own: it re-exports the workspace's
//! crates. [`Classification`], [`FicError`] and
//! [`ParseClassificationError`] come from `who-fic-core` and are always
//! available. Everything else is behind a feature; `icd`, `icf` and `ichi`
//! are enabled by default, and `full` enables all.
//!
//! | Module | Feature |
//! |---|---|
//! | `icd` | `icd` |
//! | `icf` | `icf` |
//! | `ichi` | `ichi` |
//! | `claml` | `claml` |
//! | `linearization` | `linearization` |
//! | `icd_api` | `icd-api` |
//! | `fake` | `fake` |
//! | `cli` | `cli` |
//!
//! # Example
//!
//! ```
//! # #[cfg(feature = "icd")] {
//! use who_fic::icd::icd11::Icd11Code;
//! use std::str::FromStr;
//!
//! let code = Icd11Code::from_str("8B20").unwrap();
//! assert_eq!(code.as_str(), "8B20");
//! # }
//! ```

#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]

pub use who_fic_core::{Classification, FicError, ParseClassificationError};

#[cfg(feature = "icd")]
pub use who_fic_icd as icd;

#[cfg(feature = "icf")]
pub use who_fic_icf as icf;

#[cfg(feature = "ichi")]
pub use who_fic_ichi as ichi;

#[cfg(feature = "claml")]
pub use who_fic_claml as claml;

#[cfg(feature = "linearization")]
pub use who_fic_linearization as linearization;

#[cfg(feature = "icd-api")]
pub use who_fic_icd_api as icd_api;

#[cfg(feature = "fake")]
pub use who_fic_fake as fake;

#[cfg(feature = "cli")]
pub use who_fic_cli as cli;
