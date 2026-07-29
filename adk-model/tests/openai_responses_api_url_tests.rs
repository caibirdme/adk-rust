//! Request tests for configurable OpenAI Responses API URLs.

#![cfg(feature = "openai")]

use adk_core::{Content, Llm, LlmRequest};
use adk_model::openai::{OpenAIResponsesClient, OpenAIResponsesConfig};
use adk_model::retry::RetryConfig;
use futures::StreamExt;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn responses_client_uses_exact_http_api_url_without_appending_suffix() {
    let server = MockServer::start().await;
    let response = serde_json::json!({
        "id": "resp_router",
        "object": "response",
        "created_at": 0,
        "model": "router-model",
        "status": "completed",
        "output": [],
        "usage": {
            "input_tokens": 1,
            "input_tokens_details": { "cached_tokens": 0 },
            "output_tokens": 1,
            "output_tokens_details": { "reasoning_tokens": 0 },
            "total_tokens": 2
        }
    });

    Mock::given(method("POST"))
        .and(path("/router/arbitrary/invoke"))
        .and(query_param("tenant", "internal"))
        .respond_with(ResponseTemplate::new(200).set_body_json(response))
        .expect(1)
        .mount(&server)
        .await;

    let config = OpenAIResponsesConfig::new("test-key", "router-model")
        .with_api_url(format!("{}/router/arbitrary/invoke?tenant=internal", server.uri()));
    let client = OpenAIResponsesClient::new(config)
        .expect("client creation should succeed")
        .with_retry_config(RetryConfig::disabled());
    let request = LlmRequest::new("router-model", vec![Content::new("user").with_text("Hello")]);

    let mut responses =
        client.generate_content(request, false).await.expect("request should succeed");
    assert!(responses.next().await.transpose().expect("response should be valid").is_some());
}

#[tokio::test]
async fn responses_streaming_client_uses_exact_http_api_url_without_appending_suffix() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/router/stream/invoke"))
        .respond_with(ResponseTemplate::new(400))
        .expect(1)
        .mount(&server)
        .await;

    let config = OpenAIResponsesConfig::new("test-key", "router-model")
        .with_api_url(format!("{}/router/stream/invoke", server.uri()));
    let client = OpenAIResponsesClient::new(config)
        .expect("client creation should succeed")
        .with_retry_config(RetryConfig::disabled());
    let request = LlmRequest::new("router-model", vec![Content::new("user").with_text("Hello")]);

    let result = client.generate_content(request, true).await;
    assert!(result.is_err(), "mock error response should be returned");
}
