-- Migration 046: rename the built-in engine identity from `aionrs` to `bbrs`.
--
-- The in-process engine was forked as `bbrs`. Its persisted agent type, logo,
-- and native skill directory follow that name. Rows written before this
-- migration are rewritten in place so existing conversations, cron jobs,
-- channel sessions, and assistant bindings keep resolving. This rewrite is
-- the only place the old value appears: runtime parsing accepts `bbrs` only.

UPDATE agent_metadata SET
    agent_type = 'bbrs',
    icon = CASE
        WHEN icon = '/api/assets/logos/brand/aion.svg'
        THEN '/api/assets/logos/brand/bbrs.svg'
        ELSE icon
    END,
    native_skills_dirs = CASE
        WHEN native_skills_dirs = '[".aionrs/skills"]'
        THEN '[".bbrs/skills"]'
        ELSE native_skills_dirs
    END,
    updated_at = unixepoch('now', 'subsec') * 1000
WHERE agent_type = 'aionrs';

UPDATE conversations SET type = 'bbrs' WHERE type = 'aionrs';
UPDATE assistant_sessions SET agent_type = 'bbrs' WHERE agent_type = 'aionrs';
