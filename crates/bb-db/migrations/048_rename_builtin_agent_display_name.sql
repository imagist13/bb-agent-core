-- Migration 048: rename the built-in agent's display label.
--
-- Migration 046 rewrote the identity columns, but the seed row created by
-- migration 001 still carries the pre-fork label. The management UI renders
-- `agent_metadata.name` verbatim, so existing installs keep showing the old
-- name until it is rewritten here. Runtime code reads the engine name only
-- through `AgentType::Bbrs`; this row is display text.

UPDATE agent_metadata SET
    name = 'bbdev',
    updated_at = unixepoch('now', 'subsec') * 1000
WHERE agent_type = 'bbrs'
  AND agent_source = 'internal'
  AND name = 'Aion CLI';
