//! Reference probe strings and names used by recognizers and stored answers.
//!
//! Builds randomize fields, states, and options; [`super::vocabulary`] translates session names
//! to this reference. This module declares all reference names used by the crate. Tests check
//! them against their probe families so regenerating `reference.json` exposes stale
//! declarations.

use std::sync::LazyLock;

use serde::Deserialize;
use sha2::Sha256;

/// The reference build: each probe's collection strings, in program order.
#[derive(Deserialize)]
pub(crate) struct Reference {
    pub probes: Vec<Vec<String>>,
    /// Reference-text identifier used by stored answers.
    #[serde(skip)]
    pub digest: String,
}

/// The embedded reference build, parsed once.
pub(crate) static REFERENCE: LazyLock<Reference> = LazyLock::new(|| {
    use sha2::Digest;

    let text = include_str!("reference.json");
    let mut reference: Reference =
        serde_json::from_str(text).expect("the embedded reference is valid JSON");
    reference.digest = format!("{:x}", Sha256::digest(text))[..16].to_owned();
    reference
});

/// The challenge option (`_cf_chl_opt`) naming the platform segment of a probe's request path.
pub(crate) const PLATFORM_OPTION: &str = "_71174c2435312af106f7f394";
/// The option holding the session's ray, which the worker fetch requests.
pub(crate) const RAY_OPTION: &str = "_17a8a3f2534514aefb5ab201";
/// The option holding the nonce the worker fetch requests.
pub(crate) const NONCE_OPTION: &str = "_75b2a0a7ab53d67bb0b62ab6";

/// Shared result field used by clock and private-token probes.
pub(crate) const SHARED_RESULT: &str = "_c194977513b8ee219e1c82f9";

/// What the clock probe reports when its worker fails.
pub(crate) const CLOCK_FALLBACK: &str = "_a641dd7bd7e5f551ec6eedef";

pub(crate) const DATES_TODAY: &str = "_0f7550160a2f8ad267a5f1a3";
pub(crate) const DATES_OFFSET: &str = "_43dfffcd0f84026a6ff6e618";
pub(crate) const DATES_ZONE: &str = "_41e44fc63cffc71f6a6a76cd";

pub(crate) const DOM_MUTATION_RESULT: &str = "_3d9b5de0622facca84adbbda";

// Environment and environment-audit names with session-specific replay patches.

/// The environment probe's `document.referrer`.
pub(crate) const ENVIRONMENT_REFERRER: &str = "_17b37d4f75be535a2c4988c3";
/// The audit's groups of readers, by the value they read.
pub(crate) const ENVIRONMENT_AUDIT_GROUPS: &str = "_104a10b4a889b13f3b9db06b";
/// The audit's measured values.
pub(crate) const ENVIRONMENT_AUDIT_VALUES: &str = "_6a30ed92da45bff5e41b0a0a";
/// Navigation decoded size minus a Server-Timing duration.
pub(crate) const ENVIRONMENT_AUDIT_REDUCTION: &str = "_304dafadb43f559576b2d166";
/// Navigation decoded size.
pub(crate) const ENVIRONMENT_AUDIT_DECODED: &str = "_22518cad93fb423e4c02aa0a";
/// Navigation encoded size.
pub(crate) const ENVIRONMENT_AUDIT_ENCODED: &str = "_805bebc85ea40089560cc2e1";
/// Whether the probe's frame supports touch events.
pub(crate) const ENVIRONMENT_AUDIT_TOUCH: &str = "_33436fa5fa131857365191b7";
/// The probe frame's `isSecureContext` value.
pub(crate) const ENVIRONMENT_AUDIT_SECURE: &str = "_5e8853206e1b52e948cf2b77";
/// The value of `Notification.permission`.
pub(crate) const ENVIRONMENT_AUDIT_PERMISSION: &str = "_57a43961c14b8cd4e04a0422";

/// The isolation probe's results for blocked evaluation and cross-origin history writes.
pub(crate) const ISOLATION_FAILURE_FIELDS: [&str; 2] =
    ["_73f98eb8315e7857885009d3", "_5f3bba1472b3244291712f77"];
pub(crate) const STYLESHEETS_TEXT: &str = "_6e586fcbaad98121e882b469";
pub(crate) const STYLESHEETS_HASH: &str = "_306f5cd60131bd58753afdcd";

pub(crate) const ERROR_MESSAGE_LENGTH_RESULT: &str = "_e49f8dc0e7c0ef16954fe00c";

