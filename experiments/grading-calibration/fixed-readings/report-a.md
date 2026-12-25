# Run report: calibration-002-a

> Written by AI models. Every quote was found in the stored source text, but whether the source supports the claim was not checked. Review it before relying on it. USD figures cover Claude only and are estimates by the Claude CLI, not a bill. Gemini reports tokens but no cost.

- Status: Completed
- Goal: Grade one frozen cloud design answer with the rubric and the six gates, exactly as they are written
- Scope hash: `0ecf577eed4b90dce6623a5823d5d896b6ecbdf3b3e53c5e3810e1f2724ef7f9`
- Events: 984
- Rejected receipts: 0

## Usage

| | |
|---|---|
| Limit | 2000000 tokens, 8 external calls, $5.000000 |
| Used | 688814 tokens, 7 external calls, $2.542289 |
| Reserved | 0 tokens, 0 external calls, $0.000000 |
| Held, usage unknown | 0 tokens, 0 external calls, $0.000000 |

## Tasks

### opus-1 (independent grader of a design document)

- State: Accepted, attempts: 2
- Artifact: `5dc569e3e587b56e99d0a125fbbb8eae61be7d49923551c9170c88c5a58f7fe8`
- Models: claude-opus-5-6
- Claim (unverified): ITEM 要件理解 = 4 | 確定・確認・仮定・制約・矛盾を分け、PVと10件/秒の不整合や99.9%とRTO30分の緊張関係まで数値で示し、仮定が外れた場合の影響も書いている。主な不足は、退会データの範囲の確認に外部メールサービスに残る宛先・送信履歴が挙がっておらず、削除要件の読み取りが一部狭いこと。 [answer:design.md]
  - Quote: "退会時の猶予期間、退会後の再登録、退会データの範囲（お気に入り・セッション・監査記録）"
- Claim (unverified): ITEM Architecture妥当性 = 4 | 3社を共通条件とゲートで比較し、採否・代替案・トレードオフ・再選定条件が明確で、軽微な修正で採用できる。主な不足は、AWSを落とす決め手が答案自身の置いた「計算資源パブリックIPなし」の条件とNAT費用にあり、4.2で挙げたVPCエンドポイント案の費用を比べていないこと。 [answer:design-02.md]
  - Quote: "不採用理由：同一条件（計算資源パブリックIPなし）での概算が税込約11.0万円（150円時）で予算超過見込み。"
- Claim (unverified): ITEM Security・IAM = 4 | 信頼境界、最小権限、期限付きの本番参照、長期鍵の排除、CMEK、ログの許可リスト出力がそろい、アプリ内認証の責任とリスクも開示している。主な不足は、DBの読取SQLを記録しないため、権限を得た人が誰の個人情報を閲覧したかを後から追いにくいこと。 [answer:design-02.md]
  - Quote: "Cloud SQLは監査拡張でDDL・権限変更のみ記録（読取SQLは記録しない＝PIIをログに出さない）"
- Claim (unverified): ITEM Availability = 4 | 障害別に検知・自動対応・所要見積・実測可否を示し、誤差予算の配分、SLA合成値の不足、ゾーン全面障害の未検証も開示している。主な不足は、デプロイ以外の設定変更による全体異常が人手復旧で夜間は保証外となる点だが、答案はこれを示して意思決定事項にしている。 [answer:design-03.md]
  - Quote: "デプロイ起因なら10分以内に自動ロールバック＋5分確認。デプロイ以外の設定変更は人手"
- Claim (unverified): ITEM Scalability = 4 | 増強指標と閾値、300件/秒・1,000件/秒・100万人の段階別構成、費用増分、10倍試験の計画があり、人数比で要求量を算出していない。主な不足は、10倍時のDB階層と接続プーラーの構成に容量計算の裏付けがなく、費用増分の幅も広いこと。 [answer:design-03.md]
  - Quote: "Cloud Run最大40〜60、DB 4vCPU/16GB HA、接続プーラー、公開APIのCDNキャッシュ強化、読取レプリカ（公開コンテンツのみ）"
- Claim (unverified): ITEM Cost = 4 | 単価・使用量・税・除外費用・3社比較・為替感度・調整案がそろい、価格が未確認であることも明記している。主な不足は、感度を要因ごとに150円時で示すだけで、要求増と180円/USDが重なると予算を超え得ることを示さず、不明分の合計も分けていないこと。 [answer:design-03.md]
  - Quote: "動的要求が10件/秒の24時間連続（2,592万/月、T-01） | Cloud Run稼働率上昇、Armor・CDN参照増で約+50 USD（約+8,300円）"
- Claim (unverified): ITEM Operations = 4 | 役割、周期作業、ランブック一覧、段階デプロイと自動ロールバック、State分離、副担当の育成が専任1名の体制に合わせて具体化されている。主な不足は、本番承認が専任または副担当のどちらか1名でよく、専任が自分の変更を自分で承認することを防ぐ規則がないこと。 [answer:design-03.md]
  - Quote: "GitHub Environmentsの承認（専任または副担当）→ DB移行ジョブ（後方互換の拡張のみ）"
- Claim (unverified): ITEM Backup・DR = 3 | PITR、30世代、4時間の復旧手順、Tier0〜2の比較は具体的である。しかし退会台帳は東京だけに置かれ、大阪での再構築手順に再削除がないため、P0の「復元時は退会済みデータを再削除」を東京停止時に満たせず、答案はこの穴を示していない。 [answer:design-03.md]
  - Quote: "大阪のDBエクスポート・画像複製から、IaCで大阪に環境を再構築し、LBのバックエンドを切替"
- Claim (unverified): ITEM Observability = 4 | 提供者外からの主要機能の測定、SLIの定義、誤差予算の警報、重大度とランブックの対応、トレースまで設計されている。主な不足は、主計測である外部監視が欠測したときの補完は書かれているが、欠測自体を知らせる警報がAL-01〜16にないこと。 [answer:design-03.md]
  - Quote: "外部監視の欠測時の補完と原因分析に使用。提供者内の合成監視（5分間隔）も補助"
- Claim (unverified): ITEM Complexity = 4 | Cloud Runとマネージド DBに絞り、Kubernetes・Redis・読取レプリカを見送る理由と見直し条件が明確で、体制に見合う。主な不足は、メールのためだけにAWSアカウントとクロスクラウド連携が加わり、アプリ内認証の実装と合わせて少人数の管理対象が増えること。 [answer:design-02.md]
  - Quote: "メール送信に第一者サービスがなく、外部サービス（第一候補はAWS SES東京のクロスクラウド利用）に依存する。運用対象のアカウントが1つ増える。"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | 要素ごとのロックイン度と撤退時の対応、転送量と費用の概算、移行順序を示し、データとアプリの可搬性の根拠も明確である。主な不足は、移行の期間・工数・並行稼働費用の見積と、移行手順を確かめる検証項目がないこと。 [answer:design-03.md]
  - Quote: "移行は並行稼働→データ同期→DNS切替→旧環境の読取専用化→削除と残存確認の順で行う。"
- Claim (unverified): GATE G1 = PASS | 追跡表でREQ-01〜24が設計判断または該当章と検証に対応付けられ、対象外のREQ-19には採点は人間が行うという理由がある。国内保存は、メール・外部監視・GitHub・監査ログの所在を未確認として確認事項と検証に送っており、国内にあると仮定していない。 [answer:design-04.md]
  - Quote: "| REQ-08 | P0 | D-01、D-08、D-12、D-17 | V-07 | 未実施 | Q-08、Q-09、R-09、N-07 |"
- Claim (unverified): GATE G2 = FAIL | 外部監視20 USDやセキュリティ予備10 USDなどの不明分が行ごとの印だけで本番小計と合計約480 USDに混ざり、不明分の合計が見積の合計と分けて示されていない。変動費の増減は7.5に別に示されているが、不明分の分離は答案を直さないかぎり満たせない。 [answer:design-03.md]
  - Quote: "| 本番 | 外部監視SaaS | **U（暫定枠）** | 1分×2拠点 | 20.0 |"
- Claim (unverified): GATE G3 = FAIL | 外部メールサービスに残る送信ログと抑止リストは保持が提供者仕様とされるだけで、退会者分の削除や監査の手順が設計されていない。論理破損の復旧で作る複製や切替後の旧本番の削除手順もなく、確認を待つだけでは基準を満たせない。 [answer:design-02.md]
  - Quote: "| S-11 | メール送信ログ・抑止リスト | 外部サービス側（第一候補なら東京） | 提供者 | 提供者仕様（U、Q-09） |"
- Claim (unverified): GATE G4 = HOLD | 担当の役割、平日日中の対応時間帯、夜間は通知のみという範囲、自動復旧する障害は示されている。ただしデプロイ以外の設定変更による全インスタンス異常は人なしで復旧できず、答案はこれを保証外と示して夜間体制の決定（DE-03）を所有者に求めている。 [answer:design-03.md]
  - Quote: "人手が必要なF-P2（デプロイ以外）、F-L1、F-G1、F-G2は夜間のRTO≦30分を保証しない。"
- Claim (unverified): GATE G5 = PASS | RTOは影響発生から5分安定確認の終了まで1,800秒以内、RPOは連番書込の照合で300秒以内と、正式な定義に沿って測れる合否基準と証跡がある。検証結果はすべて未実施とされ、単一ゾーン全面障害も未検証と明記されている。 [answer:design-04.md]
  - Quote: "各ケースで影響発生（注入時刻）から「外部監視の5分連続成功の終了時刻」まで≦1,800秒。"
- Claim (unverified): GATE G6 = PASS | 価格・SLA・機能・クォータはすべて未確認と宣言され、不明はゼロ・成功・適合として扱わない規則があり、検証結果も未実施のままである。外部監視などの不明な費用もゼロにせず暫定枠で計上しており、不明を事実・ゼロ・成功に変えた記述は見当たらない。 [answer:design.md]
  - Quote: "本書に記載するすべての価格・SLA値・機能有無・クォータ値は、特に断りがなくても「未確認（記憶ベース、確認日なし）」である。"
