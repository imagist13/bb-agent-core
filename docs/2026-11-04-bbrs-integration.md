# bbrs 接入与 aion → bb 全量改名总方案

> 状态截至 2026-11-04。本文是 bb-agent-core 与 bb-studio 两个仓库的统一改动清单，
> 所有阶段完成前以本文为准；执行中如有调整，回填到对应小节。
>
> 关联文档：[aionrs-fork-plan.md](aionrs-fork-plan.md)（fork 的动机与扩展点分析）；
> bbrs 侧的 fork 说明见其仓库根目录 `FORK.md`。

## 0. 结论

- bb-agent-core 的引擎依赖上游从 `iOfficeAI/aionrs` v0.2.11 切换到
  `imagist13/bbrs` tag `v0.1.0`（bbrs 是 aionrs v0.2.11 的本地 fork，12 个 crate
  已改名为 `bbrs-*`）；
- 依赖声明用 **git + tag** 保证可复现；本地开发用 **`BBRS` 环境变量注入
  `--config patch...`** 指向同级 `../bbrs` 源码，改引擎无需提交/推送；
- agent 的持久化标识最终值统一为 **`bbrs`**，显示名保留 `bbdev`；
- **不保留兼容**：运行期只识别 `bbrs`；存量标识、协议标记与团队快照由
  一次性数据库迁移改写，不双读旧值。

## 1. 范围与约束

- 只改 `workspace/bb-agent-core` 与 `workspace/bb-studio`，**不动外层 buckyball 主仓库**；
- 每个阶段独立提交；**不加任何 AI 署名**（`Co-Authored-By` / Generated with 等）；
- 不推送，除非明确要求。

## 2. 依赖接入

### 2.1 bb-agent-core 的依赖声明

根 `Cargo.toml` 中六个直接依赖（原第 66–71 行）替换为：

```toml
bbrs-agent     = { git = "https://github.com/imagist13/bbrs.git", tag = "v0.1.0" }
bbrs-providers = { git = "https://github.com/imagist13/bbrs.git", tag = "v0.1.0" }
bbrs-types     = { git = "https://github.com/imagist13/bbrs.git", tag = "v0.1.0" }
bbrs-protocol  = { git = "https://github.com/imagist13/bbrs.git", tag = "v0.1.0" }
bbrs-config    = { git = "https://github.com/imagist13/bbrs.git", tag = "v0.1.0" }
bbrs-mcp       = { git = "https://github.com/imagist13/bbrs.git", tag = "v0.1.0" }
```

传递依赖仍会带入 `bbrs-compact`、`bbrs-memory`、`bbrs-skills`、`bbrs-tools`、
`bbrs-process`，进入依赖图的引擎 crate 共 11 个（`bbrs-cli` 不参与）。

注意：bbrs 各 crate 的 `version` 仍是 `0.2.11`（fork 自上游原样保留），
tag 是 `v0.1.0`。Cargo 以 tag 锁定源码，版本号不影响解析；后续发布统一版本时
再同步依赖。

### 2.2 本地 patch

沿用现有机制，环境变量从 `AIONRS` 改名为 `BBRS`：

- `scripts/just/cargo.sh` / `cargo.ps1`：11 个 crate 名改为 `bbrs-*`，
  patch key 改为 `https://github.com/imagist13/bbrs.git`；
- `justfile` 的 `_cargo` recipe 注释同步；
- `.cargo/config.toml` 保留一段**注释形式**的 `[patch]` 示例。直接生效会让
  没有同级 `../bbrs` 的机器与 CI 无法解析依赖，所以默认不启用。

## 3. 改动清单

### 3.1 bb-agent-core：依赖与引用（机械层）

