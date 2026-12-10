//! The files a person joins to a message (ADR-262): joined unsent, sent
//! with the message that names them, read back as a conversation lists them
//! and as a request gives them to the model (a document's text cut in SQL,
//! an image's bytes), downloaded and withdrawn by their owner alone. Read
//! and written in the person's company's transaction.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

/// A file to keep, as joined.
pub struct NewAttachment<'a> {
    pub tenant_id: Uuid,
    pub owner_user_id: Uuid,
    pub file_name: &'a str,
    pub kind: &'a str,
    pub page_count: Option<i32>,
    /// An image's width and height.
    pub image_size: Option<(i32, i32)>,
    /// A document's text, as read.
    pub text: Option<&'a str>,
    pub content: &'a [u8],
}

/// A file, without its bytes nor its text.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AttachmentRow {
    pub id: Uuid,
    pub owner_user_id: Uuid,
    pub message_id: Option<Uuid>,
    pub position: Option<i16>,
    pub file_name: String,
    pub kind: String,
    pub byte_size: i32,
    pub page_count: Option<i32>,
    pub image_width: Option<i32>,
    pub image_height: Option<i32>,
    pub text_chars: Option<i32>,
    /// What an active detection decided of a document (ADR-213, D6).
    pub screened: Option<String>,
    pub created_at: DateTime<Utc>,
}

const COLUMNS: &str = "id, owner_user_id, message_id, position, file_name, kind, byte_size, \
    page_count, image_width, image_height, text_chars, screened, created_at";

/// A file to download: its name, kind and bytes.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AttachmentFileRow {
    pub file_name: String,
    pub kind: String,
    pub content: Vec<u8>,
}

/// Keeps a file joined by its owner, unsent: its identifier.
pub async fn insert_attachment(
    conn: &mut PgConnection,
    new: NewAttachment<'_>,
) -> sqlx::Result<Uuid> {
    let (width, height) = new.image_size.unzip();
    let chars = new
        .text
        .map(|text| i32::try_from(text.chars().count()).unwrap_or(i32::MAX));
    sqlx::query_scalar(
        "insert into message_attachments (tenant_id, owner_user_id, file_name, kind, byte_size, \
         page_count, image_width, image_height, text_content, text_chars, content) \
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) returning id",
    )
    .bind(new.tenant_id)
    .bind(new.owner_user_id)
    .bind(new.file_name)
    .bind(new.kind)
    .bind(i32::try_from(new.content.len()).unwrap_or(i32::MAX))
    .bind(new.page_count)
    .bind(width)
    .bind(height)
    .bind(new.text)
    .bind(chars)
    .bind(new.content)
    .fetch_one(conn)
    .await
}

/// The files `owner_user_id` joined and has not sent.
pub async fn count_unsent(conn: &mut PgConnection, owner_user_id: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "select count(*) from message_attachments \
         where owner_user_id = $1 and message_id is null",
    )
    .bind(owner_user_id)
    .fetch_one(conn)
    .await
}

/// The files `owner_user_id` joined and has not sent, under a lock of
/// theirs until the transaction ends: two files joined at once count each
/// other.
pub async fn lock_unsent(conn: &mut PgConnection, owner_user_id: Uuid) -> sqlx::Result<i64> {
    sqlx::query("select pg_advisory_xact_lock(hashtextextended($1::text, 262))")
        .bind(owner_user_id)
        .execute(&mut *conn)
        .await?;
    count_unsent(conn, owner_user_id).await
}

/// Keeps what an active detection decided of the documents `verdicts`
/// name, `clear` or `suspect`: a document screened already keeps its first.
pub async fn keep_screened(conn: &mut PgConnection, verdicts: &[(Uuid, &str)]) -> sqlx::Result<()> {
    let (ids, said): (Vec<Uuid>, Vec<&str>) = verdicts.iter().copied().unzip();
    sqlx::query(
        "update message_attachments set screened = v.said \
         from unnest($1::uuid[], $2::text[]) as v(id, said) \
         where message_attachments.id = v.id and screened is null",
    )
    .bind(ids)
    .bind(said)
    .execute(conn)
    .await?;
    Ok(())
}

