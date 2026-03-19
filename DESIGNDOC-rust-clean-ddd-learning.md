# Rust + Clean Architecture + DDD 実践学習プログラム 設計書

## 1. 概要

バックエンド開発経験者（Rails / Go / Python）を対象に、7日間でRustの基礎と実践力を習得し、Clean Architecture + DDD（Domain-Driven Design）を組み合わせた設計力を身につける実践型学習プログラム。

成果物は、axum + SQLite で構築された「タスク管理 REST API」であり、Clean Architecture 4層構成 + DDDパターンを適用したコードベースが完成する。

**到達基準（Go/No-Go判断に使用）：**

- axum + SQLite を使った REST API を Clean Architecture 構成でゼロから実装できる
- Rust の所有権・借用・ライフタイムのコンパイルエラーを自力で解消できる
- `Result<T, E>` と `?` 演算子を使ったエラーハンドリングを設計として組み込める
- DDD の ValueObject / Entity をRustの構造体とトレイトで表現できる
- ドメインルールを1箇所変更した場合に、影響範囲をレイヤー単位で予測できる

---

## 2. 背景・目的

### 背景

- Rustは Linux Kernel（6.1以降）、AWS Firecracker、Cloudflare Workers 等で大規模採用が進んでいるが、日本語の実践的学習リソースが不足している
- 既存のRust学習リソース（The Rust Programming Language 等）は言語仕様の解説に特化しており、「実務で使えるAPIサーバをどう書くか」の情報が欠落している
- 「Clean Architecture + DDD + Rust」を統合して解説した日本語コンテンツはほぼ存在しない
- バックエンド経験者は「ゼロから学ぶ」ではなく「既存知識を転用しながら習得する」コンテンツを求めている

### 目的

1. バックエンド経験者が Rust の所有権モデルを**コードを書きながら**理解する
2. Clean Architecture の依存性逆転を Rust のクレート分割で構造的に強制する方法を習得する
3. DDD のドメインモデルを Rust の型システム（NewType パターン・列挙型）で表現する設計力を獲得する
4. 学習成果物が実務プロジェクトのスターターテンプレートとして転用可能な品質であること

---

## 3. 想定ユーザーと利用シナリオ

### ターゲットユーザー

| 属性 | 詳細 |
|---|---|
| 経験年数 | バックエンドエンジニア 3〜8年 |
| 使用言語 | Rails / Go / Python / Java / Kotlin のいずれかで実務経験あり |
| Rust経験 | なし、または The Book を途中まで読んだ程度 |
| 設計知識 | DDD / Clean Architecture の書籍を読んだことがあるが、コードへの落とし込みで詰まった経験がある |
| 学習時間 | 1日6時間以上を7日間確保できる（合計42時間以上） |
| 動機 | 社内のRust採用検討、個人プロジェクトでの使用、キャリアの差別化 |

### 前提スキル（必須）

- HTTP と REST API の概念（ステータスコード、リクエスト/レスポンス構造）
- RDBMS の基本操作（SQL、テーブル設計、マイグレーションの概念）
- Git の基本操作（clone, commit, branch）
- ターミナル操作（コマンド実行、環境変数設定）

### 前提スキル（推奨）

- 非同期処理の概念（async/await を別言語で使ったことがある）
- 静的型付け言語（Go / Java / TypeScript）での型システムの扱い

### 利用シナリオ

1. **転職準備**: Rust エンジニアポジションへの応募に向け、「自分が書いたコード」を根拠として提示できるレベルに到達する
2. **社内提案**: 社内の新規プロジェクトで Rust 採用を提案する際に、プロトタイプとして動作するコードベースを作成する
3. **スキル拡張**: 現職（Rails / Go）のプロジェクトに Clean Architecture / DDD の設計パターンを適用するための設計力を養う

---

## 4. スコープ定義（In / Out / 今回やらない理由）

### In Scope（今回やること）

**Rust言語基礎**
- 所有権・借用・ライフタイムの基本操作（構造体定義・メソッド実装に必要な範囲）
- `Result<T, E>` / `Option<T>` のエラーハンドリングパターン
- トレイト定義と実装（Repository パターンの interface として使用）
- `async/await` の基本（axum ハンドラで必要な最小限）
- `derive` マクロの使用（`Debug`, `Clone`, `Serialize`, `Deserialize`）