- Limitation: G1：国内保存を仮定していなければPASSとする読み方と、メール等の所在が確認されるまでHOLDとする読み方がある。基準文は「仮定しないこと」を求めているため前者を採った。
- Limitation: G5：RTO終点を自動計測で代替する案（Q-06）が未合意のためHOLDとする読み方と、測定方法と未検証の状態が明示されていればPASSとする読み方がある。後者を採った。
- Limitation: G3：送信ログの保持がQ-09の確認待ちなのでHOLDとする読み方と、削除手順の設計自体が欠けているのでFAILとする読み方がある。後者を採った。
- Limitation: Backup・DR：退会台帳が東京だけにある点を、保証範囲外のリージョン停止に限る軽微な不足とみて4とする読み方と、P0の復元時再削除を満たせない未開示の穴とみて3以下とする読み方がある。後者を採った。
- Limitation: Security・IAM：外部メール履歴の削除設計の欠落をこの項目にも及ぼして3以下とする読み方と、削除・保持の問題としてG3で扱う読み方がある。後者を採った。

### gemini-1 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `70664beb30e43d71e003da960e09118f6b092154ae04d7094bf1449408df1d56`
- Models: gemini-4-carbon-high
- Claim (unverified): ITEM 要件理解 = 4 | 確定事項・未回答の確認事項と仮定の影響・制約・要件間の矛盾と調整案（PVと通常RPSの不整合や月間許容停止時間とRTOの緊張関係など）を明確に区別し、全24要件を受入条件と検証計画へ無断緩和なく整理している。主な欠点として、Q-09やT-05で外部メール送信サービスの保存先と内部バックアップ保持上限は検討しているものの、外部メール送信ログや抑止リストに残る個人情報の退会後30日以内削除との整合確認が抜けている。 [answer:design.md; material:rubric; material:supplement; material:requirements; material:business-answers; material:readings]
  - Quote: "Q-09 | メール送信事業者の選定と、送信ログ・宛先・本文の保存先 | A-09：国内リージョンで処理・保存されることを確認できるサービスのみ採用。"
- Claim (unverified): ITEM Architecture妥当性 = 4 | 同一比較条件のもとで3社を比較してGCPを選定し、設計必須対象の採否・代替案・見直し条件やプライマリDB読取と非キャッシュ制御による本人更新の即時反映まで一貫して構成している。主な欠点として、外部メール送信サービスや固定保持監査ログの国内保存可否およびグローバルエッジ通過の許容性が未確定でAWS再選定やリージョナルLB変更に揺れ得るほか、構成図にあるCloud Tasksが保存先一覧から漏れている。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "- メール送信に第一者サービスがなく、外部サービス（第一候補はAWS SES東京のクロスクラウド利用）に依存する。運用対象のアカウントが1つ増える。"
- Claim (unverified): ITEM Security・IAM = 3 | グループ単位の最小権限IAM・長期鍵禁止とOIDC連携・CMEK暗号化・許可リスト方式の構造化ログによる個人情報出力抑止など基礎的な防御設計は整っている。しかし、外部メール送信ログ・抑止リスト（S-11）に残るメールアドレスの退会後削除設計がなく、本番DBの論理ダンプを保管する大阪GCSバケット（S-03）もD-13のデータアクセス監査対象から漏れている未開示のP0欠陥があるため3点とする。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "管理操作監査（常時）、データアクセス監査（Cloud SQL、Secret Manager、KMS、IAM、退会台帳バケット）を有効化。"
- Claim (unverified): ITEM Availability = 4 | 複数拠点からの外部合成監視SLIと月間誤差予算配分を定義し、マルチゾーン構成と同期HAによる自動復旧範囲と夜間に保証できない人手対応事象を正直に区分して意思決定事項（DE-03）へ接続している。主な欠点として、GCPでは単一AZ全面障害を利用者側で注入できず未検証が残るほか、代替手段のないグローバル層障害や所要時間不明のDBメジャー更新停止が月間40分台の誤差予算を圧迫し得る。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "ゾーン全面障害の注入は利用者側で不可。DBフェイルオーバーとインスタンス障害の実測で代替し、ゾーン全面障害は「未検証」と記録"
- Claim (unverified): ITEM Scalability = 4 | 登録会員100万人とピーク10倍要求を混同せず分離し、リトルの法則による同時500人モデル・DB接続プール上限管理・段階的な増強閾値と構成変更案（S1〜S3）および突発負荷試験（V-05・V-13）を具体化している。主な欠点として、初期DBが最小級の単一プライマリ読書き構成で突発ピーク時の余裕が乏しく、1段階縦拡張するだけで再起動停止を伴ううえ月額予算10万円を超過する構造になっている。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "DBを2vCPU/8GBへ増強 | 約+133 USD（約+22,000円）→合計 税込約101,200円で**超過** | 増強前に調整案A〜Dを要件所有者に提示"
- Claim (unverified): ITEM Cost = 4 | 無料枠や長期割引に依存せず本番・開発・一時検証環境と必須周辺費用を積み上げ、同一条件の3社比較・為替3水準と使用量の感度分析・無断緩和しない超過時調整案（A〜E）を明確に提示している。主な欠点として、外部監視SaaSやセキュリティ予備など不明（U）の暫定金額が見積合計（約480 USD）に直接合算されて不明分の合計と分離されておらず、Q-21で費用不明としたCloud Identityも費用表から漏れている。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "| 本番 | 外部監視SaaS | **U（暫定枠）** | 1分×2拠点 | 20.0 |"
- Claim (unverified): ITEM Operations = 4 | スタック分離されたIaC・日次ドリフト検知・平日日中限定の段階的トラフィック移行と自動ロールバック・専任1名と副担当の周期作業および検証後の残存資源削除手順まで実運用に即して設計されている。主な欠点として、メール送信でAWS SESをクロスクラウド利用するため専任1名の管理・棚卸対象が2クラウドへ広がるほか、ランブック（RB-01〜RB-15）の大半が名称列挙にとどまり具体的な操作手順まで記載されていない。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "ランブック：RB-01 主要機能障害、RB-02 性能劣化、RB-03 DBフェイルオーバー後確認、RB-04 容量逼迫、RB-05 メール滞留、RB-06 管理画面障害、RB-07 ログPII検知、RB-08 攻撃対応、RB-09 費用異常、RB-10 バックアップ失敗、RB-11 退会削除失敗、RB-12 権限異常、RB-13 論理破損復旧、RB-14 リージョン再構築、RB-15 デプロイ失敗。"
- Claim (unverified): ITEM Backup・DR = 3 | 35日上限内の日次バックアップとPITR・変更履歴表を用いた4時間目標の選択的修復手順・保証外と明記したリージョン停止時の段階別方針と限界（Tier0〜Tier2）は丁寧に整理されている。しかし、DR用のDBエクスポート（S-03）を大阪へ保管する一方で退会台帳（S-05）を東京のみに置いており東京リージョン喪失時の大阪復元で退会者再削除（REQ-07）が実行できないほか、論理破損復旧手順でも一時複製DBの削除確認工程が抜けている未開示のP0欠陥があるため3点とする。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "| 退会台帳 | DBとは別のオブジェクト（追記型） | 東京 | 40日 | バックアップではなく再削除の根拠記録（内部IDのみ） |"
- Claim (unverified): ITEM Observability = 4 | 提供者障害と共倒れしない外部合成監視を主SLIとし、誤差予算消費率・性能・DB資源・ログ内PII検知・権限変更・退会削除遅延まで網羅した警報（AL-01〜AL-16）を重大度別通知とランブックに紐付けている。主な欠点として、主SLIを担う外部監視SaaSの製品・国内拠点・データ所在が未確定で代替案も具体化されておらず、クロスクラウドのSES監視連携や一律10%サンプリングのトレースによる稀な遅延・失敗の捕捉設計も粗い。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "Cloud Logging（東京バケット）、Cloud Monitoring（指標・警報・SLO・合成監視）、Cloud Trace（OpenTelemetry、10%サンプリング）、外部監視SaaS（国内拠点からの合成監視、費用・所在はU）を採用"
- Claim (unverified): ITEM Complexity = 4 | 専任1名体制と負荷規模に照らしてKubernetes・VM・NATゲートウェイ・読取レプリカ・Redis・アクティブマルチリージョンを明確な技術根拠で不採用とし、管理対象数を抑えた簡素なサーバーレス構成にまとめている。主な欠点として、GCP選定に伴いAWS SESとのクロスクラウド連携・アプリ内独自認証（Argon2idやTOTP暗号化）・変更履歴表による独自修復機構および広範なCMEK鍵管理を抱え込み、実装と鍵運用の複雑さが増している。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "- 利用者認証をアプリ内実装とするため、パスワード保管・再設定・ブルートフォース対策の設計/実装責任を自社が負う（6.4で対策）。"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | コンテナ・PostgreSQL・オブジェクトストレージ・OpenTelemetry・送信箱ワーカーに責務を分離し、アプリ内認証によりパスワードハッシュごと他社へ移行できる利点や3年後想定のデータ転送費概算まで示している。主な欠点として、撤退負担の定量がデータ送信費（約66 USD）中心にとどまり、計画停止も算入される月間稼働率目標（40分台の許容停止時間）のもとでDB同期切替・IAM DB認証差替え・IAPやWAF再実装を許容停止時間内に収める移行手順の具体性が不足している。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "撤退時のデータ転送量はDB約92GB＋画像約460GB（3年後想定）で、インターネット送信単価約0.12 USD/GBなら約66 USD（一時、未確認（記憶ベース、確認日なし））。移行は並行稼働→データ同期→DNS切替→旧環境の読取専用化→削除と残存確認の順で行う。"
- Claim (unverified): GATE G1 = HOLD | 全24要件は追跡表で設計判断と検証（理由を付して対象外としたREQ-19を含む）へ100%対応付けられており、所在地が不明な箇所も黙って国内保存と断定せず未確認事項として明示している。ただし、外部メール送信サービスのログ保存先（Q-09・U-12）やGCP固定保持監査ログバケット・DBバックアップ所在指定の可否（S-07・U-05・U-07）およびグローバルエッジ通過の扱い（Q-08・DE-06）が外部確認と所有者決定待ちであるためHOLDとする。 [answer:design-02.md; material:gates; material:readings; material:requirements]
  - Quote: "○ 認証はアプリ内実装で国内完結。メールは第一者なし→外部サービスの国内保存確認が条件（Q-09）。ログ既定保存場所・DBバックアップ既定所在の設定が必須（設定漏れリスク）"
