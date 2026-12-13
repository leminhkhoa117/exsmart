//! Helper dung chung cho chat SSE: AI chay trong task nen rieng, finalize (ghi quota/luu lich su)
//! chay trong chinh task do nen ke ca khi client da ngat ket noi.

use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::{stream, StreamExt};
use serde_json::{json, Value};
use tokio::sync::{mpsc, oneshot};

use crate::{app::AppState, error::AppError};

use super::client::{chat_completion_stream, ChatOptions, ChatResponse};

pub type FinalizeFuture = Pin<Box<dyn Future<Output = Result<Value, AppError>> + Send>>;
pub type Finalizer = Box<dyn FnOnce(ChatResponse) -> FinalizeFuture + Send>;

/// Chay AI stream trong task nen; khi upstream xong, finalize duoc goi ngay trong task
/// (ghi quota/luu lich su) ke ca khi client da dong ket noi. Ket qua gui qua oneshot de dung stream gui event done.
pub fn spawn_chat_finalized(
    state: AppState,
    messages: Value,
    opts: ChatOptions,
    finalize: Finalizer,
) -> (
    mpsc::Receiver<String>,
    oneshot::Receiver<Result<Value, AppError>>,
) {
    let (delta_tx, delta_rx) = mpsc::channel::<String>(64);
    let (done_tx, done_rx) = oneshot::channel::<Result<Value, AppError>>();
    tokio::spawn(async move {
        let result = chat_completion_stream(&state, messages, &opts, delta_tx).await;
        let finalized = match result {
            Ok(resp) => finalize(resp).await,
            Err(e) => Err(e),
        };
        let _ = done_tx.send(finalized);
    });
    (delta_rx, done_rx)
}

/// Dung stream SSE tu cac delta da nhan; event done mang payload ma finalize da tao.
pub fn build_sse_response(
    delta_rx: mpsc::Receiver<String>,
    done_rx: oneshot::Receiver<Result<Value, AppError>>,
) -> Sse<impl futures_util::Stream<Item = Result<Event, std::convert::Infallible>>> {
    let partial = Arc::new(Mutex::new(String::new()));
    let partial_tail = Arc::clone(&partial);
    let deltas = stream::unfold((delta_rx, partial), |(mut rx, partial)| async move {
        match rx.recv().await {
            Some(text) => {
                if let Ok(mut guard) = partial.lock() {
                    guard.push_str(&text);
                }
                let payload = json!({ "text": text }).to_string();
                Some((
                    Ok::<Event, std::convert::Infallible>(
                        Event::default().event("delta").data(payload),
                    ),
                    (rx, partial),
                ))
            }
            None => None,
        }
    });
    let tail = stream::once(async move {
        let outcome = match done_rx.await {
            Ok(Ok(payload)) => Ok(Event::default().event("done").data(payload.to_string())),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(AppError::coded(
                axum::http::StatusCode::BAD_GATEWAY,
                "AI_ERROR",
                "AI không trả lời được câu hỏi này. Vui lòng thử lại.",
            )),
        };
        match outcome {
            Ok(event) => Ok(event),
            Err(e) => {
                let partial_text = partial_tail.lock().map(|g| g.clone()).unwrap_or_default();
                let payload =
                    json!({ "message": e.message(), "partial": partial_text }).to_string();
                Ok(Event::default().event("error").data(payload))
            }
        }
    });
    let stream = deltas.chain(tail);
    Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    )
}
