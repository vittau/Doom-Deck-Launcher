//! The reviewed DSDA-Doom list (spec 004, R1/R9; specs 118, decisions D-007 and
//! D-046).
//!
//! [`ReviewedList`] is the parsed, validated form of
//! `crates/ddl-core/data/engines.toml`. Each `[[version]]` entry pins one
//! upstream release: its tag, the exact Linux x86-64 AppImage asset name, the
//! asset size and SHA-256, whether it has passed Deck validation, and the
//! attribution data the Settings screen shows (licence, release page, tagged
//! source tree).
//!
//! A `[[series]]` entry ([`ReviewedSeries`]) accepts every stable release of a
//! version series that upstream publishes with a GitHub SHA-256 digest, without
//! DDL pinning each one (D-046, spec 118 R1/R2). Membership is strict: a tag is
//! a member of series `0.30` only when it is exactly `v0.30.` followed by one
//! or more ASCII digits.
//!
//! Only releases in this list — pinned or accepted by a series — are offered by
//! default ([`Availability::Reviewed`] in [`super::discovery`]); anything else is
//! an explicit, unreviewed opt-in.
//!
//! The type is deliberately strict: loading rejects a wrong schema version, an
//! empty list, duplicate tags, a tag that is not `v` + a path-safe version, a
//! non-bare asset name, a zero size, a malformed hash and a missing/unattributed
//! URL. Series keys must be `<digits>.<digits>` and unique, and a series may
//! only carry the audited `stats.txt` format. The `validated` flags default to
//! `false`, so an entry never claims Deck validation it has not recorded.

use std::{cmp::Ordering, fmt};

use serde::{Deserialize, Serialize};

use crate::downloads::Sha256;

/// The reviewed list embedded in the binary.
pub const EMBEDDED_LIST: &str = include_str!("../../../data/engines.toml");

/// Schema version this build understands.
pub const SCHEMA_VERSION: u32 = 1;

/// The only `stats.txt` format DDL's progress reader understands (spec 116 R2,
/// audited for DSDA-Doom v0.30.1 in `docs/research/dsda-stats.md`).
pub const SUPPORTED_STATS_VERSION: u32 = 1;

/// Base URL of the official release downloads. Asset URLs are
/// `<base>/<tag>/<asset>`.
pub const RELEASE_DOWNLOAD_BASE: &str = "https://github.com/dsda-org/dsda-doom/releases/download";

/// Base URL of the upstream tag pages and source trees (`<base>/<tag>`).
pub const RELEASE_TAG_BASE: &str = "https://github.com/dsda-org/dsda-doom/releases/tag";

/// Base URL of the tagged source trees (`<base>/<tag>`).
pub const SOURCE_TREE_BASE: &str = "https://github.com/dsda-org/dsda-doom/tree";

/// One reviewed release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewedVersion {
    /// Upstream git tag, e.g. `v0.30.1`.
    pub tag: String,
    /// Exact Linux x86-64 AppImage asset name for `tag`.
    pub asset: String,
    /// Asset size in bytes.
    pub size: u64,
    /// SHA-256 of the asset, 64 lowercase hex digits.
    pub sha256: String,
    /// Whether this version passed the Deck validation (spec 004 A5).
    #[serde(default)]
    pub validated: bool,
    /// The audited `stats.txt` format this release writes, when DDL may read it
    /// (spec 116 R2/R3). `None` means the release is not audited for progress.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stats_version: Option<u32>,
    /// Upstream licence of the engine payload.
    pub license: String,
    /// GitHub release page (attribution).
    pub release_url: String,
    /// GitHub tagged source tree (attribution).
    pub source_url: String,
}

impl ReviewedVersion {
    /// The version without the leading `v`, e.g. `0.30.1`. Also the directory
    /// name DDL installs the engine into.
    #[must_use]
    pub fn version(&self) -> &str {
        self.tag.strip_prefix('v').unwrap_or(&self.tag)
    }

    /// The parsed SHA-256.
    ///
    /// The value is validated at load time, so this cannot fail for a list that
    /// came from [`ReviewedList`].
    #[must_use]
    pub fn sha256(&self) -> Sha256 {
        Sha256::parse_hex(&self.sha256).expect("validated at load time")
    }

    /// The asset download URL for this version.
    #[must_use]
    pub fn download_url(&self) -> String {
        format!("{RELEASE_DOWNLOAD_BASE}/{}/{}", self.tag, self.asset)
    }
}