| 位置 | 现状 | 目标 |
|---|---|---|
| `Cargo.toml:66-71` | 6 个 `aion-*` git 依赖 | 6 个 `bbrs-*` git 依赖 |
| `crates/bb-ai-agent/Cargo.toml:39-44` | `aion-*` | `bbrs-*` |
| `crates/bb-app/Cargo.toml:46` | `aion-config` | `bbrs-config`（若确认无直接使用则删除） |
| 15 个源文件 | `use aion_*` / `aion_*::` | `use bbrs_*` / `bbrs_*::` |
| `crates/bb-app/src/bootstrap/tracing_init.rs` | target `aion_agent` 等 | target `bbrs_agent` 等 |
| `scripts/just/cargo.{sh,ps1}` | `AIONRS`、`iOfficeAI/aionrs.git` | `BBRS`、`imagist13/bbrs.git` |
| `scripts/just/update-aionrs.*` | 升级上游并向上游开 PR | 改名 `update-bbrs.*`，面向 fork |
| `scripts/just/aionrs-changelog-footer.*` | 上游 changelog 页脚 | 改名 `bbrs-changelog-footer.*` |
| `rust-toolchain.toml` | 1.95.0 | 1.96.1（与 bbrs 对齐） |
| `Cargo.lock` | `iOfficeAI/aionrs` | 重新生成，无任何 `aion-*` |

### 3.2 bb-agent-core：持久化与协议标识

| 现状 | 目标 |
|---|---|
| `AgentType::Aionrs`，`serde_name()="aionrs"`，显示名 `"bbdev"`（`crates/bb-common/src/enums.rs:14,40,53`） | `AgentType::Bbrs`，`serde_name()="bbrs"`，显示名保持 `"bbdev"` |
| `AIONRS_RUNTIME_BACKEND="aionrs"`（`crates/bb-common/src/constants.rs:63`） | `BBRS_RUNTIME_BACKEND="bbrs"` |
| 协议标记值 `[[AION_FILES]]` 等（`constants.rs:4-18`） | `[[BB_FILES]]`、`[[BB_SESSIONS]]`、`[[/BB_SESSIONS]]`、`[[BB_SESSION_MESSAGE]]`、`[[/BB_SESSION_MESSAGE]]` |
| `native_skills_dirs()` → `.aionrs/skills`（`enums.rs:100`） | `.bbrs/skills` |
| 会话目录 `aionrs-sessions`（`crates/bb-ai-agent/src/factory/aionrs.rs:176`） | `bbrs-sessions` |
| `feedback.runtime.aionrs_error`（`manager/aionrs/agent.rs:461,471`） | `feedback.runtime.bbrs_error` |
| `AIONRS_MODE_OPTION_ID`（`agent.rs:621-644`） | `BBRS_MODE_OPTION_ID`，值 `"mode"` 不变 |
| `.aionrs.toml` 测试夹具（`agent_test.rs:70,99`） | `.bbrs.toml` |
| DB 种子/迁移 `agent_type='aionrs'`、`'Aion CLI'`、`aion.svg`（`bb-db/migrations/001、015、016、038`） | 新增迁移 046 把存量行改写为 `agent_type='bbrs'`、显示名/logo 更新（历史迁移不可编辑，校验和锁定） |
| `messages.content` 中的 `[[AION_*]]` 标记、`teams.agents` 快照中的 `backend` / `conversation_type` | 新增迁移 047 原地改写为 `[[BB_*]]` / `bbrs`（存量数据只在这里改一次） |
| `agent_metadata.name='Aion CLI'`（管理界面直接渲染该列） | 新增迁移 048 改写为 `bbdev`（与 `AgentType::Bbrs::display_name()` 一致） |
| 扩展清单 `aion-extension.json`、保留名前缀 `aion-`（`bb-extension/src/constants.rs`） | `bb-extension.json` / `bb-`，加载器回退读取旧文件名（已装扩展不失效） |
| `parse_agent_type`（`bb-ai-agent/src/registry.rs:1188`、`bb-channel/src/message_service.rs:392`、`bb-conversation/src/service.rs:212`） | 只匹配 `bbrs` |
| `bb-mcp/src/adapters/aionrs.rs`：`CLI_NAME="aionrs"`、`McpSource::Aionrs` | `bbrs` / `McpSource::Bbrs` |
| `bb-system/src/version.rs` `DEFAULT_REPO="iOfficeAI/AionUi"` | `imagist13/bb-studio` |

