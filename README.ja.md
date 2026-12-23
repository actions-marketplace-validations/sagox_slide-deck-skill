[English](README.md) | [简体中文](README.zh-CN.md) | 日本語 · [![skills.sh](https://img.shields.io/badge/skills.sh-slide--deck--skill-blue)](https://skills.sh/sagox/slide-deck-skill/slide-deck-skill) [![CI](https://github.com/sagox/slide-deck-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sagox/slide-deck-skill/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

# slide-deck-skill

[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-sagox-slide-deck-skill-a4a2ec17/badge.svg)](https://www.tensorblock.co/mcp/servers/github-sagox-slide-deck-skill-a4a2ec17)

**566 KB・外部依存ゼロの純 Rust Agent Skill / CLI / オフライン MCP サーバー / WASM スタジオ：Markdown から 12 テーマ対応の単一ファイル HTML/PDF スライドと 16:9 SVG プレビューを 3.09 ms で生成。**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/hero-light.svg" />
  <img alt="slide-deck-skill hero banner" src="docs/hero-dark.svg" width="100%" />
</picture>

```bash
# Agent Skill（Claude Code / Codex / Cursor / OpenCode / Antigravity 対応）
npx skills add sagox/slide-deck-skill
```

[オンライン Rust-WASM スタジオ](https://sagox.github.io/slide-deck-skill/) · [Agent Skill](skills/slide-deck-skill/SKILL.md) · [ベンチマーク](bench/run_bench.sh)

## 主な機能

1. **単一ファイル・オフライン HTML5 スライド**：外部 CDN やフォント通信ゼロ。`S` でスピーカーノート、`G` でグリッド一覧、`T` で 12 テーマ切替、`P` で 16:9 PDF 印刷に対応。
2. **8 項目の自動品質監査（0–100 点）**：テキスト過多（wall-of-text）や箇条書き過剰、ノート不足、ローカルリンク切れを 2.77 ms で検出。
3. **実測ベンチマーク**：HTML ビルド **3.09 ms**（Python CLI 比 **11.74 倍**高速）、SVG プレビュー **2.73–2.78 ms**。

## インストール

```bash
npx skills add sagox/slide-deck-skill
brew install sagox/tap/slide-deck-skill
curl -fsSL https://raw.githubusercontent.com/sagox/slide-deck-skill/main/install.sh | sh
```

## 制限事項・非目標

- GUI ドラッグ＆ドロップ編集や `.pptx` バイナリ出力は非対応です。Markdown を単一のソースとし、HTML5 / PDF / SVG を出力します。

## 関連ローカルファーストツール

- **[readme-visual-skill](https://github.com/sagox/readme-visual-skill)** — 外部依存ゼロの README 視覚監査・明暗対応 SVG バナー/構成図生成ツール
- **[devpad](https://github.com/sagox/devpad)** — 7.2 MB Go 単一バイナリのオフライン開発ワークベンチ（MCP / SSE / JWT / Go-WASM）
- **[thinkxray](https://github.com/sagox/thinkxray)** — `~/.claude` / `~/.codex` / `~/.gemini` のトークン浪費監査・重複読み込み防止ガード・退避ツール
- **[planpeek](https://github.com/sagox/planpeek)** — DB 接続不要の SQL マイグレーション監査・`EXPLAIN ANALYZE` フレームグラフ / Diff ツール

## ライセンス

MIT — [LICENSE](LICENSE) を参照してください。
