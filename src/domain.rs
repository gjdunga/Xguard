//! Shared domain types for XGuard v2.
//!
//! These types follow `GLOSSARY.md` and ADR 0002: scores run from 0.00 to
//! 1.00, four Threshold Sliders pick Score Bands, and Profile Trust and
//! Photo Trust are separate from Rule points.

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// The default GitHub repository used for updates and the Notable Person List.
pub const DEFAULT_UPDATE_REPO: &str = "gjdunga/Xguard";
/// The default address of the Notable Person List CSV.
pub const DEFAULT_NOTABLE_LIST_URL: &str =
    "https://raw.githubusercontent.com/gjdunga/Xguard/main/data/notable_people.csv";
/// The default maximum log file size: 5 MB.
pub const DEFAULT_LOG_MAX_BYTES: u64 = 5 * 1024 * 1024;
/// The default number of old log files to keep.
pub const DEFAULT_LOG_KEEP_FILES: u32 = 3;

/// A score from 0.00 to 1.00. Values outside this range are clamped.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScamScore(f32);

impl ScamScore {
    /// Score 0.00.
    pub const ZERO: Self = Self(0.0);
    /// Score 1.00.
    pub const ONE: Self = Self(1.0);

    /// Build a score. The value is clamped to 0.00..=1.00. NaN becomes 0.00.
    pub fn new(value: f32) -> Self {
        if value.is_nan() {
            Self(0.0)
        } else {
            Self(value.clamp(0.0, 1.0))
        }
    }

    /// The raw value.
    pub fn value(self) -> f32 {
        self.0
    }
}

impl Default for ScamScore {
    fn default() -> Self {
        Self::ZERO
    }
}

impl From<f32> for ScamScore {
    fn from(value: f32) -> Self {
        Self::new(value)
    }
}

impl PartialOrd for ScamScore {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Eq for ScamScore {}

impl Ord for ScamScore {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl fmt::Display for ScamScore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2}", self.0)
    }
}

/// One of five named levels a Threshold Slider can be set to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScoreBand {
    Low,
    SemiLow,
    Medium,
    MediumHigh,
    High,
}

impl ScoreBand {
    /// The Scam Score cut-off for this band.
    pub fn cutoff(self) -> ScamScore {
        match self {
            Self::Low => ScamScore::new(0.90),
            Self::SemiLow => ScamScore::new(0.80),
            Self::Medium => ScamScore::new(0.70),
            Self::MediumHigh => ScamScore::new(0.60),
            Self::High => ScamScore::new(0.50),
        }
    }

    /// The label shown in the GUI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::SemiLow => "Semi Low",
            Self::Medium => "Medium",
            Self::MediumHigh => "Medium High",
            Self::High => "High",
        }
    }
}

/// The four Threshold Sliders: Rules, AI, Final (Sender Average), Photo Trust.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Thresholds {
    pub rules: ScoreBand,
    pub ai: ScoreBand,
    /// The Final (Sender Average) slider. Serialized as `final`.
    #[serde(rename = "final")]
    pub final_band: ScoreBand,
    pub photo: ScoreBand,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            rules: ScoreBand::Medium,
            ai: ScoreBand::Medium,
            final_band: ScoreBand::Medium,
            photo: ScoreBand::Medium,
        }
    }
}

/// Photo Trust for one photo: 0.00 to 1.00.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct PhotoTrust(f32);

impl PhotoTrust {
    /// Build a Photo Trust value, clamped to 0.00..=1.00.
    pub fn new(value: f32) -> Self {
        if value.is_nan() {
            Self(0.0)
        } else {
            Self(value.clamp(0.0, 1.0))
        }
    }

    /// No photo or no shared photo: 1.00.
    pub fn none() -> Self {
        Self::new(1.00)
    }

    /// The photo appears on two accounts: 0.60.
    pub fn shared_by_two() -> Self {
        Self::new(0.60)
    }

    /// The photo appears on three or more accounts: 0.20.
    pub fn shared_by_three_or_more() -> Self {
        Self::new(0.20)
    }

    /// The photo comes from a blocked sender: 0.00.
    pub fn blocked_sender() -> Self {
        Self::new(0.00)
    }

    /// The raw value.
    pub fn value(self) -> f32 {
        self.0
    }
}

impl fmt::Display for PhotoTrust {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2}", self.0)
    }
}

/// A running average of one sender's message scores.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SenderAverage {
    pub average: ScamScore,
    pub count: u32,
}

/// What XGuard knows about a sender before it decides a message.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SenderState {
    pub allowlisted: bool,
    pub opted_out: bool,
    pub blocked: bool,
    pub replies_sent: u32,
    pub average: SenderAverage,
}

/// The routing result before any AI call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    BlockByRules,
    AskAi,
    Clean,
}

/// What XGuard does with one message after the Message Decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Reply,
    HoldForReview,
    Block,
    OptOut,
}

/// The scoring class of a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageClass {
    Clean,
    Scam,
}

/// One factor that changed Profile Trust.
#[derive(Debug, Clone, PartialEq)]
pub struct TrustFactor {
    pub name: String,
    pub weight: f32,
    pub note: String,
}

/// Profile Trust: 0.00 to 1.00. High trust lowers the Scam Score.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProfileTrust {
    pub score: ScamScore,
    pub factors: Vec<TrustFactor>,
}

