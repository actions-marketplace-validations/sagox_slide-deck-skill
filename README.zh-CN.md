[English](README.md) | 简体中文 | [日本語](README.ja.md) · [![skills.sh](https://img.shields.io/badge/skills.sh-slide--deck--skill-blue)](https://skills.sh/sagox/slide-deck-skill/slide-deck-skill) [![CI](https://github.com/sagox/slide-deck-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/slide-deck-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

# slide-deck-skill

[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-slide-deck-skill-a4a2ec17/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-slide-deck-skill-a4a2ec17)

**566 KB 零依赖纯 Rust Agent Skill、CLI、离线 MCP Server 与 WASM 演示文稿工作室：3.09 ms 将 Markdown 编译为单文件 12 套主题 HTML/PDF 幻灯片与 16:9 SVG 预览图。**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="slide-deck-skill hero banner" src="docs/hero-dark.svg" width="100%" />
</picture>

```bash
# Agent Skill（支持 Claude Code、Codex、Cursor、OpenCode、Antigravity）
npx skills add sagox/slide-deck-skill
```

[在线 Rust-WASM 工作室](https://sagox.github.io/slide-deck-skill/) · [Agent Skill](skills/slide-deck-skill/SKILL.md) · [基准测试脚本](bench/run_bench.sh)

## 核心特性

1. **单文件离线 HTML5 幻灯片（`< 40 KB`）**：`slide-deck-skill build deck.md --theme obsidian --out deck.html`，零外部字体与 CDN 请求，内置键盘翻页、`S` 演讲者备注、`G` 缩略图总览、`T` 实时切换 12 套主题、`P` 一键导出 16:9 PDF。
2. **8 项反文字堆砌审计（0–100 分）**：`slide-deck-skill audit deck.md --strict --min-score 80`，检测页数、平均字数、项目符号上限、图表/分栏多样性、演讲者备注覆盖率及本地断链。
3. **12 套精选离线配色**：`obsidian`、`swiss`、`editorial`、`terminal`、`blueprint`、`paper`、`bauhaus`、`slate`、`executive`、`terracotta`、`nordic`、`contrast`。
4. **实测性能（`./bench/run_bench.sh`）**：单文件构建 **3.09 ms**（比 Python CLI 快 **11.74 倍**），审计 **2.77 ms**，6 页总览 SVG **2.78 ms**，全部 **0 外部 crate 依赖**。

## 安装

```bash
npx skills add sagox/slide-deck-skill
brew install sagox/tap/slide-deck-skill
curl -fsSL https://raw.githubusercontent.com/sagox/slide-deck-skill/main/install.sh | sh
```

## 局限与非目标

- 不提供拖拽式所见即所得编辑器或 `.pptx` 二进制导出；以 Markdown 为唯一事实源，输出离线 HTML5、16:9 打印 PDF 与 SVG 预览图。
- 仅使用系统字体栈，不加载任何外部网络字体。

## 相关本地优先工具

- **[readme-visual-skill](https://github.com/sagox/readme-visual-skill)** — 零依赖 README 视觉审计与自适应深浅色 SVG 横幅/架构图生成器
- **[devpad](https://github.com/sagox/devpad)** — 7.2 MB Go 单文件离线开发工作台（MCP/SSE/Token/JWT 检测与 Go-WASM 界面）
- **[thinkxray](https://github.com/sagox/thinkxray)** — 零配置 `~/.claude` / `~/.codex` / `~/.gemini` 会话开销审计、防重复读取守卫与归档工具
- **[planpeek](https://github.com/sagox/planpeek)** — 零数据库凭据 SQL 迁移审计与 `EXPLAIN ANALYZE` 火焰图 / Diff 工具

## 开源协议

MIT — 详见 [LICENSE](LICENSE)。