**Clean Architecture（4層構成）**
- Cargo workspace による crate 分割（各レイヤーを独立 crate にする）
- 依存方向の強制: 外側から内側への依存のみ許可
- 依存性逆転: domain 層に定義した trait を infrastructure 層が実装

**DDD パターン（限定スコープ）**
- Entity: ID を持つドメインオブジェクト
- Value Object: 不変・等値比較可能な型（NewType パターン + バリデーション）
- Repository trait: ドメイン層に定義、インフラ層で実装
- Domain Error: `thiserror` による型安全なエラー定義

**技術スタック**
- axum 0.8.x（Web フレームワーク）
- tokio（非同期ランタイム）
- SQLx（DB アクセス、SQLite 使用）
- thiserror（ドメイン / インフラ層のエラー定義）
- anyhow（アプリケーション層のエラー集約）
- serde / serde_json（シリアライズ / デシリアライズ）
- uuid（ID 生成）

**ドメイン: タスク管理**
- Task Entity: id, title, status, created_at
- Value Object: TaskId, TaskTitle, TaskStatus（enum: Todo / InProgress / Done）
- CRUD 操作: Create / Read / List / Update（ステータス変更）/ Delete

**テスト**
- ドメイン層のユニットテスト
- モックリポジトリを使ったユースケーステスト
- SQLite を使った統合テスト（`sqlx::test`）

### Out of Scope（今回やらないこと）

| 除外項目 | 除外理由 |
|---|---|
| PostgreSQL | SQLite で同一の学習効果が得られる。Docker セットアップの時間コスト（2-4時間）が学習目標と無関係 |
| 認証・JWT・OAuth | セキュリティ実装は独立したトピックであり、別の1週間が必要 |
| Aggregate パターンの完全実装 | 複数 Entity の整合性管理は DDD 上級トピック。Entity + ValueObject で基礎を固めた後に取り組むべき |
| Domain Event / Event Sourcing | 基礎習得後のフェーズ2以降のトピック |
| CQRS | Read/Write Model の分離は基本アーキテクチャ習得後の拡張 |
| UnitOfWork パターン | `sqlx` のトランザクション管理で代替可能。抽象化の追加は複雑性を増加させる |
| gRPC / WebSocket | REST に限定し axum の学習コストを最小化する |
| Kubernetes / Docker Compose / CI/CD | インフラ構成管理は別の学習領域 |
| フロントエンド / OpenAPI 仕様 | `curl` / `httpie` でエンドポイント検証を代替 |
| Prometheus / メトリクス公開 | 運用監視は学習スコープ外 |
| ライフタイム注釈の深い理解 | `'static` と `Arc<T>` で回避できる設計に限定する |

---

## 5. 機能仕様（論理仕様）

### 7日間ロードマップ

#### Day 1: Rust 環境構築 + 所有権・借用の基礎

- **学習テーマ**: 所有権モデルの理解
- **理解すべき概念**: 所有権の移動（move）、借用（&T / &mut T）、ライフタイムの基本、`String` vs `&str`、`Option<T>`、`Result<T, E>`、`match` 式
- **実装タスク**: rustup / cargo セットアップ → 所有権の動作確認コードを自力で書く → Cargo workspace の初期構成作成
- **完了条件**:
  - `cargo build --workspace` が成功する
  - `cargo test --workspace` が全パスする
  - 所有権クイズ3問を全問正解する（「この変数の所有者は誰か」「この借用は有効か」「このコードはなぜコンパイルエラーになるか」）

#### Day 2: ドメイン層の設計と実装

- **学習テーマ**: NewType パターンとドメインモデリング
- **理解すべき概念**: struct によるドメインモデル表現、enum によるステータス管理、`TryFrom` トレイトによるバリデーション、`thiserror` によるエラー型定義、`#[derive]` マクロの活用
- **実装タスク**: `domain` crate 作成 → Task Entity / TaskId / TaskTitle / TaskStatus の実装 → DomainError 定義 → ユニットテスト作成
- **完了条件**:
  - `cargo test -p domain` が全パスする
  - `cargo tree -p domain` に sqlx / axum が含まれない（外部依存ゼロ）
  - 不正な TaskTitle（空文字列、101文字以上）を渡した場合に DomainError が返ることをテストで確認済み

