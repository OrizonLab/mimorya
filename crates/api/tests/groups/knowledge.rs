//! The API's tests of documents, memory and attached files (ADR-263): one test
//! binary for these files, each a module of it, its tests starting on a
//! database of their own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../document_access.rs"]
mod document_access;
#[path = "../document_extraction.rs"]
mod document_extraction;
#[path = "../document_labels.rs"]
mod document_labels;
#[path = "../document_list.rs"]
mod document_list;
#[path = "../document_meaning.rs"]
mod document_meaning;
#[path = "../document_search.rs"]
mod document_search;
#[path = "../document_types_read.rs"]
mod document_types_read;
#[path = "../document_uploads.rs"]
mod document_uploads;
#[path = "../document_version_bounds.rs"]
mod document_version_bounds;
#[path = "../document_versions.rs"]
mod document_versions;
#[path = "../documents.rs"]
mod documents;
#[path = "../knowledge_share_admin.rs"]
mod knowledge_share_admin;
#[path = "../knowledge_share_bounds.rs"]
mod knowledge_share_bounds;
#[path = "../knowledge_shares.rs"]
mod knowledge_shares;
#[path = "../memory.rs"]
mod memory;
#[path = "../memory_indexing.rs"]
mod memory_indexing;
#[path = "../message_attachment_isolation.rs"]
mod message_attachment_isolation;
#[path = "../message_attachment_quota.rs"]
mod message_attachment_quota;
#[path = "../message_attachment_rules.rs"]
mod message_attachment_rules;
#[path = "../message_attachments.rs"]
mod message_attachments;
#[path = "../semantic_memory.rs"]
mod semantic_memory;
