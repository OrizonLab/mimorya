//! The platform's own address, reached as anyone reaches it: the domain
//! resolves to this server, its ports answer, its certificate is one
//! browsers trust. Reached directly, never through the models' proxy.
//! Run just after the stack starts, the check waits a while for an API
//! still starting behind a proxy that already answers.

use std::time::Duration;

use tokio::time::Instant;

use super::{Finding, State};
use crate::config::AppConfig;

const TOPIC: &str = "Domaine et certificat";
const TIMEOUT: Duration = Duration::from_secs(15);
/// How long the check waits for an API still starting, and between tries.
const PATIENCE: Duration = Duration::from_secs(60);
const PAUSE: Duration = Duration::from_secs(3);

pub(super) async fn reachable(config: &AppConfig, web: &reqwest_mcp::Client) -> Finding {
    reachable_within(config.web_origin.as_str(), web, PATIENCE, PAUSE).await
}

/// `origin` reached; while a proxy answers that the API behind it is not
/// up yet, tried again every `pause` for at most `patience`.
async fn reachable_within(
    origin: &str,
    web: &reqwest_mcp::Client,
    patience: Duration,
    pause: Duration,
) -> Finding {
    let health = format!("{origin}/api/health");
    let deadline = Instant::now() + patience;
    loop {
        let answer = web.get(&health).timeout(TIMEOUT).send().await;
        let answer = answer.map(|response| response.status().as_u16());
        match answer {
            Ok(status) if behind_a_proxy(status) && Instant::now() + pause <= deadline => {
                tokio::time::sleep(pause).await;
            }
            answer => return said(origin, answer),
        }
    }
}

/// Whether a proxy answers `status` for the API behind it: not reached,
/// perhaps still starting.
fn behind_a_proxy(status: u16) -> bool {
    matches!(status, 502..=504)
}

/// What reaching `origin` gave: its status, or why it could not.
pub(super) fn said(origin: &str, answer: Result<u16, reqwest_mcp::Error>) -> Finding {
    match answer {
        Ok(status) if (200..300).contains(&status) && origin.starts_with("https://") => {
            Finding::new(
                TOPIC,
                State::Ready,
                format!("{origin} répond, son certificat est reconnu"),
            )
        }
        Ok(status) if (200..300).contains(&status) => Finding::new(
            TOPIC,
            State::ToComplete,
            format!(
                "{origin} répond, mais sans HTTPS : en production, MIMORYA_DOMAIN et une \
                 adresse e-mail dans MIMORYA_TLS donnent un certificat public (derrière un \
                 reverse proxy déjà installé, c’est lui qui sert HTTPS)"
            ),
        ),
        Ok(status) if behind_a_proxy(status) => Finding::new(
            TOPIC,
            State::Failed,
            format!(
                "{origin}/api/health répond {status} depuis une minute : le reverse proxy \
                 répond, mais pas l’API derrière lui. Est-elle démarrée (docker compose ps api, \
                 docker compose logs --tail 50 api) ? Derrière un reverse proxy déjà installé, \
                 joint-il le service api ?"
            ),
        ),
        Ok(status) => Finding::new(
            TOPIC,
            State::Failed,
            format!(
                "{origin}/api/health répond {status} : la pile est-elle entière ? (docker compose … ps)"
            ),
        ),
        Err(error) => Finding::new(TOPIC, State::Failed, unreached(origin, &error)),
    }
}