pub(crate) const IMAGE_WIDTH: &str = "_c43173beaa01f136ad14f441";
pub(crate) const IMAGE_HEIGHT: &str = "_1d6bc6805ed7d8a8cdd59ea6";
pub(crate) const IMAGE_EFFECTIVE_TYPE: &str = "_aa825c190d2419cc9548849e";
pub(crate) const IMAGE_ONLINE: &str = "_9c57c4ee5e84224dc983d201";
pub(crate) const IMAGE_COMPLETE: &str = "_8ff779c9109ec6f7e19c245f";
pub(crate) const IMAGE_NATURAL_WIDTH: &str = "_cbbd02f1483d4ebf7b8d8f84";
pub(crate) const IMAGE_TIMESTAMP: &str = "_ca33d4efaf338356224cea07";
/// What the probe reports as both dimensions when the image fails to load.
pub(crate) const IMAGE_LOAD_ERROR: &str = "_f2bf7e46cc90b1ac4bf35321";
/// Dimension values reported before the image load finishes.
pub(crate) const IMAGE_PENDING: &str = "_498d4f1b1a79a8a30a0b829e";
/// The key the probe's worker replies with when its deadline passes.
pub(crate) const IMAGE_WORKER_TIMEOUT: &str = "_8b1b21e8d1355a8cac73d866";
/// A name the probe shares with the other probes that await a promise.
pub(crate) const IMAGE_AWAITING: &str = "_bea774064b217b61dca78ba3";

pub(crate) const MEDIA_STATE: &str = "_e49396bb885af2ecc7a48851";
pub(crate) const MEDIA_CODECS: &str = "_8c75bc3fd0315c6d157b0762";
pub(crate) const MEDIA_CANDIDATES: &str = "_5cdda33916ec397e701bc18d";
pub(crate) const MEDIA_SDP: &str = "_d5628e814b64ce05ece22d1c";
pub(crate) const MEDIA_SUPPORT: &str = "_240f56d232fb2f77e7382ec3";
pub(crate) const MEDIA_ICE_STATE: &str = "_29f2f91f9adab7bfc942575d";
pub(crate) const MEDIA_UNAVAILABLE: &str = "_5307267f037f7c3bc76293a3";
pub(crate) const MEDIA_CANDIDATE: &str = "_071e4a1b8656679140496118";
pub(crate) const MEDIA_CANDIDATE_TIME: &str = "_03d00d489843fe962a202b18";
pub(crate) const MEDIA_DATA_CHANNEL: &str = "_e831ec16e9060f8fc6af516a";
pub(crate) const MEDIA_REUSED: &str = "_920b8d4f003038b60885560b";
pub(crate) const MEDIA_PRIOR_COUNT: &str = "_4fd2a4048017ab4e09961d9c";
pub(crate) const MEDIA_FIRST_CANDIDATE: &str = "_ebb7f105e3457ae7400e1866";
pub(crate) const MEDIA_ELAPSED: &str = "_aa841585964d65db757116b8";
pub(crate) const MEDIA_CHANNEL_ERROR: &str = "_21062d8269d3fd0db7873a9a";
pub(crate) const MEDIA_SEED_OFFER_ERROR: &str = "_d95b34b89bf07699e3ec2ae8";
pub(crate) const MEDIA_SEED_GATHER_ERROR: &str = "_8fd72d053ecf5f8ef3fc2a24";

/// Recognition recovers the network information probe's output names from the probe itself.
#[cfg(test)]
pub(crate) const NETWORK_INFORMATION_OUTPUTS: [&str; 6] = [
    "_c323df13f752b28a4d01ed89",
    "_5ae2a30fa95ad1b5eb8c9174",
    "_541f50189904a0e8bbbefd33",
    "_c73fe833f47ea5c726df9cb4",
    "_16c005c80bf7325484c750b6",
    "_4e9ed75167c8cf1199346892",
];

pub(crate) const PRIVATE_TOKEN_ELAPSED: &str = "_06e2424cb32645d35844a4bb";
pub(crate) const PRIVATE_TOKEN_ERROR: &str = "_def6437731f0437e2eac73a7";
pub(crate) const PRIVATE_TOKEN_TOKEN: &str = "_b76e4da7e41b4b76197fbc60";
pub(crate) const PRIVATE_TOKEN_TIMESTAMP: &str = "_d87742ba09d9f5b9c8c711f8";
/// The error the probe reports when its worker reaches its deadline.
pub(crate) const PRIVATE_TOKEN_TIMEOUT_ERROR: &str = "_86c32014dd85d5c0ea2bb2c7";
/// The flag every reply of the probe's worker sets.
pub(crate) const PRIVATE_TOKEN_WORKER_REPLIED: &str = "_cbf5b1b9b52e62546be63859";
/// The reply field holding the worker fetch error.
pub(crate) const PRIVATE_TOKEN_WORKER_ERROR: &str = "_9eefa884a36bc84d54ab92ca";

pub(crate) const WORKER_FETCH_STATUS: &str = "_dfbd53819946333d0c65b47b";
pub(crate) const WORKER_FETCH_TOKEN: &str = "_67149cd3a73cca6469996dc7";