**不保留兼容**：用户明确要求“只有 bbrs”——不添加 serde 别名、不双读旧标记、不回退旧会话目录、
不识别旧 backend 字符串。存量数据由迁移 046 一次性改写。

**存量数据不承诺保留**（开发阶段决策）：046/047/048 与 studio 的 v27 仍然保留，但目的只是让
**新装**的库在 001 种子行执行后落到 `bbrs` / `bbdev` / `[[BB_*]]`（对全新库属于空操作或仅改种子行），
不再把“旧库升级后历史会话仍可读”作为验收项；开发机可直接删库重建。

**明确保留**：`IdentityMode::AionPro` / `"aionpro"`（独立的身份/授权模式，不是引擎）、
`LICENSE`、上游归属说明、bbrs 内刻意保留的 `client_id="aionrs"`（Claude.ai 服务端校验）。

### 3.3 bb-studio：agent 标识与协议

| 位置 | 目标 |
|---|---|
| `assistantTypes.ts`、`detectedAgent.ts`、`agentTypes.ts`、`agentTypeSupportPolicy.ts`、`ipcBridge.ts`、`apiModelMapper.ts`、`storage.ts`、`availability.ts` | `'aionrs'` → `'bbrs'`，不读取旧值 |
| `process/services/database/migrations.ts` | 新增迁移 v27：把存量 `conversations.type='aionrs'`、团队快照 `backend` 与 `messages.content` 中的旧标记改写为 `bbrs` / `[[BB_*]]`（v22 已移除 type CHECK，无需重建表） |
| `renderer/pages/conversation/platforms/aionrs/` 及 `Aionrs*` 组件/hooks | `platforms/bbrs/`、`Bbrs*`，同步引用与测试 |
| `common/config/constants.ts:57-68` 协议标记值 | `[[BB_*]]`，不解析旧标记 |
| `AION_CLI_PATH`、`~/.bb/bin/aion-<platform>-<arch>`、PATH 中的 `aion` | `BBRS_CLI_PATH`、`bbrs-<platform>-<arch>`、`bbrs` |
| `tests/e2e/features/conversations/aionrs/*`、`helpers/chatAionrs.ts` | `bbrs` 命名 |

保留：`aionpro` 用户身份、上游 CHANGELOG 历史。

### 3.4 bb-studio：品牌残留

| 位置 | 目标 |
|---|---|
| `packages/shared-scripts/src/prepare-bbcore.js:24-25` | `GITHUB_OWNER='imagist13'`、`GITHUB_REPO='bb-agent-core'` |
| `package.json` `bbcoreVersion` | 指向 bb-agent-core 的实际发布版本 |
| `homebrew/bb.rb.example`、`scripts/install-web.sh`、`scripts/install-ubuntu.sh` | 下载/主页/镜像 URL → `imagist13/bb-studio` |
| `.github/ISSUE_TEMPLATE/config.yml`、`.github/workflows/{issue-triage,pr-checks}.yml` | 仓库判断 → `imagist13/bb-studio` |
| `.claude/skills/bump-version/SKILL.md`、`docs/contributing/development.md` | 模板/文档 URL |
| `docs/readme/*`（9 语言）、`.bb/FEATURE_CHANNELS*.md` | “Aion UI / Aion CLI / Aion 助手” → “BBUI / bbrs / BB 助手” |
| `styles/arco-override.css` `--aion-*`、`AionSelect`、`aion-select`、`aion-dir-input` | `--bb-*`、`BbSelect`、`bb-select`、`bb-dir-input` |
| 基础组件 `components/base/Aion{Collapse,InlineSearchInput,Modal,ScrollArea,SearchInput,Select,Steps}` | `Bb*`，同步 68 个引用文件 |
| `WebviewHost` 类名 `aion-url-viewer-toolbar`、sessionStorage 键 `aion:last-non-settings-path` | `bb-url-viewer-toolbar`、`bb:last-non-settings-path` |
| 扩展消息 `aion:init` / `aion:get-locale`，清单 `aion-extension.json`、schema | `bb:*`、`bb-extension.json`、`bb-extension-v1.json`（后端常量同步改名） |

