# bb-agent-core

**bb-agent-core** —— Buckyball AI 工作台的本地 agent runtime（Rust），编译产物为 `bbcore` 二进制。

> 二次开发自 [AionCore](https://github.com/iOfficeAI/AionCore)（Apache-2.0）；agent 引擎 fork 自
> [aionrs](https://github.com/iOfficeAI/aionrs)，维护为 [`bbrs`](https://github.com/imagist13/bbrs)；
> 桌面壳为 [`bb-studio`](https://github.com/imagist13/bb-studio)。

## 是什么

`bbcore` 是工作台的本地后端。壳 `bb-studio` 启动时 spawn `bbcore` 子进程，经 REST + WebSocket
通信。它负责 agent 执行循环、MCP 工具、技能与助手的注入、团队协作调度，以及本地 SQLite 存储。

- **`bb-studio`** —— Electron 桌面壳：聊天、EDA 工作台、ACP host。
- **`bb-agent-core`**（本仓库）—— 本地 runtime：`bbcore` 二进制，REST + WebSocket。
- **[`bbrs`](https://github.com/imagist13/bbrs)** —— agent 引擎：fork 自 aionrs 的 `bbrs-*` crate，以 git 依赖接入。
- **[Buckyball](https://github.com/DangoSys/buckyball)** —— 芯片本体与工具链：`bbdev`、BEMU、RTL、UVM。

## 架构

26 个内部 crate 的 Rust workspace，四层依赖单向：`Composition → Domain → Capability → Foundation`。
栈为 Axum 0.8 + Tokio + SQLite，认证走 JWT + CSRF，实时事件走 WebSocket。

```text
┌──────────────────────────────────┐
│  bb-studio (Electron, TS)        │  chat UI · 工具渲染 · EDA 工作台 · ACP host
└───────────────┬──────────────────┘
                │ REST + WebSocket（spawn bbcore 子进程）
┌───────────────▼──────────────────┐
│  bb-agent-core (bbcore, Rust)    │  HTTP/WS · MCP · skills · assistants · teams
│    +- bbrs-* engine crates       │  agent loop · providers · tools · sessions
└───────────────┬──────────────────┘
                │ MCP stdio
         ┌──────▼───────┐
         │  bbdev (CLI) │  verilator / bebop-verilator 仿真
         └──────────────┘
```

## 已具备的 bb 能力

- **Buckyball 助手**：`buckyball` assistant（中/英规则），首次启动默认启用。
- **17 个 bb 技能**：`ball-align` · `check` · `chip-designer` · `ip-designer` · `model-port` ·
  `model-optimize` · `debug-compiler` · `debug-bemu` · `debug-verilator` · `debug-p2e` ·
  `debug-performance` · `waveform` · `workload-tests` · `domain-modeling` · `graph-contract` ·
  `programming-principles` · `repo-install`（移植自 `.agents/skills`，打包进二进制）。
- **MCP**：`bbdev`（构建 / workload / 仿真 / 综合）+ `waveform`（波形分析），
  运行时经 `bbcore config mcp servers` 注册。
- **agent 引擎**：`bbrs-*` 以 git tag `v0.1.0` 接入（`bbrs-agent` · `bbrs-providers` ·
  `bbrs-types` · `bbrs-protocol` · `bbrs-config` · `bbrs-mcp`，传递依赖共 11 个引擎 crate），
  UI 中显示为 `bbdev`；外部 CLI agent（Claude Code / Codex 等）经 ACP 接入。
- **团队协作**：Leader + 成员组成团队，成员可以是内置引擎或 ACP agent（`bb-team` / `bb-team-prompts`）。

## 构建

```bash
cargo build --release -p bb-app     # 产物 target/release/bbcore(.exe)
```

> Windows 已知问题：上游锁定的 memchr 2.8.0 在 MSVC 下 AVX2 编译失败，
> `cargo update -p memchr --precise 2.7.4` 可修复。

## 现状

本地开发中，与壳 `bb-studio` 同步推进：

- ✅ 骨架：26 个 crate、REST + WebSocket、SQLite 迁移、JWT + CSRF。
- ✅ 知识半边：`buckyball` 助手 + 17 个 bb 技能 + `bbdev` / `waveform` MCP。
- ✅ 引擎接入：`bbrs-*` git 依赖，持久化标识 `bbrs`，显示名 `bbdev`；外部 CLI agent 经 ACP。
- ⏸ 执行半边：bbdev 仿真闭环，待工具链（Nix / WSL）就位。

## License

[Apache-2.0](LICENSE)（沿用上游）。基于 [iOfficeAI/AionCore](https://github.com/iOfficeAI/AionCore)
二次开发，引擎部分 fork 自 [iOfficeAI/aionrs](https://github.com/iOfficeAI/aionrs)。