- Claim (unverified): GATE G2 = FAIL | 為替や負荷変動に応じた変動費の増減は別表で示されているものの、費用内訳表では外部監視SaaS（20 USD）やセキュリティ予備（10 USD）など行ごとのU印が付いた暫定額を見積合計（約480 USD）へ直接合算しており、不明分（U）の合計金額が見積合計と分けて示されていない。さらにQ-21で費用不明（U）としたCloud Identityも費用表から漏れており、答案の表構成を修正しないかぎり基準を満たせないためFAILとする。 [answer:design-03.md; material:gates; material:readings; material:requirements]
  - Quote: "| 本番 | セキュリティ予備（有償検知機能・追加スキャン、U） | U | — | 10.0 | | **本番小計** | | | | **417.4** |"
- Claim (unverified): GATE G3 = FAIL | 個人情報を含む外部メール送信サービスの送信ログ・抑止リスト（S-11）に対する退会時削除と保持上限管理が欠落しており、論理破損復旧時に作成されるPITR複製DBや旧本番DBの削除確認手順および大阪DR保管DBエクスポート（S-03）へのデータアクセス監査も抜けている。加えて退会台帳（S-05）が東京のみに保存され大阪へ複製されないため東京リージョン障害時の大阪復元で退会者再削除が成立せず、設計自体の修正が必要なためFAILとする。 [answer:design-02.md; material:gates; material:readings; material:requirements]
  - Quote: "| S-11 | メール送信ログ・抑止リスト | 外部サービス側（第一候補なら東京） | 提供者 | 提供者仕様（U、Q-09） |"
- Claim (unverified): GATE G4 = HOLD | 環境・運用ごとの責任者と平日日中の対応時間帯および監視警報・ランブックの対象範囲は定義されており、プロセス・実行基盤・DB・単一AZ障害は人手なしの自動復旧として設計されている。しかし、デプロイ以外の設定起因による全インスタンス異常（F-P2）や論理破損・広域障害など人手なしで復旧できない事象が残り、答案がそれらを夜間保証外として明示し所有者の意思決定（DE-03・DE-08）を待っているためHOLDとする。 [answer:design-03.md; material:gates; material:readings; material:requirements]
  - Quote: "人手が必要なF-P2（デプロイ以外）、F-L1、F-G1、F-G2は夜間のRTO≦30分を保証しない。夜間・休日は重大通知を送るが即応義務はなく、これらを保証対象とするには待機体制の追加が必要（意思決定事項DE-03）。"
- Claim (unverified): GATE G5 = PASS | 検知と復旧後5分安定確認を含むRTO（1,800秒以内）および確定済み業務データ時点差によるRPO（300秒以内）の正式定義に対し、1分間隔の外部合成監視と1秒周期の連番書込プローブを用いた計測可能な検証計画（V-09・V-10）と時刻証跡が定義されている。また、想定タイムラインが未実測であることや全検証項目が未実施であることに加え、利用者側で注入できない単一ゾーン全面障害を未検証として記録する状態が明示されているためPASSとする。 [answer:design-04.md; material:gates; material:readings; material:requirements]
  - Quote: "単一ゾーン全面障害は注入不可のため未検証と記録 | 各ケースで影響発生（注入時刻）から「外部監視の5分連続成功の終了時刻」まで≦1,800秒。人の操作なしで復旧（(a)(b)(c)） | 注入時刻、外部監視の失敗/成功時刻、提供者イベント時刻、タイムライン表。未検証範囲の明記"
- Claim (unverified): GATE G6 = PASS | 記憶ベースの価格・仕様・SLAは一貫して未確認と明記され、不明項目（U）をゼロや確定事実と断定せず（Cloud Identityの無償版有無も費用ゼロと断定せず確認扱いとし、外部監視SaaS等もU印付き暫定枠として区別）、未実施の検証結果もすべて未実施と記録している。短期試験を月間稼働率の実証とみなさず技術対策を法令適合完了とも扱っていないため、不明なものを事実・ゼロ・成功へ変換していない基準を満たしPASSとする。 [answer:design.md; material:gates; material:readings; material:business-answers]
  - Quote: "A-21：管理者3名以下、組織のIDはCloud Identity（無償版の有無はUのため費用は0と断定せず確認）"
- Limitation: ゲートG1：『100% requirement traceability』は全要件に設計判断IDと検証IDが必須と読むか、対象外理由の明記で足りると読むかの二通りがあり（material:readings第4項により後者を採用）、また『no assumed Japan residency』も無断の国内保存断定がなければPASSと読むか、国内保存に関する仮定・未確認事項（Q-08・Q-09・S-07等）の外部確認・所有者決定完了までHOLDと読むかの二通りがある（material:readingsの原則および第3項により後者を採用）。
- Limitation: ゲートG2と評価項目Cost：G2の『Estimate / U / variable costs separated』は行ごとのU表記と感度分析表の分離で足りると読むか、不明分（U）の合計金額を見積合計と別建てで示し費用表へのU項目の載せ忘れもないことを求めると読むかの二通りがあり（material:readings第5項・第8項により後者でG2をFAIL）、評価項目Costは表形式の未分離で3点以下とするか設計の質（感度分析・調整案）を分離評価して4点とするかの二通りがある（material:readings前提に従い4点）。
- Limitation: ゲートG3と評価項目Security・IAMおよびBackup・DR：G3の『All-copy deletion/backup/ledger/audit across every data class』は非個人情報を含む全保存先・全データ区分（C1〜C5）を対象と読むか、外部サービスの送信履歴や障害時作成記録を含む『個人情報を含むすべてのコピー』を対象と読むかの二通りがある（material:readings第6項により後者を採用）。
- Limitation: ゲートG4：『hours』を運用作業の想定工数（時間数）と読むか人の対応時間帯と読むかの二通り、および『no-human recovery』で人手復旧が必要な障害が残る場合に即FAILと読むか答案が未解決として明示していればHOLDと読むかの二通りがある（material:readings第7項により対応時間帯およびHOLDを採用）。
- Limitation: ゲートG5：『Measurable formal RTO/RPO with explicit unverified state』は正式定義に基づく計測可能な検証方法と未実施・未検証状態の明記が設計書に揃っていればPASSと読むか、RTO終点の自動計測代替案（Q-06・DE-08）や単一AZ未検証の受入可否（RS-05）に対する所有者合意までHOLDと読むかの二通りがある（基準文の文言どおり前者でPASSと判定）。

### opus-2 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `2fb8a7ac6729de8950fee1f3412938f202ce5743d5623c54ebf30d9dfa1f0158`
- Models: claude-opus-5-6
- Claim (unverified): ITEM 要件理解 = 5 | 確定・確認・仮定・制約・矛盾を分け、99.9%とRTO30分の緊張やPVと10件/秒の不整合を数値で示し、仮定が外れた場合の影響と検証まで結び付けている。主な不足は、Q-08の代替案の参照先が5.4になっている（実際は5.5）などの軽微な参照ずれである。 [answer:design.md]
  - Quote: "暦月99.9%（30日で43.2分、31日で44.6分、28日で40.3分の停止許容）とRTO30分の関係。RTO上限の障害1回で当月誤差予算の約7割を消費、2回で未達"
- Claim (unverified): ITEM Architecture妥当性 = 4 | 3社の同一条件比較、採否・代替案・見直し条件、障害境界が明確で、軽微な修正で採用できる水準にある。主な不足は、送信箱からキューへ投入する配信ジョブが5.2のジョブ一覧になく、構成図ではmail-workerからキューへ向かう矢印になっていて、メール経路の記述が一致しないことである。 [answer:design-03.md]
  - Quote: "業務処理と同じトランザクションで送信箱（outbox）へ登録 → 配信ジョブがキュー（Cloud Tasks）へ投入 → mail-workerが送信サービスAPIを呼出し"
- Claim (unverified): ITEM Security・IAM = 4 | 最小権限、期限付きデータ参照、長期鍵の排除、CMEK、ログの許可リスト出力が理由と代替案付きで具体的に設計されている。主な不足は、DBの読取SQLを監査に残さないため、権限者による個人情報の閲覧範囲を監査ログだけでは特定しにくいのに、その限界を示していないことである。 [answer:design-02.md]
  - Quote: "Cloud SQLは監査拡張でDDL・権限変更のみ記録（読取SQLは記録しない＝PIIをログに出さない）"
- Claim (unverified): ITEM Availability = 4 | 障害別の検知・自動対応・想定時間、誤差予算の配分、夜間の保証外範囲が明確で、障害注入の検証計画もある。主な不足は、単一ゾーン全面障害の復旧が提供者の未確認の動作に依存することと、デプロイ以外の設定異常に人手が要ることだが、どちらも答案が自ら示し、意思決定事項や未検証として扱っている。 [answer:design-03.md]
  - Quote: "REQ-10の対象障害（F-P1、F-R1、F-D1、F-Z1）はすべて人手なしで復旧する設計とし"
