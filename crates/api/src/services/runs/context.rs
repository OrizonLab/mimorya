//! What a run is given to work with: the tools in reach of the user (and
//! the connectors in reach that could not start), who it works for and the
//! skills it may read (its system prompt: `start_context`), and the
//! memories relevant to the request.

use mimorya_agent::runtime::{
    EnginePorts, MemoryHit, SkillSummary, UnavailableConnectors, UserProfileContext,
};
use mimorya_agent::tools::ToolRegistry;
use mimorya_agent::tools::platform::platform_tools;
use mimorya_core::authz::Actor;
use mimorya_core::memory::{MemoryKind, MemoryScope, memory_read_filter};
use mimorya_db::Database;
use mimorya_db::repositories::memory::{MemorySearchHit, mark_memory_used, search_memory};
use mimorya_db::repositories::skills::list_active_skills;
use uuid::Uuid;

use crate::services::access::AccessContext;
use crate::services::connectors::{
    CONNECTOR_USE, ConnectorService, Served, TenantTools, to_authorize_in_reach,
    unavailable_in_reach,
};
use crate::services::embeddings::{EmbeddingService, UsageBy};

const MEMORY_RECALL_LIMIT: i64 = 5;

/// The tools of a run, and the connectors in reach of its user that could
/// not start (ADR-048), among them those they must first authorize for
/// themself (ADR-174).
pub struct RunTools {
    pub registry: ToolRegistry,
    pub unavailable: UnavailableConnectors,
}

/// The tools of a run serving `access`'s person: on a server each person
/// authorizes, their own authorization (ADR-174); `patient`, a connector
/// still starting once the patience is over is gone without (ADR-177).
pub async fn build_run_tools(
    access: &AccessContext,
    actor: &Actor,
    ports: &EnginePorts,
    connectors: &ConnectorService,
    patient: bool,
) -> anyhow::Result<RunTools> {
    let served = Served::Person {
        user: access.subject.user_id,
        // Nothing sent for tools they could not be given (ADR-174).
        uses_connectors: access.engine.has(&access.subject, CONNECTOR_USE, actor),
    };
    let tenant_id = access.subject.tenant_id;
    let connector_tools = if patient {
        connectors.tools_within_patience(tenant_id, served).await?
    } else {
        connectors.tools_for(tenant_id, served).await?
    };
    run_tools(access, actor, ports, connector_tools)
}

/// The tools of a run given those of its company's connectors.
pub fn run_tools(
    access: &AccessContext,
    actor: &Actor,
    ports: &EnginePorts,
    connector_tools: TenantTools,
) -> anyhow::Result<RunTools> {
    let holds = |permission: &str| access.engine.has(&access.subject, permission, actor);
    let unavailable = UnavailableConnectors {
        connectors: unavailable_in_reach(&connector_tools.issues, holds),
        to_authorize: to_authorize_in_reach(&connector_tools.issues, holds),
    };
    let mut tools = platform_tools(
        ports.memory.clone(),
        ports.skills.clone(),
        ports.documents.clone(),
    );
    tools.extend(connector_tools.tools);
    let registry = ToolRegistry::new(tools, &connector_tools.overrides)?;
    Ok(RunTools {
        registry,
        unavailable,
    })
}

/// Whether the agent, as `actor`, may read the skills for the person it
/// serves; the welcome asks it too, for a run on the web (ADR-236).
pub fn agent_reads_skills(access: &AccessContext, actor: &Actor) -> bool {
    access.engine.has(&access.subject, "skill:read", actor)
}

/// The company's active skills, when the agent may read skills for the
/// person it serves; none otherwise.
pub async fn readable_skills(
    db: &Database,
    access: &AccessContext,
    actor: &Actor,
) -> anyhow::Result<Vec<SkillSummary>> {
    if !agent_reads_skills(access, actor) {
        return Ok(Vec::new());
    }
    let mut tx = db.begin(access.subject.tenant_id).await?;
    let skills = list_active_skills(&mut tx).await?;
    tx.commit().await?;
    Ok(skills
        .into_iter()
        .map(|s| SkillSummary {
            name: s.name,
            description: s.description,
        })
        .collect())
}

/// Who the agent works for, as the system prompt presents them.
pub fn user_profile(access: &AccessContext, assistant_name: &str) -> UserProfileContext {
    UserProfileContext {
        assistant_name: assistant_name.to_string(),
        tenant_name: access.tenant.name.clone(),
        display_name: access.profile.display_name.clone(),
        job_title: access.profile.job_title.clone(),
        org_unit_path: access
            .profile
            .primary_unit_id
            .map(|unit| access.org_tree().path_label(unit)),
        roles: access.grants.clone(),
    }
}

/// Memories the agent may read for this user, ranked against the request:
/// by its words, and by its meaning when the company chose an embedding
/// model (ADR-074).
pub async fn recall_memories(
    db: &Database,
    embeddings: &EmbeddingService,
    access: &AccessContext,
    actor: &Actor,
    text: &str,
    run_id: Uuid,
) -> anyhow::Result<Vec<MemoryHit>> {
    let filter = memory_read_filter(&access.engine, &access.subject, actor);
    let tenant_id = access.subject.tenant_id;
    let by = UsageBy {
        user_id: Some(access.subject.user_id),
        run_id: Some(run_id),
    };
    let meaning = embeddings.meaning_of(tenant_id, text, by).await;
    let mut tx = db.begin(tenant_id).await?;
    let hits = search_memory(
        &mut tx,
        &filter,
        text,
        meaning.as_ref().map(|m| m.as_meaning()),
        MEMORY_RECALL_LIMIT,
        access.subject.clearance(),
    )
    .await?;
    let hits: Vec<MemoryHit> = hits.into_iter().filter_map(memory_hit).collect();
    let ids: Vec<_> = hits.iter().map(|h| h.id).collect();
    mark_memory_used(&mut tx, &ids).await?;
    tx.commit().await?;
    Ok(hits)
}

/// A stored search hit as the engine sees it (rows with unknown values are skipped).
pub fn memory_hit(row: MemorySearchHit) -> Option<MemoryHit> {
    Some(MemoryHit {
        id: row.id,
        scope: MemoryScope::parse(&row.scope)?,
        kind: MemoryKind::parse(&row.kind)?,
        title: row.title,
        content: row.content,
        org_unit_id: row.org_unit_id,
        updated_at: row.updated_at,
        score: f64::from(row.score),
    })
}
