# Nexus tools

Full registry with Atlas enabled. Profile and project permissions can narrow this set. Send JSON-RPC tools/call to the configured MCP endpoint with name and arguments. A field marked * is required. See [machine-readable schemas](tools.json) for types, variants and limits.

## nexus_brain_publish

Publish, roll back or archive by draft revision.

Arguments · `action`, `brain_key*`, `expected_revision*`, `project*`, `reason`, `target_revision`

## nexus_brain_upsert

Create or update a Brain draft with optimistic expected_revision.

Arguments · `brain_key*`, `definition*`, `expected_revision*`, `kind`, `project*`, `return_full`

## nexus_brains

List Brains or read revision history.

Arguments · `brain_key`, `include_archived`, `include_draft`, `include_revisions`, `inherit`, `limit`, `offset`, `project*`

## nexus_capture

Durable idempotent history message capture into the canonical archive.

Arguments · `content*`, `event_id`, `external_conversation_id*`, `external_message_id*`, `is_transfer_packet`, `project*`, `provider*`, `role*`, `title`

## nexus_claim_next

Atomically claim the next ready issue in an authorized project.

Arguments · `fence*`, `project*`, `request_id*`, `scope_paths`, `ttl_seconds`

## nexus_code_graph

Render a Vision-Agent PNG (image/png + compact #id legend) of a repo architecture map or impact cone from self-hosted atlasd via cortex-source-graph. Zero source blobs in PostgreSQL.

Arguments · `anchor`, `include_subprojects`, `max_nodes`, `mode`, `project*`, `repo_id*`, `theme`

## nexus_code_query

Discover Multi-Route failover endpoints, verified Signed Repo Card, and mint a short-lived Ed25519 capability token for direct zero-copy data-plane access.

Arguments · `allowed_paths`, `include_subprojects`, `project*`, `repo_id*`, `ttl_secs`

## nexus_config

Config Hub. Review published config, draft audits, preview target files or approve a revision. Personal scope is passive only.

Arguments · `content`, `evidence_refs`, `expected_revision`, `expires_at`, `op*`, `project*`, `provider_versions`, `revision`, `role`, `scope`, `set_id`, `signature`, `signer_id`, `target`, `verified_at`

## nexus_continuity_switch

Switch continuity with verified capture receipt.

Arguments · `capture_verified*`, `expected_revision`, `logical_key*`, `project*`, `receipt_event_id`, `request_id`, `to_provider*`, `to_segment_id*`

## nexus_create_issue

Create an issue idempotently by request_id.

Arguments · `acceptance_criteria`, `description`, `labels`, `milestone_id`, `priority`, `project*`, `relations`, `request_id*`, `return_full`, `title*`

## nexus_docs

List tools or describe one or up to 10 tools.

Arguments · `tool`, `tools`

## nexus_history

Read conversations, turn ranges or capture status.

Arguments · `conversation_id`, `event_id`, `expected_sha256`, `expected_source_revision`, `include_transfer_packets`, `length`, `limit`, `mode`, `offset`, `project`, `query`, `record_id`, `role`, `source`, `tag`

## nexus_history_edit

Edit archived turns or erase with tombstones.

Arguments · `action*`, `content`, `expected_revision`, `project`, `record_id*`

## nexus_import_linear

Preview, diff or apply a prepared Linear snapshot.

Arguments · `action*`, `project*`, `request_id`, `sha256`, `snapshot*`

## nexus_issue

Read issue fields by revision and range, comments or compact summary.

Arguments · `comment_limit`, `comment_offset`, `expected_revision`, `field`, `include_attachments`, `include_comments`, `include_relations`, `issue*`, `length`, `offset`, `project*`, `projection`

## nexus_issue_action

Apply an issue workflow action.

Arguments · `action*`, `body`, `code_refs`, `evidence`, `expected_expiry_unix`, `fence`, `handoff_type`, `issue*`, `kind`, `next_owner_id`, `options`, `project*`, `rel_type`, `request_id*`, `reviewer_id`, `revision`, `scope_paths`, `target`, `ttl_seconds`, `usage`

## nexus_issues

List issues or ready work (mode=inbox).

Arguments · `assignee_id`, `external_work_hold`, `fields`, `include_archived`, `include_subprojects`, `issue_type`, `label`, `limit`, `milestone_id`, `mode`, `offset`, `order`, `parent`, `priority`, `project`, `projection`, `q`, `sort`, `status`, `updated_after`, `updated_before`

## nexus_knowledge

Read Project Hub fields or CAS-upsert content or patch. Archive or rollback.

Arguments · `action`, `archived`, `content`, `expected_revision`, `fields`, `include_archived`, `kind`, `metadata`, `page_key`, `patch`, `project`, `projection`, `reason`, `return_full`, `target_revision`, `template_page`, `title`

## nexus_media

List evidence or pass id for metadata or format=image.

Arguments · `before`, `format`, `id`, `issue`, `project*`, `target`, `target_id`

## nexus_media_write

Upload private evidence (upload or prepare_upload + complete_upload), edit or delete. See nexus_docs.

Arguments · `action*`, `bytes`, `caption`, `data_base64`, `expected_revision`, `filename`, `id`, `issue`, `project*`, `purpose`, `sha256`, `target`, `target_id`, `upload_id`

## nexus_packet

Budgeted context, fingerprint and required_reads.

Arguments · `brain_key`, `checkpoint`, `continuation`, `head_sha`, `include_brief`, `issue`, `known_context_sha256`, `profile`, `project*`, `query`, `since_fingerprint`, `token_budget`, `workspace`

## nexus_plugin

Manage project plugins & CPLUGIN authority: list, toggle, configure, approve (64-hex digests), grant, revoke, reconcile UNKNOWN holds.

Arguments · `action`, `capability_id`, `config_json`, `display_name`, `enabled`, `entrypoint_digest`, `invocation_id`, `manifest_digest`, `op*`, `outcome`, `params`, `plugin_id`, `principal_id`, `project*`, `reason`

## nexus_projects

Manage projects; update with expected_updated_at.

Arguments · `action`, `archived`, `description`, `expected_updated_at`, `include_descriptions`, `include_subprojects`, `key`, `name`, `parent_project`, `project`, `project_key`

## nexus_relay_gate

Review or close a relay session.

Arguments · `acceptance_criteria`, `action*`, `expected_revision`, `max_wait_ms`, `project*`, `request_id`, `session_key`, `target_type`, `wait_for_turn`

## nexus_relay_send

Discover, dispatch or poll. Writes need request_id; updates need expected_revision.

Arguments · `action*`, `auto_relay`, `delta`, `expected_revision`, `initiator_link_key`, `issue_id`, `logical_conversation_id`, `max_turns`, `max_wait_ms`, `mode`, `project*`, `prompt_text`, `provider`, `request_id`, `response_text`, `role`, `sender_link_key`, `session_key`, `target_link_key`, `title`, `topic_key`, `turn_id`, `turn_timeout_secs`

## nexus_repo

Register external Atlas/Lattice source providers, publish Ed25519 Signed Repo Cards, and submit/list Proof-Carrying Proposals (zero source blobs in PostgreSQL).

Arguments · `author_pubkey_hex`, `include_subprojects`, `op*`, `project*`, `proposal_bundle`, `registration`, `repo_id`, `signed_card`, `ttl_secs`

## nexus_roadmap

Roadmaps, milestones, PM planning and notifications.

Arguments · `action`, `clear_due_at`, `depth`, `due_at`, `expected_due_at`, `expected_title`, `expected_version`, `include_subprojects`, `issue`, `milestone_id`, `nodes`, `project*`, `request_id`, `status`, `title`, `view`

## nexus_scope

Inspect identity, permissions and projects.

Arguments · `include_archived`

## nexus_search

Search work and memory. Follow read_hint for the source.

Arguments · `domain`, `include_transfer_packets`, `limit`, `project*`, `query*`

## nexus_secret

Project secret handles and JIT lease requests. No credentials.

Arguments · `action*`, `binding`, `challenge`, `handle`, `host_id`, `host_proof`, `issued_ns`, `lease_id`, `principal`, `probe`, `project*`, `task_id`, `user_id`, `wait_seconds`

## nexus_topics

Read editions or tag_catalog; CAS-update project topics.

Arguments · `action`, `archived`, `expected_revision`, `include_archived`, `limit`, `offset`, `project`, `reason`, `revision`, `source`, `status`, `summary`, `tag_key`, `target_revision`, `thread`, `title`, `topic_key`

## nexus_update_issue

CAS-fenced issue field update (revision + optional fence, fields, or label change).

Arguments · `acceptance_criteria`, `assignee_id`, `clear_assignee`, `clear_milestone`, `description`, `fence`, `issue`, `label`, `label_operation`, `milestone_id`, `notes`, `operation`, `patch`, `patch_op`, `priority`, `project`, `request_id*`, `return_full`, `revision`, `status`, `title`

## nexus_vcs

Browse verified Atlas revisions. Provide project and repo_id. Read up to 220 lines, diff revisions or review a signed proposal. Only explicit review actions mutate.

Arguments · `action`, `anchor`, `args`, `blast`, `block_id`, `end_line`, `expected`, `from_rev`, `include_trivia`, `key`, `kind`, `limit`, `line`, `offset`, `op*`, `path`, `permission`, `pkg`, `project`, `proposal_id`, `query`, `raw`, `recipe`, `repo_id`, `resolves`, `reverse`, `revision`, `rows`, `semantic_only`, `start_line`, `target`, `targets`, `text`, `thread`, `to_rev`, `tree`, `workline`

## nexus_workspace_read

Read workspace pages (fields or projection=summary), checkpoints and continuations.

Arguments · `checkpoint`, `continuation`, `expected_revision`, `fields`, `include_archived`, `kind`, `length`, `managed`, `offset`, `page_id`, `project`, `projection`, `query`, `task_id`, `workspace`

## nexus_workspace_write

Write pages/checkpoints with task_id, page_id, expected_revision and body or patch.

Arguments · `action`, `archived`, `body`, `checkpoint_page_key`, `checkpoint_revision`, `continuation_key`, `expected_revision`, `kind`, `logical_key`, `managed`, `metadata`, `operation`, `page_id`, `patch`, `pinned`, `project`, `reason`, `receipt_event_id`, `request_id`, `return_full`, `summary`, `target_provider`, `target_revision`, `target_segment_id`, `task_id`, `title`, `workspace_key`