#### Day 3: ユースケース層の実装

- **学習テーマ**: Repository trait と依存性逆転
- **理解すべき概念**: trait の定義と実装の分離、`async trait` と `#[async_trait]` マクロ、`Send + Sync` 境界、モック（`mockall` crate）を使ったテスト
- **実装タスク**: `application` crate 作成 → `TaskRepository` trait 定義 → `CreateTask` / `GetTask` / `ListTasks` / `UpdateTaskStatus` / `DeleteTask` ユースケース実装 → Input/Output DTO 定義 → MockRepository を使ったテスト
- **完了条件**:
  - `cargo test -p application` が全パスする（モック使用）
  - `TaskRepository` trait が `Send + Sync` を要求している
  - `cargo tree -p application` に sqlx / axum が含まれない

#### Day 4: インフラ層の実装（SQLite + SQLx）

- **学習テーマ**: trait の具体実装とDB接続
- **理解すべき概念**: `sqlx` の基本（接続プール、クエリ実行、マッピング）、マイグレーション管理、`impl TaskRepository for SqliteTaskRepository`、エラー型の変換（`From<sqlx::Error> for InfraError`）
- **実装タスク**: `infrastructure` crate 作成 → SQLite マイグレーション作成 → `SqliteTaskRepository` 実装 → `sqlx::test` を使った統合テスト
- **完了条件**:
  - `cargo test -p infrastructure` が全パスする（`sqlx::test` 使用）
  - マイグレーションが冪等に実行できる（2回実行してもエラーにならない）
  - domain 層のエラーに正しく変換されている

#### Day 5: API層の実装（axum）

- **学習テーマ**: axum によるHTTPハンドラとDI配線
- **理解すべき概念**: `axum::Router` のルーティング、`axum::extract::State` による依存注入、`Arc<dyn Trait + Send + Sync>` による動的ディスパッチ、`IntoResponse` トレイトの実装、JSON リクエスト / レスポンスの DTO 定義
- **実装タスク**: `presentation` crate 作成 → ルーティング定義 → ハンドラ関数実装（5エンドポイント）→ AppState 構築 → `main.rs` での起動配線
- **完了条件**:
  - `curl -X POST http://localhost:3000/tasks -H "Content-Type: application/json" -d '{"title":"テスト"}' ` が 201 を返す
  - 不正リクエスト（title なし）に対して 400 が返る
  - 全5エンドポイントが動作確認済み

#### Day 6: エラーハンドリング統一 + テスト強化

- **学習テーマ**: レイヤー横断のエラー設計とテスト戦略
- **理解すべき概念**: エラー型の変換チェーン（`InfraError → DomainError → AppError → HTTP Response`）、統一エラーレスポンス形式、`cargo clippy` / `cargo fmt` によるコード品質管理
- **実装タスク**: 統一エラー型（`AppError`）の実装 → HTTP ステータスコードへのマッピング → E2E テスト追加 → `cargo clippy -- -D warnings` 通過
- **完了条件**:
  - 全 HTTP エラーレスポンスが統一 JSON フォーマット（`{"error": "...", "code": "..."}`）を返す
  - `cargo clippy --workspace -- -D warnings` が警告ゼロ
  - 異常系テスト（存在しない Task の取得、無効なステータス遷移）がパスする

#### Day 7: リファクタリング + 設計理解の確認

- **学習テーマ**: アーキテクチャの俯瞰と自走力の確認
- **理解すべき概念**: レイヤー間の依存方向の視覚化、変更影響範囲の予測、`cargo test --workspace` による全体テスト
- **実装タスク**: ドメインルールの変更実験（TaskTitle の文字数制限を変更し影響範囲を観察）→ 新しい ValueObject の追加（自力）→ アーキテクチャ図の作成
- **完了条件**:
  - `cargo test --workspace` が全パスする
  - `cargo clippy --workspace -- -D warnings` が警告ゼロ
  - 「なぜ domain crate は sqlx に依存しないのか」を依存性逆転の原則で説明できる
  - アーキテクチャ図（4層 + 依存方向の矢印付き）を再現できる

