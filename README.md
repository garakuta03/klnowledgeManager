# ナレッジ管理システム (Knowledge Manager)

PDFやWebクリップなど様々なリソースを暗号化保存し、LLMで検索・整理する統合ナレッジベースアプリケーションです。

## 特徴

- 📚 **多様なリソース管理**: PDF、Webクリップ、Twitterなど一元管理
- 🔍 **強力な検索**: タグ、全文検索（SQLite FTS5）、LLMチャット検索
- 🔐 **セキュア**: AES-256-GCMによる暗号化保存
- 🤖 **LLM連携**: 自動タグ付け、Markdown変換、文書分析
- 📊 **拡張性**: PostgreSQLへの移行も可能な設計

## 技術スタック

### フロントエンド
- Vue 3 + TypeScript (Composition API)
- Vite
- Tailwind CSS
- Tauri 2.x

### バックエンド (Rust)
- Tauri 2.x
- rusqlite (SQLite + FTS5)
- aes-gcm (AES-256-GCM暗号化)
- pdf-extract (PDFテキスト抽出)
- reqwest (HTTP通信)

### LLM連携
- OpenAI互換API対応
- LM Studio (ローカル・無料)
- Ollama (ローカル・無料)
- Claude API (クラウド・有料)
- OpenAI (クラウド・有料)

## プロジェクト構造

```
knowledge-manager/
├── src/                          # フロントエンド (Vue 3)
│   ├── components/               # Vueコンポーネント
│   │   ├── UploadZone.vue
│   │   ├── ResourceList.vue
│   │   └── ResourceViewer.vue
│   ├── composables/              # Vue Composables
│   │   ├── useTauri.ts
│   │   └── useResources.ts
│   ├── types/                    # TypeScript型定義
│   └── App.vue
│
├── src-tauri/                    # バックエンド (Rust)
│   └── src/
│       ├── models.rs             # データモデル
│       ├── repository/           # DB抽象化レイヤー
│       │   ├── mod.rs
│       │   └── sqlite.rs
│       ├── crypto.rs             # 暗号化/復号化
│       ├── parsers/              # リソースパーサー
│       │   ├── mod.rs
│       │   └── pdf.rs
│       ├── llm.rs                # LLM API連携
│       ├── markdown.rs           # Markdown変換
│       └── lib.rs                # Tauriコマンド
```

## セットアップ

### 前提条件

- Node.js (v18以上)
- Rust (最新安定版)
- npm または yarn

### インストール

```bash
# 依存関係のインストール
npm install

# 開発サーバー起動
npm run tauri dev

# ビルド
npm run tauri build
```

## 実装済み機能 (Phase 1-4)

### ✅ Phase 1: プロジェクトセットアップ
- Tauri + Vue 3 + TypeScriptプロジェクト
- 依存関係インストール
- Tailwind CSS設定

### ✅ Phase 2: データベース実装
- SQLiteリポジトリ（FTS5全文検索対応）
- AES-256-GCM暗号化
- PDFパーサー
- LLM連携
- Markdown変換

### ✅ Phase 3: Tauriコマンド実装
- PDFアップロード・暗号化保存
- リソース取得・一覧・削除
- 全文検索
- タグ管理
- LLMプロバイダー設定

### ✅ Phase 4: フロントエンド実装
- PDFアップロード（ドラッグ&ドロップ対応）
- リソース一覧表示
- リソース内容表示
- Markdown/テキスト表示切り替え
- タグ表示

## 主な機能

### PDFアップロード
- ドラッグ&ドロップでPDFをアップロード
- 自動的にテキスト抽出
- AES-256-GCMで暗号化保存

### 全文検索
- SQLite FTS5による高速全文検索
- タイトル、タグ、本文から検索

### LLM連携
- 自動タグ付け
- 文書タイプ分析（領収書、契約書など）
- Markdown変換

### セキュリティ
- ローカルストレージのみ使用
- AES-256-GCMによる暗号化
- 復号化はアプリ内でのみ実行

## 使用方法

1. **PDFアップロード**: ドラッグ&ドロップまたはクリックでPDFを選択
2. **リソース表示**: 左サイドバーからリソースを選択
3. **検索**: 検索バーからキーワード検索
4. **削除**: リソース右側のゴミ箱アイコンで削除

## LLMプロバイダー設定

アプリ内でLLMプロバイダーを設定できます：

- **LM Studio**: `http://localhost:1234/v1`
- **Ollama**: `http://localhost:11434/v1`
- **Claude API**: APIキーが必要
- **OpenAI**: APIキーが必要

## 今後の予定

- 🔄 検索UIの強化
- 🔄 LLMチャット検索
- 🔄 Webクリップ対応
- 🔄 Twitter連携
- 🔄 PostgreSQL対応

## ライセンス

MIT

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Vue - Official](https://marketplace.visualstudio.com/items?itemName=Vue.volar) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
