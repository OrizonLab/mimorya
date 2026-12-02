//! What the guide says of the shell and of the development database stays
//! true of the stack (ADR-227): the check it gives lists every variable the
//! stack's files take from the shell, which would override
//! `.env.production`, and the three the guide has the shell export; the
//! database it tells apart from the stack is the development file's.

use regex::Regex;

use super::stack::repository;

/// The stack's files, as the guide names them, behind a proxy or not.
const STACK: [&str; 2] = ["compose.production.yml", "compose.behind-proxy.yml"];

#[test]
fn the_guide_checks_every_variable_the_stack_takes_from_the_shell() {
    let guide = repository("docs/INSTALLATION.md");
    let given = Regex::new(r"env \| grep -E '(\^\([A-Z_|]+\))' \| cut -d= -f1")
        .unwrap()
        .captures(&guide)
        .expect("the guide gives the shell's check")[1]
        .to_string();
    let listed = Regex::new(&given).unwrap();
    let interpolated = Regex::new(r"\$\{([A-Z][A-Z0-9_]*)").unwrap();
    let mut seen = 0;
    for file in STACK {
        for found in interpolated.captures_iter(&repository(file)) {
            seen += 1;
            assert!(
                listed.is_match(&found[1]),
                "{file}: {} escapes the guide's check ({given})",
                &found[1]
            );
        }
    }
    assert!(seen > 30, "the stack's variables were read");
    for exported in [
        "COMPOSE_FILE",
        "COMPOSE_ENV_FILES",
        "MIMORYA_BACKUP_RECIPIENTS_FILE",
    ] {
        assert!(
            guide.contains(&format!("export {exported}="))
                || guide.contains(&format!(" {exported}="))
        );
        assert!(
            listed.is_match(exported),
            "{exported} escapes the guide's check"
        );
    }
}

#[test]
fn the_database_the_guide_tells_apart_is_the_development_file_s() {
    let guide = repository("docs/INSTALLATION.md");
    assert!(guide.contains("docker compose -f docker-compose.yml down -v"));
    for said in [
        "`pgvector/pgvector`",
        "`mimorya-production-…`",
        "`<dossier>-db-1`",
    ] {
        assert!(guide.contains(said), "the guide names {said}");
    }
    // Its project is its folder's, as the guide says: no name of its own.
    let development = repository("docker-compose.yml");
    assert!(!development.lines().any(|line| line.starts_with("name:")));
    assert!(development.contains("image: pgvector/pgvector:"));
    let production = repository("compose.production.yml");
    assert!(
        production
            .lines()
            .any(|line| line == "name: mimorya-production")
    );
    assert!(!production.contains("pgvector/pgvector"));
}