fn unreached(origin: &str, error: &reqwest_mcp::Error) -> String {
    let mut cause = error.to_string();
    let mut source = std::error::Error::source(error);
    while let Some(inner) = source {
        cause = inner.to_string();
        source = inner.source();
    }
    if cause.to_ascii_lowercase().contains("certificate") {
        return format!(
            "certificat de {origin} non reconnu ({cause}) : MIMORYA_TLS=internal ne sert qu’aux \
             essais ; une adresse e-mail obtient un certificat public (derrière un reverse \
             proxy déjà installé, c’est son certificat qui compte)"
        );
    }
    format!(
        "{origin} injoignable depuis le serveur ({cause}) : le DNS de MIMORYA_DOMAIN \
         pointe-t-il ici, les ports 80 et 443 sont-ils ouverts ? Essayez aussi depuis un poste \
         extérieur : curl -I {origin}"
    )
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use axum::Router;
    use axum::http::StatusCode;
    use axum::routing::get;
    use mimorya_connectors::outbound::{NetworkPolicy, http_client};

    use super::*;

    #[test]
    fn an_answer_is_said_as_the_operator_reads_it() {
        let secure = said("https://beta.example.com", Ok(200));
        assert_eq!(secure.state, State::Ready);
        let plain = said("http://localhost:3000", Ok(200));
        assert_eq!(plain.state, State::ToComplete);
        assert!(plain.said.contains("sans HTTPS"));
        let broken = said("https://beta.example.com", Ok(502));
        assert_eq!(broken.state, State::Failed);
        assert!(broken.said.contains("répond 502 depuis une minute"));
        assert!(broken.said.contains("docker compose logs --tail 50 api"));
        let refused = said("https://beta.example.com", Ok(404));
        assert_eq!(refused.state, State::Failed);
        assert!(refused.said.contains("la pile est-elle entière"));
    }

    /// A site that answers `first` to its first `starting` requests, then
    /// its API: its address and how many requests it saw.
    async fn starting_site(starting: usize, first: u16) -> (String, Arc<AtomicUsize>) {
        let seen = Arc::new(AtomicUsize::new(0));
        let counted = seen.clone();
        let app = Router::new().route(
            "/api/health",
            get(move || {
                let seen = counted.fetch_add(1, Ordering::SeqCst);
                async move {
                    if seen < starting {
                        StatusCode::from_u16(first).unwrap()
                    } else {
                        StatusCode::OK
                    }
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await });
        (format!("http://{address}"), seen)
    }

    /// The check's client, the tests' site on this machine allowed.
    fn direct() -> reqwest_mcp::Client {
        http_client(NetworkPolicy {
            allow_private_network: true,
            ..NetworkPolicy::default()
        })
        .unwrap()
    }

    #[tokio::test]
    async fn an_api_still_starting_behind_its_proxy_is_waited_for() {
        let web = direct();
        let pause = Duration::from_millis(10);
        for proxy in [502, 503, 504] {
            let (origin, seen) = starting_site(2, proxy).await;
            let found = reachable_within(&origin, &web, Duration::from_secs(5), pause).await;
            assert_eq!(found.state, State::ToComplete, "{proxy}: {}", found.said);
            assert_eq!(seen.load(Ordering::SeqCst), 3, "{proxy}");
        }
    }

    #[tokio::test]
    async fn anything_else_is_said_at_once() {
        let web = direct();
        let pause = Duration::from_millis(10);
        for status in [500, 404] {
            let (origin, seen) = starting_site(usize::MAX, status).await;
            let found = reachable_within(&origin, &web, Duration::from_secs(5), pause).await;
            assert_eq!(found.state, State::Failed);
            let said = format!("répond {status} : la pile est-elle entière");
            assert!(found.said.contains(&said), "{}", found.said);
            assert_eq!(seen.load(Ordering::SeqCst), 1, "{status}");
        }
        // Nothing listening: said at once too, never waited for, well
        // within a patience it would have spent trying again.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let closed = format!("http://{}", listener.local_addr().unwrap());
        drop(listener);
        let started = Instant::now();
        let found = reachable_within(&closed, &web, Duration::from_secs(30), pause).await;
        assert_eq!(found.state, State::Failed);
        assert!(found.said.contains("injoignable"), "{}", found.said);
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[tokio::test]
    async fn an_api_that_never_answers_is_said_after_the_wait() {
        let (origin, seen) = starting_site(usize::MAX, 502).await;
        let web = direct();
        let pause = Duration::from_millis(20);
        let found = reachable_within(&origin, &web, Duration::from_millis(100), pause).await;
        assert_eq!(found.state, State::Failed);
        assert!(
            found.said.contains("répond 502 depuis une minute"),
            "{}",
            found.said
        );
        // Tried again, never past its patience.
        let tries = seen.load(Ordering::SeqCst);
        assert!((2..=6).contains(&tries), "{tries}");
    }
}