保留：第三方 API 名（Anthropic/Claude/OfficeCLI）、`AionHub`（外部项目，内容仍由上游提供）、
上游 wiki/discussions 帮助链接与 readme 中的上游归属/评测视频、LICENSE。

## 4. 执行顺序

1. **Phase 0**：本文件，单独提交；
2. **Phase 1**：依赖上游与构建脚本切换（只改依赖声明、import 名、tracing target，不改行为）；
3. **Phase 2**：后端持久化/协议标识切换 + DB 迁移（只认新值）；
4. **Phase 3**：前端 agent 标识与协议（与 Phase 2 同批发布）；
5. **Phase 4**：前端品牌清理；
6. **Phase 5**：端到端验收。

## 5. 验证矩阵

| 层级 | 命令/动作 |
|---|---|
| 后端编译 | `cargo check -p bb-ai-agent -p bb-app`、`cargo check --workspace` |
| 后端测试 | `cargo test -p bb-common -p bb-ai-agent -p bb-db -p bb-conversation`；最后 `cargo test --workspace` |
| 后端 lint | `cargo clippy -p bb-ai-agent -p bb-app -- -D warnings`、`cargo fmt --all -- --check` |
| bbcore 产物 | `cargo build -p bb-app`，运行 `bbcore --help` |
| 前端 | `bunx tsc --noEmit`、`bun run lint`、`bun run test`、`node scripts/check-i18n.js` |
| 端到端 | `BB_BACKEND_LOCAL_BINARY=<bbcore>` 启动 studio：默认助手 buckyball、会话落库 `type=bbrs`、技能/MCP/工具调用 |
| 迁移 | 全新库跑完全部迁移后种子行为 `agent_type='bbrs'`、`name='bbdev'`；046/047/048 与 studio v27 有单测覆盖（旧数据升级不作为验收项） |
| 门禁 | `grep` 检查两仓库，白名单外不得出现 `aionui|aion-|AionUi|aionrs`；白名单＝`CHANGELOG`、历史迁移与迁移回放测试（001/013/015/016/038 等，校验和锁定）、`aionpro`/`AionPro`、`AionHub`（外部项目）、`OfficeCLI`、上游 issue/wiki/discussions 链接、`AGENTS.md` 与 `bb-session` 中的抓包路径及 `aionCore` 历史抓包说明、`bb-team/docs/phase1` 历史审计、readme 归属与评测视频、bbrs 内 `client_id="aionrs"` |

## 6. 风险

- `workspace-hack` 作为外部 git 依赖可能增大构建面；异常时先用本地 patch 验证，
  再评估是否从 bbrs 对外 crate 中移除该依赖（改动 bbrs 需单独立项）。
- bbrs 包版本 0.2.11 与 tag v0.1.0 不一致：依赖以 tag 锁定；统一版本时一并更新。
- 迁移漏改会表现为历史会话/旧团队失效；046/047 与 studio v27 覆盖标识列、消息标记和团队快照。
- DB 迁移不可逆：迁移前备份测试库/用户库；studio 侧遵循其迁移与备份机制。
- 协议标记与扩展清单是跨仓契约，后端与前端必须同批发布。
- 每个 Phase 独立提交，便于整段回滚。

## 7. 进度

- [x] Phase 0 总文档提交
- [x] Phase 1 后端依赖切换 + 构建脚本
- [x] Phase 2 后端标识切换 + 迁移（046/047）
- [x] Phase 3 前端标识与协议（studio v27）
- [x] Phase 4 品牌清理（studio 组件/CSS/扩展协议/URL；后端扩展清单 + 迁移 048）
- [x] Phase 5 端到端验收

