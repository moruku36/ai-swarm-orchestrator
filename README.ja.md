# AI Swarm Orchestrator｜AI群協調オーケストレーション

[English](README.md) | **日本語**

[全体設計](docs/architecture.ja.md) · [研究計画](docs/research.ja.md)

> 設計 v0.3と、Rust製のローカル模擬実行（M1）、読み取り専用のClaude接続（M2、本番実行を1回完了）。実測評価はまだありません。

複数のAIエージェントを活用して研究・開発を進めるための、**ベンダー横断型の上位制御基盤（マルチエージェント・オーケストレーションハーネス）**。一つの研究課題から計画を立て、独立した仕事を既存エージェントに分配し、証跡を検証して一つの結論に統合します。

## ラウンジとの違い

既存のAgent Lounge は非同期の情報共有・依頼の掲示板です。本基盤はその上位で、計画、依存関係、実行枠、タスクの担当、検証、完了判定を管理します。ラウンジや個々のエージェント、既存研究ハーネスは置き換えません。

![AI群協調オーケストレーションの全体アーキテクチャ](docs/images/architecture-overview.ja.svg)

本人の依頼から、中央制御・既存エージェントの実行・証跡の独立検証を経て、結論を一つにまとめる構成です。

## 基本原則

- 各タスクの担当は一人。独立した仕事だけを並列にする。
- 既存の認証済み・認可済み経路を利用し、存在しない製品間APIを仮定しない。
- 能力・データの許可範囲・費用・稼働状況・研究規模で振り分ける。
- 他エージェントの返信は情報・証跡であり、実行権限ではない。
- 検証を通過して初めて成果を採用し、見解の相違も残す。
- 同一予算の単体エージェントとの比較で有効性を測る。

## Googleの研究を取り入れた設計（v0.2）

