//! [`Section`]: the top-level grouping of ICHI interventions by the kind of
//! [`Target`](crate::Target) they act on.

use crate::axis::Target;

/// The top-level grouping of ICHI interventions by what kind of
/// [`Target`](crate::Target) the intervention acts on.
///
/// The October 2025 WHO ICHI Reference Guide (page 9) groups chapters
/// into four sections. The chapter boundaries alone do not establish a
/// mapping from target prefixes to chapters. Until that mapping is
/// verified for the supported edition, [`Target::section`] and
/// [`crate::IchiCode::section`] return `None`.
///
/// # Examples
///
/// ```
/// use who_fic_ichi::Section;
///
/// // Section is non_exhaustive and PartialEq-comparable.
/// assert_eq!(Section::Environment, Section::Environment);
/// assert_ne!(Section::Environment, Section::BodySystemsAndFunctions);
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Section {
    /// Chapters 1–12.
    BodySystemsAndFunctions,
    /// Chapters 13–21.
    ActivitiesAndParticipationDomains,
    /// Chapters 22–27.
    Environment,
    /// Chapter 28.
    HealthRelatedBehaviours,
}

/// Best-effort section lookup for a [`Target`]'s leading character(s).
///
/// See the [`Section`] documentation for why this currently always returns
/// `None`.
pub(crate) fn section_for_target(_target: &Target) -> Option<Section> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No target prefix alone establishes the section.
    #[test]
    fn section_for_target_is_always_none() {
        for s in ["AAA", "KAB", "VBA", "XZZ", "000", "ZZZ"] {
            let target: Target = s.parse().unwrap();
            assert_eq!(
                section_for_target(&target),
                None,
                "target {s} unexpectedly resolved to a section"
            );
        }
    }

    #[test]
    fn section_variants_are_distinct() {
        assert_ne!(Section::Environment, Section::HealthRelatedBehaviours);
        assert_ne!(
            Section::BodySystemsAndFunctions,
            Section::ActivitiesAndParticipationDomains
        );
        assert_ne!(
            Section::ActivitiesAndParticipationDomains,
            Section::Environment
        );
        assert_ne!(Section::BodySystemsAndFunctions, Section::Environment);
    }

    #[test]
    fn section_ordering_matches_chapter_range_order() {
        assert!(Section::BodySystemsAndFunctions < Section::ActivitiesAndParticipationDomains);
        assert!(Section::ActivitiesAndParticipationDomains < Section::Environment);
        assert!(Section::Environment < Section::HealthRelatedBehaviours);
    }
}
