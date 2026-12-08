-- DeepSeek Harness (`dsh`) builtin ACP agent.
--
-- `dsh --profile acp` is the vendor-supported automation surface: persistent
-- sessions over ACP stdio. The CLI is installed globally, so the launch is a
-- direct PATH command rather than an npx bridge.
--
-- Probe evidence (2026-12-08, @deepseek-ai/dsh 0.1.5-rc.1):
--   initialize ok, protocolVersion 1, no auth methods
--   session/new ok, model options from deepseek-official
--     (deepseek-flash / deepseek-v4-flash / deepseek-v4-pro /
--      deepseek-v4-flash-vision-exp) and reasoning_effort high
--   no ACP session modes; yolo_id therefore stays NULL
--
-- Skill roots are the project-native `.dsh/skills` plus the shared
-- `.agents/skills` directory documented by dsh-skill-filesystem. The default
-- NULL skill_delivery reads as injected, so BBUI remains authoritative for the
-- assistant's attached skills.
--
-- Post-030 seed shape: builtin rows use agent_id = id and user_id NULL.
INSERT INTO agent_metadata
    (id, agent_id, icon, name, description, backend, agent_type, agent_source, agent_source_info,
     enabled, command, args, env, native_skills_dirs, behavior_policy, yolo_id,
     agent_capabilities, sort_order, created_at, updated_at)
VALUES
    ('5efff482', '5efff482', '/api/assets/logos/ai-major/deepseek-harness.svg', 'DeepSeek Harness',
     'DeepSeek Harness via the dsh ACP server',
     'deepseek-harness', 'acp', 'builtin', '{"binary_name":"dsh"}',
     1, 'dsh', '["--profile","acp"]', '[]',
     '[".dsh/skills",".agents/skills"]',
     '{"supports_side_question":false}',
     NULL,
     '{"mcp_capabilities":{"http":true},"prompt_capabilities":{"image":false,"audio":false,"embedded_context":false},"session_capabilities":{"close":{},"list":{},"resume":{}}}',
     3350,
     unixepoch('now','subsec')*1000, unixepoch('now','subsec')*1000)
ON CONFLICT(id) DO UPDATE SET
    agent_id = excluded.agent_id,
    icon = excluded.icon,
    name = excluded.name,
    description = excluded.description,
    backend = excluded.backend,
    agent_type = excluded.agent_type,
    agent_source = excluded.agent_source,
    agent_source_info = excluded.agent_source_info,
    enabled = excluded.enabled,
    command = excluded.command,
    args = excluded.args,
    env = excluded.env,
    native_skills_dirs = excluded.native_skills_dirs,
    behavior_policy = excluded.behavior_policy,
    yolo_id = excluded.yolo_id,
    sort_order = excluded.sort_order,
    updated_at = unixepoch('now','subsec')*1000;