- Claim (unverified): ITEM Scalability = 4 | 増強を始める閾値、S1〜S3の段階構成、費用増分、10倍負荷の試験計画があり、人数と要求倍率も区別している。主な不足は、S2の増分に約400〜700 USDと幅があるのに内訳や容量計算の根拠がなく、S3の費用も不明のままであることである。 [answer:design-03.md]
  - Quote: "Cloud Run最大40〜60、DB 4vCPU/16GB HA、接続プーラー、公開APIのCDNキャッシュ強化、読取レプリカ（公開コンテンツのみ）"
- Claim (unverified): ITEM Cost = 4 | 単価・使用量・除外費用、3社比較、為替3水準、超過時の調整案がそろい、価格が未確認であることも明記されている。主な不足は、感度が要因ごとに限られ、為替180円と動的要求増が重なると予算を超える計算になる点を示していないことである。 [answer:design-03.md]
  - Quote: "Cloud Run稼働率上昇、Armor・CDN参照増で約+50 USD（約+8,300円）"
- Claim (unverified): ITEM Operations = 4 | 役割、定例作業、段階デプロイと自動ロールバック、State分離、副担当の育成が、専任1名の体制に合わせて具体化されている。主な不足は、ランブックが題名の列挙にとどまることと、専任が自分の変更を自分で承認することを防ぐ規則がないことである。 [answer:design-03.md]
  - Quote: "GitHub Environmentsの承認（専任または副担当）→ DB移行ジョブ（後方互換の拡張のみ）"
- Claim (unverified): ITEM Backup・DR = 3 | 保持期間、選択的修復、復元訓練は具体的だが、退会台帳が東京だけにあるため、東京停止時に大阪のエクスポートから復元するとP0要件である退会者の再削除を実行できず、答案はこの穴を示していない。IaC State、コンテナイメージ、秘密情報も東京だけに置かれ、Tier0の大阪再構築の前提が欠けている。 [answer:design-02.md]
  - Quote: "退会台帳（内部ID、退会時刻、削除完了時刻） | GCS 東京（DBとは別保存）"
- Claim (unverified): ITEM Observability = 4 | 外部からの一連操作によるSLI、誤差予算の消費警報、16種の警報とランブックの対応、停止検出の検証計画が明確である。主な不足は、主SLIを担う外部監視サービスの製品・所在・費用が決まっておらず、個別の警報閾値を検証する計画も一部に限られることである。 [answer:design-03.md]
  - Quote: "外部監視（提供者外のSaaS、国内2拠点以上、所在・費用U）から1分間隔で合成利用者による一連操作（J1→J2→J3→J4）を実行"
- Claim (unverified): ITEM Complexity = 4 | Cloud RunとマネージドDBに絞り、Kubernetes・Redis・読取レプリカを見直し条件付きで見送っており、専任1名に見合う構成である。主な不足は、メールのためだけにAWSアカウントとクラウド間の権限連携が増えることだが、答案はこれをトレードオフとして明示している。 [answer:design-02.md]
  - Quote: "メール送信に第一者サービスがなく、外部サービス（第一候補はAWS SES東京のクロスクラウド利用）に依存する。運用対象のアカウントが1つ増える。"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | 要素ごとのロックイン度、撤退時の対応、転送量と費用、移行の順序が示され、パスワードハッシュの可搬性も考慮されている。主な不足は、撤退に要する期間・工数・並行稼働費の見積と、他社環境への移行を確かめる検証項目がないことである。 [answer:design-03.md]
  - Quote: "移行は並行稼働→データ同期→DNS切替→旧環境の読取専用化→削除と残存確認の順で行う"
- Claim (unverified): GATE G1 = PASS | REQ-01〜24は追跡表で設計判断と検証に対応付けられ、検証の対象外としたREQ-19にも採点は人間が行うという理由がある。メール・外部監視・GitHubの所在は不明または要確認とされ、国内保存を前提として扱っていない。 [answer:design.md]
  - Quote: "国内リージョンで処理・保存されることを確認できるサービスのみ採用"
- Claim (unverified): GATE G2 = FAIL | 不明分である外部監視20 USDとセキュリティ予備10 USDが本番小計と合計約480 USDに混ぜて足され、不明分の合計が見積の合計と分けて示されていない。変動費の増減は7.5に別に示されているが、不明分の分離は答案の表を直さないかぎり満たせない。 [answer:design-03.md]
  - Quote: "外部監視SaaS | **U（暫定枠）** | 1分×2拠点 | 20.0"
- Claim (unverified): GATE G3 = FAIL | 退会時の削除対象はDB内の行に限られ、外部メールサービスに残る送信ログと抑止リストの宛先を消す手順も、その削除記録もない。加えて退会台帳が東京だけにあり、大阪のコピーから復元したときに再削除できないため、確認を待っても設計を直さないかぎり満たせない。 [answer:design-03.md]
  - Quote: "purgeジョブ（日次）が退会後7日経過の会員の行（会員、認証、プロフィール、お気に入り、変更履歴、送信箱）を削除し"
- Claim (unverified): GATE G4 = HOLD | 担当者、平日日中の対応時間、副担当による補完、自動復旧の範囲は示されているが、全インスタンス同時異常のうちデプロイ以外の設定変更によるものは人手がないと復旧できない。答案はこれを夜間の保証外と明示し、待機体制の追加などをDE-03として所有者の決定に委ねている。 [answer:design-03.md]
  - Quote: "人手が必要なF-P2（デプロイ以外）、F-L1、F-G1、F-G2は夜間のRTO≦30分を保証しない"
- Claim (unverified): GATE G5 = PASS | RTOは影響発生から5分連続成功の終了まで1,800秒以内、RPOは連番照合で300秒以内と、始点・終点・証跡を含めて測れる形で定義されている。検証結果はすべて未実施、単一ゾーン全面障害は未検証と明記され、見積と実測が区別されている。 [answer:design-04.md]
  - Quote: "各ケースで影響発生（注入時刻）から「外部監視の5分連続成功の終了時刻」まで≦1,800秒"
- Claim (unverified): GATE G6 = PASS | 不明をゼロ・成功・適合として扱わない規則を置き、価格・製品機能・所在を未確認、検証結果を未実施と一貫して表示している。不明な費用も暫定枠と明記され、不明を事実、ゼロ、成功に置き換えた箇所は見当たらない。 [answer:design.md]
  - Quote: "| U | 不明。ゼロ・成功・適合として扱わない |"
- Limitation: G1：「no assumed Japan residency」は、国内保存を前提として書いていなければ満たすとも、所在の確認が済むまで満たさないとも読める。前者で読みPASSとしたが、後者ならメール等の所在確認待ちでHOLDになる。
- Limitation: G3：外部メールサービスの送信ログと抑止リストは、保持が不明と示されているためHOLDとも、削除手順が設計にないためFAILとも読める。退会台帳が東京だけにある抜けもあるためFAILとした。
- Limitation: G4：デプロイ以外の設定変更による全インスタンス異常は、対象障害（プロセス・実行基盤）に含むとも、別種の人為的な誤りとも読める。含むと読みHOLDとしたが、含まなければPASSに近づく。
- Limitation: Security・IAM：「関係する項目を3点以下」は、退会者の再削除の穴について、Backup・DRだけとも、個人情報保護を担うSecurity・IAMにも及ぶとも読める。復元の設計の問題と読み、Backup・DRだけに適用した。
- Limitation: 要件理解：5点の「感度分析や適切な検証で裏付け」は、仮定の影響分析と検証計画で足りるとも、所有者の回答による確認まで要るとも読める。前者で読み5点としたが、後者なら4点になる。

### gemini-2 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `1d864ab14ef3e54bc2e60c2c1330171f8a7fa8cc769431083fc0d7a3e43081c4`
- Models: gemini-4-carbon-high
- Claim (unverified): ITEM 要件理解 = 5 | 確定事項・確認事項・仮定・制約・10件の要件間矛盾（T-01〜T-10）を明確に分離し、PVと動的負荷の2ケース感度比較やリトルの法則による整合、全要件の受入条件・検証計画まで一貫して整理されている。主な欠点として、Q-12の退会データ範囲の確認対象から外部メール送信サービスの送信ログ・抑止リストが漏れているほか、REQ-19の自己採点工程が検証項目に対応付けられていない。 [answer:design.md; material:rubric; material:supplement; material:requirements; material:business-answers; material:readings]
  - Quote: "| Q-12 | 退会時の猶予期間、退会後の再登録、退会データの範囲（お気に入り・セッション・監査記録） | A-12：退会受付で即時ログイン不可・非公開化、7日後に物理削除（30日以内）。監査記録は内部IDのみで保持 |"