/// The parsed reviewed list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewedList {
    /// Schema version of the source document.
    pub schema_version: u32,
    /// One entry per reviewed release, in table order (newest first).
    #[serde(rename = "version", default)]
    pub versions: Vec<ReviewedVersion>,
    /// Accepted release series (spec 118, D-046), in table order.
    #[serde(rename = "series", default)]
    pub series: Vec<ReviewedSeries>,
}

/// An accepted upstream release series (spec 118, D-046).
///
/// Every stable release tagged `<series>.<digits>` that upstream publishes with
/// a Linux AppImage and a SHA-256 digest is offered by default, without DDL
/// pinning the individual release. The series also carries the audited
/// `stats.txt` format its members write (spec 116 R2/R3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewedSeries {
    /// The series key, `<major>.<minor>`, e.g. `0.30`.
    pub series: String,
    /// The audited `stats.txt` format every accepted member writes.
    pub stats_version: u32,
    /// Whether a member passed the Deck validation (spec 004 A5).
    #[serde(default)]
    pub validated: bool,
    /// Upstream licence of the engine payload.
    pub license: String,
}

impl ReviewedSeries {
    /// Whether `version` (the tag without its leading `v`) belongs to this
    /// series: exactly `<series>.` followed by one or more ASCII digits
    /// (spec 118 R2). `v0.30.2-rc1`, `v0.30`, `v0.300.1` and `0.30.2` are not
    /// members of `0.30`.
    #[must_use]
    pub fn accepts(&self, version: &str) -> bool {
        let Some(rest) = version.strip_prefix(self.series.as_str()) else {
            return false;
        };
        let Some(rest) = rest.strip_prefix('.') else {
            return false;
        };
        !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit())
    }

    /// Whether DDL may read the `stats.txt` members write (spec 118 R5): the
    /// series must carry the audited format this build understands.
    #[must_use]
    pub fn audits_stats(&self) -> bool {
        self.stats_version == SUPPORTED_STATS_VERSION
    }

    fn validate(&self) -> Result<(), ListError> {
        let invalid = |field: &'static str, detail: String| ListError::InvalidSeries {
            series: self.series.clone(),
            field,
            detail,
        };
        if !is_series_key(&self.series) {
            return Err(invalid(
                "series",
                "must be `<major>.<minor>` with ASCII digits, e.g. `0.30`".to_owned(),
            ));
        }
        if self.stats_version != SUPPORTED_STATS_VERSION {
            return Err(invalid(
                "stats_version",
                format!("must be {SUPPORTED_STATS_VERSION} (the audited stats.txt format)"),
            ));
        }
        if self.license.trim().is_empty() {
            return Err(invalid(
                "license",
                "must name the upstream licence".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Compares two dotted version strings numerically per component, so
/// `0.30.10` sorts after `0.30.2` (spec 118 R7). A component that is not a
/// number counts as zero, and a shorter version is zero-padded.
#[must_use]
pub fn compare_versions(left: &str, right: &str) -> Ordering {
    let mut left = left.split('.');
    let mut right = right.split('.');
    loop {
        let l = left.next().map(component_number);
        let r = right.next().map(component_number);
        match (l, r) {
            (None, None) => return Ordering::Equal,
            (Some(l), Some(r)) if l == r => continue,
            (l, r) => return l.unwrap_or(0).cmp(&r.unwrap_or(0)),
        }
    }
}

/// One dot-separated version component as a number; non-numeric parts are zero.
fn component_number(component: &str) -> u64 {
    component.parse().unwrap_or(0)
}

/// Why loading or validating the reviewed list failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListError {
    /// The TOML could not be parsed.
    Parse(String),
    /// The document declares a schema version this build does not know.
    UnsupportedSchema(u32),
    /// The list contains no entries.
    Empty,
    /// Two entries share a tag.
    DuplicateTag(String),
    /// A field of an entry is missing or malformed.
    Invalid {
        /// The tag (or a placeholder when the tag itself is bad).
        tag: String,
        /// The field name.
        field: &'static str,
        /// What is wrong.
        detail: String,
    },
    /// Two series entries share a key.
    DuplicateSeries(String),
    /// A field of a series entry is missing or malformed.
    InvalidSeries {
        /// The series key (or a placeholder when the key itself is bad).
        series: String,
        /// The field name.
        field: &'static str,
        /// What is wrong.
        detail: String,
    },
}

impl fmt::Display for ListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(message) => write!(f, "engines.toml is not valid TOML: {message}"),
            Self::UnsupportedSchema(version) => write!(
                f,
                "engines.toml schema_version {version} is not supported (expected {SCHEMA_VERSION})"
            ),
            Self::Empty => f.write_str("engines.toml defines no reviewed versions"),
            Self::DuplicateTag(tag) => write!(f, "engines.toml defines the tag `{tag}` twice"),
            Self::Invalid { tag, field, detail } => {
                write!(f, "engines.toml version `{tag}` field `{field}`: {detail}")
            }
            Self::DuplicateSeries(series) => {
                write!(f, "engines.toml defines the series `{series}` twice")
            }
            Self::InvalidSeries {
                series,
                field,
                detail,
            } => write!(
                f,
                "engines.toml series `{series}` field `{field}`: {detail}"
            ),
        }
    }
}

