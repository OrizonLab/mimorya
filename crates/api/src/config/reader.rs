//! Reads the environment variables one by one, collecting every problem
//! instead of stopping at the first.

use std::sync::Arc;
use std::time::Duration;

use mimorya_agent::decision::{DEFAULT_JEV_MODEL, is_versioned_jev};
use mimorya_agent::llm::anthropic::DEFAULT_BASE_URL as ANTHROPIC_OFFICIAL;
use mimorya_agent::llm::{OperatorPrice, PROVIDER_KINDS, ProviderConfig, parse_operator_prices};
use mimorya_connectors::outbound::OutboundProxy;

use super::Environment;
use crate::mail::MailSettings;
use crate::secrets::{PUBLIC_TEST_MASTER_KEYS, SecretCipher};

pub(super) fn is_http_url(value: &str) -> bool {
    value.starts_with("http://") || value.starts_with("https://")
}

/// The most a company's quota may be set to, in megabytes (1 TiB).
const MAX_QUOTA_MB: u32 = 1024 * 1024;

pub(super) struct Reader<'a> {
    pub(super) get: &'a dyn Fn(&str) -> Option<String>,
    pub(super) issues: Vec<String>,
}

impl Reader<'_> {
    pub(super) fn value(&self, key: &str) -> Option<String> {
        (self.get)(key)
    }

    pub(super) fn issue(&mut self, key: &str, message: &str) {
        self.issues.push(format!("- {key}: {message}"));
    }

    /// Records the issue and returns a placeholder (the configuration is rejected anyway).
    pub(super) fn invalid<T: Default>(&mut self, key: &str, message: &str) -> T {
        self.issue(key, message);
        T::default()
    }

    pub(super) fn parsed<T: std::str::FromStr + Copy>(&mut self, key: &str, default: T) -> T {
        match self.value(key) {
            None => default,
            Some(raw) => raw.trim().parse().unwrap_or_else(|_| {
                self.issue(key, "nombre invalide");
                default
            }),
        }
    }

    /// A company's quota, set in megabytes, `default` unset: in bytes.
    pub(super) fn quota(&mut self, key: &str, default: u32) -> i64 {
        let megabytes = self.parsed(key, default);
        if !(1..=MAX_QUOTA_MB).contains(&megabytes) {
            self.issue(key, "entre 1 et 1048576 Mo");
        }
        i64::from(megabytes) * 1024 * 1024
    }

    pub(super) fn boolean(&mut self, key: &str, default: bool) -> bool {
        match self.value(key).as_deref() {
            None => default,
            Some("true" | "1") => true,
            Some("false" | "0") => false,
            Some(_) => self.invalid(key, "true, false, 1 ou 0 attendu"),
        }
    }

    pub(super) fn master_key(&mut self, env: Environment) -> Option<Arc<SecretCipher>> {
        let encoded = self.value("MIMORYA_MASTER_KEY")?;
        if env == Environment::Production && PUBLIC_TEST_MASTER_KEYS.contains(&encoded.trim()) {
            return self.invalid(
                "MIMORYA_MASTER_KEY",
                "clé publiée par les tests, refusée en production : générez-en une \
                 (openssl rand -base64 32)",
            );
        }
        match SecretCipher::from_base64(&encoded) {
            Ok(cipher) => Some(Arc::new(cipher)),
            Err(_) => self.invalid(
                "MIMORYA_MASTER_KEY",
                "base64 de 32 octets attendu (openssl rand -base64 32)",
            ),
        }
    }

    /// Comma-separated http(s) URLs.
    pub(super) fn endpoints(&mut self, key: &str) -> Vec<String> {
        let endpoints: Vec<String> = self
            .value(key)
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|url| !url.is_empty())
            .map(str::to_string)
            .collect();
        if endpoints.iter().any(|url| !is_http_url(url)) {
            self.issue(key, "URL http(s) séparées par des virgules attendues");
        }
        endpoints
    }

    /// The prices the operator gives for other models
    /// (`MIMORYA_MODEL_PRICES`, ADR-243), what is wrong with them said.
    pub(super) fn model_prices(&mut self) -> Vec<OperatorPrice> {
        let text = self.value("MIMORYA_MODEL_PRICES").unwrap_or_default();
        parse_operator_prices(&text)
            .unwrap_or_else(|problem| self.invalid("MIMORYA_MODEL_PRICES", &problem))
    }

    /// The operator's proxy (`MIMORYA_OUTBOUND_PROXY`, the hosts reached
    /// without it in `MIMORYA_OUTBOUND_NO_PROXY`), only with private
    /// addresses allowed: the proxy resolves the names, the platform can no
    /// longer check they lead to public servers (ADR-162). Its address is
    /// never repeated: it may hold credentials.
    pub(super) fn outbound_proxy(
        &mut self,
        private_allowed: bool,
    ) -> Option<&'static OutboundProxy> {
        let given = |reader: &Self, key: &str| reader.value(key).filter(|v| !v.trim().is_empty());
        let bypass = given(self, "MIMORYA_OUTBOUND_NO_PROXY");
        let Some(address) = given(self, "MIMORYA_OUTBOUND_PROXY") else {
            if bypass.is_some() {
                self.issue(
                    "MIMORYA_OUTBOUND_NO_PROXY",
                    "sans effet sans MIMORYA_OUTBOUND_PROXY",
                );
            }
            return None;
        };
        if !private_allowed {
            return self.invalid(
                "MIMORYA_OUTBOUND_PROXY",
                "seulement avec MIMORYA_MCP_ALLOW_PRIVATE_NETWORK=true : le mandataire résout \
                 les noms, la plateforme ne peut plus vérifier qu’une adresse mène à un serveur \
                 public",
            );
        }
        let read = bypass.as_deref().map(str::trim);
        if let Some(problem) = read.and_then(OutboundProxy::bypass_problem) {
            return self.invalid("MIMORYA_OUTBOUND_NO_PROXY", problem);
        }
        match OutboundProxy::new(&address, bypass.as_deref()) {
            Ok(proxy) => Some(proxy.leak()),
            Err(problem) => self.invalid("MIMORYA_OUTBOUND_PROXY", &problem),
        }
    }

    /// Both or neither of `SMTP_URL` and `MAIL_FROM`.
    pub(super) fn mail(&mut self) -> Option<MailSettings> {
        match (self.value("SMTP_URL"), self.value("MAIL_FROM")) {
            (None, None) => None,
            (Some(url), Some(from)) => match MailSettings::new(&url, &from) {
                Ok(settings) => Some(settings),
                Err((key, problem)) => self.invalid(key, &problem),
            },
            (Some(_), None) => self.invalid("MAIL_FROM", "obligatoire avec SMTP_URL"),
            (None, Some(_)) => self.invalid("SMTP_URL", "obligatoire avec MAIL_FROM"),
        }
    }

    /// Whether Jev may decide, its pinned version and how long it may take
    /// (ADR-213).
    pub(super) fn decisions(&mut self) -> (bool, String, Duration) {
        let allowed = self.boolean("MIMORYA_TYPESAFE_JEV", false);
        let model = self
            .value("MIMORYA_JEV_MODEL")
            .unwrap_or_else(|| DEFAULT_JEV_MODEL.to_string());
        if !is_versioned_jev(&model) {
            self.issue(
                "MIMORYA_JEV_MODEL",
                "version de Jev attendue (jev-1.14.0), jamais un alias",
            );
        }
        let millis = self.parsed("MIMORYA_DECISION_TIMEOUT_MS", 2_000_u64);
        if !(100..=30_000).contains(&millis) {
            self.issue(
                "MIMORYA_DECISION_TIMEOUT_MS",
                "entre 100 et 30000 millisecondes",
            );
        }
        (allowed, model, Duration::from_millis(millis))
    }

    pub(super) fn llm(&mut self) -> Option<ProviderConfig> {
        let anthropic_key = self.value("ANTHROPIC_API_KEY");
        let kind = self.value("LLM_PROVIDER").unwrap_or_else(|| {
            if anthropic_key.is_some() {
                "anthropic".into()
            } else {
                "none".into()
            }
        });
        if kind == "none" {
            return None;
        }
        if !PROVIDER_KINDS.contains(&kind.as_str()) {
            let expected = format!("{} ou none attendu", PROVIDER_KINDS.join(", "));
            self.issue("LLM_PROVIDER", &expected);
            return None;
        }
        // Written out, Anthropic's official address when none is set: no
        // provider reads a key or an address from the environment (ADR-221),
        // and whether the platform's model is at that address decides its
        // advisor (ADR-207).
        let read = |key: &'static str| self.value(key).map(|url| (key, url));
        let endpoint = read("LLM_BASE_URL").or_else(|| {
            (kind == "anthropic")
                .then(|| read("ANTHROPIC_BASE_URL"))
                .flatten()
        });
        if let Some((key, url)) = &endpoint
            && !is_http_url(url)
        {
            self.issue(key, "URL http(s) attendue");
        }
        let base_url = endpoint
            .map(|(_, url)| url)
            .or_else(|| (kind == "anthropic").then(|| ANTHROPIC_OFFICIAL.to_string()));
        let api_key = self
            .value("LLM_API_KEY")
            .or_else(|| (kind == "anthropic").then_some(anthropic_key).flatten());
        Some(ProviderConfig {
            kind,
            model: self.value("LLM_MODEL"),
            api_key,
            base_url,
        })
    }
}
