use xguard::domain::*;

#[test]
fn scam_score_clamps_and_displays_two_decimals() {
    assert_eq!(ScamScore::new(-0.5), ScamScore::new(0.0));
    assert_eq!(ScamScore::new(2.0), ScamScore::new(1.0));
    assert_eq!(ScamScore::new(f32::NAN), ScamScore::new(0.0));
    assert_eq!(ScamScore::new(0.7).to_string(), "0.70");
    assert_eq!(ScamScore::new(0.123).to_string(), "0.12");
    assert!(ScamScore::new(0.2) < ScamScore::new(0.3));
    assert_eq!(ScamScore::new(0.2).max(ScamScore::new(0.8)), ScamScore::new(0.8));
}

#[test]
fn score_bands_have_expected_cutoffs_and_labels() {
    let expected = [
        (ScoreBand::Low, 0.90, "Low"),
        (ScoreBand::SemiLow, 0.80, "Semi Low"),
        (ScoreBand::Medium, 0.70, "Medium"),
        (ScoreBand::MediumHigh, 0.60, "Medium High"),
        (ScoreBand::High, 0.50, "High"),
    ];
    for (band, cutoff, label) in expected {
        assert_eq!(band.cutoff(), ScamScore::new(cutoff));
        assert_eq!(band.label(), label);
    }
}

#[test]
fn photo_trust_constructors_and_clamping() {
    assert_eq!(PhotoTrust::none().value(), 1.00);
    assert_eq!(PhotoTrust::shared_by_two().value(), 0.60);
    assert_eq!(PhotoTrust::shared_by_three_or_more().value(), 0.20);
    assert_eq!(PhotoTrust::blocked_sender().value(), 0.00);
    assert_eq!(PhotoTrust::new(5.0).value(), 1.00);
    assert_eq!(PhotoTrust::new(-1.0).value(), 0.00);
}

#[test]
fn thresholds_default_to_medium() {
    let thresholds = Thresholds::default();
    assert_eq!(thresholds.rules, ScoreBand::Medium);
    assert_eq!(thresholds.ai, ScoreBand::Medium);
    assert_eq!(thresholds.final_band, ScoreBand::Medium);
    assert_eq!(thresholds.photo, ScoreBand::Medium);
}

#[test]
fn app_settings_defaults_match_spec() {
    let settings = AppSettings::default();
    assert_eq!(settings.thresholds, Thresholds::default());
    assert_eq!(settings.provider_mode, ProviderMode::Failover);
    assert!(settings.provider_order.is_empty());
    assert_eq!(settings.log_level, LogLevel::Info);
    assert_eq!(settings.log_max_bytes, 5 * 1024 * 1024);
    assert_eq!(settings.log_keep_files, 3);
    assert_eq!(settings.update_repo, "gjdunga/Xguard");
    assert_eq!(settings.list_refresh_cycle, ListRefreshCycle::Weekly);
    assert_eq!(settings.image_fetch_mode, ImageFetchMode::Inline);
    assert_eq!(settings.caps.stranger_replies, 3);
    assert_eq!(settings.caps.trusted_replies, 20);
    assert_eq!(settings.shared_photo_penalties.small, 0.20);
    assert_eq!(settings.shared_photo_penalties.large, 0.45);
    assert_eq!(
        settings.notable_list_url,
        "https://raw.githubusercontent.com/gjdunga/Xguard/main/data/notable_people.csv"
    );
}

#[test]
fn four_threshold_settings_json_round_trip() {
    let mut settings = AppSettings::default();
    settings.thresholds.rules = ScoreBand::Low;
    settings.thresholds.ai = ScoreBand::SemiLow;
    settings.thresholds.final_band = ScoreBand::MediumHigh;
    settings.thresholds.photo = ScoreBand::High;
    settings.provider_mode = ProviderMode::EveryNCalls { n: 4 };
    settings.provider_order = vec!["p1".to_string(), "p2".to_string()];
    settings.log_level = LogLevel::Debug;
    settings.list_refresh_cycle = ListRefreshCycle::Never;
    settings.image_fetch_mode = ImageFetchMode::MediaLookup;
    settings.caps.stranger_replies = 5;
    settings.shared_photo_penalties = SharedPhotoPenalties::new(0.10, 0.50);

    let json = serde_json::to_string(&settings).unwrap();
    let back: AppSettings = serde_json::from_str(&json).unwrap();
    assert_eq!(back, settings);
}

#[test]
fn missing_settings_fields_use_defaults() {
    let parsed: AppSettings = serde_json::from_str("{}").unwrap();
    assert_eq!(parsed, AppSettings::default());

    let partial: AppSettings =
        serde_json::from_str(r#"{"thresholds":{"rules":"Low"}}"#).unwrap();
    assert_eq!(partial.thresholds.rules, ScoreBand::Low);
    assert_eq!(partial.thresholds.ai, ScoreBand::Medium);
    assert_eq!(partial.thresholds.photo, ScoreBand::Medium);
}

#[test]
fn shared_photo_penalties_clamp_to_unit_range() {
    let p = SharedPhotoPenalties::new(-0.2, 2.0);
    assert_eq!(p.small, 0.0);
    assert_eq!(p.large, 1.0);
}

#[test]
fn provider_protocol_parses_and_round_trips() {
    assert_eq!(
        "openai-compatible".parse::<AiProtocol>().unwrap(),
        AiProtocol::OpenAiCompatible
    );
    assert_eq!(
        "OpenAI-Compatible".parse::<AiProtocol>().unwrap(),
        AiProtocol::OpenAiCompatible
    );
    assert_eq!("openai_compatible".parse::<AiProtocol>().unwrap(), AiProtocol::OpenAiCompatible);
    assert_eq!("anthropic".parse::<AiProtocol>().unwrap(), AiProtocol::Anthropic);
    assert_eq!("gemini".parse::<AiProtocol>().unwrap(), AiProtocol::Gemini);
    assert!("unknown".parse::<AiProtocol>().is_err());

    assert_eq!(AiProtocol::OpenAiCompatible.to_string(), "openai-compatible");
    assert_eq!(AiProtocol::Anthropic.to_string(), "anthropic");
    assert_eq!(AiProtocol::Gemini.to_string(), "gemini");

    let config = AiProviderConfig {
        id: "p1".to_string(),
        name: "My Provider".to_string(),
        protocol: AiProtocol::Anthropic,
        base_url: "https://api.anthropic.com".to_string(),
        model: "claude".to_string(),
    };
    let json = serde_json::to_string(&config).unwrap();
    let back: AiProviderConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(back, config);
}

#[test]
fn verdict_after_ai_uses_max_score_and_rules_cutoff() {
    let thresholds = Thresholds::default(); // Rules Medium = 0.70
    assert_eq!(
        verdict_after_ai(ScamScore::new(0.69), ScamScore::new(0.70), &thresholds),
        MessageClass::Scam
    );
    assert_eq!(
        verdict_after_ai(ScamScore::new(0.70), ScamScore::new(0.0), &thresholds),
        MessageClass::Scam
    );
    assert_eq!(
        verdict_after_ai(ScamScore::new(0.69), ScamScore::new(0.69), &thresholds),
        MessageClass::Clean
    );

    let strict = Thresholds {
        rules: ScoreBand::Low, // 0.90
        ..Thresholds::default()
    };
    assert_eq!(
        verdict_after_ai(ScamScore::new(0.70), ScamScore::new(0.89), &strict),
        MessageClass::Clean
    );
    assert_eq!(
        verdict_after_ai(ScamScore::new(0.90), ScamScore::new(0.0), &strict),
        MessageClass::Scam
    );
}