impl std::error::Error for ListError {}

impl ReviewedList {
    /// Parses and validates a reviewed-list document.
    ///
    /// # Errors
    ///
    /// Returns [`ListError`] when the TOML is malformed or fails validation
    /// (see the module docs for the rules).
    pub fn parse(text: &str) -> Result<Self, ListError> {
        let list: Self =
            toml::from_str(text).map_err(|error| ListError::Parse(error.to_string()))?;
        list.validate()?;
        Ok(list)
    }

    /// Loads the reviewed list embedded in the binary.
    ///
    /// # Panics
    ///
    /// Panics only if the embedded data is invalid, which a unit test forbids.
    #[must_use]
    pub fn embedded() -> Self {
        Self::parse(EMBEDDED_LIST).expect("embedded engines.toml is valid")
    }

    /// Validates an already-deserialized list.
    ///
    /// # Errors
    ///
    /// Returns [`ListError`] describing the first problem found.
    pub fn validate(&self) -> Result<(), ListError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(ListError::UnsupportedSchema(self.schema_version));
        }
        if self.versions.is_empty() {
            return Err(ListError::Empty);
        }
        let mut seen: Vec<&str> = Vec::with_capacity(self.versions.len());
        for version in &self.versions {
            if seen.contains(&version.tag.as_str()) {
                return Err(ListError::DuplicateTag(version.tag.clone()));
            }
            seen.push(&version.tag);
            version.validate()?;
        }
        let mut seen_series: Vec<&str> = Vec::with_capacity(self.series.len());
        for series in &self.series {
            if seen_series.contains(&series.series.as_str()) {
                return Err(ListError::DuplicateSeries(series.series.clone()));
            }
            seen_series.push(&series.series);
            series.validate()?;
        }
        Ok(())
    }

    /// The entry with this upstream tag, if any.
    #[must_use]
    pub fn get_by_tag(&self, tag: &str) -> Option<&ReviewedVersion> {
        self.versions.iter().find(|version| version.tag == tag)
    }

    /// The entry whose version (tag without `v`) equals `version`, if any.
    #[must_use]
    pub fn get_by_version(&self, version: &str) -> Option<&ReviewedVersion> {
        self.versions
            .iter()
            .find(|entry| entry.version() == version)
    }

    /// Whether `tag` is on the reviewed list.
    #[must_use]
    pub fn contains_tag(&self, tag: &str) -> bool {
        self.get_by_tag(tag).is_some()
    }

    /// The accepted series `version` (the tag without its leading `v`) belongs
    /// to, if any (spec 118 R2).
    #[must_use]
    pub fn series_for_version(&self, version: &str) -> Option<&ReviewedSeries> {
        self.series.iter().find(|series| series.accepts(version))
    }

    /// The accepted series `tag` belongs to, if any (spec 118 R2).
    #[must_use]
    pub fn series_for_tag(&self, tag: &str) -> Option<&ReviewedSeries> {
        self.series_for_version(tag.strip_prefix('v')?)
    }

    /// Whether `tag` is offered by default: pinned exactly or accepted by a
    /// series (spec 118 R1/R3). A series member still needs a Linux AppImage and
    /// a SHA-256 digest before it is installable (see
    /// [`super::discovery::classify_release`]).
    #[must_use]
    pub fn accepts_tag(&self, tag: &str) -> bool {
        self.contains_tag(tag) || self.series_for_tag(tag).is_some()
    }

    /// The reviewed entries, newest first (table order).
    pub fn iter(&self) -> impl Iterator<Item = &ReviewedVersion> {
        self.versions.iter()
    }

    /// The most recently released reviewed version (first table entry).
    #[must_use]
    pub fn newest(&self) -> &ReviewedVersion {
        self.versions
            .first()
            .expect("a validated list is never empty")
    }

    /// Whether progress may be imported for `version` (spec 116 R3, spec 118
    /// R5): a pinned entry was audited for the stats format this build reads, or
    /// the version is a member of an accepted series audited for that format. A
    /// newer release needs an explicit audit and a new `stats_version`, never an
    /// assumption that the format did not change.
    #[must_use]
    pub fn audits_stats(&self, version: &str) -> bool {
        if let Some(entry) = self.get_by_version(version) {
            return entry.stats_version == Some(SUPPORTED_STATS_VERSION);
        }
        self.series_for_version(version)
            .is_some_and(ReviewedSeries::audits_stats)
    }
}

