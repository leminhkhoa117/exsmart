use std::collections::HashMap;

/// Cau hinh he thong, doc tu bien moi truong va validate fail-fast nhu config/env.js cu.
#[derive(Debug, Clone)]
pub struct Config {
    pub node_env: String,
    pub port: u16,
    pub log_level: String,
    pub trust_proxy: u32,
    pub mongo_uri: String,
    pub jwt_access_secret: String,
    pub jwt_refresh_secret: String,
    pub access_token_ttl: String,
    pub refresh_token_ttl_days: u64,
    pub session_refresh_ttl_hours: u64,
    pub client_origins: Vec<String>,
    pub app_public_url: String,
    pub cookie_secure: bool,
    pub serve_client: bool,
    pub client_dist_dir: String,
    pub google_client_id: String,
    pub google_client_secret: String,
    pub google_redirect_uri: String,
    pub resend_api_key: String,
    pub mail_from: String,
    pub password_reset_ttl_minutes: u64,
    pub storage_driver: String,
    pub ai_provider: String,
    pub ai_base_url: String,
    pub ai_api_key: String,
    pub ai_model: String,
    pub ai_vision_model: String,
    pub ai_timeout_ms: u64,
    pub ai_daily_limit_per_user: u64,
    pub contact_email: String,
    pub openfoodfacts_user_agent: String,
    pub openfoodfacts_base_url: String,
    pub europepmc_base_url: String,
    pub openalex_base_url: String,
    pub crossref_base_url: String,
    pub pubmed_base_url: String,
    pub unpaywall_base_url: String,
    pub semanticscholar_base_url: String,
    pub research_allow_private_urls: bool,
    pub pdf_max_mb: u64,
    pub upload_dir: String,
}

fn get<'a>(env: &'a HashMap<String, String>, key: &str, def: &'a str) -> String {
    env.get(key).cloned().unwrap_or_else(|| def.to_string())
}

fn parse_num<T: std::str::FromStr>(
    env: &HashMap<String, String>,
    key: &str,
    def: T,
    errors: &mut Vec<String>,
) -> T
where
    T::Err: std::fmt::Display,
{
    let raw = get(env, key, "");
    if raw.is_empty() && !env.contains_key(key) {
        return def;
    }
    match raw.parse::<T>() {
        Ok(v) => v,
        Err(e) => {
            errors.push(format!("{key} khong hop le: {e}"));
            def
        }
    }
}

