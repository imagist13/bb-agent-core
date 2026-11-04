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
- 所有改名遵循 **双读 + 迁移**：新写入用新标识，读取同时兼容旧值，
  数据库提供一次性迁移，不破坏历史会话、旧协议标记和旧扩展。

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

| 现状 | 目标 | 兼容 |
|---|---|---|
| `AgentType::Aionrs`，`serde_name()="aionrs"`，显示名 `"bbdev"`（`crates/bb-common/src/enums.rs:14,40,53`） | `AgentType::Bbrs`，`serde_name()="bbrs"`，显示名保持 `"bbdev"` | `#[serde(alias="aionrs")]`；三处 `parse_agent_type` 同时接受旧值 |
| `AIONRS_RUNTIME_BACKEND="aionrs"`（`crates/bb-common/src/constants.rs:63`） | `BBRS_RUNTIME_BACKEND="bbrs"` | 比较逻辑接受旧值 |
| 协议标记值 `[[AION_FILES]]` 等（`constants.rs:4-18`） | `[[BB_FILES]]`、`[[BB_SESSIONS]]`、`[[/BB_SESSIONS]]`、`[[BB_SESSION_MESSAGE]]`、`[[/BB_SESSION_MESSAGE]]` | 常量名已为 `BB_*`；解析双读旧值，新写入用新值 |
| `native_skills_dirs()` → `.aionrs/skills`（`enums.rs:100`） | `.bbrs/skills` | 同时读取 `.aionrs/skills` |
| 会话目录 `aionrs-sessions`（`crates/bb-ai-agent/src/factory/aionrs.rs:176`） | `bbrs-sessions` | 旧目录继续可读 |
| `feedback.runtime.aionrs_error`（`manager/aionrs/agent.rs:461,471`） | `feedback.runtime.bbrs_error` | 若前端消费则双认 |
| `AIONRS_MODE_OPTION_ID`（`agent.rs:621-644`） | `BBRS_MODE_OPTION_ID` | 值 `"mode"` 不变 |
| `.aionrs.toml` 测试夹具（`agent_test.rs:70,99`） | `.bbrs.toml` | 读取优先级：新 > 旧 |
| DB 种子/迁移 `agent_type='aionrs'`、`'Aion CLI'`、`aion.svg`（`bb-db/migrations/001、015、016、038`） | `agent_type='bbrs'`、新显示名/logo | 新增迁移 NNN 更新存量行；有 CHECK 约束则重建表 |
| `parse_agent_type`（`bb-ai-agent/src/registry.rs:1188`、`bb-channel/src/message_service.rs:392`、`bb-conversation/src/service.rs:212`） | 优先匹配 `bbrs` | 回退匹配 `aionrs` |
| `bb-mcp/src/adapters/aionrs.rs`：`CLI_NAME="aionrs"`、`McpSource::Aionrs` | `bbrs` / `McpSource::Bbrs` | PATH 兜底识别旧 CLI 名 |
| `bb-system/src/version.rs` `DEFAULT_REPO="iOfficeAI/AionUi"` | `imagist13/bb-studio` | 更新检查指向自己的发布仓库 |

**明确保留**：`IdentityMode::AionPro` / `"aionpro"`（独立的身份/授权模式，不是引擎）、
`LICENSE`、上游归属说明、bbrs 内刻意保留的 `client_id="aionrs"`（Claude.ai 服务端校验）。

### 3.3 bb-studio：agent 标识与协议

| 位置 | 目标 | 兼容 |
|---|---|---|
| `assistantTypes.ts`、`detectedAgent.ts`、`agentTypes.ts`、`agentTypeSupportPolicy.ts`、`ipcBridge.ts`、`apiModelMapper.ts`、`storage.ts`、`availability.ts` | `'aionrs'` → `'bbrs'` | 读取兼容旧值 |
| `process/services/database/migrations.ts` | 新增迁移：`CHECK(type IN (..., 'bbrs'))` 并重写存量 `'aionrs'` | 表重建 |
| `renderer/pages/conversation/platforms/aionrs/` 及 `Aionrs*` 组件/hooks | `platforms/bbrs/`、`Bbrs*` | 同步引用与测试 |
| `common/config/constants.ts:57-68` 协议标记值 | `[[BB_*]]` | 解析双读旧值 |
| `AION_CLI_PATH`、`~/.bb/bin/aion-<platform>-<arch>`、PATH 中的 `aion` | `BBRS_CLI_PATH`、`bbrs-<platform>-<arch>`、`bbrs` | 旧变量/旧文件名兜底 |
| `tests/e2e/features/conversations/aionrs/*`、`helpers/chatAionrs.ts` | `bbrs` 命名 | 旧夹具兼容 |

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
| 扩展消息 `aion:init` / `aion:get-locale`，清单 `aion-extension.json`、schema | `bb:*`、`bb-extension.json`、`bb-extension-v1.json`，双读旧名 |

保留：第三方 API 名（Anthropic/Claude）、上游历史链接、LICENSE。

## 4. 执行顺序

1. **Phase 0**：本文件，单独提交；
2. **Phase 1**：依赖上游与构建脚本切换（只改依赖声明、import 名、tracing target，不改行为）；
3. **Phase 2**：后端持久化/协议标识双读 + DB 迁移；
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
| 兼容回归 | 旧 `agent_type='aionrs'` 行、旧 `[[AION_*]]` 文本、旧 `.aionrs.toml`/会话目录、旧扩展清单 |
| 门禁 | `grep` 检查两仓库，白名单外不得出现 `aionui|aion-|AionUi|aionrs` |

## 6. 风险

- `workspace-hack` 作为外部 git 依赖可能增大构建面；异常时先用本地 patch 验证，
  再评估是否从 bbrs 对外 crate 中移除该依赖（改动 bbrs 需单独立项）。
- bbrs 包版本 0.2.11 与 tag v0.1.0 不一致：依赖以 tag 锁定；统一版本时一并更新。
- 双读路径漏改会表现为历史会话/旧扩展失效，用兼容性测试兜底。
- DB 迁移不可逆：迁移前备份测试库/用户库；studio 侧遵循其迁移与备份机制。
- 协议标记与扩展清单是跨仓契约，后端与前端必须同批发布。
- 每个 Phase 独立提交，便于整段回滚。

## 7. 进度

- [ ] Phase 0 总文档提交
- [ ] Phase 1 后端依赖切换 + 构建脚本
- [ ] Phase 2 后端标识双读 + 迁移
- [ ] Phase 3 前端标识与协议
- [ ] Phase 4 前端品牌清理
- [ ] Phase 5 端到端验收