impl ReviewedVersion {
    fn validate(&self) -> Result<(), ListError> {
        let invalid = |field: &'static str, detail: String| ListError::Invalid {
            tag: self.tag.clone(),
            field,
            detail,
        };

        let Some(version) = self.tag.strip_prefix('v') else {
            return Err(invalid(
                "tag",
                "must start with `v` (e.g. `v0.30.1`)".to_owned(),
            ));
        };
        if !is_safe_version(version) {
            return Err(invalid(
                "tag",
                "must be `v` followed by a path-safe version of letters, digits, '-', '_' or '.'"
                    .to_owned(),
            ));
        }
        if !is_bare_filename(&self.asset) {
            return Err(invalid(
                "asset",
                "must be a bare file name without path separators".to_owned(),
            ));
        }
        if self.size == 0 {
            return Err(invalid("size", "must be greater than zero".to_owned()));
        }
        if let Some(stats) = self.stats_version
            && stats != SUPPORTED_STATS_VERSION
        {
            return Err(invalid(
                "stats_version",
                format!(
                    "must be {SUPPORTED_STATS_VERSION} (the audited stats.txt format) when present"
                ),
            ));
        }
        if !is_lower_hex_64(&self.sha256) {
            return Err(invalid(
                "sha256",
                "must be 64 lowercase hex digits".to_owned(),
            ));
        }
        if self.license.trim().is_empty() {
            return Err(invalid(
                "license",
                "must name the upstream licence".to_owned(),
            ));
        }
        for (field, url) in [
            ("release_url", &self.release_url),
            ("source_url", &self.source_url),
        ] {
            if !is_https_url(url) {
                return Err(invalid(
                    field,
                    "must be an absolute https URL with a host".to_owned(),
                ));
            }
        }
        Ok(())
    }
}

/// `true` when `series` is exactly `<digits>.<digits>` (spec 118 R1).
fn is_series_key(series: &str) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let mut parts = series.split('.');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(major), Some(minor), None) => digits(major) && digits(minor),
        _ => false,
    }
}