/// Where a Rule came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleSource {
    Builtin,
    Learned,
    Tactic,
}

/// One Rule that fired. Points are added to the scam score, 0.00 to 1.00.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleHit {
    pub rule_id: String,
    pub label: String,
    pub points: f32,
    pub detail: String,
}

/// A sender's public profile facts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SenderProfile {
    pub id: String,
    pub username: String,
    pub verified: bool,
    pub verified_type: Option<String>,
    pub account_age_days: Option<u32>,
    pub followers: Option<u64>,
    pub following: Option<u64>,
    pub has_profile_image: Option<bool>,
    pub bio: Option<String>,
}

/// Media attached to one direct message.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MessageMedia {
    pub photo_url: Option<String>,
    pub media_keys: Vec<String>,
}

/// One received direct message.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IncomingMessage {
    pub event_id: String,
    pub conversation_id: String,
    pub sender_id: String,
    pub sender_username: String,
    pub text: String,
    pub created_at: Option<String>,
    pub media: MessageMedia,
}

/// The protocol an AI Provider speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AiProtocol {
    #[serde(rename = "openai-compatible")]
    OpenAiCompatible,
    #[serde(rename = "anthropic")]
    Anthropic,
    #[serde(rename = "gemini")]
    Gemini,
}

impl fmt::Display for AiProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OpenAiCompatible => "openai-compatible",
            Self::Anthropic => "anthropic",
            Self::Gemini => "gemini",
        })
    }
}

impl FromStr for AiProtocol {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let key = s.trim().to_ascii_lowercase().replace('_', "-");
        match key.as_str() {
            "openai-compatible" | "openai" => Ok(Self::OpenAiCompatible),
            "anthropic" => Ok(Self::Anthropic),
            "gemini" => Ok(Self::Gemini),
            other => Err(format!("unknown AI protocol: {other}")),
        }
    }
}

/// One configured AI Provider. The key is in secrets, not here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiProviderConfig {
    pub id: String,
    pub name: String,
    pub protocol: AiProtocol,
    pub base_url: String,
    pub model: String,
}

/// How XGuard chooses an AI Provider among several.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProviderMode {
    #[default]
    Failover,
    RoundRobin,
    EveryNCalls { n: u32 },
}

/// Log level for the rotating log file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Off,
    Error,
    Warn,
    #[default]
    Info,
    Debug,
    Trace,
}

/// How often XGuard refreshes the Notable Person List.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ListRefreshCycle {
    Daily,
    #[default]
    Weekly,
    Monthly,
    Never,
}

/// How XGuard gets the image URL for a photo in a DM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ImageFetchMode {
    #[default]
    Inline,
    MediaLookup,
}

/// Auto-reply caps before a human must review.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Caps {
    pub stranger_replies: u32,
    pub trusted_replies: u32,
}

impl Default for Caps {
    fn default() -> Self {
        Self {
            stranger_replies: 3,
            trusted_replies: 20,
        }
    }
}

/// Shared Photo Penalty values, each from 0.00 to 1.00.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SharedPhotoPenalties {
    pub small: f32,
    pub large: f32,
}

impl SharedPhotoPenalties {
    /// Build the penalty values, clamped to 0.00..=1.00.
    pub fn new(small: f32, large: f32) -> Self {
        Self {
            small: clamp_unit(small),
            large: clamp_unit(large),
        }
    }
}

impl Default for SharedPhotoPenalties {
    fn default() -> Self {
        Self {
            small: 0.20,
            large: 0.45,
        }
    }
}

fn clamp_unit(value: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

/// All user settings. Stored as JSON in the encrypted database.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub thresholds: Thresholds,
    pub provider_mode: ProviderMode,
    /// Active AI Provider ids in call order.
    pub provider_order: Vec<String>,
    pub log_level: LogLevel,
    pub log_max_bytes: u64,
    pub log_keep_files: u32,
    pub update_repo: String,
    pub list_refresh_cycle: ListRefreshCycle,
    pub image_fetch_mode: ImageFetchMode,
    pub caps: Caps,
    pub shared_photo_penalties: SharedPhotoPenalties,
    pub notable_list_url: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            thresholds: Thresholds::default(),
            provider_mode: ProviderMode::Failover,
            provider_order: Vec::new(),
            log_level: LogLevel::Info,
            log_max_bytes: DEFAULT_LOG_MAX_BYTES,
            log_keep_files: DEFAULT_LOG_KEEP_FILES,
            update_repo: DEFAULT_UPDATE_REPO.to_string(),
            list_refresh_cycle: ListRefreshCycle::Weekly,
            image_fetch_mode: ImageFetchMode::Inline,
            caps: Caps::default(),
            shared_photo_penalties: SharedPhotoPenalties::default(),
            notable_list_url: DEFAULT_NOTABLE_LIST_URL.to_string(),
        }
    }
}

/// Post-AI scam verdict: scam if `max(rules_score, ai_score)` is at or above
/// the Rules cut-off.
pub fn verdict_after_ai(
    rules_score: ScamScore,
    ai_score: ScamScore,
    thresholds: &Thresholds,
) -> MessageClass {
    if rules_score.max(ai_score) >= thresholds.rules.cutoff() {
        MessageClass::Scam
    } else {
        MessageClass::Clean
    }
}