### ドメインモデル仕様

**Task Entity**
- 識別子: `TaskId`（UUID、外部から指定不可、生成時に自動付与）
- タイトル: `TaskTitle`（1文字以上100文字以下、空白のみは不可）
- ステータス: `TaskStatus`（Todo → InProgress → Done の状態遷移）
  - 許可される遷移: Todo → InProgress、InProgress → Done、InProgress → Todo
  - 禁止される遷移: Todo → Done（直接完了は不可）、Done → 任意（完了後は不変）
- 作成日時: `DateTime<Utc>`（生成時に自動付与）

**ドメインルール**
- タスクの作成時、ステータスは必ず `Todo` で初期化される
- ステータス遷移のバリデーションは Entity のメソッド内で行い、違反時は `DomainError::InvalidStatusTransition` を返す
- TaskTitle のバリデーションは Value Object の生成時（`TryFrom<String>`）に行い、違反時は `DomainError::InvalidTitle` を返す

---

## 6. API 観点の設計要点

### エンドポイント構成

5つの REST エンドポイントを提供する：

| メソッド | パス | 操作 | 成功時ステータス |
|---|---|---|---|
| POST | /tasks | タスク作成 | 201 Created |
| GET | /tasks | タスク一覧取得 | 200 OK |
| GET | /tasks/:id | タスク単体取得 | 200 OK |
| PATCH | /tasks/:id | ステータス更新 | 200 OK |
| DELETE | /tasks/:id | タスク削除 | 204 No Content |

### エラーレスポンス方針

- 全エラーレスポンスは統一 JSON フォーマットで返す
- HTTP ステータスコードはドメインエラーの種別に応じてマッピングする
  - `DomainError::NotFound` → 404
  - `DomainError::InvalidTitle` → 400
  - `DomainError::InvalidStatusTransition` → 422
  - インフラエラー（DB接続障害等）→ 500（内部エラー詳細はレスポンスに含めない）

### 依存注入方針

- `Arc<dyn TaskRepository + Send + Sync>` を `axum::extract::State` 経由で注入する（動的ディスパッチ）
- `AppState` 構造体に全依存を集約し、`Clone` を derive する
- ユースケース層を直接 handler から呼び出す（ユースケースが1引数なら State に含めず引数に Repository を渡す形でもよい）

---

## 7. データ観点の設計要点

### データストア選定

- **SQLite** を採用する
- 採用理由: Docker / 外部プロセス不要、`sqlx` の `sqlx::test` によるトランザクション分離テストが容易、学習に集中できる

### データアクセスパターン

- SQLx のランタイムクエリ（`sqlx::query()` / `sqlx::query_as()`）を使用する
- `sqlx::query!` マクロ（コンパイル時チェック）は使用しない（`DATABASE_URL` の事前設定が学習のハードルとなるため）
- マイグレーションは `sqlx migrate` コマンドで管理し、アプリ起動時に `sqlx::migrate!()` マクロで自動実行する

### ドメインオブジェクトとDBレコードの変換

- infrastructure 層に DB レコード用の行型（Row 構造体）を定義する
- Row 構造体 → Entity への変換は `From<Row> for Entity` で実装する
- Entity → Row への変換は Repository 実装内で行う
- domain 層は `sqlx` に一切依存しない

---

## 8. UI / UX 観点の設計要点

### 学習体験設計

**段階的スキャフォールド**

各 Day に対して、詰まった際の救済レベルを設計する：

| レベル | 内容 | 解放タイミング |
|---|---|---|
| Level 0 | 完全なコード例（動作保証） | 初回挑戦前に参照可能 |
| Level 1 | シグネチャとコメントのみ（実装は空） | 20分経過後 |
| Level 2 | 実装の50%を穴埋め形式で提供 | 40分経過後 |
| Level 3 | 正解コード全体 + 「なぜ動くか」の記述要求 | 60分経過後 |

**コンパイラエラー別ガイド**

頻出するコンパイラエラーに対して、エラーコード別の対処ガイドを事前に用意する：