pub(crate) const WORKER_NAVIGATOR_INDICATOR: &str = "_4e65ce27862662ba750d037b";
pub(crate) const WORKER_NAVIGATOR_RESULT: &str = "_83932379dede7ef6b032353d";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage2::registry::Kind;

    #[test]
    fn every_name_is_in_its_familys_reference_probes() {
        let mut names = vec![
            (Kind::ClockResolution, SHARED_RESULT),
            (Kind::ClockResolution, CLOCK_FALLBACK),
            (Kind::DateParsingOffsets, DATES_TODAY),
            (Kind::DateParsingOffsets, DATES_OFFSET),
            (Kind::DateParsingOffsets, DATES_ZONE),
            (Kind::DomMutation, DOM_MUTATION_RESULT),
            (Kind::Environment, ENVIRONMENT_REFERRER),
            (Kind::Stylesheets, STYLESHEETS_TEXT),
            (Kind::Stylesheets, STYLESHEETS_HASH),
            (Kind::EnvironmentAudit, ENVIRONMENT_AUDIT_GROUPS),
            (Kind::EnvironmentAudit, ENVIRONMENT_AUDIT_VALUES),
            (Kind::EnvironmentAudit, ENVIRONMENT_AUDIT_REDUCTION),
            (Kind::EnvironmentAudit, ENVIRONMENT_AUDIT_DECODED),
            (Kind::EnvironmentAudit, ENVIRONMENT_AUDIT_ENCODED),
            (Kind::EnvironmentAudit, ENVIRONMENT_AUDIT_TOUCH),
            (Kind::EnvironmentAudit, ENVIRONMENT_AUDIT_SECURE),
            (Kind::EnvironmentAudit, ENVIRONMENT_AUDIT_PERMISSION),
            (Kind::ErrorMessageLength, ERROR_MESSAGE_LENGTH_RESULT),
            (Kind::Image, PLATFORM_OPTION),
            (Kind::Image, IMAGE_WIDTH),
            (Kind::Image, IMAGE_HEIGHT),
            (Kind::Image, IMAGE_EFFECTIVE_TYPE),
            (Kind::Image, IMAGE_ONLINE),
            (Kind::Image, IMAGE_COMPLETE),
            (Kind::Image, IMAGE_NATURAL_WIDTH),
            (Kind::Image, IMAGE_TIMESTAMP),
            (Kind::Image, IMAGE_LOAD_ERROR),
            (Kind::Image, IMAGE_PENDING),
            (Kind::Image, IMAGE_WORKER_TIMEOUT),
            (Kind::Image, IMAGE_AWAITING),
            (Kind::Media, MEDIA_STATE),
            (Kind::Media, MEDIA_CODECS),
            (Kind::Media, MEDIA_CANDIDATES),
            (Kind::Media, MEDIA_SDP),
            (Kind::Media, MEDIA_SUPPORT),
            (Kind::Media, MEDIA_ICE_STATE),
            (Kind::Media, MEDIA_UNAVAILABLE),
            (Kind::Media, MEDIA_CANDIDATE),
            (Kind::Media, MEDIA_CANDIDATE_TIME),
            (Kind::Media, MEDIA_DATA_CHANNEL),
            (Kind::Media, MEDIA_REUSED),
            (Kind::Media, MEDIA_PRIOR_COUNT),
            (Kind::Media, MEDIA_FIRST_CANDIDATE),
            (Kind::Media, MEDIA_ELAPSED),
            (Kind::Media, MEDIA_CHANNEL_ERROR),
            (Kind::Media, MEDIA_SEED_OFFER_ERROR),
            (Kind::Media, MEDIA_SEED_GATHER_ERROR),
            (Kind::PrivateToken, PLATFORM_OPTION),
            (Kind::PrivateToken, SHARED_RESULT),
            (Kind::PrivateToken, PRIVATE_TOKEN_ELAPSED),
            (Kind::PrivateToken, PRIVATE_TOKEN_ERROR),
            (Kind::PrivateToken, PRIVATE_TOKEN_TOKEN),
            (Kind::PrivateToken, PRIVATE_TOKEN_TIMESTAMP),
            (Kind::PrivateToken, PRIVATE_TOKEN_TIMEOUT_ERROR),
            (Kind::PrivateToken, PRIVATE_TOKEN_WORKER_REPLIED),
            (Kind::PrivateToken, PRIVATE_TOKEN_WORKER_ERROR),
            (Kind::WorkerFetch, PLATFORM_OPTION),
            (Kind::WorkerFetch, RAY_OPTION),
            (Kind::WorkerFetch, NONCE_OPTION),
            (Kind::WorkerFetch, WORKER_FETCH_STATUS),
            (Kind::WorkerFetch, WORKER_FETCH_TOKEN),
            (Kind::WorkerNavigator, WORKER_NAVIGATOR_INDICATOR),
            (Kind::WorkerNavigator, WORKER_NAVIGATOR_RESULT),
        ];
        names.extend(NETWORK_INFORMATION_OUTPUTS.map(|name| (Kind::NetworkInformation, name)));
        for (kind, name) in names {
            for &reference in kind.references() {
                assert!(
                    REFERENCE.probes[reference - 1]
                        .iter()
                        .any(|text| text == name),
                    "reference probe {reference} ({kind}) has no {name}: update the name to the \
                     reference build's"
                );
            }
        }
    }
}
