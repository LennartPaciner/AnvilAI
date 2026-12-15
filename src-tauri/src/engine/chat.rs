//! Chat über die OpenAI-kompatible Schnittstelle, die lokale Text-Engines üblicherweise anbieten.

use super::manager::Endpoint;
use crate::error::{AppError, Result};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", content = "value", rename_all = "lowercase")]
pub enum Event {
    Text(String),
    /// Gedankengang von Modellen, die ihn getrennt liefern.
    Thinking(String),
    /// Token pro Sekunde, falls die Engine es meldet.
    Speed(f64),
}

const GENERATE_KEYS: [&str; 3] = ["temperature", "top_p", "max_tokens"];

fn parse(line: &str) -> Result<Vec<Event>> {
    let Some(data) = line.strip_prefix("data:").map(str::trim) else {
        return Ok(vec![]);
    };
    if data.is_empty() || data == "[DONE]" {
        return Ok(vec![]);
    }
    let v: Value = serde_json::from_str(data)?;
    if let Some(e) = v.get("error") {
        let message = e["message"].as_str().unwrap_or("?");
        return Err(AppError::new("chat_failed", message));
    }
    let delta = &v["choices"][0]["delta"];
    let part = |key: &str| delta[key].as_str().filter(|t| !t.is_empty());
    let mut events = Vec::new();
    if let Some(t) = part("reasoning_content") {
        events.push(Event::Thinking(t.into()));
    }
    if let Some(t) = part("content") {
        events.push(Event::Text(t.into()));
    }
    if let Some(s) = v["timings"]["predicted_per_second"].as_f64() {
        events.push(Event::Speed(s));
    }
    Ok(events)
}

pub async fn stream(
    http: &reqwest::Client,
    endpoint: &Endpoint,
    messages: &[Message],
    params: &Map<String, Value>,
    mut on_event: impl FnMut(Event) -> Result<()>,
) -> Result<()> {
    let failed = |e: reqwest::Error| AppError::new("chat_failed", e);
    let mut body = json!({ "messages": messages, "stream": true });
    for key in GENERATE_KEYS {
        if let Some(v) = params.get(key).filter(|v| v.is_number()) {
            body[key] = v.clone();
        }
    }
    let response = http
        .post(format!("{}/v1/chat/completions", endpoint.url))
        .bearer_auth(&endpoint.key)
        .json(&body)
        .send()
        .await
        .map_err(failed)?;
    if !response.status().is_success() {
        let text = response.text().await.unwrap_or_default();
        let message = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| v["error"]["message"].as_str().map(String::from))
            .unwrap_or(text);
        return Err(AppError::new("chat_failed", message));
    }
    // Erst an Zeilenenden dekodieren: Netzwerkpakete können Umlaute zerteilen.
    let mut buffer: Vec<u8> = Vec::new();
    let mut chunks = response.bytes_stream();
    while let Some(chunk) = chunks.next().await {
        buffer.extend_from_slice(&chunk.map_err(failed)?);
        while let Some(end) = buffer.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = buffer.drain(..=end).collect();
            for event in parse(String::from_utf8_lossy(&line).trim())? {
                on_event(event)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stream_lines() {
        assert_eq!(
            parse(r#"data: {"choices":[{"delta":{"content":"Grüß"}}]}"#).unwrap(),
            [Event::Text("Grüß".into())]
        );
        assert_eq!(
            parse(r#"data: {"choices":[{"delta":{"reasoning_content":"hm","content":null}}]}"#)
                .unwrap(),
            [Event::Thinking("hm".into())]
        );
        assert_eq!(
            parse(r#"data: {"choices":[],"timings":{"predicted_per_second":12.5}}"#).unwrap(),
            [Event::Speed(12.5)]
        );
        assert!(parse("data: [DONE]").unwrap().is_empty());
        assert!(parse(": ping").unwrap().is_empty());
        assert!(parse(r#"data: {"error":{"message":"x"}}"#).is_err());
    }
}