fn parse_bool(env: &HashMap<String, String>, key: &str, errors: &mut Vec<String>) -> bool {
    match env.get(key).map(|s| s.as_str()) {
        None => false,
        Some("true") => true,
        Some("false") => false,
        Some(other) => {
            errors.push(format!("{key} phai la true/false, nhan: {other}"));
            false
        }
    }
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let map: HashMap<String, String> = std::env::vars().collect();
        Self::from_map(&map)
    }

    pub fn from_map(env: &HashMap<String, String>) -> Result<Self, String> {
        let mut errors: Vec<String> = Vec::new();

        let node_env = get(env, "NODE_ENV", "development");
        if !["development", "test", "production"].contains(&node_env.as_str()) {
            errors.push(format!(
                "NODE_ENV phai la development/test/production, nhan: {node_env}"
            ));
        }
        let port_raw = parse_num::<u32>(env, "PORT", 4000, &mut errors);
        if !(1..=65535).contains(&port_raw) {
            errors.push("PORT phai trong 1..=65535".to_string());
        }
        let storage_driver = get(env, "STORAGE_DRIVER", "disk");
        if !["disk", "mongo"].contains(&storage_driver.as_str()) {
            errors.push(format!(
                "STORAGE_DRIVER phai la disk/mongo, nhan: {storage_driver}"
            ));
        }
        let jwt_access_secret = get(env, "JWT_ACCESS_SECRET", "dev-access-secret-change-me");
        let jwt_refresh_secret = get(env, "JWT_REFRESH_SECRET", "dev-refresh-secret-change-me");
        if jwt_access_secret.len() < 16 {
            errors.push("JWT_ACCESS_SECRET phai dai toi thieu 16 ky tu".to_string());
        }
        if jwt_refresh_secret.len() < 16 {
            errors.push("JWT_REFRESH_SECRET phai dai toi thieu 16 ky tu".to_string());
        }
        if node_env == "production"
            && (jwt_access_secret.contains("change-me") || jwt_refresh_secret.contains("change-me"))
        {
            errors.push("Production yeu cau JWT_ACCESS_SECRET/JWT_REFRESH_SECRET that (khong dung gia tri mac dinh)".to_string());
        }

        let client_origins: Vec<String> = get(env, "CLIENT_ORIGIN", "http://localhost:5173")
            .split(',')
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let cfg = Config {
            node_env,
            port: port_raw as u16,
            log_level: get(env, "LOG_LEVEL", "info"),
            trust_proxy: parse_num::<u32>(env, "TRUST_PROXY", 0, &mut errors),
            mongo_uri: get(env, "MONGO_URI", "mongodb://127.0.0.1:27017/pt-brain"),
            jwt_access_secret,
            jwt_refresh_secret,
            access_token_ttl: get(env, "ACCESS_TOKEN_TTL", "15m"),
            refresh_token_ttl_days: parse_num::<u64>(
                env,
                "REFRESH_TOKEN_TTL_DAYS",
                30,
                &mut errors,
            ),
            session_refresh_ttl_hours: parse_num::<u64>(
                env,
                "SESSION_REFRESH_TTL_HOURS",
                24,
                &mut errors,
            ),
            client_origins,
            app_public_url: get(env, "APP_PUBLIC_URL", ""),
            cookie_secure: parse_bool(env, "COOKIE_SECURE", &mut errors),
            serve_client: parse_bool(env, "SERVE_CLIENT", &mut errors),
            client_dist_dir: get(env, "CLIENT_DIST_DIR", "client/dist"),
            google_client_id: get(env, "GOOGLE_CLIENT_ID", ""),
            google_client_secret: get(env, "GOOGLE_CLIENT_SECRET", ""),
            google_redirect_uri: get(env, "GOOGLE_REDIRECT_URI", ""),
            resend_api_key: get(env, "RESEND_API_KEY", ""),
            mail_from: get(env, "MAIL_FROM", "PT Brain <no-reply@ptbrain.local>"),
            password_reset_ttl_minutes: parse_num::<u64>(
                env,
                "PASSWORD_RESET_TTL_MINUTES",
                30,
                &mut errors,
            ),
            storage_driver,
            ai_provider: get(env, "AI_PROVIDER", "opencode-go"),
            ai_base_url: get(
                env,
                "AI_BASE_URL",
                "https://opencode.ai/inference/go/openai/v1",
            ),
            ai_api_key: get(env, "AI_API_KEY", ""),
            ai_model: get(env, "AI_MODEL", "deepseek-v4.1-flash"),
            ai_vision_model: get(env, "AI_VISION_MODEL", "gemini-4-argon"),
            ai_timeout_ms: parse_num::<u64>(env, "AI_TIMEOUT_MS", 180000, &mut errors),
            ai_daily_limit_per_user: parse_num::<u64>(
                env,
                "AI_DAILY_LIMIT_PER_USER",
                30,
                &mut errors,
            ),
            contact_email: get(env, "CONTACT_EMAIL", "dev@example.com"),
            openfoodfacts_user_agent: get(env, "OPENFOODFACTS_USER_AGENT", ""),
            openfoodfacts_base_url: get(
                env,
                "OPENFOODFACTS_BASE_URL",
                "https://world.openfoodfacts.org",
            ),
            europepmc_base_url: get(
                env,
                "EUROPEPMC_BASE_URL",
                "https://www.ebi.ac.uk/europepmc/webservices/rest",
            ),
            openalex_base_url: get(env, "OPENALEX_BASE_URL", "https://api.openalex.org/works"),
            crossref_base_url: get(env, "CROSSREF_BASE_URL", "https://api.crossref.org/works"),
            pubmed_base_url: get(
                env,
                "PUBMED_BASE_URL",
                "https://eutils.ncbi.nlm.nih.gov/entrez/eutils",
            ),
            unpaywall_base_url: get(env, "UNPAYWALL_BASE_URL", "https://api.unpaywall.org/v2"),
            semanticscholar_base_url: get(
                env,
                "SEMANTICSCHOLAR_BASE_URL",
                "https://api.semanticscholar.org/graph/v1",
            ),
            research_allow_private_urls: parse_bool(
                env,
                "RESEARCH_ALLOW_PRIVATE_URLS",
                &mut errors,
            ),
            pdf_max_mb: parse_num::<u64>(env, "PDF_MAX_MB", 20, &mut errors),
            upload_dir: get(env, "UPLOAD_DIR", "uploads"),
        };

        if cfg.refresh_token_ttl_days == 0 {
            errors.push("REFRESH_TOKEN_TTL_DAYS phải là số dương".to_string());
        }
        if cfg.session_refresh_ttl_hours == 0 {
            errors.push("SESSION_REFRESH_TTL_HOURS phải là số dương".to_string());
        }
        if cfg.password_reset_ttl_minutes == 0 {
            errors.push("PASSWORD_RESET_TTL_MINUTES phải là số dương".to_string());
        }
        if cfg.ai_timeout_ms == 0 {
            errors.push("AI_TIMEOUT_MS phải là số dương".to_string());
        }
        if cfg.ai_daily_limit_per_user == 0 {
            errors.push("AI_DAILY_LIMIT_PER_USER phải là số dương".to_string());
        }
        if cfg.pdf_max_mb == 0 || cfg.pdf_max_mb > 100 {
            errors.push("PDF_MAX_MB phải từ 1 đến 100".to_string());
        }
        if cfg.research_allow_private_urls && cfg.node_env == "production" {
            errors.push("RESEARCH_ALLOW_PRIVATE_URLS không được bật ở production".to_string());
        }

        if errors.is_empty() {
            Ok(cfg)
        } else {
            Err(errors.join("; "))
        }
    }

    pub fn is_production(&self) -> bool {
        self.node_env == "production"
    }

    /// Production luon bat Secure ke ca khi COOKIE_SECURE tat (port tu services/tokens.js cu).
    pub fn secure_cookie(&self) -> bool {
        self.is_production() || self.cookie_secure
    }

    pub fn primary_client_origin(&self) -> String {
        self.client_origins
            .first()
            .cloned()
            .unwrap_or_else(|| "http://localhost:5173".to_string())
    }

    pub fn public_app_url(&self) -> String {
        if self.app_public_url.is_empty() {
            self.primary_client_origin()
        } else {
            self.app_public_url.trim_end_matches('/').to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty() -> HashMap<String, String> {
        HashMap::new()
    }

    #[test]
    fn defaults_are_valid() {
        let cfg = Config::from_map(&empty()).expect("defaults hop le");
        assert_eq!(cfg.port, 4000);
        assert_eq!(
            cfg.client_origins,
            vec!["http://localhost:5173".to_string()]
        );
        assert!(cfg.mongo_uri.contains("27017"));
    }

    #[test]
    fn production_rejects_default_secrets() {
        let mut env = empty();
        env.insert("NODE_ENV".into(), "production".into());
        assert!(Config::from_map(&env).is_err());
    }

    #[test]
    fn production_accepts_real_secrets() {
        let mut env = empty();
        env.insert("NODE_ENV".into(), "production".into());
        env.insert(
            "JWT_ACCESS_SECRET".into(),
            "a-very-long-real-secret-value-1".into(),
        );
        env.insert(
            "JWT_REFRESH_SECRET".into(),
            "a-very-long-real-secret-value-2".into(),
        );
        let cfg = Config::from_map(&env).expect("production hop le");
        assert!(cfg.secure_cookie());
    }

    #[test]
    fn bool_parsing_strict_like_zod() {
        let mut env = empty();
        env.insert("COOKIE_SECURE".into(), "yes".into());
        assert!(Config::from_map(&env).is_err());
    }
}
