//! Unit tests for `heyu_core::config`.

use super::{BrainKind, Config, ConfigError};

#[test]
fn defaults_are_valid() {
    let cfg = Config::default();
    assert_eq!(cfg.brain, BrainKind::Agy);
    assert_eq!(cfg.listen, "127.0.0.1:8787");
    assert_eq!(cfg.agy_bin, "agy");
    assert!(cfg.speak_replies);
    cfg.validate().unwrap();
}

#[test]
fn parses_partial_toml_with_defaults() {
    let cfg = Config::from_toml(
        r#"
        listen = "127.0.0.1:9000"
        model = "Gemini Helium"
        speak_replies = false
        "#,
    )
    .unwrap();
    assert_eq!(cfg.listen, "127.0.0.1:9000");
    assert_eq!(cfg.model.as_deref(), Some("Gemini Helium"));
    assert!(!cfg.speak_replies);
    assert_eq!(cfg.agy_bin, "agy");
}

#[test]
fn rejects_invalid_toml_and_blank_fields() {
    assert!(matches!(
        Config::from_toml("listen = [1, 2"),
        Err(ConfigError::Parse(_))
    ));
    assert!(matches!(
        Config::from_toml(r#"listen = "   ""#),
        Err(ConfigError::EmptyField("listen"))
    ));
    assert!(matches!(
        Config::from_toml(r#"agy_bin = """#),
        Err(ConfigError::EmptyField("agy_bin"))
    ));
    assert!(matches!(
        Config::from_toml(r#"voice = "  ""#),
        Err(ConfigError::EmptyField("voice"))
    ));
}
