//! Property tests for configurable model API URLs.

use proptest::prelude::*;

fn api_url_strategy() -> impl Strategy<Value = String> {
    ("https?", "[a-z]{1,16}", "[a-z/]{1,64}")
        .prop_map(|(scheme, host, path)| format!("{scheme}://{host}.internal/{path}"))
}

#[cfg(feature = "anthropic")]
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn anthropic_api_url_survives_config_serialization(api_url in api_url_strategy()) {
        use adk_model::anthropic::AnthropicConfig;

        let config = AnthropicConfig::new("key", "model").with_api_url(&api_url);
        let json = serde_json::to_string(&config).unwrap();
        let decoded: AnthropicConfig = serde_json::from_str(&json).unwrap();

        prop_assert_eq!(decoded.api_url.as_deref(), Some(api_url.as_str()));
    }
}

#[cfg(feature = "openai")]
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn openai_api_url_survives_config_serialization(api_url in api_url_strategy()) {
        use adk_model::openai::OpenAIConfig;

        let config = OpenAIConfig::new("key", "model").with_api_url(&api_url);
        let json = serde_json::to_string(&config).unwrap();
        let decoded: OpenAIConfig = serde_json::from_str(&json).unwrap();

        prop_assert_eq!(decoded.api_url.as_deref(), Some(api_url.as_str()));
    }

    #[test]
    fn openai_compatible_api_url_survives_config_serialization(api_url in api_url_strategy()) {
        use adk_model::openai_compatible::OpenAICompatibleConfig;

        let config = OpenAICompatibleConfig::new("key", "model").with_api_url(&api_url);
        let json = serde_json::to_string(&config).unwrap();
        let decoded: OpenAICompatibleConfig = serde_json::from_str(&json).unwrap();

        prop_assert_eq!(decoded.api_url.as_deref(), Some(api_url.as_str()));
    }

    #[test]
    fn openai_responses_api_url_survives_config_serialization(api_url in api_url_strategy()) {
        use adk_model::openai::OpenAIResponsesConfig;

        let config = OpenAIResponsesConfig::new("key", "model").with_api_url(&api_url);
        let json = serde_json::to_string(&config).unwrap();
        let decoded: OpenAIResponsesConfig = serde_json::from_str(&json).unwrap();

        prop_assert_eq!(decoded.api_url.as_deref(), Some(api_url.as_str()));
    }
}

#[cfg(feature = "deepseek")]
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn deepseek_api_url_survives_config_serialization(api_url in api_url_strategy()) {
        use adk_model::deepseek::DeepSeekConfig;

        let config = DeepSeekConfig::new("key", "model").with_api_url(&api_url);
        let json = serde_json::to_string(&config).unwrap();
        let decoded: DeepSeekConfig = serde_json::from_str(&json).unwrap();

        prop_assert_eq!(decoded.api_url.as_deref(), Some(api_url.as_str()));
    }
}

#[cfg(feature = "groq")]
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100))]

    #[test]
    fn groq_api_url_survives_config_serialization(api_url in api_url_strategy()) {
        use adk_model::groq::GroqConfig;

        let config = GroqConfig::new("key", "model").with_api_url(&api_url);
        let json = serde_json::to_string(&config).unwrap();
        let decoded: GroqConfig = serde_json::from_str(&json).unwrap();

        prop_assert_eq!(decoded.api_url.as_deref(), Some(api_url.as_str()));
    }
}
