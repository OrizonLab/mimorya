//! Long conversations whose earlier messages are summarised (ADR-145), for
//! the end-to-end tests to read them so (`conversation-summary.spec.ts`),
//! as passes at the end of runs would have left them: Marc's nine exchanges
//! on the Lumière site, the first six summarised and all shown above the
//! note; and two of 105 exchanges, more than a conversation shows (200
//! messages), whose summary stops before the messages shown (Horizon) or
//! among them, the first ones it covers no longer shown (Azur); both lag
//! behind, more messages after them than are reread (ADR-149), as one more
//! does by a single message (Écluse, its last question unanswered). And
//! two whose older messages the retention deleted (ADR-256), as its purge
//! would have left them: the text of one's summary erased (Rivage), the
//! other's written afresh since, from a later message (Falaise).
//! Written at start, so that the scripted model plays no pass.

use mimorya_api::contract::MessageMetadata;
use mimorya_core::demo::{tenant, user};
use mimorya_db::TenantTx;
use mimorya_db::repositories::conversation_summaries::{FoldedSummary, store_summary};
use mimorya_db::repositories::conversations::{NewMessage, add_message, create_conversation};

/// A conversation as the test reads it: its site, how many messages
/// (questions and answers in turn, a question first), how many of them its
/// summary covers, the last how many of those its text reflects (none once
/// erased), the summary, and whether the retention deleted older messages.
struct Summarised {
    site: &'static str,
    messages: usize,
    folded: usize,
    reflected: usize,
    summary: &'static str,
    purged: bool,
}

const CONVERSATIONS: [Summarised; 6] = [
    Summarised {
        site: "Lumière",
        messages: 18,
        folded: 12,
        reflected: 12,
        summary: "Marc suit le chantier Lumière : INT-2049 reste en cours, \
                  la mise en service est prévue lundi avec Léa.",
        purged: false,
    },
    Summarised {
        site: "Horizon",
        messages: 210,
        folded: 8,
        reflected: 8,
        summary: "Marc prépare la réception du chantier Horizon : réserves levées, \
                  procès-verbal à signer vendredi.",
        purged: false,
    },
    Summarised {
        site: "Azur",
        messages: 210,
        folded: 20,
        reflected: 20,
        summary: "Marc suit les retards du chantier Azur : livraison des panneaux \
                  décalée, Léa replanifie la pose.",
        purged: false,
    },
    Summarised {
        site: "Écluse",
        messages: 31,
        folded: 10,
        reflected: 10,
        summary: "Marc prépare la visite du chantier Écluse : accès par la rive nord.",
        purged: false,
    },
    Summarised {
        site: "Rivage",
        messages: 12,
        folded: 6,
        reflected: 0,
        summary: "Marc suit le chantier Rivage.",
        purged: true,
    },
    Summarised {
        site: "Falaise",
        messages: 12,
        folded: 6,
        reflected: 4,
        summary: "Marc prépare la réception du chantier Falaise : levée des réserves jeudi.",
        purged: true,
    },
];

/// Leaves Marc's summarised conversations.
pub async fn leave(app: &mimorya_api::app::App) -> anyhow::Result<()> {
    let mut tx = app.services.db.begin(tenant::ID).await?;
    for conversation in &CONVERSATIONS {
        summarised(&mut tx, conversation).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// « Suivi du chantier … », its « Question n » and « Réponse n », and its
/// summary up to the message `folded`, its text reflecting the last
/// `reflected` of them, or erased.
async fn summarised(tx: &mut TenantTx, written: &Summarised) -> anyhow::Result<()> {
    let title = format!("Suivi du chantier {}", written.site);
    let conversation = create_conversation(tx, tenant::ID, user::MARC, Some(&title)).await?;
    // An erased text reflected them all before the purge erased it.
    let reflected = match written.reflected {
        0 => written.folded,
        some => some,
    };
    let first_reflected = written.folded - reflected + 1;
    let mut reflects_since = None;
    let mut through = None;
    for count in 1..=written.messages {
        // Question 1, Réponse 1, Question 2…
        let n = count.div_ceil(2);
        let (role, text, author) = if count % 2 == 1 {
            ("user", "Question", Some(user::MARC))
        } else {
            ("assistant", "Réponse", None)
        };
        let message = add_message(
            tx,
            NewMessage {
                tenant_id: tenant::ID,
                conversation_id: conversation.id,
                role,
                content: format!("{text} {n} sur le chantier {}", written.site),
                author_user_id: author,
                run_id: None,
                metadata: serde_json::to_value(MessageMetadata::default())?,
            },
        )
        .await?;
        if count == first_reflected {
            reflects_since = Some(message.created_at);
        }
        if count == written.folded {
            through = Some(message.id);
        }
    }
    let (Some(through), Some(first_folded_at)) = (through, reflects_since) else {
        anyhow::bail!("no message folded");
    };
    let summary = FoldedSummary {
        tenant_id: tenant::ID,
        conversation_id: conversation.id,
        content: written.summary.into(),
        through_message_id: through,
        folded: i32::try_from(reflected)?,
        first_folded_at,
    };
    anyhow::ensure!(
        store_summary(tx, summary, None).await?,
        "summary not stored"
    );
    if written.reflected == 0 {
        sqlx::query(
            "update conversation_summaries set content = null, reflects_since = null, \
             folded_messages = 0 where conversation_id = $1",
        )
        .bind(conversation.id)
        .execute(&mut **tx)
        .await?;
    }
    if written.purged {
        sqlx::query(
            "update conversations set messages_purged_before = now() - interval '24 months' \
             where id = $1",
        )
        .bind(conversation.id)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}