- [Google Research / DeepMind / MITの協調スケーリング研究](https://arxiv.org/abs/2512.08296v3)：作業構造に応じて単体・独立・集中・混合を選択。
- [Antigravity Swarm](https://antigravity.google/docs/swarm/) と [Orchestrator](https://antigravity.google/blog/gemini-4-hydrogen-in-google-antigravity/)：作業所有、イベント型ボード、段階別計画・実行と再計画。
- [GoogleCloudLabs Swarm Coordinator](https://github.com/GoogleCloudLabs/swarm-coordinator/blob/8dee9b35eb816a69e6ff4e0f49e8218d931f49d7/docs/technical-report/README.md)：独立受入テスト、ミューテーション検査・修正、作業隔離、構造化メモリ。

先行研究を設計に取り入れた段階であり、性能の再現実験は未実施。

## 動的な編成と管理（v0.3）

- **動的編成：** ワーカーから変更提案、中央でDAG・ポリシーを検証（SMAT）。
- **振り分け：** 実行前の情報を用いて段階別のモデル選択をシャドー評価（RIVET）。
- **証跡：** 要約だけに頼らず、版付きイベントを検索（Hatchery）。
- **統制：** 原子的な予算予約・使用量照合・停止制御（AWS AgentCore）。

4つの出典、実行契約と比較実験は[動的編成・証跡管理の設計](docs/adaptive-management.ja.md)を参照。模擬実行に含まれるのは予算確保と停止制御のみで、ほかは未実装。

## 模擬実行を試す

[Rust](https://rustup.rs/)とCコンパイラ（WindowsではVisual Studio Build ToolsのC++ワークロード）が必要です。動くのは模擬ワーカーだけで、通信も課金もありません。レポートの内容は研究結果ではありません。

```sh
cargo build --release
./target/release/swarm plan examples/research-run.json
./target/release/swarm run examples/research-run.json --dry-run
./target/release/swarm report public-paper-pilot-001
cargo test
```

状態は`runs/swarm.sqlite3`に保存します（`--db`または`SWARM_DB`で変更可）。同じマニフェストを再実行すると、中断したRunの続きから始まります。`swarm run`の終了コードは、完了なら0、保留・失敗・取消・待機なら3です。

## Claudeを使った試験実行（M2）

本番実行では、タスクの文面と出典の固定テキストを、インストール済みのClaude Code CLIと既存のログインを使ってAnthropicへ送ります。ツールはすべて無効にし、`ANTHROPIC_API_KEY`は渡しません。

マニフェストには`"mode": "live"`、アダプター`claude-cli`、正確な`routing.model`、タスクごとの上限、各出典の固定テキストを示す`source_snapshots`（`source`、`path`、`sha256`）が必要です。1回のRunの上限はコード側で12回・5ドルに制限しています。公開データか合成データだけを使ってください。

```sh
swarm plan my-run.json                               # 上限とスコープハッシュを表示
swarm run my-run.json --live --approve <scope-hash>  # その内容だけを承認して実行
```

- マニフェストを少しでも変えるとハッシュが変わり、承認し直す必要があります。
- 出典を挙げる主張には原文どおりの引用が必須で、固定テキストと機械的に照合します。出典が主張を裏付けているかまでは確認しません。
- 金額はCLIの推定値で、請求額ではありません。1回の呼び出しが上限を超えることはあります。初回の本番実行では、上限0.30ドルのタスクがCLIに止められるまでに0.42ドルに達しました。余裕を持たせてください。
- 強制終了や異常終了した呼び出しは使用量が分からないため、予約した全量を使用枠に数え続けます。

## まず単体、足りないときだけチーム

マニフェストに`solo_first`のタスクを書くと、まずその1つだけを実行します。`tasks`には、必要になったときに動くチームを書きます。予算と承認は両方で1つです。

```sh
swarm run examples/solo-first.json --dry-run
```

チームに切り替わるのは、次の2つの場合だけです。

- 決められた回数だけ直しても、単体の回答が証跡の検査に通らない。
- 単体が読む出典の固定テキストが、`max_tokens`に対して大きすぎる。呼び出し前の大まかな見積もりで、固定テキストがある場合だけ判定します。

呼び出しの失敗、結果不明、予算切れでは切り替えません。チームにしても費用が増えるだけだからです。検査で見るのは引用だけで、回答の正しさや漏れは見ません。引用が正しければ、内容の弱い回答も合格します。

タスクごとに`sources`を書くと、読む出典を一部に絞れます。長い文書1つを分担するときは、先に複数の固定テキストに分けて保存してください。自動では分割しません。

本番で1回試したところ、単体の上限に収まらない記録は最初から5人のチームに渡り、仕込んだ誤り10個をすべて見つけました（約0.68ドル）。上限は切り替えを起こすために決めた値なので、チームのほうが優れているとは言えません。詳細は[結果](experiments/handover-trial/RESULTS.md)（英語）にあります。回答が検査に落ちた場合の切り替えは、模擬ワーカーだけで確認しています。

## チームと単体の比較（M3）

実験ファイルに、比べる構成、採点基準、繰り返し回数、合計の上限を書きます。構成ごとに変えてよいのはタスクだけで、目的、出典、モデル、予算、最終報告への指示が違うと実行を拒否します。

```sh
swarm experiment plan experiments/magentic-one/experiment.json
swarm experiment run experiments/magentic-one/experiment.json --live --approve <hash>
swarm experiment report experiments/magentic-one/experiment.json  # 点数・費用・時間
swarm experiment sheet experiments/magentic-one/experiment.json   # 構成名を伏せた採点表
```

承認ハッシュは採点基準、全構成、両方の上限を含むため、承認後は何も変えられません。失敗した実行も結果に残します。点数は採点基準の事実に触れた数を語句で数えたもので、誤った主張は検出しません。構成名を伏せた採点表でも確認してください。例の実行には、記録したハッシュと一致する論文テキストが手元に必要です。

最初の結果：論文1本、各3回の比較では、5タスクのチームは単体の約8倍の費用がかかり、重要な事実を拾う数にはっきりした差はありませんでした。詳細と限界は[結果](experiments/magentic-one/RESULTS.md)（英語）にあります。

2つ目の結果：誤りを10個ずつ仕込んだ架空の短い研究報告3本では、単体、単体の見直し、4タスクのチームのどれもが全部の誤りを見つけました。チームの費用は単体の約9倍でした。問題が易しすぎたため、質の優劣は判断できません。詳細は[結果](experiments/error-finding/RESULTS.md)（英語）にあります。

3つ目の結果：チームが役立ちそうな難しい課題を探すため、3種類の文書を単体だけで試しました。提出された回答はどれも、仕込んだ誤り10個をすべて見つけていました。ただし1つの文書では、このツール自身の引用の規則が回答を却下していました。詳細は[結果](experiments/hard-tasks/RESULTS.md)（英語）にあります。今のところ、まず単体で始めるのがよく、チームが必要な課題はまだ見つかっていません。

複数の文書は`cases`に並べます。

未実装のもの：動的な編成提案、シャドー振り分け、証跡検索、共有ボード。

## 開発段階

| 段階 | 成果物 |
|---|---|
| M0 | 設計、データ契約、合成ワークロード、評価計画（本リポジトリ） |
| M1 | ローカルの模擬スケジューラ、イベント記録、再現テスト（実装済み） |
| M2 | モデル接続1つ（Claude接続は実装済み、本番実行を1回完了）と既存認可済みラウンジ経路1つを読み取り中心に試験 |
| M3 | 2〜3体の専門役と検証役で、条件を揃えた比較実験（完了：小さな比較2回、難しさの確認1回、本番での切り替え1回。チームによる質の明確な向上は確認できず） |
| M4 | 非公開ダッシュボード・承認キュー、提供元を順次追加 |

最初は公開論文1件の調査を対象にします。本番反映やコンペ提出の自動化は行いません。接続・実行は個別検証と承認の後に進めます。

## ドキュメント

- [全体設計](docs/architecture.ja.md) · [English](docs/architecture.en.md)
- [研究計画](docs/research.ja.md) · [English](docs/research.en.md)
- [動的編成・証跡管理](docs/adaptive-management.ja.md) · [English](docs/adaptive-management.en.md)
- [実行マニフェスト例](examples/research-run.json) · [まず単体の例](examples/solo-first.json)