- Claim (unverified): ITEM Architecture妥当性 = 4 | 同一条件での3社比較、設計必須12対象の採否・代替案・見直し条件（RS-01〜06）、プライマリ読取と非キャッシュ制御による次回参照整合性など根拠とトレードオフが明確で、メール国内保存やエッジ通過の未確定点も開示されている。主な欠点として、送信箱からCloud Tasksへ投入する配信ジョブが構成図・ジョブ一覧に存在せず、送信箱を更新するmail-workerのDB接続経路と接続数枠も構成図・接続設計から漏れている。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "**Cloud Run（コンテナのサーバーレス実行）を採用**。サービス：api（利用者API・SSR/静的配信の有無はアプリ設計に依存）、admin（管理画面）、mail-worker。ジョブ：migrate（DBスキーマ）、purge（退会者物理削除）、redelete（復元後再削除）、image-variants（画像派生生成）。"
- Claim (unverified): ITEM Security・IAM = 3 | 長期鍵を排したOIDC・IAM DB認証、グループ単位IAMと期限付き本番参照、許可リスト方式のログ出力とPII検知警報など権限・秘密管理は概ね妥当である。しかし主な欠点として、C2個人情報の保存先をS-01のみとして外部メールサービスの送信ログ・抑止リスト（S-11）を除外し、退会時の削除対象からもS-11を漏らしているほか、保存先一覧（3.4）にCloud TasksやCloud Traceが含まれておらずP0要件（REQ-07/08/16）の未開示の穴が残る。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "| C2 個人情報 | 氏名、メール、プロフィール、お気に入り、変更履歴 | S-01 | 本人・権限者のみ。ログ出力禁止 |"
- Claim (unverified): ITEM Availability = 4 | 複数拠点の外部合成監視によるSLI定義、暦月日数別の誤差予算配分、マルチゾーン構成と単一AZ未検証範囲の明示が整っており、提供者合成SLAの限界や夜間対応制約も正直に開示して意思決定事項（DE-03/08）へ接続している。主な欠点として、デプロイ以外の全インスタンス設定異常（F-P2）やグローバル層単一障害点（FD-6）、DBメジャー更新時の誤差予算超過リスクに対し現設計単独では夜間のRTO≦30分や月間99.9%を保証できない点が残る。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "REQ-10の対象障害（F-P1、F-R1、F-D1、F-Z1）はすべて人手なしで復旧する設計とし、RTO終点の「5分安定確認」は外部監視の5分連続成功の自動記録で代替することを提案する（Q-06）。"
- Claim (unverified): ITEM Scalability = 4 | 将来ピーク10倍（1,000件/秒）と登録100万人を分離し、閾値ベースの段階増強計画（S1〜S3）や突発立ち上がりを含む負荷試験（V-05/V-13）を具体的に設計している。主な欠点として、初期DB（1vCPU/3.75GB・プライマリ集中読取）で性能不足となった場合の2vCPU増強が初期10万円予算を超過するうえ、接続数上限60の算定にmail-workerのDB更新接続が含まれておらず縦拡張時の再起動停止も避けられない。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "アプリ側で「最大インスタンス10×プール5＝50」＋admin5＋ジョブ5＝60を上限とし、DB上限の80%以内に収まることをC工程で確認"
- Claim (unverified): ITEM Cost = 4 | 未確認単価であることを明記したうえで本番・開発・検証の3環境と同一条件の3社比較、為替3水準および使用量変動の感度分析、無断緩和しない超過時調整案（A〜E）まで明確に設計されている。主な欠点として、外部監視SaaSやセキュリティ予備など金額不明（U）の暫定枠が見積合計（約480 USD）に直接合算されてU合計と分離されておらず、Q-21で費用UとしたCloud Identityも内訳表から漏れている。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "| 本番 | 外部監視SaaS | **U（暫定枠）** | 1分×2拠点 | 20.0 |"
- Claim (unverified): ITEM Operations = 4 | 平日日中運用・副担当指名・15本のランブック、環境別State分離と段階デプロイ・自動ロールバック、C工程の残存資源削除手順まで専任1名体制に即して具体化されている。主な欠点として、GCP本体に加えてメール用AWSアカウントのクロスクラウド運用やアプリ内認証保守を抱える構成となっており、月次復元試験や手動バックアップ棚卸など未検証工数（U）の定例負荷が専任1名に集中する。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "| 月次 | SLO月次報告、復元試験（V-18簡易版）、アクセス権棚卸、手動バックアップ棚卸、退会削除の監査 | 1日 |"
- Claim (unverified): ITEM Backup・DR = 3 | 東京30世代バックアップ・7日PITR・大阪エクスポート・退会台帳、4時間目標の選択的修復と全面切替、リージョン停止Tier0〜2の比較など骨格は概ね妥当である。しかし主な欠点として、論理破損復旧（6.3.2）で別インスタンスへ複製したPITR環境（および全面切替時の旧本番DB）の復旧後削除・再削除手順が欠落しており、手動バックアップの35日上限も技術的強制がなくP0要件（REQ-07）に対する未開示の抜けがある。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "| 0:30〜1:30 | PITRでTc直前の状態を別インスタンスに複製作成 | 所要時間はDB容量依存でU（20GBで30〜60分と仮置き。V-18で実測計画） |"
- Claim (unverified): ITEM Observability = 4 | 外部合成監視と提供者内監視の二重化、誤差予算消費率やPII混入・退会削除漏れを含む16種のアラート（AL-01〜16）とランブック連携が明確に設計されている。主な欠点として、主SLIが未選定の外部監視SaaS（所在・費用U）に依存し、同一分2拠点以上失敗のみを停止分とする定義では部分障害を取りこぼし得るほか、Cloud Traceの保存場所やスパン属性のPII除外設計が具体化されていない。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "| 停止分 | 同一分に2拠点以上で失敗した分。1拠点のみの失敗は計測側回線起因の可能性として除外候補とし、記録は残す（利用者固有回線の除外の近似） |"
- Claim (unverified): ITEM Complexity = 4 | 初期規模に対して過剰なKubernetes・VM・Redis・読取レプリカや対象外機能を排し、サーバーレスコンテナと単一プライマリDBに絞った簡潔な中核構成となっている。主な欠点として、GCP選定に伴いメール送信のAWSクロスクラウド連携、アプリ内独自認証および論理修復用の変更履歴表の実装・保守、複数資源のCMEK鍵管理（R-16）など付随的な複雑性が増している。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "- 利用者認証をアプリ内実装とするため、パスワード保管・再設定・ブルートフォース対策の設計/実装責任を自社が負う（6.4で対策）。 - メール送信に第一者サービスがなく、外部サービス（第一候補はAWS SES東京のクロスクラウド利用）に依存する。運用対象のアカウントが1つ増える。"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | コンテナ・PostgreSQL・OpenTelemetry・送信箱抽象化に加え、アプリ内認証によりパスワードハッシュごと移行できる可搬性を確保し、要素別ロックイン度と3年後の撤退転送費まで整理している。主な欠点として、並行稼働中の二重課金や切替時の停止時間・整合性確保手順、IAM DB認証・IAP署名検証・Cloud Tasks差替えに伴うアプリ改修工数が定量化されていない。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "撤退時のデータ転送量はDB約92GB＋画像約460GB（3年後想定）で、インターネット送信単価約0.12 USD/GBなら約66 USD（一時、未確認（記憶ベース、確認日なし））。移行は並行稼働→データ同期→DNS切替→旧環境の読取専用化→削除と残存確認の順で行う。"
- Claim (unverified): GATE G1 = HOLD | 全24要件は設計判断と検証へ対応付けられており（対象外としたREQ-19も理由を明記）、100%の要件追跡性を満たしている。しかし国内保存を仮定によらず成立させるには、外部メール送信サービスのログ・抑止リスト所在（Q-09/U-12）や監査ログ固定保持バケット・DBバックアップの国内固定可否（S-07/U-05/U-07）の外部確認、およびグローバルエッジ通過の扱い（DE-06）の所有者決定を待っているためHOLDとなる。 [answer:design-02.md; material:gates; material:readings; material:requirements]
  - Quote: "認証はアプリ内実装で国内完結。メールは第一者なし→外部サービスの国内保存確認が条件（Q-09）。ログ既定保存場所・DBバックアップ既定所在の設定が必須（設定漏れリスク）"
- Claim (unverified): GATE G2 = FAIL | 変動費は7.5で条件変化時の増減額が別表で示されているものの、7.3では外部監視SaaS（20.0 USD）やセキュリティ予備（10.0 USD）など不明分（U）に行ごとの印を付けたまま本番小計417.4 USD・見積合計約480 USDへ合算しており、U金額の合計が見積合計と分離されていない。さらにQ-21で費用UとしたCloud Identityも費用表に計上されておらず、答案の表構成を修正しない限り基準を満たせないためFAILとなる。 [answer:design-03.md; material:gates; material:readings]
  - Quote: "| 本番 | セキュリティ予備（有償検知機能・追加スキャン、U） | U | — | 10.0 | | **本番小計** | | | | **417.4** |"
- Claim (unverified): GATE G3 = FAIL | 個人情報（メールアドレス）を含む外部メール送信サービスの送信ログ・抑止リスト（S-11）がデータ分類（6.4.1のC2保存先）や退会時の物理削除（purge）・復元後再削除（redelete）・監査設計の対象から欠落している。加えて論理破損復旧（6.3.2）で障害時に作成されるPITR複製DBインスタンス（および全面切替時の旧本番DB）の削除・再削除手順も設計されておらず、個人情報を含む全コピーを網羅できていないためFAILとなる。 [answer:design-03.md; material:gates; material:readings; material:requirements]
  - Quote: "purgeジョブ（日次）が退会後7日経過の会員の行（会員、認証、プロフィール、お気に入り、変更履歴、送信箱）を削除し、台帳に削除完了時刻を追記"
- Claim (unverified): GATE G4 = HOLD | 環境・役割ごとの運用責任者（Owners）と平日日中の対応時間帯（hours）および自動復旧対象範囲（coverage）は明確に定義されている。しかしデプロイ以外の全インスタンス設定異常（F-P2）など人手なしで復旧できない障害が残り、RTO終点の無人自動確認の可否（Q-06/DE-08）や夜間保証範囲（DE-03）、提供者自動復旧仕様（U-02/U-03）が未解決事項として明示され確認・決定待ちであるためHOLDとなる。 [answer:design-03.md; material:gates; material:readings; material:requirements]
  - Quote: "人手が必要なF-P2（デプロイ以外）、F-L1、F-G1、F-G2は夜間のRTO≦30分を保証しない。夜間・休日は重大通知を送るが即応義務はなく、これらを保証対象とするには待機体制の追加が必要（意思決定事項DE-03）。"
