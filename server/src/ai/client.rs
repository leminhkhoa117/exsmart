//! Client goi AI OpenAI-compatible (port services/ai/client.js cu).

use std::time::Duration;

use axum::http::StatusCode;
use base64::{engine::general_purpose::STANDARD, Engine};
use futures_util::StreamExt;
use serde_json::{json, Value};
use tokio::sync::mpsc;

use crate::{app::AppState, error::AppError};

#[derive(Debug, Clone, Default)]
pub struct Usage {
    pub input: i64,
    pub output: i64,
    pub cost: f64,
}

impl Usage {
    pub fn add(&mut self, other: &Usage) {
        self.input += other.input;
        self.output += other.output;
        self.cost += other.cost;
    }

    pub fn to_value(&self) -> Value {
        json!({ "input": self.input, "output": self.output, "cost": self.cost })
    }
}

#[derive(Debug, Clone)]
pub struct ChatOptions {
    pub model: Option<String>,
    pub temperature: f64,
    pub max_tokens: u32,
    pub json: bool,
    pub reasoning_effort: Option<String>,
    pub timeout_ms: Option<u64>,
    pub session_id: Option<String>,
}

impl Default for ChatOptions {
    fn default() -> Self {
        ChatOptions {
            model: None,
            temperature: 0.2,
            max_tokens: 6000,
            json: false,
            reasoning_effort: None,
            timeout_ms: None,
            session_id: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ChatResponse {
    pub text: String,
    pub model: String,
    pub finish_reason: String,
    pub usage: Usage,
}

struct PostError {
    upstream_status: Option<u16>,
    finish_reason: Option<String>,
    error: AppError,
}

fn user_agent(state: &AppState) -> String {
    format!(
        "PTBrain/0.2 (research-reader; mailto:{})",
        state.config.contact_email
    )
}

fn ensure_key(state: &AppState) -> Result<(), AppError> {
    if state.config.ai_api_key.trim().is_empty() {
        return Err(AppError::coded(
            StatusCode::SERVICE_UNAVAILABLE,
            "AI_NOT_CONFIGURED",
            "Chưa cấu hình AI_API_KEY. Thêm key vào .env rồi khởi động lại server.",
        ));
    }
    Ok(())
}

fn usage_from(v: Option<&Value>) -> Usage {
    let get = |k: &str| -> f64 {
        v.and_then(|x| x.get(k))
            .and_then(|n| n.as_f64())
            .unwrap_or(0.0)
    };
    let cost = v
        .and_then(|x| x.get("cost"))
        .and_then(|n| n.as_f64())
        .or_else(|| {
            v.and_then(|x| x.get("opencode"))
                .and_then(|o| o.get("list_cost"))
                .and_then(|n| n.as_f64())
        })
        .unwrap_or(0.0);
    Usage {
        input: get("prompt_tokens") as i64,
        output: get("completion_tokens") as i64,
        cost,
    }
}

fn timeout_of(state: &AppState, opts: &ChatOptions) -> Duration {
    Duration::from_millis(opts.timeout_ms.unwrap_or(state.config.ai_timeout_ms))
}

#[allow(clippy::result_large_err)]
async fn post_once(
    state: &AppState,
    body: &Value,
    session_id: Option<&str>,
    timeout: Duration,
) -> Result<ChatResponse, PostError> {
    let url = format!(
        "{}/chat/completions",
        state.config.ai_base_url.trim().trim_end_matches('/')
    );
    let response = state
        .http_client
        .post(&url)
        .header(
            "Authorization",
            format!("Bearer {}", state.config.ai_api_key),
        )
        .header("Content-Type", "application/json")
        .header("User-Agent", user_agent(state))
        .header("x-opencode-session", session_id.unwrap_or("ptbrain-reader"))
        .timeout(timeout)
        .json(body)
        .send()
        .await
        .map_err(|_e| PostError {
            upstream_status: None,
            finish_reason: None,
            error: AppError::coded(
                StatusCode::GATEWAY_TIMEOUT,
                "AI_TIMEOUT",
                "AI không phản hồi kịp. Vui lòng thử lại sau.".to_string(),
            ),
        })?;
    let status = response.status();
    let raw = response.text().await.unwrap_or_default();
    let parsed: Option<Value> = serde_json::from_str(&raw).ok();
    if !status.is_success() {
        let message = parsed
            .as_ref()
            .and_then(|j| {
                j.get("error")
                    .and_then(|e| e.get("message"))
                    .and_then(|m| m.as_str())
                    .or_else(|| j.get("message").and_then(|m| m.as_str()))
            })
            .unwrap_or(&format!("AI trả lỗi HTTP {}", status.as_u16()))
            .to_string();
        return Err(PostError {
            upstream_status: Some(status.as_u16()),
            finish_reason: None,
            error: AppError::coded(StatusCode::BAD_GATEWAY, "AI_ERROR", message),
        });
    }
    let finish = parsed
        .as_ref()
        .and_then(|j| j.pointer("/choices/0/finish_reason"))
        .and_then(|f| f.as_str())
        .unwrap_or("unknown")
        .to_string();
    let text = parsed
        .as_ref()
        .and_then(|j| j.pointer("/choices/0/message/content"))
        .and_then(|c| c.as_str())
        .unwrap_or("")
        .to_string();
    if text.trim().is_empty() {
        return Err(PostError {
            upstream_status: None,
            finish_reason: Some(finish.clone()),
            error: AppError::coded(
                StatusCode::BAD_GATEWAY,
                "AI_EMPTY",
                format!("AI trả về nội dung rỗng (finish_reason: {finish})"),
            ),
        });
    }
    Ok(ChatResponse {
        text,
        model: parsed
            .as_ref()
            .and_then(|j| j.get("model"))
            .and_then(|m| m.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| state.config.ai_model.clone()),
        finish_reason: finish,
        usage: usage_from(parsed.as_ref().and_then(|j| j.get("usage"))),
    })
}

/// Neu model dung het token cho reasoning (finish_reason=length, content rong),
/// thu lai mot lan voi budget lon hon nhu ban cu.
#[allow(clippy::result_large_err)]
async fn post_with_retry(
    state: &AppState,
    body: &Value,
    session_id: Option<&str>,
    timeout: Duration,
) -> Result<ChatResponse, PostError> {
    match post_once(state, body, session_id, timeout).await {
        Ok(r) => Ok(r),
        Err(e) => {
            let by_length =
                e.error.code() == "AI_EMPTY" && e.finish_reason.as_deref() == Some("length");
            if !by_length {
                return Err(e);
            }
            let mut retry_body = body.clone();
            let current = body.get("max_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
            let bumped = (current * 2).clamp(9000, 16000);
            retry_body["max_tokens"] = json!(bumped);
            // Lượt thử lại sinh output dài hơn nên cần thêm thời gian tương xứng.
            post_once(state, &retry_body, session_id, timeout.saturating_mul(2)).await
        }
    }
}

fn matches_any(message: &str, needles: &[&str]) -> bool {
    let lower = message.to_lowercase();
    needles.iter().any(|n| lower.contains(n))
}

/// Goi chat completion thuong. json=true se yeu cau JSON mode; neu model khong ho tro
/// response_format/reasoning thi tu thu lai khong co cac tuy chon do.
pub async fn chat_completion(
    state: &AppState,
    messages: Value,
    opts: &ChatOptions,
) -> Result<ChatResponse, AppError> {
    ensure_key(state)?;
    let timeout = timeout_of(state, opts);
    let build = |with_json: bool, with_reasoning: bool| -> Value {
        let mut body = json!({
            "model": opts.model.clone().unwrap_or_else(|| state.config.ai_model.clone()),
            "messages": messages,
            "temperature": opts.temperature,
            "max_tokens": opts.max_tokens,
        });
        if with_json && opts.json {
            body["response_format"] = json!({ "type": "json_object" });
        }
        if with_reasoning {
            if let Some(effort) = &opts.reasoning_effort {
                body["reasoning_effort"] = Value::String(effort.clone());
            }
        }
        body
    };
    let session = opts.session_id.as_deref();
    let first = post_with_retry(state, &build(true, true), session, timeout).await;
    match first {
        Ok(r) => Ok(r),
        Err(e) => {
            let message = e.error.message();
            let unsupported_reasoning = e.upstream_status == Some(400)
                && matches_any(
                    &message,
                    &["reasoning", "unknown", "unsupported", "invalid"],
                );
            if unsupported_reasoning {
                return post_with_retry(state, &build(true, false), session, timeout)
                    .await
                    .map_err(|e| e.error);
            }
            let unsupported_json = opts.json
                && e.upstream_status == Some(400)
                && matches_any(
                    &message,
                    &["response_format", "json mode", "json_mode", "not support"],
                );
            if !unsupported_json {
                return Err(e.error);
            }
            post_with_retry(state, &build(false, true), session, timeout)
                .await
                .map_err(|e| e.error)
        }
    }
}

async fn fallback_for_length(
    state: &AppState,
    messages: &Value,
    opts: &ChatOptions,
    tx: &mpsc::Sender<String>,
) -> Result<ChatResponse, AppError> {
    let mut fb_opts = opts.clone();
    fb_opts.max_tokens = (opts.max_tokens * 2).clamp(9000, 16000);
    fb_opts.json = false;
    let fallback = chat_completion(state, messages.clone(), &fb_opts).await?;
    let _ = tx.send(fallback.text.clone()).await;
    Ok(fallback)
}

/// Goi o che do streaming: moi delta gui qua channel, tra ve cau tra loi day du + usage.
pub async fn chat_completion_stream(
    state: &AppState,
    messages: Value,
    opts: &ChatOptions,
    tx: mpsc::Sender<String>,
) -> Result<ChatResponse, AppError> {
    ensure_key(state)?;
    let timeout = timeout_of(state, opts);
    let mut body = json!({
        "model": opts.model.clone().unwrap_or_else(|| state.config.ai_model.clone()),
        "messages": messages,
        "temperature": opts.temperature,
        "max_tokens": opts.max_tokens,
        "stream": true,
    });
    if let Some(effort) = &opts.reasoning_effort {
        body["reasoning_effort"] = Value::String(effort.clone());
    }
    let url = format!(
        "{}/chat/completions",
        state.config.ai_base_url.trim().trim_end_matches('/')
    );
    let response = state
        .http_client
        .post(&url)
        .header(
            "Authorization",
            format!("Bearer {}", state.config.ai_api_key),
        )
        .header("Content-Type", "application/json")
        .header("User-Agent", user_agent(state))
        .header(
            "x-opencode-session",
            opts.session_id.as_deref().unwrap_or("ptbrain-chat-stream"),
        )
        .timeout(timeout)
        .json(&body)
        .send()
        .await
        .map_err(|_e| {
            AppError::coded(
                StatusCode::GATEWAY_TIMEOUT,
                "AI_TIMEOUT",
                "AI không phản hồi kịp. Vui lòng thử lại sau.".to_string(),
            )
        })?;
    let status = response.status();
    if !status.is_success() {
        let raw = response.text().await.unwrap_or_default();
        let parsed: Option<Value> = serde_json::from_str(&raw).ok();
        let message = parsed
            .as_ref()
            .and_then(|j| {
                j.get("error")
                    .and_then(|e| e.get("message"))
                    .and_then(|m| m.as_str())
                    .or_else(|| j.get("message").and_then(|m| m.as_str()))
            })
            .unwrap_or(&format!("AI trả lỗi HTTP {}", status.as_u16()))
            .to_string();
        return Err(AppError::coded(
            StatusCode::BAD_GATEWAY,
            "AI_ERROR",
            message,
        ));
    }
    let content_type = response
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    if !content_type.contains("text/event-stream") {
        let raw = response.text().await.unwrap_or_default();
        let parsed: Value = serde_json::from_str(&raw).map_err(|_| {
            AppError::coded(
                StatusCode::BAD_GATEWAY,
                "AI_INVALID_STREAM",
                "AI trả về định dạng không hỗ trợ",
            )
        })?;
        let text = parsed
            .pointer("/choices/0/message/content")
            .and_then(|c| c.as_str())
            .unwrap_or("");
        if text.trim().is_empty() {
            if parsed
                .pointer("/choices/0/finish_reason")
                .and_then(|f| f.as_str())
                == Some("length")
            {
                return fallback_for_length(state, &messages, opts, &tx).await;
            }
            return Err(AppError::coded(
                StatusCode::BAD_GATEWAY,
                "AI_EMPTY",
                "AI trả về nội dung rỗng",
            ));
        }
        let _ = tx.send(text.to_string()).await;
        return Ok(ChatResponse {
            text: text.to_string(),
            model: parsed
                .get("model")
                .and_then(|m| m.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| state.config.ai_model.clone()),
            finish_reason: parsed
                .pointer("/choices/0/finish_reason")
                .and_then(|f| f.as_str())
                .unwrap_or("")
                .to_string(),
            usage: usage_from(parsed.get("usage")),
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn parse_line(
        line: &str,
        full: &mut String,
        usage: &mut Option<Value>,
        model: &mut String,
        finish: &mut String,
    ) -> Option<String> {
        let trimmed = line.strip_suffix('\r').unwrap_or(line);
        let data = trimmed.strip_prefix("data:")?.trim();
        if data.is_empty() || data == "[DONE]" {
            return None;
        }
        let parsed: Value = serde_json::from_str(data).ok()?;
        if let Some(u) = parsed.get("usage") {
            *usage = Some(u.clone());
        }
        if let Some(m) = parsed.get("model").and_then(|m| m.as_str()) {
            *model = m.to_string();
        }
        if let Some(f) = parsed
            .pointer("/choices/0/finish_reason")
            .and_then(|f| f.as_str())
        {
            *finish = f.to_string();
        }
        let delta = parsed
            .pointer("/choices/0/delta/content")
            .and_then(|c| c.as_str())
            .or_else(|| {
                parsed
                    .pointer("/choices/0/message/content")
                    .and_then(|c| c.as_str())
            })
            .unwrap_or("");
        if delta.is_empty() {
            None
        } else {
            full.push_str(delta);
            Some(delta.to_string())
        }
    }

    let mut byte_stream = response.bytes_stream();
    let mut buffer = String::new();
    let mut full = String::new();
    let mut usage: Option<Value> = None;
    let mut resolved_model = state.config.ai_model.clone();
    let mut finish_reason = String::new();
    let mut tx_dead = false;
    while let Some(chunk) = byte_stream.next().await {
        if tx_dead {
            break;
        }
        let chunk = chunk.map_err(|_e| {
            AppError::coded(
                StatusCode::GATEWAY_TIMEOUT,
                "AI_TIMEOUT",
                "AI không phản hồi kịp. Vui lòng thử lại sau.".to_string(),
            )
        })?;
        buffer.push_str(&String::from_utf8_lossy(&chunk));
        while let Some(pos) = buffer.find('\n') {
            let line = buffer[..pos].to_string();
            buffer.drain(..=pos);
            if let Some(delta) = parse_line(
                &line,
                &mut full,
                &mut usage,
                &mut resolved_model,
                &mut finish_reason,
            ) {
                if !tx_dead && tx.send(delta).await.is_err() {
                    tx_dead = true;
                }
            }
        }
    }
    if !buffer.is_empty() {
        let line = buffer.clone();
        if let Some(delta) = parse_line(
            &line,
            &mut full,
            &mut usage,
            &mut resolved_model,
            &mut finish_reason,
        ) {
            if !tx_dead {
                let _ = tx.send(delta).await;
            }
        }
    }
    if full.trim().is_empty() {
        if finish_reason == "length" {
            return fallback_for_length(state, &messages, opts, &tx).await;
        }
        return Err(AppError::coded(
            StatusCode::BAD_GATEWAY,
            "AI_EMPTY",
            format!(
                "AI trả về nội dung rỗng (finish_reason: {})",
                if finish_reason.is_empty() {
                    "unknown"
                } else {
                    &finish_reason
                }
            ),
        ));
    }
    Ok(ChatResponse {
        text: full,
        model: resolved_model,
        finish_reason,
        usage: usage_from(usage.as_ref()),
    })
}

/// Goi model vision voi anh (bytes + mime), tra ve JSON neu json=true.
pub async fn vision_completion(
    state: &AppState,
    system: &str,
    text: &str,
    images: &[(Vec<u8>, String)],
    opts: &ChatOptions,
) -> Result<ChatResponse, AppError> {
    let mut content: Vec<Value> = vec![json!({ "type": "text", "text": text })];
    for (bytes, mime) in images {
        content.push(json!({
            "type": "image_url",
            "image_url": { "url": format!("data:{};base64,{}", if mime.is_empty() { "image/jpeg" } else { mime }, STANDARD.encode(bytes)) }
        }));
    }
    let mut vision_opts = opts.clone();
    if vision_opts.model.is_none() {
        vision_opts.model = Some(state.config.ai_vision_model.clone());
    }
    vision_opts.temperature = 0.1;
    let messages = json!([
        { "role": "system", "content": system },
        { "role": "user", "content": content },
    ]);
    chat_completion(state, messages, &vision_opts).await
}