- `E0382`（use of moved value）→ 所有権フローチャートで確認
- `E0277`（trait bound not satisfied）→ `Send + Sync` 境界チェックリスト
- `E0038`（cannot be made into object）→ `dyn Trait` と `impl Trait` の使い分けガイド
- `E0432`（unresolved import）→ Cargo.toml の依存関係確認手順

**日次チェックポイント**

各 Day 終了時に Go/No-Go 判定を行い、失敗した場合は翌日に進まずリカバリを優先する：

- `cargo build --workspace` / `cargo test --workspace` の成功
- `cargo tree` によるレイヤー依存方向の検証
- 理解度確認（特定の設計判断の理由を説明できるか）

### 学習者の操作環境

- エディタ: VS Code + rust-analyzer 拡張（推奨）
- ターミナル: `cargo watch -x test` による自動テスト実行
- API テスト: `curl` または `httpie` による手動確認

---

## 9. 非機能要件・制約

### 技術的制約

| 制約 | 内容 | 対処方針 |
|---|---|---|
| async trait + dyn Trait 非互換 | Rust の stable では `dyn Trait` に async メソッドを含められない | `async-trait` クレートを使用し `#[async_trait]` マクロを適用 |
| `Send + Sync` 境界 | tokio マルチスレッドランタイムでは `Future` が `Send` を満たす必要がある | Repository trait に `: Send + Sync` を明示 |
| `'static` 制約 | axum の `State<T>` は `Clone + Send + Sync + 'static` を要求 | `Arc<T>` で所有権を共有し、ライフタイム注釈を回避 |
| SQLx の型制約 | `sqlx::FromRow` はフラット構造のみサポート | infrastructure 層に Row 構造体を分離定義 |

### 学習制約

| 制約 | 内容 |
|---|---|
| 学習時間 | 1日6時間 × 7日 = 42時間 |
| 対象OS | macOS / Linux / Windows（WSL2） |
| ネットワーク | crate のダウンロードに必要（初回ビルド時） |
| ディスク | Rust toolchain + 依存 crate で約 2-3GB |

### コード品質基準

- `cargo clippy --workspace -- -D warnings` が警告ゼロ
- `cargo fmt --check` がフォーマット差分ゼロ
- domain crate の外部依存: `uuid`, `chrono`, `thiserror`, `serde` のみ許可
- domain crate が infrastructure / presentation に依存しないこと（`cargo tree` で検証）

---

## 10. 影響範囲

### ワークスペースへの影響

本プログラムの成果物は以下のファイル群として生成される：

```
workspace/
├── Cargo.toml              (workspace 定義)
├── Cargo.lock
├── domain/                  (ドメイン層 crate)
│   ├── Cargo.toml
│   └── src/
├── application/             (ユースケース層 crate)
│   ├── Cargo.toml
│   └── src/
├── infrastructure/          (インフラ層 crate)
│   ├── Cargo.toml
│   └── src/
├── presentation/            (API層 crate)
│   ├── Cargo.toml
│   └── src/
└── migrations/              (SQLite マイグレーション)
```

### 依存方向の制約マップ

```
presentation ──→ application ──→ domain
      │                             ↑
      └──→ infrastructure ──────────┘
```

- `domain`: 他のどの crate にも依存しない（最内層）
- `application`: `domain` にのみ依存
- `infrastructure`: `domain` にのみ依存（application には依存しない）
- `presentation`: `application`, `infrastructure`, `domain` に依存（DI配線のため）

### 既存システムへの影響

- なし。新規プロジェクトとして空のワークスペースに構築する
- 既存コードの変更・破壊は発生しない

---

## 11. リスクと未決事項

### リスク