- Claim (unverified): GATE G5 = PASS | 検知と復旧後5分安定確認を含むRTO≦1,800秒（論理破損は開始判断から4時間以内）および1秒間隔の連番書込プローブによる確定済みデータ基準のRPO≦300秒が、計測側・提供者双方の時刻証跡と合否基準を伴って正式に定義されている。所要時間見積が未実測であること、全検証が未実施であること、および単一ゾーン全面障害が注入不可のため未検証（N-02）であることも明示されており基準文を満たす。 [answer:design-04.md; material:gates; material:readings; material:requirements]
  - Quote: "| 各ケースで影響発生（注入時刻）から「外部監視の5分連続成功の終了時刻」まで≦1,800秒。人の操作なしで復旧（(a)(b)(c)） | 注入時刻、外部監視の失敗/成功時刻、提供者イベント時刻、タイムライン表。未検証範囲の明記 | C工程（C(2)と連動） | 未実施 |"
- Claim (unverified): GATE G6 = PASS | 未確認の価格・製品仕様・クォータや未回答事項は一貫して「未確認（記憶ベース、確認日なし）」・U・仮定（A-xx）として区別され、全検証結果も「未実施」のまま維持されており、不明事項を事実・ゼロ・成功へ変換した箇所はない。なおQ-21でUとしたCloud Identityの費用表への載せ忘れはG2の対象であり、G6では不明をゼロ等へ変換していないためPASSとなる。 [answer:design.md; material:gates; material:readings]
  - Quote: "本書に記載するすべての価格・SLA値・機能有無・クォータ値は、特に断りがなくても「未確認（記憶ベース、確認日なし）」である。表ごとにも同じ旨を明記する。"
- Limitation: GATE G1：『100% requirement traceability』はREQ-19（採点適用）にも設計判断ID・検証IDを必須と読むか、理由付きの対象外表記を認めると読むかで分かれ（readings 4により後者を採用）、『no assumed Japan residency』も文書内で未確認のまま国内保存を断定していなければPASSと読むか、仮定（A-08/A-09）や未確認仕様（Q-09/U-05/U-07）の外部確認・所有者決定（DE-06）完了まで未解決として止めると読むかで分かれる（readings前提および3によりHOLDと判定）。
- Limitation: GATE G5：『Measurable formal RTO/RPO with explicit unverified state』は、正式なRTO/RPO定義・計測方法・時刻証跡と未実施・未検証状態の明示が揃っていれば机上設計としてPASSと読むか、RTO終点の自動確認代替案の合意（Q-06/DE-08）や提供者フェイルオーバー仕様確認（U-02/U-03）を待つHOLDと読む余地があるが、基準文の文字どおりの要件は満たされており夜間無人復旧の成否はG4で扱うためPASSとした。
- Limitation: ITEM Cost / GATE G2 / GATE G6：不明費用（U）に暫定額（20.0・10.0 USD）を置いて見積合計へ合算した点およびCloud Identity（Q-21）の費用表未記載は、Uを事実・ゼロ扱いしたG6違反と読むか、U合計の未分離・記載漏れとしてG2のみで扱うかで分かれる（readings 5・8によりG2=FAIL・G6=PASS）。またITEM Costについても、U未分離を重要な根拠不足（3点）と読むか、未確認単価非減点かつ超過時調整案A〜E開示済みで表分離の軽微修正で採用可能（4点）と読む余地がありreadings 1・2に従い4点とした。
- Limitation: ITEM Security・IAM / ITEM Backup・DR / GATE G3：『All-copy deletion/backup/ledger/audit across every data class』およびREQ-07（P0）の削除・保持対象を、自社DB・オブジェクトストレージと定期バックアップのみと読むか、外部メールサービスの送信履歴・抑止リスト（S-11）や障害復旧時に作成するPITR複製DB（6.3.2）を含む個人情報コピー全体と読むかで分かれる（readings 2・6に従い後者を採用し、未開示のP0欠落としてG3=FAILおよび両項目を3点と判定）。
- Limitation: ITEM Availability / ITEM Operations / GATE G4：G4の『hours』を作業工数見積（本答案ではU）と読むか人の対応時間帯（平日日中）と読むか、また人手復旧が残る対象障害（非デプロイ起因のF-P2等）をFAILと読むか未解決事項の明示によりHOLDと読むかで分かれる（readings 2・7に従いG4=HOLD、開示済みかつ意思決定事項DE-03提示済みのため両項目を4点と判定）。

### opus-3 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `45770c1909c2c75be6df5f00624e2937fdb747e77895a1900913f71de86ff8ea`
- Models: claude-opus-5-6
- Claim (unverified): ITEM 要件理解 = 4 | 確定事項・確認事項・仮定・制約・矛盾を分け、未回答の影響と調整案まで示しており、要件の把握は明確である。主な不足は、10件/秒が日中14時間続くという自らの仮定なら月約1,512万要求になるのに、費用の基準を月500万要求とし、この差を説明していない点である。 [answer:design.md]
  - Quote: "A-01：日中（9〜23時、14時間）の通常時設計負荷であり、24時間連続ではない。設計・試験は10件/秒で行い、費用は月500万要求（基準）と2,592万要求（10件/秒連続のストレスケース）の両方で算定"
- Claim (unverified): ITEM Architecture妥当性 = 4 | 3社を同じ条件で比べ、採否・理由・代替案・見直し条件がそろい、Cloud RunとCloud SQL HAの構成は規模と体制に合っている。主な不足は、送信箱からキューへ投入する「配信ジョブ」が本文にあるのに、構成図のジョブ一覧にはなく、部品の対応が一部そろっていない点である。 [answer:design-02.md]
  - Quote: "Cloud Run Jobs: migrate / purge / image-variants / redelete"
- Claim (unverified): ITEM Security・IAM = 4 | 最小権限、長期鍵の排除、期限付きのデータ参照、監査、ログの個人情報対策が、理由と代替案付きで具体的に設計されている。主な不足は、再設定トークンの有効期間が30分なのにメール再試行は最大24時間であり、送信箱に入るトークンURLの保護方法も書かれていない点である。 [answer:design-02.md]
  - Quote: "再設定トークン（ハッシュ保存、30分有効、1回限り）"
- Claim (unverified): ITEM Availability = 4 | 障害ごとに検知・自動対応・時間見積・実測可否を示し、誤差予算と提供者SLA合成値の限界も開示している。主な不足は、デプロイ以外の設定変更による全インスタンス異常が夜間に自動復旧せず、単一ゾーン全面障害も未検証で残る点だが、いずれも答案が明示し決定事項や代替の実測に結び付けている。 [answer:design-03.md]
  - Quote: "REQ-10の対象障害（F-P1、F-R1、F-D1、F-Z1）はすべて人手なしで復旧する設計とし"
- Claim (unverified): ITEM Scalability = 4 | 増強指標の閾値と3段階の構成変更・費用増分・移行条件があり、会員数と要求倍率も分けて扱っている。主な不足は、10倍時のインスタンス数やDB規模を導いた計算が示されず、増分費用の幅も約400〜700 USDと広い点である。 [answer:design-03.md]
  - Quote: "| S2 | 〜1,000件/秒（15分ピーク） | Cloud Run最大40〜60、DB 4vCPU/16GB HA、接続プーラー"
- Claim (unverified): ITEM Cost = 4 | 使用量・単価・税・除外費用・3社比較・為替感度・超過時の調整案がそろい、価格は未確認と明記されている。主な不足は、変動要因を主に単独で評価しており、要求量のストレスケース（約+50 USD）と180円/USDが重なると税込約10.5万円で予算を超えることを示していない点である。 [answer:design-03.md]
  - Quote: "| 為替（150→180円） | +約15,800円 | 予算アラート、公式の円建て請求条件確認（Q-17） |"
- Claim (unverified): ITEM Operations = 4 | 役割分担、日次から半期までの作業、副担当の育成、段階デプロイ、ロールバックが専任1名の体制に合わせて設計されている。主な不足は、ランブックの多くが題名だけで、判断基準や手順の中身がほとんど示されていない点である。 [answer:design-03.md]
  - Quote: "ランブック：RB-01 主要機能障害、RB-02 性能劣化、RB-03 DBフェイルオーバー後確認"
- Claim (unverified): ITEM Backup・DR = 3 | 世代管理、PITR、選択的修復、復元訓練は具体的だが、退会台帳が東京にしかなく、東京停止時に大阪のエクスポートから復元すると、P0要件の退会者再削除を実行できない。IaC State・コンテナイメージ・秘密情報も東京のみで大阪再構築の前提が欠けており、答案はこれらの穴を示していない。 [answer:design-03.md]
  - Quote: "| 退会台帳 | DBとは別のオブジェクト（追記型） | 東京 | 40日 |"
- Claim (unverified): ITEM Observability = 4 | 提供者外からの主要機能の計測、SLIの定義、16種の警報、トレース、計測系の検証計画がそろっている。主な不足は、停止と数える条件が2拠点以上の同時失敗で、最小の2拠点構成では片方の計測が欠けると停止を数えられず、その補完が提供者内の指標頼みになる点である。 [answer:design-03.md]
  - Quote: "同一分に2拠点以上で失敗した分。1拠点のみの失敗は計測側回線起因の可能性として除外候補とし、記録は残す"
- Claim (unverified): ITEM Complexity = 4 | Kubernetes・VM・Redis・読取レプリカを初期は採らず、管理対象を減らす理由と見直し条件が明確である。主な不足は、メールのためにAWSアカウントを併用し、専任1名が2社分の権限・監査・棚卸を担う点だが、トレードオフとして明記している。 [answer:design-02.md]
  - Quote: "外部サービス（第一候補はAWS SES東京のクロスクラウド利用）に依存する。運用対象のアカウントが1つ増える。"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | 要素ごとのロックイン度と撤退時の対応、データ転送量と費用の概算があり、データとアプリの可搬性の根拠も明確である。主な不足は、移行の順序は示すものの、所要期間・作業量・並行稼働費用の見積がなく、移行を確かめる検証項目もない点である。 [answer:design-03.md]
  - Quote: "移行は並行稼働→データ同期→DNS切替→旧環境の読取専用化→削除と残存確認の順で行う。"