/// The bytes of the files the company's people joined, sent or not.
pub async fn attachment_bytes(conn: &mut PgConnection) -> sqlx::Result<i64> {
    sqlx::query_scalar("select coalesce(sum(byte_size), 0)::bigint from message_attachments")
        .fetch_one(conn)
        .await
}

/// The bytes of the company's files, under a lock of the company until the
/// transaction ends: two files joined at once, by anyone of it, count each
/// other. Taken after the person's own (`lock_unsent`), never before.
pub async fn lock_attachment_quota(conn: &mut PgConnection, tenant_id: Uuid) -> sqlx::Result<i64> {
    sqlx::query("select pg_advisory_xact_lock(hashtextextended($1::text || ':bytes', 262))")
        .bind(tenant_id)
        .execute(&mut *conn)
        .await?;
    attachment_bytes(conn).await
}

/// Withdraws `id`, joined by `owner_user_id` and unsent: whether it was.
pub async fn delete_unsent(
    conn: &mut PgConnection,
    owner_user_id: Uuid,
    id: Uuid,
) -> sqlx::Result<bool> {
    let deleted = sqlx::query(
        "delete from message_attachments \
         where id = $1 and owner_user_id = $2 and message_id is null",
    )
    .bind(id)
    .bind(owner_user_id)
    .execute(conn)
    .await?;
    Ok(deleted.rows_affected() == 1)
}

/// Sends `ids`, joined by `owner_user_id` and unsent, with `message_id`,
/// each at its place in `ids`: how many were. A file sent meanwhile, or
/// another's, is not.
pub async fn send_with_message(
    conn: &mut PgConnection,
    owner_user_id: Uuid,
    message_id: Uuid,
    ids: &[Uuid],
) -> sqlx::Result<u64> {
    let sent = sqlx::query(
        "update message_attachments a set message_id = $2, position = (k.place - 1)::smallint \
         from unnest($3::uuid[]) with ordinality as k(id, place) \
         where a.id = k.id and a.owner_user_id = $1 and a.message_id is null",
    )
    .bind(owner_user_id)
    .bind(message_id)
    .bind(ids)
    .execute(conn)
    .await?;
    Ok(sent.rows_affected())
}

/// The files of `message_ids`, message by message, in their places.
pub async fn attachments_of_messages(
    conn: &mut PgConnection,
    message_ids: &[Uuid],
) -> sqlx::Result<Vec<AttachmentRow>> {
    sqlx::query_as(&format!(
        "select {COLUMNS} from message_attachments \
         where message_id = any($1) order by message_id, position"
    ))
    .bind(message_ids)
    .fetch_all(conn)
    .await
}

/// The first characters of each document's text `wanted` names, as many as
/// it says.
pub async fn attachment_texts(
    conn: &mut PgConnection,
    wanted: &[(Uuid, i32)],
) -> sqlx::Result<Vec<(Uuid, String)>> {
    let (ids, chars): (Vec<Uuid>, Vec<i32>) = wanted.iter().copied().unzip();
    sqlx::query_as(
        "select a.id, left(a.text_content, k.chars) from message_attachments a \
         join unnest($1::uuid[], $2::int[]) as k(id, chars) on k.id = a.id \
         where a.text_content is not null",
    )
    .bind(ids)
    .bind(chars)
    .fetch_all(conn)
    .await
}

/// The bytes of the images `ids` that are still there.
pub async fn attachment_images(
    conn: &mut PgConnection,
    ids: &[Uuid],
) -> sqlx::Result<Vec<(Uuid, Vec<u8>)>> {
    sqlx::query_as(
        "select id, content from message_attachments \
         where id = any($1) and text_content is null",
    )
    .bind(ids)
    .fetch_all(conn)
    .await
}

/// The file `id`, to download by `owner_user_id`, who joined it: none
/// for anyone else, its bytes never read for them.
pub async fn attachment_file(
    conn: &mut PgConnection,
    owner_user_id: Uuid,
    id: Uuid,
) -> sqlx::Result<Option<AttachmentFileRow>> {
    sqlx::query_as(
        "select file_name, kind, content from message_attachments \
         where id = $1 and owner_user_id = $2",
    )
    .bind(id)
    .bind(owner_user_id)
    .fetch_optional(conn)
    .await
}
