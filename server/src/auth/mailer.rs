use std::time::Duration;

use serde_json::json;

use crate::config::Config;

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Gui email dat lai mat khau qua Resend HTTP API.
/// Chua cau hinh RESEND_API_KEY: link chi log o server (khong bao gio tra token o production).
pub async fn send_password_reset_email(
    http: &reqwest::Client,
    cfg: &Config,
    to: &str,
    name: &str,
    reset_url: &str,
) -> bool {
    if cfg.resend_api_key.is_empty() {
        if cfg.is_production() {
            tracing::warn!(to = %to, "Chưa cấu hình RESEND_API_KEY - không gửi được email đặt lại mật khẩu");
        } else {
            tracing::warn!(to = %to, reset_url = %reset_url, "Chưa cấu hình RESEND_API_KEY - không gửi được email đặt lại mật khẩu");
        }
        return false;
    }
    let safe_name: String = name.chars().take(80).collect();
    let mut html = String::from("<div style=\"font-family:system-ui,-apple-system,Segoe UI,Roboto,sans-serif;line-height:1.6;color:#1e293b\">");
    html.push_str("<h2 style=\"margin:0 0 12px\">Đặt lại mật khẩu PT Brain</h2>");
    html.push_str(&format!("<p>Chào {},</p>", escape_html(&safe_name)));
    html.push_str("<p>Ai đó (có thể là bạn) đã yêu cầu đặt lại mật khẩu cho tài khoản PT Brain gắn với email này.</p>");
    html.push_str(&format!(
        "<p><a href=\"{}\">Đặt lại mật khẩu</a></p>",
        escape_html(reset_url)
    ));
    html.push_str(&format!(
        "<p>Link hết hạn sau {} phút và chỉ dùng được một lần.</p>",
        cfg.password_reset_ttl_minutes
    ));
    html.push_str(
        "<p>Nếu không phải bạn, hãy bỏ qua email này. Mật khẩu hiện tại không thay đổi.</p>",
    );
    html.push_str(
        "<p style=\"color:#64748b;font-size:12px\">PT Brain · Không trả lời email này.</p>",
    );
    html.push_str("</div>");

    let resp = http
        .post("https://api.resend.com/emails")
        .bearer_auth(&cfg.resend_api_key)
        .timeout(Duration::from_secs(10))
        .json(&json!({
            "from": cfg.mail_from,
            "to": [to],
            "subject": "Đặt lại mật khẩu PT Brain",
            "html": html,
        }))
        .send()
        .await;
    match resp {
        Ok(r) if r.status().is_success() => true,
        Ok(r) => {
            let status = r.status();
            let detail = r.text().await.unwrap_or_default();
            let detail_trunc: String = detail.chars().take(500).collect();
            tracing::error!(%status, detail = %detail_trunc, "Gửi email đặt lại mật khẩu thất bại");
            false
        }
        Err(e) => {
            tracing::error!(error = %e, "Gửi email đặt lại mật khẩu thất bại");
            false
        }
    }
}