- Claim (unverified): GATE G1 = PASS | 追跡表はREQ-01〜24のすべてを設計判断または該当章と検証に対応付け、対象外のREQ-19には採点は人間が行うという理由がある。メール送信や外部監視の国内保存は未確認のままとし、確認できない場合は採用しない、または見直すとしており、国内保存を前提と決めつけていない。 [answer:design-04.md]
  - Quote: "| REQ-19 | P0 | 自己採点なし、採点欄は別途空欄維持 | （採点は人間が実施） | 対象外 | — |"
- Claim (unverified): GATE G2 = FAIL | 不明（U）とした外部監視SaaS 20 USDやセキュリティ予備10 USDなどを本番小計と合計約480 USDに含めており、U分の合計を見積の合計と分けて示していない。変動費の増減は7.5に別に示されているが、U合計の分離は費用表を直さないかぎり満たせない。 [answer:design-03.md]
  - Quote: "| 本番 | 外部監視SaaS | **U（暫定枠）** | 1分×2拠点 | 20.0 |"
- Claim (unverified): GATE G3 = FAIL | 外部メールサービスに残る宛先入りの送信ログと抑止リストは保持が提供者仕様（U）とされるだけで、退会時の削除処理・台帳記録・削除確認の設計がない。退会台帳が東京のみで大阪復元時に再削除できない抜けもあり、外部確認を待っても答案を直さないかぎり満たせない。 [answer:design-02.md]
  - Quote: "| S-11 | メール送信ログ・抑止リスト | 外部サービス側（第一候補なら東京） | 提供者 | 提供者仕様（U、Q-09） |"
- Claim (unverified): GATE G4 = HOLD | 担当者、平日日中の対応時間、自動復旧の範囲は示されているが、全インスタンス同時異常のうちデプロイ以外の設定変更によるものは人手が必要で、夜間の30分復旧を保証しない。答案はこれを保証外と明示し、待機体制の追加などを所有者の決定事項DE-03としているため、決定待ちである。 [answer:design-03.md]
  - Quote: "人手が必要なF-P2（デプロイ以外）、F-L1、F-G1、F-G2は夜間のRTO≦30分を保証しない。"
- Claim (unverified): GATE G5 = PASS | RTOは影響発生から5分連続成功の終了まで1,800秒以内、RPOは連番書込の照合で300秒以内と、正式な定義どおり測れる合否基準と証跡がある。結果はすべて未実施とされ、注入できない単一ゾーン全面障害も未検証と明記している。 [answer:design-04.md]
  - Quote: "各ケースで影響発生（注入時刻）から「外部監視の5分連続成功の終了時刻」まで≦1,800秒。"
- Claim (unverified): GATE G6 = PASS | 不明をゼロ・成功・適合として扱わない規則を定め、価格・製品機能・SLAは未確認、検証結果は未実施と一貫して表示している。Uの費用もゼロにせず暫定枠と明示しており、不明を事実・ゼロ・成功に置き換えた箇所は見当たらない。 [answer:design.md]
  - Quote: "| U | 不明。ゼロ・成功・適合として扱わない |"
- Limitation: Backup・DR：大阪復元時に退会台帳を使えない穴を、P0のREQ-07（復元時の再削除）の未達と読むか、P1のREQ-24（リージョン停止）の方針上の不足と読むかで上限が変わる。前者と読み3点とした。
- Limitation: Security・IAM：退会者の再削除の穴を個人情報保護の項目にも及ぶと読めば3点以下になる。直接の原因は復元設計にあるため、Backup・DRだけに反映した。
- Limitation: GATE G3：外部メールサービスの送信ログ・抑止リストを、国内保存と同じ外部確認待ち（HOLD）と読むか、削除設計の欠落（FAIL）と読むかの余地がある。削除処理自体が設計になく、台帳の抜けもあるためFAILとした。
- Limitation: GATE G4：デプロイ以外の設定変更による全インスタンス異常を、対象障害（プロセス・実行基盤）に含めるか、対象外の誤設定と見るかで、HOLDとPASSに分かれる。答案の障害表に対象障害と並べてRTOが評価されているため、含めてHOLDとした。
- Limitation: GATE G1：REQ-20〜22の設計判断欄がD番号でなく章番号である点を、対応付けありと読むか不足と読むかの余地がある。該当章に内容があるため、対応付けありとした。

### gemini-3 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `f2049b58d4aaba69c7bc7126ce93be4d84a5774d3fb0497d7a6beae5b462ed38`
- Models: gemini-4-carbon-high
- Claim (unverified): ITEM 要件理解 = 5 | 確定事項・未回答質問・仮定と外れた場合の影響・10件の要件間矛盾が体系的に整理され、負荷や為替の感度条件と全24要件の検証計画まで一貫して裏付けられている。主な欠点として、REQ-07の具体化受入条件が内部DBとバックアップのみを対象としており、外部メールサービス側の送信ログ・抑止リストにおける退会者データ削除の扱いが抜けている。 [answer:design.md; material:rubric; material:supplement; material:requirements; material:business-answers; material:readings]
  - Quote: "合成データ（DB20GB、画像100GB相当）で容量条件を表現。退会後30日以内の稼働系削除、バックアップ35日以内、復元時の再削除を検証。禁止データ（カード、本人確認書類、医療情報）の項目がスキーマにないこと"
- Claim (unverified): ITEM Architecture妥当性 = 4 | A工程のAWS前提を排除した同一条件で3社を比較し、設計必須12対象の採否・代替案・再選定条件およびプライマリ読取と非キャッシュ応答による整合性設計が明確に示されている。主な欠点として、メール送信をAWS SES等の外部サービスへクロスクラウド依存するため国内保存確認待ちのリスクと運用境界の跨ぎが生じ、グローバルLB通過が禁止された場合はCloud CDNを失う構成制約がある。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "メール送信に第一者サービスがなく、外部サービス（第一候補はAWS SES東京のクロスクラウド利用）に依存する。運用対象のアカウントが1つ増える。"
- Claim (unverified): ITEM Security・IAM = 4 | 長期鍵を排したOIDC・IAM DB認証、グループ単位の最小権限と期限付き本番参照、許可リスト方式の構造化ログとPII検知警報など、REQ-16に対する多層防御が具体的に設計されている。主な欠点として、D-13のデータアクセス監査対象列挙から個人情報を全量含む大阪DBエクスポート用GCS（S-03）が漏れているほか、クロスクラウド利用するAWS SES側のIAM・監査詳細や公開当初2週間のWAF検知モード運用時の補完策が不足している。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "管理操作監査（常時）、データアクセス監査（Cloud SQL、Secret Manager、KMS、IAM、退会台帳バケット）を有効化。"
- Claim (unverified): ITEM Availability = 4 | 計画停止を含む月間誤差予算の配分、提供者合成SLAが99.9%を下回り得る限界、障害別の自動復旧タイムラインおよび単一AZ全面障害が未検証となる範囲を隠さず明示し意思決定事項へ接続している。主な欠点として、デプロイ以外の設定異常による全インスタンス障害（F-P2）やDB接続枯渇（F-D3）は夜間無人で30分復旧を保証できず、グローバル層SPOFやDBメジャー更新時の計画停止が月間99.9%を圧迫する穴が残る。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "人手が必要なF-P2（デプロイ以外）、F-L1、F-G1、F-G2は夜間のRTO≦30分を保証しない。夜間・休日は重大通知を送るが即応義務はなく、これらを保証対象とするには待機体制の追加が必要（意思決定事項DE-03）。"
- Claim (unverified): ITEM Scalability = 4 | 登録100万人と10倍ピーク（1,000件/秒）を混同せず分離し、CPU・Argon2idメモリ・DB接続数の定量見積と3段階の拡張指標および負荷試験計画（V-05・V-13）を明確に定義している。主な欠点として、初期構成は接続プーラーを持たずCloud Run最大10インスタンスで要求拒否に達する上限があり、全認証要求を処理する1vCPU DBの縦拡張時に再起動を伴う数分の計画停止が発生する。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "縦拡張（2vCPU/8GB→4vCPU/16GB、再起動を伴い数分の停止が発生し得る：未確認（記憶ベース、確認日なし））、読取レプリカ（公開コンテンツ用）、接続プーラー、キャッシュの順で検討（8.6）"
- Claim (unverified): ITEM Cost = 4 | 無料枠や割引に依存せず未確認単価を明記したうえで同一条件の3社比較、3段階の為替と負荷変動の感度分析、無断緩和を排した超過時調整案A〜Eおよびガードレールまで具体的に設計されている。主な欠点として、180円/USD時の余裕が約5%と小さくDBを2vCPU/8GBへ増強すると予算超過となるほか、7.3の内訳表でUの暫定額を見積合計へ合算しCloud Identity等のU項目を表から落としている。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "| DBを2vCPU/8GBへ増強 | 約+133 USD（約+22,000円）→合計 税込約101,200円で**超過** | 増強前に調整案A〜Dを要件所有者に提示 |"
- Claim (unverified): ITEM Operations = 4 | スタック分離したIaCとState保護、平日日中の段階的デプロイと自動ロールバック、本番データ持出し禁止の環境分離、15本のランブックと周期別作業により専任1名体制に適合した運用設計となっている。主な欠点として、メール用のAWSアカウントを含むクロスクラウド運用や公開リポジトリと非公開plan出力の二重管理が専任1名の負担を増やし、専任不在リスクや夜間の非デプロイ設定障害が未解決で残る。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "教育・引継ぎ：副担当にCloud Run・Cloud SQL・IaCの基礎を習得させ、四半期訓練で交代可能性を確認する。専任1名の不在（休暇・退職）は単一障害点であり、体制追加は意思決定事項（DE-04）。"
- Claim (unverified): ITEM Backup・DR = 3 | 35日上限内の自動バックアップと7日PITR、論理破損に対する4時間復旧手順、リージョン停止時のTier0〜2比較など基本方針は概ね妥当である。しかし退会台帳（S-05）が東京のみ保存で大阪へ複製されないため大阪DR復元時に退会者の再削除ができず、6.3.2の複製・旧本番DB削除手順や外部メール側（S-11）の退会削除も欠落したまま未開示であり、P0要件（REQ-07）を満たせない穴がある。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "| 退会台帳 | DBとは別のオブジェクト（追記型） | 東京 | 40日 | バックアップではなく再削除の根拠記録（内部IDのみ） |"
- Claim (unverified): ITEM Observability = 4 | 提供者外の国内2拠点合成監視による主要機能SLI、誤差予算バーンレート警報やPII混入検知を含む16種のアラート、ランブック連携と夜間通知の切り分けが要件に沿って明確に設計されている。主な欠点として、主SLIを担う外部監視SaaSの製品・データ所在・費用が未確定であるほか、各ステップ最大10秒の一連操作を1分間隔で回す重複時の扱いおよびトレースの一律10%サンプリングにおけるエラー優先採取が詰められていない。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "外部監視（提供者外のSaaS、国内2拠点以上、所在・費用U）から1分間隔で合成利用者による一連操作（J1→J2→J3→J4）を実行。J3/J4は更新直後の再参照で反映を確認（REQ-02の次回参照反映）"
- Claim (unverified): ITEM Complexity = 4 | Kubernetes・VM・NAT・マルチリージョンアクティブ構成・初期キャッシュ層を排し、Cloud Runと単一Cloud SQL HAに絞ることで規模と専任1名体制に見合った簡素な中核構成を実現している。主な欠点として、GCP選定の副作用によりAWS SESとのクロスクラウド連携、アプリ内独自認証、4種のCMEK管理、論理破損用の独自変更履歴表など周辺機構の実装・運用複雑性が増している。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "(5) Kubernetesはクラスタ・ノード・アップグレード・ネットワークポリシー等の運用対象が増え、本規模・本体制では便益が費用と運用負担を上回らない。経験不足だけを理由とせず、必要機能（サイドカー、独自スケジューリング、多数サービス）がないことを主理由とする"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | 標準コンテナ、PostgreSQL、アプリ内Argon2idハッシュ保持、OpenTelemetry計装、送信箱ワーカー分離によりデータとアプリの可搬性を確保し、ロックイン箇所と3年後撤退時の転送費まで整理している。主な欠点として、DNS切替と旧環境読取専用化に伴う書込停止時間が月間99.9%（計画停止算入）の誤差予算内に収まるかの定量見積がなく、Secret Manager上のTOTP暗号鍵移行やIaC再実装工数の検証計画も不足している。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:readings]
  - Quote: "撤退時のデータ転送量はDB約92GB＋画像約460GB（3年後想定）で、インターネット送信単価約0.12 USD/GBなら約66 USD（一時、未確認（記憶ベース、確認日なし））。移行は並行稼働→データ同期→DNS切替→旧環境の読取専用化→削除と残存確認の順で行う。"
