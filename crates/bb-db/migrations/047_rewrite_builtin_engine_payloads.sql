-- Migration 047: rewrite the built-in engine name inside persisted payloads.
--
-- Migration 046 changed the identity columns (agent_metadata, conversations,
-- assistant_sessions). Two payloads embed the engine name as plain text:
--
--   * messages.content carries the attachment/session protocol markers, and
--   * teams.agents stores each member's `backend` and `conversation_type`.
--
-- The runtime parses `bbrs` and the `[[BB_*]]` markers only, so pre-existing
-- rows are rewritten here. This is the last place the old value survives.

-- Protocol markers in message content.
UPDATE messages SET content = replace(
    replace(
        replace(
            replace(
                replace(
                    content,
                    '[[AION_FILES]]',
                    '[[BB_FILES]]'
                ),
                '[[AION_SESSIONS]]',
                '[[BB_SESSIONS]]'
            ),
            '[[/AION_SESSIONS]]',
            '[[/BB_SESSIONS]]'
        ),
        '[[AION_SESSION_MESSAGE]]',
        '[[BB_SESSION_MESSAGE]]'
    ),
    '[[/AION_SESSION_MESSAGE]]',
    '[[/BB_SESSION_MESSAGE]]'
)
WHERE content LIKE '%[[AION_%';

-- Team member snapshots. serde_json writes compact JSON, but legacy rows may
-- carry a space after the colon, so both spellings are rewritten.
UPDATE teams SET agents = replace(
    replace(
        replace(
            replace(
                agents,
                '"backend":"aionrs"',
                '"backend":"bbrs"'
            ),
            '"backend": "aionrs"',
            '"backend": "bbrs"'
        ),
        '"conversation_type":"aionrs"',
        '"conversation_type":"bbrs"'
    ),
    '"conversation_type": "aionrs"',
    '"conversation_type": "bbrs"'
)
WHERE agents LIKE '%aionrs%';