/// `true` when `version` is a non-empty, path-safe single token.
fn is_safe_version(version: &str) -> bool {
    !version.is_empty()
        && version != "."
        && version != ".."
        && version
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

/// `true` when `name` is a bare file name with no directory components.
pub(crate) fn is_bare_filename(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\'])
        && !name.contains('\0')
}

/// `true` when `value` is exactly 64 lowercase hex digits.
fn is_lower_hex_64(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// `true` when `value` parses as an absolute `https` URL with a host.
fn is_https_url(value: &str) -> bool {
    url::Url::parse(value)
        .map(|url| url.scheme() == "https" && url.host_str().is_some())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_list_parses_and_matches_the_research() {
        let list = ReviewedList::embedded();
        assert_eq!(list.schema_version, SCHEMA_VERSION);
        assert!(!list.versions.is_empty());

        let seed = list.get_by_tag("v0.30.1").expect("seed entry present");
        assert_eq!(seed.version(), "0.30.1");
        assert_eq!(seed.asset, "dsda-doom-0.30.1-linux-x86_64.appimage");
        assert_eq!(seed.size, 14_608_888);
        assert_eq!(
            seed.sha256(),
            Sha256::parse_hex("b06adf3f0c7d4e82dc1870baf97e67e4dc4e663e37f69070ddc02fa3e97608b0")
                .unwrap()
        );
        assert!(!seed.validated, "Deck validation (A5) has not happened yet");
        assert_eq!(seed.license, "GPL-2.0-or-later");
        assert_eq!(
            seed.download_url(),
            "https://github.com/dsda-org/dsda-doom/releases/download/v0.30.1/dsda-doom-0.30.1-linux-x86_64.appimage"
        );

        // Spec 118 R1: the one accepted series, and the pin above is unchanged.
        assert_eq!(list.series.len(), 1, "{:?}", list.series);
        let series = &list.series[0];
        assert_eq!(series.series, "0.30");
        assert_eq!(series.stats_version, SUPPORTED_STATS_VERSION);
        assert_eq!(series.license, "GPL-2.0-or-later");
        assert!(!series.validated);
    }

    #[test]
    fn lookups_work_by_tag_and_version() {
        let list = ReviewedList::embedded();
        assert!(list.contains_tag("v0.30.1"));
        assert!(!list.contains_tag("v0.30.0"));
        assert_eq!(
            list.get_by_version("0.30.1").map(|v| v.tag.clone()),
            Some("v0.30.1".to_owned())
        );
        assert!(list.get_by_version("9.9.9").is_none());
    }

    /// Spec 118 A1/R2: the membership table, every example the contract names.
    #[test]
    fn series_membership_is_strict() {
        let list = ReviewedList::embedded();
        for member in ["0.30.2", "0.30.15", "0.30.0"] {
            let series = list
                .series_for_version(member)
                .unwrap_or_else(|| panic!("{member} is a member"));
            assert_eq!(series.series, "0.30", "{member}");
            assert!(list.series_for_tag(&format!("v{member}")).is_some());
            assert!(list.accepts_tag(&format!("v{member}")));
        }
        for outsider in [
            "v0.30.2-rc1",
            "v0.30",
            "v0.300.1",
            "v0.31.0",
            "0.30.2",
            "v0.30.",
            "v0.30.2.1",
            "v 0.30.2",
        ] {
            assert!(
                list.series_for_tag(outsider).is_none(),
                "{outsider} is not a member"
            );
            assert!(!list.accepts_tag(outsider), "{outsider}");
        }
        // The pinned version still resolves through the pin, not the series.
        assert!(list.contains_tag("v0.30.1"));
        assert!(
            list.series_for_tag("v0.30.1").is_some(),
            "0.30.1 is a member too"
        );
    }

    #[test]
    fn only_the_audited_release_may_import_stats() {
        let list = ReviewedList::embedded();
        assert_eq!(
            list.get_by_tag("v0.30.1")
                .expect("seed entry")
                .stats_version,
            Some(SUPPORTED_STATS_VERSION)
        );
        assert!(list.audits_stats("0.30.1"));
        assert!(list.audits_stats("0.30.2"), "an accepted series member");
        assert!(list.audits_stats("0.30.15"), "any series member");
        assert!(list.audits_stats("0.30.0"), "a series member");
        assert!(
            !list.audits_stats("0.31.0"),
            "another series is not accepted"
        );
        assert!(
            !list.audits_stats("0.30.2-rc1"),
            "a prerelease is not a member"
        );
        assert!(!list.audits_stats("9.9.9"));

        // An entry without the audit is offered as an engine but never read for
        // progress, even when its asset is otherwise reviewed.
        let text = minimal("v1.0.0", "a.appimage", 1);
        let list = ReviewedList::parse(&text).unwrap();
        assert_eq!(list.get_by_tag("v1.0.0").unwrap().stats_version, None);
        assert!(!list.audits_stats("1.0.0"));

        // An unknown stats format cannot be enabled by a reviewed entry.
        let bad = text.replace("source_url", "stats_version = 2\nsource_url");
        assert!(matches!(
            ReviewedList::parse(&bad),
            Err(ListError::Invalid {
                field: "stats_version",
                ..
            })
        ));

        // A series may only carry the audited format either: never assume the
        // writer is unchanged.
        let bad_series = minimal("v1.0.0", "a.appimage", 1) + &series_entry("0.30", 2);
        assert!(matches!(
            ReviewedList::parse(&bad_series),
            Err(ListError::InvalidSeries {
                field: "stats_version",
                ..
            })
        ));
    }

    #[test]
    fn malformed_and_duplicate_series_are_rejected() {
        for bad in [
            "0.30.1", "0", "0.", ".30", "v0.30", "0.30-rc1", "0.30.a", "0.30.1.2",
        ] {
            let text = minimal("v1.0.0", "a.appimage", 1) + &series_entry(bad, 1);
            assert!(
                matches!(
                    ReviewedList::parse(&text),
                    Err(ListError::InvalidSeries {
                        field: "series",
                        ..
                    })
                ),
                "`{bad}` must be rejected"
            );
        }

        let duplicate = minimal("v1.0.0", "a.appimage", 1)
            + &series_entry("0.30", 1)
            + &series_entry("0.30", 1);
        assert_eq!(
            ReviewedList::parse(&duplicate),
            Err(ListError::DuplicateSeries("0.30".to_owned()))
        );

        // A list without a series is still valid (backwards compatible).
        ReviewedList::parse(&minimal("v1.0.0", "a.appimage", 1)).expect("no series is fine");
    }

    /// Spec 118 A5/R7: numeric, per-component ordering.
    #[test]
    fn versions_compare_numerically_per_component() {
        use std::cmp::Ordering;

        assert_eq!(compare_versions("0.30.10", "0.30.2"), Ordering::Greater);
        assert_eq!(compare_versions("0.30.2", "0.30.10"), Ordering::Less);
        assert_eq!(compare_versions("0.30.2", "0.30.2"), Ordering::Equal);
        assert_eq!(compare_versions("0.31.0", "0.30.15"), Ordering::Greater);
        assert_eq!(compare_versions("0.30", "0.30.0"), Ordering::Equal);
        assert_eq!(compare_versions("1.0", "0.99.99"), Ordering::Greater);
        assert_eq!(compare_versions("0.30.1", "0.30"), Ordering::Greater);
    }

    #[test]
    fn duplicate_tags_are_rejected() {
        let text = r#"
schema_version = 1

[[version]]
tag = "v1.0.0"
asset = "a.appimage"
size = 1
sha256 = "0000000000000000000000000000000000000000000000000000000000000000"
license = "GPL-2.0-or-later"
release_url = "https://example.invalid/r"
source_url = "https://example.invalid/s"

[[version]]
tag = "v1.0.0"
asset = "b.appimage"
size = 2
sha256 = "1111111111111111111111111111111111111111111111111111111111111111"
license = "GPL-2.0-or-later"
release_url = "https://example.invalid/r"
source_url = "https://example.invalid/s"
"#;
        assert_eq!(
            ReviewedList::parse(text),
            Err(ListError::DuplicateTag("v1.0.0".to_owned()))
        );
    }

    #[test]
    fn a_tag_without_v_is_rejected() {
        let text = minimal("0.30.1", "a.appimage", 1);
        let error = ReviewedList::parse(&text).expect_err("tag");
        assert!(matches!(error, ListError::Invalid { field: "tag", .. }));
    }

    #[test]
    fn an_unsafe_version_is_rejected() {
        let text = minimal("v../escape", "a.appimage", 1);
        let error = ReviewedList::parse(&text).expect_err("path traversal");
        assert!(matches!(error, ListError::Invalid { field: "tag", .. }));
    }

    #[test]
    fn a_non_https_attribution_url_is_rejected() {
        let text = minimal("v1.0.0", "a.appimage", 1)
            .replace("https://example.invalid/s", "http://example.invalid/s");
        let error = ReviewedList::parse(&text).expect_err("plain http");
        assert!(matches!(
            error,
            ListError::Invalid {
                field: "source_url",
                ..
            }
        ));
    }

    #[test]
    fn a_zero_size_is_rejected() {
        let text = minimal("v1.0.0", "a.appimage", 0);
        let error = ReviewedList::parse(&text).expect_err("zero size");
        assert!(matches!(error, ListError::Invalid { field: "size", .. }));
    }

    #[test]
    fn wrong_schema_and_empty_list_are_rejected() {
        assert_eq!(
            ReviewedList::parse("schema_version = 99\n"),
            Err(ListError::UnsupportedSchema(99))
        );
        assert_eq!(
            ReviewedList::parse("schema_version = 1\n"),
            Err(ListError::Empty)
        );
    }

    /// A minimal `[[series]]` table for the validation tests.
    fn series_entry(series: &str, stats_version: u32) -> String {
        format!(
            r#"
[[series]]
series = "{series}"
stats_version = {stats_version}
license = "GPL-2.0-or-later"
"#
        )
    }

    /// A minimal one-entry document for the rejection tests.
    fn minimal(tag: &str, asset: &str, size: u64) -> String {
        format!(
            r#"
schema_version = 1

[[version]]
tag = "{tag}"
asset = "{asset}"
size = {size}
sha256 = "0000000000000000000000000000000000000000000000000000000000000000"
license = "GPL-2.0-or-later"
release_url = "https://example.invalid/r"
source_url = "https://example.invalid/s"
"#
        )
    }
}