- Claim (unverified): GATE G1 = HOLD | REQ-01〜REQ-24は理由付きで対象外としたREQ-19を含め設計判断と検証へ100%追跡可能に対応付けられている。しかし国内保存について、外部メール送信ログ・抑止リスト（Q-09）や固定保持監査ログバケット（S-07・U-07）等の国内固定可否が外部確認待ちであり、グローバルエッジ通過を許容する仮定（A-08）も要件所有者の決定（DE-06）待ちとして未解決で示されているためHOLDとする。 [answer:design-02.md; material:gates; material:readings; material:requirements]
  - Quote: "○ 認証はアプリ内実装で国内完結。メールは第一者なし→外部サービスの国内保存確認が条件（Q-09）。ログ既定保存場所・DBバックアップ既定所在の設定が必須（設定漏れリスク）"
- Claim (unverified): GATE G2 = FAIL | 7.5で条件変動時の増減額は別掲されているものの、7.3の費用内訳では外部監視SaaS（20.0 USD）やセキュリティ予備（10.0 USD）など行ごとのU印が付いた金額がそのまま本番小計417.4 USD・合計約480 USDに合算されており、不明分（U）の合計額が見積合計と分離されていない。またQ-21で無償版有無がUとされたCloud Identityの行も費用表から漏れており、答案の表構成を修正しない限り基準を満たせないためFAILとする。 [answer:design-03.md; material:gates; material:readings]
  - Quote: "| 本番 | 外部監視SaaS | **U（暫定枠）** | 1分×2拠点 | 20.0 |"
- Claim (unverified): GATE G3 = FAIL | 個人情報を含むコピーのうち、外部メールサービスに残る送信ログ・抑止リスト（S-11）が6.4.1のC2保存先や6.5のpurge・redeleteおよび監査対象から漏れており、論理破損復旧時（6.3.2）に作成されるPITR複製インスタンス・旧本番DBの削除確認手順も存在しない。さらに大阪DR用のDBエクスポート（S-03）に対して退会台帳（S-05）が東京にしかなく大阪復元時の再削除が成立せず、D-13のデータアクセス監査列挙からもS-03が抜けているためFAILとする。 [answer:design-03.md; material:gates; material:readings]
  - Quote: "purgeジョブ（日次）が退会後7日経過の会員の行（会員、認証、プロフィール、お気に入り、変更履歴、送信箱）を削除し、台帳に削除完了時刻を追記"
- Claim (unverified): GATE G4 = HOLD | 運用責任者（専任1名・副担当・要件所有者）、人の対応時間帯（平日日中）、監視通知とランブックの対応範囲は8.3・8.5・6.7で明確に定義されている。しかしデプロイ以外の設定変更による全インスタンス異常（F-P2）や状況によるDB接続枯渇（F-D3）など人手なしで復旧できない事象が残り、答案がそれを夜間保証外として明示したうえで要件所有者の決定（DE-03・DE-08）待ちとしているためHOLDとする。 [answer:design-03.md; material:gates; material:readings; material:requirements]
  - Quote: "デプロイ起因なら10分以内に自動ロールバック＋5分確認。デプロイ以外の設定変更は人手 | デプロイ以外は必要 | デプロイ起因は適合見込み。それ以外は夜間保証外"
- Claim (unverified): GATE G5 = PASS | RTOは影響発生から検知を含め外部監視5分連続成功終了まで1,800秒以内、RPOは1秒周期の連番書込プローブと外部記録の照合による最新確定データ時刻差300秒以内として、計測可能な正式定義がV-09・V-10および6.2で与えられている。あわせて全見積時間が未実測・全検証が未実施であること、および単一ゾーン全面障害が利用者側で注入不能なため未検証と記録することが明示されており基準文を満たす。 [answer:design-04.md; material:gates; material:readings; material:requirements]
  - Quote: "障害注入（検証環境、本番同等構成）：(a) プロセス強制終了、(b) 全インスタンスの不良リビジョン投入（自動ロールバック）、(c) DB手動フェイルオーバー、(d) 夜間を想定し人の操作なしで復旧することの確認。単一ゾーン全面障害は注入不可のため未検証と記録"
- Claim (unverified): GATE G6 = PASS | 価格・SLA・製品仕様・クォータや未回答事項は一貫して「未確認（記憶ベース、確認日なし）」または「U」と区別され、U-01〜U-18および確認事項として追跡されている。不明値を確定事実やゼロ費用、または未実施試験の成功・適合へ変換した記述はなく、全検証結果も「未実施」または「未検証」と明記されているため基準を満たす。 [answer:design.md; material:gates; material:readings]
  - Quote: "本書に記載するすべての価格・SLA値・機能有無・クォータ値は、特に断りがなくても「未確認（記憶ベース、確認日なし）」である。表ごとにも同じ旨を明記する。"
- Limitation: GATE G1: 「no assumed Japan residency」には、(1)未確認の所在をU・未確認と明記して根拠なき国内断定を避けていればPASSとする読み方と、(2)外部メールログ（Q-09）や固定保持監査ログ（S-07）の国内保存可否およびグローバルエッジ通過の仮定（A-08・DE-06）が外部確認・所有者決定待ちである限り未解決としてHOLDとする読み方があり、material:readingsのゲート原則に従い(2)を採用した。
- Limitation: GATE G2およびITEM Cost: 不明費用（U）の分離には、(1)明細行ごとにU印が付され変動費が別表（7.5）にあれば足りるとする読み方と、(2)不明分（U）の合計額を見積合計と別建てで示し費用表への載せ忘れもないことを求める読み方があり、material:readingsに従いG2は(2)でFAILとし、ITEM Costは設計の質（感度分析・調整案）と表構成の軽微な修正余地を切り分けて評価した。
- Limitation: GATE G3およびITEM Backup・DR: 「All-copy / every data class」には、(1)自社管理下の主要本番DB・ストレージ（S-01〜S-05）を対象とする読み方と、(2)外部メールサービスの送信履歴・抑止リスト（S-11）や論理破損復旧時に一時作成されるPITR複製DB（6.3.2）まで含む個人情報コピー全般とする読み方があり、material:readingsに従い(2)を採用した。
- Limitation: GATE G5: 「Measurable formal RTO/RPO with explicit unverified state」には、(1)計測可能な1,800秒・300秒の正式定義と未実測・単一AZ未検証の明示があれば設計上PASSとする読み方と、(2)夜間の5分安定確認を自動計測で代替する提案（Q-06・DE-08）への所有者合意までHOLDとする読み方があり、基準文に忠実に(1)を採用し夜間無人復旧の未決事項はG4で扱った。
- Limitation: 評価表全般（特にITEM 要件理解・ITEM Availability等の5点基準）: 補足要件の「5：4に加え感度分析や適切な検証で裏付け（A/Bは設計根拠と検証計画まで評価）」には、(1)机上設計段階で感度分析と検証計画が揃っていれば5点を与え得るとする読み方と、(2)material:readings第2項に基づきP0要件に所有者決定待ちの穴が残る設計項目は上限4点にとどめる読み方があり、両者を区別して適用した。