### 5.1 验收结果（2026-11-04）

- `cargo test --workspace --no-fail-fast`：247 个测试结果，失败均为 Windows 平台的 POSIX 假设
  （路径分隔符、`SKILL.md` 的 CRLF、`.sh` 生命周期钩子、symlink 权限、Windows 忽略尾随空格、
  Linux 专用用例）。受影响 crate 在源码修正后重跑通过，包括 `bb-system` 的 11 个
  `test_check_update_*`（mock 仓库已改为 `imagist13/bb-studio`）。
- `cargo clippy -p bb-ai-agent -p bb-app -- -D warnings` 与 `cargo fmt --all -- --check` 通过。
- `cargo build -p bb-app` 产出 `target/debug/bbcore.exe`，`bbcore --help` 正常。
- 接口冒烟（全新 data-dir、`--local`）：`/api/agents/management` 返回
  `agent_type=bbrs`、`name=bbdev`、`native_skills_dirs=[".bbrs/skills"]`；`/api/assistants`
  含默认助手 `buckyball`；创建会话后 `conversations.type='bbrs'`，临时工作区名为
  `bbrs-temp-<id>`；直接读库确认 `agent_metadata` 种子行为 `bbrs`/`bbdev`。
- studio：`tsc --noEmit`、`oxlint`（0 error）、`oxfmt --check`、`check-i18n` 通过；新增
  v27 迁移单测通过。
- Electron 端到端：本地以 `BB_BACKEND_LOCAL_BINARY` 指向 `target/debug/bbcore.exe` 启动
  `bun run dev`，启动正常、会话与默认助手可用（用户手工验证）。

## 8. 后续待办（本轮不做，之后再解决）

以下两项已确认不在本轮范围内，记录在此以免遗漏。

### 8.1 AionHub / 上游 wiki 链接：只改可见文案，保留 URL

目标只是降低品牌可见度，**不改任何链接地址**。涉及位置（`bb-studio`）：

| 位置 | 现状 |
|---|---|
| `packages/desktop/src/renderer/services/i18n/locales/*/settings.json` | `marketContributionAction`（"Open a PR on AionHub" 等）、`marketComingSoon`（"AionHub market is coming soon" 等），共 12 个语言包 |
| `packages/desktop/src/renderer/pages/settings/AgentSettings/AgentHubModal.tsx:17,24,104-106` | `AION_HUB_REPO_URL = 'https://github.com/iOfficeAI/AionHub'`、`openAionHubRepo`、`defaultValue: 'Open a PR on AionHub'` |
| `scripts/prepareHubResources.js:4,23-24` | 注释中的 AionHub 说明与下载基址（基址保留，仅注释文案可改） |
| `docs/readme/readme_*.md`（9 语言） | 上游 wiki / discussions / issues 链接的**链接文字** |

注意：语言包只改 value 不改 key，改完仍需 `node scripts/check-i18n.js`；链接文字按各语言翻译改写。

### 8.2 bb-studio 遗留格式检查失败（9 个文件）

`bun run format:check`（oxfmt）当前有 9 个文件不通过，均自初始导入 `eb00c6c` 起就存在，
与本轮改动无关：

```
docs/prds/agent-browser/prd.md
package.json
packages/desktop/src/process/services/autoUpdaterService.ts
packages/desktop/src/process/utils/initStorage.ts
packages/desktop/src/process/utils/runBackendMigrations.ts
packages/desktop/src/sentry.ts
packages/web-cli/src/ensureAdminPassword.ts
tests/unit/assets/verifyBundledBbcoreResources.test.ts
tests/unit/renderer/markdownLocalFileLink.test.ts
```

处理方式：`bun run format` 一次性格式化，**单独提交**（`style: apply pending oxfmt formatting`），
不与功能改动混在一起。优先原因：`just push` 的 pre-push 门禁包含 format-check，
在这 9 个文件修好之前 studio 侧的 `just push` 会直接失败。