| リスク | 発生確率 | 影響度 | 対策 |
|---|---|---|---|
| Day 1 の所有権理解に8時間以上かかり、後続全日程が遅延する | 高（30%） | 高 | Day 1 のスコープを所有権の「読み書き最小限」に絞り、残りを Day 2-3 に分散させるバッファ設計 |
| Rust + DDD + Clean Architecture の3つの同時学習で、原因切り分けができず学習停止 | 中（20%） | 高 | Day 1-2 は Rust のみ、Day 3 以降で設計を導入する段階的構成。詰まった場合の原因切り分けフローチャートを提供 |
| `async trait` + `dyn Trait` のコンパイルエラー解消に半日以上消費 | 中（25%） | 中 | `async-trait` クレートの使用を前提とし、コンパイルエラーの解決パターンを事前にカタログ化 |
| SQLx のマイグレーション・接続設定で環境差異により詰まる | 中（20%） | 中 | `sqlx::query()` ランタイムクエリを使用し、`query!` マクロ（コンパイル時 DB 接続要求）を回避 |
| 「実務レベル」の期待値と実際の到達点のギャップ | 低（15%） | 高 | 到達基準を具体的行動目標として明示（本設計書 §1 に記載済み） |

### 未決事項

| 項目 | 状態 | 決定期限 | 判断基準 |
|---|---|---|---|
| `mockall` vs 手動スタブ実装 | 未決定 | Day 3 開始前 | `mockall` の `#[automock]` + `async-trait` の組み合わせでマクロエラーが出た場合は手動スタブに切り替え |
| serde の domain 層配置 | 未決定 | Day 2 開始前 | `serde::Serialize/Deserialize` を domain 層に置くか、presentation 層の DTO に限定するか。純粋な DDD 原則では domain 層に置かないが、学習コスト削減のために例外とするかを判断 |
| テストカバレッジ目標値 | 未決定 | Day 6 開始前 | domain 層 80%以上、application 層 70%以上を仮基準とするが、7日間で到達可能かを Day 5 終了時点で評価 |

---

## 12. 将来拡張の余地

### Phase 2（1週間目以降に取り組む候補）

| 拡張項目 | 概要 | 前提 |
|---|---|---|
| PostgreSQL 対応 | SQLite → PostgreSQL への切り替え。Docker Compose による環境構築を含む | Phase 1 の SQLite 実装が完了していること |
| 認証・認可 | JWT ベースの認証。`axum::middleware` による認可チェック | Phase 1 の API 層が安定していること |
| Aggregate パターン | 複数 Entity を束ねる Aggregate Root の実装。トランザクション整合性の管理 | Phase 1 の Entity / ValueObject パターンが理解できていること |
| Domain Event | ドメインイベントの発行と購読。非同期メッセージングの基礎 | Aggregate パターンの理解が前提 |
| CQRS | Read Model と Write Model の分離。クエリ専用のデータストア設計 | Phase 1 の Repository パターンが理解できていること |
| CI/CD パイプライン | GitHub Actions による自動テスト・ビルド・デプロイ | Phase 1 の全テストがパスしていること |
| Prometheus メトリクス | `axum-prometheus` による監視メトリクス公開 | 本番運用を検討するフェーズ |

### アーキテクチャの拡張性

- Cargo workspace 構成により、新規ドメイン（例: ユーザー管理、通知）を独立 crate として追加可能
- Repository trait を domain 層に定義しているため、SQLite → PostgreSQL → DynamoDB 等のストレージ切り替えが infrastructure 層の変更のみで完結する
- axum の `Router::merge` / `Router::nest` により、新規エンドポイント群を既存ルーターに合成できる

---

## スコープ削減オプション（時間超過時の対応方針）

時間超過が発生した場合の段階的なスコープ削減ルール：

**削減レベル 1**（Day 6 終了時点で2時間以上オーバー）:
- 統合テストを削減し、curl による手動確認に置換
- エンドポイント数を5から3に削減（Create / Read / Delete のみ）

**削減レベル 2**（Day 5 終了時点で1日以上の遅延）:
- Value Object を削除し、プリミティブ型（`String`, `i64`）で代替
- Cargo workspace を廃止し、単一 crate で全レイヤーを module として表現

**削減レベル 3**（Day 4 終了時点で2日以上の遅延）:
- Clean Architecture / DDD を放棄し、axum + sqlx の直接実装に切り替え
- 7日間のゴールを「Rust で CRUD API が動作する」に変更

削減レベル 1 の適用は学習の本質（DDD + Clean Architecture の構造理解）を損なわない。
削減レベル 2 以降の適用は「アーキテクチャ学習」から「Rust チュートリアル」への変質を意味する。
