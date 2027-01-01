# AI Swarm Orchestrator｜AI群協調オーケストレーション

[English](README.md) | **日本語**

[使い方](docs/usage.ja.md) · [全体設計](docs/architecture.ja.md) · [研究計画](docs/research.ja.md) · [実験記録](#実験記録)

> 研究用のツールです（Rust製）。Dotsが研究を指揮し、ClaudeかGeminiが割り当てられた仕事をし、プログラムが本人の決めた上限を守らせます。Dotsが指揮する本番実行は、Claudeに仕事を割り振る形と、割り振らない形の両方を試しました。1体だけの場合と比べて、はっきりした利点はまだ見つかっていません。

研究の問いを1つと、出典の固定テキストを渡して使います。

- **Dots**：何を調べるかを決め、仕事を割り振り、結果を読んで、答えを書きます。
- **ClaudeかGemini**：割り当てられた仕事をし、最後にDotsの答えを出典と照らして確認します。
- **プログラム**：作業役の起動、引用の検査、承認された予算の管理、全手順の記録を受け持ちます。

![AI群協調オーケストレーションの全体アーキテクチャ](docs/images/architecture-overview.ja.svg)

## 基本原則

- 研究の中身は指揮役が決め、許される範囲はプログラムが決める。計画で上限・モデル・出典・権限は変えられない。
- 各タスクの担当は一人。独立した仕事だけを並列にする。
- 他のエージェントの返信は証跡であり、実行の許可ではない。
- 検査を通った成果だけを採用し、見解の相違も残す。
- チームの効果は、同じ予算の単体と比べて確かめる。
- **追加設計案：** 形式検査の合格と次のエージェントへの共有許可を分離し、疑義成果の隔離・露出上限・独立監視を設ける。[共有成果の伝播制御（未実装）](docs/channel-integrity.ja.md)

既存のAgent Loungeは、エージェントどうしの連絡用としてそのまま使います。設計のもとにした研究は[全体設計](docs/architecture.ja.md)にあります。その性能の再現実験はしていません。

## 模擬実行を試す

[Rust](https://rustup.rs/)とCコンパイラ（WindowsではVisual Studio Build ToolsのC++ワークロード）が必要です。動くのは模擬ワーカーだけで、通信も課金もありません。レポートの内容は研究結果ではありません。

```sh
cargo build --release
./target/release/swarm plan examples/dots-led.json
./target/release/swarm run examples/dots-led.json --dry-run
./target/release/swarm report dots-led-example-001
cargo test
```

状態は`runs/swarm.sqlite3`に保存します（`--db`または`SWARM_DB`で変更可）。同じマニフェストを再実行すると、中断したRunの続きから始まります。`swarm run`の終了コードは、完了なら0、保留・失敗・取消・待機なら3です。

本番の実行方法は[使い方](docs/usage.ja.md)にあります。本番では出典がモデルの提供元に送られるため、公開データか合成データだけを使ってください。上限を確認して承認するまで、何も送りません。

## 実験記録

新しい順です（日付は2026年）。記録は主に英語です。どれも回数の少ない小さな実験なので、限界もあわせて読んでください。

| 日付 | 調べたこと | 結果 |
|---|---|---|
| 12-26〜（途中） | [同じ決まりは別の答案でも効くか。Codexを3人目の採点者に追加](experiments/grading-calibration/second-answer/PLAN.md) | 18回中6回が完了。結果はまだ見ていない |
| 12-25・26 | [読み方を決めて採点し直すと、AIの採点の割れは減るか](experiments/grading-calibration/fixed-readings/RESULTS.md) | 割れた11か所のうち9か所がそろい、新しく1か所割れた |
| 12-25 | [同じ答案へのAIの採点は、どれくらい揺れるか](experiments/grading-calibration/RESULTS.md) | 片方の答案は75〜85点に分かれ、順位もモデルで逆になった |
| 12-25 | [Dotsが割り振る場合と、Claude 1体の比較](experiments/dots-led-comparison/RESULTS.md) | 結論も費用も同じくらいで、1体のほうが速かった |
| 12-24・25 | [Dotsが指揮する最初の本番実行](experiments/dots-led-trial/RESULTS.md) | 2回目で完了。作業役は使われなかった |
| 12-24 | [複数の表を突き合わせる課題](experiments/cross-document-reconciliation/LIVE-PILOT.md) | 単体が誤り60個をすべて発見。チームとの比較は行わず |
| 12-24 | [単体に収まらない資料を、チームに引き継ぐ](experiments/handover-trial/RESULTS.md) | 設計どおり引き継ぎ、誤り10個をすべて発見 |
| 12-24 | [単体には難しい課題を探す](experiments/hard-tasks/RESULTS.md) | 見つからなかった。単体が誤りをすべて発見 |
| 12-24 | [仕込んだ誤りを見つける](experiments/error-finding/RESULTS.md) | どの構成も全部発見。チームの費用は約9倍 |
| 12-24 | [論文1本での、単体とチームの比較](experiments/magentic-one/RESULTS.md) | はっきりした差はなく、チームの費用は約8倍 |

今のところ、まず単体で始めるのがおすすめです。チームが必要な課題は、まだ見つかっていません。

## 現状

- **動くもの**：模擬実行、Dotsが指揮する研究、Claude・Gemini・Codexの作業役、Dotsへの依頼、まず単体の実行、チームと単体の比較。
- **まだないもの**：非公開の管理画面と承認待ち一覧、指揮役・Gemini・Codexを含む比較実験、作業役からの提案、シャドー振り分け、証跡検索、共有ボード。
- **行わないこと**：本番環境への自動反映、コンペへの自動提出。

開発段階の一覧は[全体設計の7章](docs/architecture.ja.md#7-開発段階と完了条件)にあります。

## ドキュメント

- [使い方](docs/usage.ja.md) · [全体設計](docs/architecture.ja.md) · [研究計画](docs/research.ja.md) · [動的編成・証跡管理](docs/adaptive-management.ja.md)
- マニフェストの例：[Dotsが指揮](examples/dots-led.json) · [固定チーム](examples/research-run.json) · [まず単体](examples/solo-first.json)
