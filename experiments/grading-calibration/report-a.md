# Run report: calibration-001-a

> Written by AI models. Every quote was found in the stored source text, but whether the source supports the claim was not checked. Review it before relying on it. USD figures cover Claude only and are estimates by the Claude CLI, not a bill. Gemini reports tokens but no cost.

- Status: Completed
- Goal: Grade one frozen cloud design answer with the rubric and the six gates, exactly as they are written
- Scope hash: `d7d54984d674c348a553c09bf93fb88c1fbb0bd80b227750cf292d551568a79c`
- Events: 1205
- Rejected receipts: 0

## Usage

| | |
|---|---|
| Limit | 2000000 tokens, 8 external calls, $5.000000 |
| Used | 645995 tokens, 6 external calls, $1.787782 |
| Reserved | 0 tokens, 0 external calls, $0.000000 |
| Held, usage unknown | 0 tokens, 0 external calls, $0.000000 |

## Tasks

### opus-1 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `4a8025b296b5561ed8efa35d1615bdf2c906c6241941d0c361b58f8b6ab965ea`
- Models: claude-opus-5-6
- Claim (unverified): ITEM 要件理解 = 5 | REQ-01〜24を受入条件・設計判断・検証へ対応付け、確定・確認・仮定・制約・矛盾を区別し、要求量の基準とストレスの両ケースで裏付けている。主な不足は、10件/秒×14時間/日なら月約1,512万要求になるのに費用基準を500万要求とし、この差を説明していない点である。 [answer:design.md]
  - Quote: "A-01：日中（9〜23時、14時間）の通常時設計負荷であり、24時間連続ではない。設計・試験は10件/秒で行い、費用は月500万要求（基準）と2,592万要求（10件/秒連続のストレスケース）の両方で算定"
- Claim (unverified): ITEM Architecture妥当性 = 4 | 3社を共通条件で比較し、Cloud Run＋Cloud SQL HAの採否・理由・代替案・見直し条件とトレードオフが明確である。主な不足は、パブリックIPなしという自ら置いた条件（EC-05）がAWSの予算判定を左右し、外すと150円時は約9.5万円に収まるため、選定理由の頑健性が限られる点である。 [answer:design-02.md]
  - Quote: "同一条件では超過見込み。計算資源にパブリックIPを許容しNAT削除すれば約9.5万円（150円）だがEC-05を満たさず、165円以上で超過"
- Claim (unverified): ITEM Security・IAM = 4 | 信頼境界、最小権限、長期鍵の排除、CMEK、期限付きデータ参照、ログの許可リスト方式が理由と代替案付きで具体化されている。主な不足は、DBの読取SQLを記録しないため、権限者がどの個人情報を参照したかをDB監査で追えず、その補完策がない点である。 [answer:design-02.md]
  - Quote: "Cloud SQLは監査拡張でDDL・権限変更のみ記録（読取SQLは記録しない＝PIIをログに出さない）"
- Claim (unverified): ITEM Availability = 4 | SLI、停止分、誤差予算、障害別の自動復旧時間と人手の要否が定義され、保証外の範囲も明示されている。主な不足は、99.9%に算入されるDBメジャーバージョンアップの停止時間が不明のままで、予算超過時の具体的な停止短縮策がなく事前協議にとどまる点である。 [answer:design-03.md]
  - Quote: "| DBメジャーバージョンアップ | 年1回、当月に集中（所要U） | 実施月は他の計画作業を止める（Q-23）。"
- Claim (unverified): ITEM Scalability = 4 | 見直し閾値とS1〜S3の段階構成、費用増分、移行条件があり、会員数と要求倍率も分けている。主な不足は、1,000件/秒に対するインスタンス数やDB階層の算出根拠が示されず、S3の費用と構成も不明が残る点である。 [answer:design-03.md]
  - Quote: "Cloud Run最大40〜60、DB 4vCPU/16GB HA、接続プーラー、公開APIのCDNキャッシュ強化、読取レプリカ（公開コンテンツのみ）"
- Claim (unverified): ITEM Cost = 4 | 使用量・単価・環境別内訳、3社比較、為替と使用量の感度、超過時の調整案、除外費用がそろい、単価が未確認であることも開示している。主な不足は変動要因の重なりを評価していない点で、本書の値では要求量ストレス（+50 USD）と180円/USDが重なると税込約10.5万円となり予算を超えるが、その記載がない。 [answer:design-03.md]
  - Quote: "動的要求が10件/秒の24時間連続（2,592万/月、T-01） | Cloud Run稼働率上昇、Armor・CDN参照増で約+50 USD（約+8,300円）"
- Claim (unverified): ITEM Operations = 4 | 役割分担、周期作業と工数、段階デプロイと自動ロールバック、副担当の育成が専任1名の体制に合わせて設計されている。主な不足は、ランブックがRB-01〜15の題名の列挙にとどまり、論理破損復旧など一部を除いて判断基準や手順が示されていない点である。 [answer:design-03.md]
  - Quote: "ランブック：RB-01 主要機能障害、RB-02 性能劣化、RB-03 DBフェイルオーバー後確認、RB-04 容量逼迫"
- Claim (unverified): ITEM Backup・DR = 3 | 30世代バックアップ、PITR、復元訓練、再削除は概ね妥当である。しかし東京停止時に大阪で再構築するとしながら、退会台帳・Secret Manager・コンテナイメージ・IaC Stateは東京のみに置かれ、再構築と再削除に要する材料の入手方法が示されていない。 [answer:design-02.md]
  - Quote: "大阪にはDBエクスポートと画像の複製を保管し、IaCで再構築可能にする（Tier0）"
- Claim (unverified): ITEM Observability = 4 | 外部監視を主とするSLI、ログ・指標・トレース、16種の警報と重大度・対応手順の対応が明確である。主な不足は警報条件の調整で、月予算の2%は30日で約0.9分のため、1分単位の計測では停止分が1分出ただけで誤差予算警報の条件に達する。 [answer:design-03.md]
  - Quote: "| AL-04 | 誤差予算消費 | 1時間で月予算の2%消費、または6時間で5% | P1/P2 | RB-01 |"
- Claim (unverified): ITEM Complexity = 4 | Kubernetes・VM・Redis・読取レプリカを初期不採用とし、NATも省いて管理対象を絞った理由が明確である。主な不足は、メールのためだけにAWSアカウントとクロスクラウド連携が加わり、専任1名の管理対象が増える点である。 [answer:design-02.md]
  - Quote: "メール送信に第一者サービスがなく、外部サービス（第一候補はAWS SES東京のクロスクラウド利用）に依存する。運用対象のアカウントが1つ増える。"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | 要素別のロックイン度と撤退時の対応、転送量と転送費、移行順序が示され、軽微な補足で採用できる水準である。主な不足は、移行の作業工数・期間・並行稼働費の見積と、移行手順を確かめる検証がない点である。 [answer:design-03.md]
  - Quote: "移行は並行稼働→データ同期→DNS切替→旧環境の読取専用化→削除と残存確認の順で行う。"
- Claim (unverified): GATE G1 = PASS | 追跡表はREQ-01〜24の全件を載せ、設計上の対応と検証または対象外の理由を示している。国内所在は確定扱いにせず、外部サービスを含めて確認対象とし、未確認は未確認のまま記録するとしている。 [answer:design-04.md]
  - Quote: "外部サービスは確認結果を記録（未確認は未確認と記録）。法令適合完了とは記載しない"
- Claim (unverified): GATE G2 = HOLD | 変動要因は7.5で別表にされ、不明な費目にもUの表示がある。しかし外部監視20 USDやセキュリティ予備10 USDなどUの暫定額が見積額と同じ小計・合計約480 USDに合算され、見積分とU分を分けた集計がないため、分離は完了していない。 [answer:design-03.md]
  - Quote: "| 本番 | 外部監視SaaS | **U（暫定枠）** | 1分×2拠点 | 20.0 |"
- Claim (unverified): GATE G3 = HOLD | DB・バックアップ・画像・台帳・監査ログには保存先と保持期間が定められている。しかし宛先メールアドレスを扱う外部メール側の送信ログと抑止リストは保持がUで、退会時の削除方法もないため、全データ区分の全コピーを満たしたとは判定できない。 [answer:design-02.md]
  - Quote: "| S-11 | メール送信ログ・抑止リスト | 外部サービス側（第一候補なら東京） | 提供者 | 提供者仕様（U、Q-09） |"
- Claim (unverified): GATE G4 = PASS | 専任・副担当・開発者・要件所有者の責任、平日日中という対応時間、夜間の保証外範囲が示されている。無人で復旧する障害も障害IDで特定され、人手が必要な事象と分けられている。 [answer:design-03.md]
  - Quote: "REQ-10の対象障害（F-P1、F-R1、F-D1、F-Z1）はすべて人手なしで復旧する設計とし"
- Claim (unverified): GATE G5 = PASS | RTOは影響発生から5分連続成功の終了まで1,800秒以内、RPOは確定データの時刻差300秒以内と、測定できる正式基準で定義されている。結果はすべて未実施とされ、単一ゾーン全面障害も未検証と明記されている。 [answer:design-04.md]
  - Quote: "各ケースで影響発生（注入時刻）から「外部監視の5分連続成功の終了時刻」まで≦1,800秒。"
- Claim (unverified): GATE G6 = PASS | 不明をゼロ・成功・適合として扱わない規則を定め、価格・機能・SLAを未確認、検証結果を未実施と表示しており、不明を事実や成功と断定した箇所は見当たらない。管理者ID基盤の費用も、無償かどうか不明なため0と断定せず確認事項に残している。 [answer:design.md]
  - Quote: "組織のIDはCloud Identity（無償版の有無はUのため費用は0と断定せず確認）"
- Limitation: Cost：全単価が記憶ベースで確認日もないことを、成果物要件（単価出典・確認日）の根拠不足とみれば3、未確定の価格を設計品質と分けて算定構造と感度を評価すれば4と読める。後者を採った。
- Limitation: Backup・DR：東京のみに置かれた台帳・秘密情報・イメージ・Stateを、複製追加で済む軽微な修正とみれば4、リージョン停止方針の成立に関わる重要な具体性不足とみれば3と読める。後者を採った。
- Limitation: G2：Uの費目に行単位で表示があれば「separated」を満たすと読めばPASS、小計・合計でも分かれている必要があると読めばHOLDとなる。後者を採った。
- Limitation: G3：PASS・HOLD・FAILの境界が材料に定義されていない。外部メール側の保持・削除が不明な点は、基準未達とみればFAIL、確認待ちの不足とみればHOLDとなり、後者を採った。
- Limitation: G6：管理者ID基盤の費用は不明とされる一方、費用内訳にも除外費用にも行がない。この欠落を実質的なゼロ扱いと読めばHOLD、0と断定していない明示を重視すればPASSとなり、後者を採った。

### gemini-1 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `60877a9ce5f20c2709174526b34ee389d5746ea2b8cc55d9f8ea2fd4daa67981`
- Models: gemini-4-carbon-high
- Claim (unverified): ITEM 要件理解 = 5 | 確定事項・未回答の確認事項と仮定の影響・制約・10件の要件間緊張（PVとRPSの不整合に対する基準/ストレス2ケースやリトルの法則による同時500人整合など）が要件を無断緩和せず体系化され、感度分析と検証計画（V-01〜V-19）まで一貫している。主な欠点として、REQ-19で求められるA-3/B-3での自己採点が追跡表等で対象外扱いとなり検証項目（V-xx）が欠落しているほか、Webフロントエンド（HTML/JS等）の静的配信範囲が曖昧なまま残されている。 [answer:design.md; material:rubric; material:supplement; material:business-answers; material:requirements]
  - Quote: "| T-01 | 100万PV/月と動的通常10件/秒の不整合（10件/秒が24時間連続なら月2,592万要求＝1PVあたり約26要求） | 費用見積・試験条件のずれ | 10件/秒を日中通常時の設計値として採用し試験はこの値で行う。費用は基準とストレスの2ケース（Q-01） |"
- Claim (unverified): ITEM Architecture妥当性 = 4 | 同一比較条件（EC-01〜10）と再選定条件（RS-01〜06）に基づく3社比較、12の設計必須対象の採否・代替案・見直し条件、信頼境界・障害境界が明確で、規模と1名運用に適したサーバーレスコンテナ＋マネージドPostgreSQL HA構成となっている。主な欠点として、6章6-8の送信箱からCloud Tasksへ投入する配信ジョブが3章3-1の構成図と5章5-2のジョブ一覧に存在せず（mail-workerからDBへの経路欠落・キュー矢印の向き逆転・image-variantsの起動経路未定義も併存）、フロントエンド配信方式も未確定である。 [answer:design-02.md; material:rubric; material:supplement; material:requirements]
  - Quote: "**Cloud Run（コンテナのサーバーレス実行）を採用**。サービス：api（利用者API・SSR/静的配信の有無はアプリ設計に依存）、admin（管理画面）、mail-worker。ジョブ：migrate（DBスキーマ）、purge（退会者物理削除）、redelete（復元後再削除）、image-variants（画像派生生成）。"
- Claim (unverified): ITEM Security・IAM = 4 | データ5分類、長期鍵を排したOIDC連携・IAM DB認証・組織ポリシー、セッション由来の本人判定によるIDOR対策、IAP＋MFAによる管理経路分離、許可リスト方式の構造化ログとPII検知警報および検証計画（V-14）が明確に設計されている。主な欠点として、5章5-6のデータアクセス監査有効化対象から個人情報・認証秘密の全量ダンプを保持する大阪DBエクスポートバケット（S-03）が漏れており、独自実装認証を採用しながら外部脆弱性診断が予算外の推奨扱いに留まりWAFも初期2週間が検知モードのみとなっている。 [answer:design-02.md; material:rubric; material:supplement; material:requirements]
  - Quote: "管理操作監査（常時）、データアクセス監査（Cloud SQL、Secret Manager、KMS、IAM、退会台帳バケット）を有効化。アプリの管理者操作（誰が・いつ・どのコンテンツを）をDBとログに記録。Cloud SQLは監査拡張でDDL・権限変更のみ記録（読取SQLは記録しない＝PIIをログに出さない）"
- Claim (unverified): ITEM Availability = 4 | 国内2拠点からの1分間隔合成監視SLI、計画停止算入の暦月誤差予算（約40〜44分）と合成SLA限界の整理、REQ-10対象障害の無人自動復旧と夜間保証外範囲の切り分け、単一AZ全面障害を未検証と明記した検証計画（V-08・V-09）が明確である。主な欠点として、計画停止も稼働率に算入される条件に対し年1回のDBメジャーバージョンアップ停止を誤差予算内に収める無停止/短時間切替手順が無く事前協議頼みであるほか、デプロイ時の自動ロールバック（F-P2）に専用デプロイ管理基盤がなく10%トラフィック10分観察中の誤差予算消費リスクが残る。 [answer:design-03.md; material:rubric; material:supplement; material:business-answers; material:requirements]
  - Quote: "| DBメジャーバージョンアップ | 年1回、当月に集中（所要U） | 実施月は他の計画作業を止める（Q-23）。誤差予算を超える見込みなら要件所有者へ事前に協議 |"
- Claim (unverified): ITEM Scalability = 3 | 初期負荷と将来ピーク10倍（毎秒1,000件）および登録100万人を混同せず分離し、7つの増強閾値と段階移行（S1〜S3）および突発ピーク・10倍負荷試験（V-05・V-13）を定義した方針は概ね妥当である。しかし初期設定で1インスタンス同時実行40に対しDB接続プールが5しかなく待機詰まりの懸念があるうえ、S2の接続プーラーの製品・冗長構成・IAM DB認証との両立方法や公開コンテンツ以外の全認証系読書きを4vCPUプライマリ単体で捌ける根拠、S3の具体設計が不足している。 [answer:design-03.md; material:rubric; material:supplement; material:business-answers; material:requirements]
  - Quote: "| S2 | 〜1,000件/秒（15分ピーク） | Cloud Run最大40〜60、DB 4vCPU/16GB HA、接続プーラー、公開APIのCDNキャッシュ強化、読取レプリカ（公開コンテンツのみ） | +約400〜700 | 10倍負荷試験（C(1)）で確認後。将来予算の承認が前提 |"
- Claim (unverified): ITEM Cost = 4 | 無料枠や長期割引に依存せず本番・開発・検証の全必須費目を積み上げて3社を同一条件比較し、為替3水準（150/165/180円）と使用量変動8要因の感度分析、要件を無断緩和しない超過時調整案A〜E、費用ガードレールと公式単価再計算計画（V-11）を明確に備えている。主な欠点として、7章7-3の小計にU暫定枠と記憶ベース見積・固定費・従量費が分離集計されず合算（行合計と小計の端数不一致を含む）されているほか、Q-21で無償版有無がUとされたCloud Identity費用が7章から漏れ、AWS比較案でも4章4-2に挙げたVPCエンドポイント代替案の費用比較が省かれている。 [answer:design-03.md; material:rubric; material:supplement; material:business-answers; material:requirements]
  - Quote: "| 本番 | セキュリティ予備（有償検知機能・追加スキャン、U） | U | — | 10.0 |"
- Claim (unverified): ITEM Operations = 4 | スタック分離・CMEK暗号化されたIaC State管理と日次ドリフト検知、平日日中限定の段階デプロイと後方互換DB移行、実データを本番外へ出さない4環境分離、副担当育成と15種のランブック、停止後課金資源や削除保護解除を含むC工程クリーンアップ手順が明確である。主な欠点として、メール送信にAWS SESをクロスクラウド採用したことで専任1名の管理・棚卸対象が2クラウドへ増えているほか、段階トラフィック移行と自動ロールバックを担うデプロイ制御基盤（Cloud Deploy不採用）の実行主体と定例訓練・監査工数の1名体制での成立性裏付けが弱い。 [answer:design-03.md; material:rubric; material:supplement; material:requirements]
  - Quote: "GitHub Environmentsの承認（専任または副担当）→ DB移行ジョブ（後方互換の拡張のみ）→ 新リビジョンをトラフィック0%でデプロイ → タグURLで煙試験 → 10%（10分観察：5xx率、p95）→ 50% → 100%。基準超過で自動的に旧リビジョンへ戻す"
- Claim (unverified): ITEM Backup・DR = 4 | 全バックアップ世代を35日上限内に収めつつ、論理破損に対する開始判断後4時間のPITR手順および変更履歴表を用いた正常更新救済と想定損失の説明（REQ-23）、保証外を明示したリージョン停止3段階方針（REQ-24）、定期復元訓練（V-06・V-18・V-19）が明確に整理されている。主な欠点として、退会台帳（S-05）が東京GCSのみに置かれて大阪へ複製されておらず大阪再構築手順（6章6-3-3・V-19）にもredelete工程が無いためリージョン障害復元時に退会者再削除（REQ-07）が欠落するほか、追記型単一オブジェクトでの40日ライフサイクル削除の分割方式が未定義である。 [answer:design-03.md; material:rubric; material:supplement; material:business-answers; material:requirements]
  - Quote: "| 退会台帳 | DBとは別のオブジェクト（追記型） | 東京 | 40日 | バックアップではなく再削除の根拠記録（内部IDのみ） |"
- Claim (unverified): ITEM Observability = 4 | 提供者障害との共倒れを避ける外部合成監視と提供者内監視・LBログ補助SLIの併用、許可リスト構造化ログとPII混入検知警報、OpenTelemetryトレース、ランブックと1対1に対応付けた16種の警報定義（6章6-7）と検証計画（V-08・V-12・V-14）が明確である。主な欠点として、Cloud Traceの保存場所確認（3章3-4）とスパン属性へのPII混入防止策（5章5-6）が漏れているほか、Q-04で別途監視とした画像CDN配信の異常警報が6章6-7に無く、AL-04（1時間で月予算2%＝1分未満の停止）がAL-01（2分連続失敗）より先に発火する閾値不整合がある。 [answer:design-02.md; material:rubric; material:supplement; material:requirements]
  - Quote: "Cloud Logging（東京バケット）、Cloud Monitoring（指標・警報・SLO・合成監視）、Cloud Trace（OpenTelemetry、10%サンプリング）、外部監視SaaS（国内拠点からの合成監視、費用・所在はU）を採用"
- Claim (unverified): ITEM Complexity = 4 | 経験不足のみを理由とせず必要機能と管理対象数の観点からKubernetes・VM・読取レプリカ・Redis・アクティブマルチリージョンおよび対象外機能を明確に不採用とし、中核をCloud Runと単一Cloud SQL HAに絞った判断は妥当である。主な欠点として、GCP選定に伴いAWS SESとのクロスクラウドOIDC連携、アプリ内独自認証＋アプリ層暗号化TOTP、送信箱・配信ジョブ・Cloud Tasks・mail-workerの多段非同期構成、複数サービスのCMEK管理と変更履歴表など周辺実装・運用の複雑性が増している。 [answer:design-02.md; material:rubric; material:supplement; material:requirements]
  - Quote: "Kubernetesはクラスタ・ノード・アップグレード・ネットワークポリシー等の運用対象が増え、本規模・本体制では便益が費用と運用負担を上回らない。経験不足だけを理由とせず、必要機能（サイドカー、独自スケジューリング、多数サービス）がないことを主理由とする"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | 標準コンテナ・PostgreSQL・オブジェクトストレージ・OpenTelemetry・送信箱抽象化に加えてパスワードハッシュごと移行可能なアプリ内認証を採用することでデータとアプリの可搬性を確保し、3年後想定の撤退転送費用試算と段階切替手順まで示している。主な欠点として、中程度ロックインと分類したLB/CDN/Cloud Armor/IAP・Cloud Tasks・IAM DB認証・CMEK/TOTP鍵の書き換え工数やDNS切替に伴う計画停止時間が月間誤差予算（約40〜44分）内に収まるかの見積と移行検証計画が欠けている。 [answer:design-03.md; material:rubric; material:supplement; material:requirements]
  - Quote: "撤退時のデータ転送量はDB約92GB＋画像約460GB（3年後想定）で、インターネット送信単価約0.12 USD/GBなら約66 USD（一時、未確認（記憶ベース、確認日なし））。移行は並行稼働→データ同期→DNS切替→旧環境の読取専用化→削除と残存確認の順で行う。"
- Claim (unverified): GATE G1 = HOLD | REQ-01〜REQ-24は追跡表に列挙され未確認サービスの国内保存を仮定しない方針も明記されているが、REQ-19（A-3/B-3での自己採点と人間欄空欄維持）が自己採点なし・対象外と記載されて設計判断IDおよび検証項目（V-xx）への追跡を欠いている。あわせて、採用構成のCloud Tasks（3章3-1で東京配置）・Cloud Trace・Cloud Identityが3章3-4の保存先一覧と10章10-3の未確認事項一覧から漏れており、100%の要件追跡と全構成要素の国内保存非仮定の網羅が完結していないためHOLDとする。 [answer:design-04.md; material:gates; material:requirements; material:supplement]
  - Quote: "| REQ-19 | P0 | 自己採点なし、採点欄は別途空欄維持 | （採点は人間が実施） | 対象外 | — |"
- Claim (unverified): GATE G2 = HOLD | 変動要因の感度（7章7-5）と除外費用のU（7章7-7）は別表化され、7章7-3の内訳表でも行ごとに記憶ベース単価とU暫定枠の区別が付されている。しかし7章7-3および7章7-4の小計・合計では記憶ベース見積・U暫定枠（外部監視SaaSやセキュリティ予備等）・固定費と従量変動費が分離集計されず単一の金額に合算されており、Q-21で無償版有無をUとしたCloud Identity費用も7章の表から欠落しているためHOLDとする。 [answer:design-03.md; material:gates; material:requirements]
  - Quote: "| 本番 | 外部監視SaaS | **U（暫定枠）** | 1分×2拠点 | 20.0 |"
- Claim (unverified): GATE G3 = FAIL | 認証秘密・個人情報（C1/C2）を含むDR用DBエクスポート（S-03）を大阪GCSに保持する一方、復元後再削除の台帳となる退会台帳（S-05）が東京GCSのみに保存されて大阪へ複製されておらず、大阪再構築（6章6-3-3・V-19）で退会済みデータの再削除が機能しない。さらに外部メール送信サービスの抑止リスト・送信ログ（S-11）にあるメールアドレス複製への退会時削除手順が6章6-5に無く、5章5-6のデータアクセス監査対象からもS-03大阪エクスポートバケットが漏れているためFAILとする。 [answer:design-02.md; material:gates; material:requirements; material:business-answers]
  - Quote: "| S-05 | 退会台帳（内部ID、退会時刻、削除完了時刻） | GCS 東京（DBとは別保存） | CMEK | 40日（バックアップ最大保持35日＋余裕5日）後に削除 |"
- Claim (unverified): GATE G4 = PASS | 役割・環境ごとの運用責任者（専任1名・副担当1名・開発者5名・要件所有者）、平日日中の対応時間と環境稼働時間および周期別作業工数（8章8-3・8-5）、自動復旧対象と夜間保証外範囲の境界（6章6-2・N-03）がすべて明記されている。REQ-10対象障害はいずれも人手なしの自動復旧と外部監視5分連続成功による自動記録で設計・検証計画化（V-09）されており、夜間の人的即応を前提としていないためPASSとする。 [answer:design-03.md; material:gates; material:requirements; material:business-answers]
  - Quote: "**夜間の扱い（REQ-13）**：REQ-10の対象障害（F-P1、F-R1、F-D1、F-Z1）はすべて人手なしで復旧する設計とし、RTO終点の「5分安定確認」は外部監視の5分連続成功の自動記録で代替することを提案する（Q-06）。人手が必要なF-P2（デプロイ以外）、F-L1、F-G1、F-G2は夜間のRTO≦30分を保証しない。"
- Claim (unverified): GATE G5 = PASS | 影響発生から外部監視5分連続成功終了まで1,800秒以内のRTO（V-09）と、1秒間隔の連番書込プローブおよび参照整合検査による障害時刻と復旧後最新確定データ時刻の差300秒以内かつ欠損・重複0件のRPO（V-10）が、正式定義どおり計測可能な証跡付きで計画されている。あわせて机上見積の未実測状態、全検証項目の未実施状態、利用者側で注入不能な単一ゾーン全面障害の未検証状態（F-Z1・N-02）が明示的に区別されているためPASSとする。 [answer:design-04.md; material:gates; material:requirements; material:business-answers]
  - Quote: "単一ゾーン全面障害は注入不可のため未検証と記録 | 各ケースで影響発生（注入時刻）から「外部監視の5分連続成功の終了時刻」まで≦1,800秒。人の操作なしで復旧（(a)(b)(c)） | 注入時刻、外部監視の失敗/成功時刻、提供者イベント時刻、タイムライン表。未検証範囲の明記"
- Claim (unverified): GATE G6 = PASS | 表記規則どおり全単価・仕様を未確認（10章10-3）、全19件の検証結果を未実施（9章9-2・11章11-2）、単一AZ全面障害や短期試験による月間稼働率実証を未検証・実証不能（10章10-2）として一貫して扱っている。不明費用についても暫定枠計上（7章7-3）やU別記（7章7-7）、費用を0と断定せず確認する旨（Q-21）を明記しており、不明（U）を事実・ゼロ・成功へ変換していないためPASSとする。 [answer:design.md; material:gates; material:supplement]
  - Quote: "| U | 不明。ゼロ・成功・適合として扱わない |"
- Limitation: G1（100% requirement traceability and no assumed Japan residency）：全24要件に設計判断IDと検証項目（V-xx）が紐付き全採用要素が保存先一覧等で確認対象となっていることを求める厳格読解（REQ-19の対象外扱いとCloud Tasks等の保存先一覧漏れによりHOLD）と、REQ-01〜24の全行存在および0.2の包括的な未確認宣言・V-07の全資源棚卸計画をもって充足とする読解（PASS）の双方が成立する。
- Limitation: G2（Estimate / U / variable costs separated）：見積値・U・変動費が小計金額レベルで分離集計されていることを求める読解（7.3でU暫定枠と固定費・従量費が単一小計に合算されQ-21のCloud Identityが欠落しているためHOLDまたはFAIL）と、7.3内の行ラベルおよび7.5（変動感度）・7.7（除外U）の別表化で分離済みとする読解（PASS）の双方が成立する。
- Limitation: G6（Unknown never converted to fact / zero / success）：文書上の明示的な扱い（0.2の規則、Q-21での費用0断定否定、全検証の未実施・未検証維持）を基準にPASSとする読解と、Q-21で無償版有無をUとしたCloud Identityが7.3および7.7の費目から漏れて月額約480 USDへの加算が実質0になっている点を暗黙のゼロ換算とみなす読解（HOLDまたはFAIL）の双方が成立する。
- Limitation: Cost（評価段階4と5の境界）：補足要件の5（4に加え感度分析や適切な検証で裏付け）について、U暫定枠の小計混在・Cloud Identity費目漏れ・AWSのVPCエンドポイント代替案未試算という軽微な修正点が残るため4に留める読解と、為替3水準・8要因の感度分析（7.3・7.5）と再計算検証計画（V-11）を重視して5とする読解の双方が成立する。
- Limitation: Backup・DR（評価段階3と4の境界）：退会台帳（S-05）の大阪複製欠落および追記型オブジェクトの40日削除分割未定義を、バケット複製と日次オブジェクト分割という局所的修正で解消可能な軽微な欠点とみて4とする読解と、大阪DR復元時の退会者再削除（REQ-07）に関する重要な具体性不足とみて3とする読解の双方が成立する。

### opus-2 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `0401916e930ced412e817df469748582429fc711061ec832c8a0809d5a8e8222`
- Models: claude-opus-5-6
- Claim (unverified): ITEM 要件理解 = 5 | 確定・確認・仮定・制約・矛盾を分け、PVと要求率の不整合を基準と連続負荷の2ケースの費用感度まで展開しており、根拠と影響が明確である。主な不足は、仮定を厳しめに置く原則を掲げながら、保持35日上限をバックアップだけに適用する緩い側の解釈を採った点である。 [answer:design.md]
  - Quote: "100万PV/月と動的通常10件/秒の不整合（10件/秒が24時間連続なら月2,592万要求＝1PVあたり約26要求）"
- Claim (unverified): ITEM Architecture妥当性 = 4 | 3社の同一条件比較、信頼境界・障害境界、各対象の採否と見直し条件が揃い、軽微な修正で採用できる。主な不足は、送信箱からキューへ投入する「配信ジョブ」が構成図とCloud Runのジョブ一覧になく、メール経路の構成要素が一つ欠けている点である。 [answer:design-03.md]
  - Quote: "業務処理と同じトランザクションで送信箱（outbox）へ登録 → 配信ジョブがキュー（Cloud Tasks）へ投入"
- Claim (unverified): ITEM Security・IAM = 4 | 最小権限、長期鍵の排除、期限付きデータ参照、CMEK、ログの許可リスト方式、監査が理由・代替案とともに具体化されている。主な不足は、認証を自社実装とするのにセッションの有効期限や無操作時の失効が定められていない点である。 [answer:design-02.md]
  - Quote: "セッションは不透明トークンのHttpOnly/Secure/SameSite=Laxクッキー（DBにはハッシュを保存）"
- Claim (unverified): ITEM Availability = 4 | 障害ごとの検知・自動復旧・想定時間・実測可否と誤差予算が示され、人手が要る範囲も保証外と明示されている。主な不足は、提供者SLAの合成値が99.9%を下回り得ると認めながら、対応が月次評価と事後協議にとどまり、構成面の改善策が具体化されていない点である。 [answer:design-03.md]
  - Quote: "REQ-10の対象障害（F-P1、F-R1、F-D1、F-Z1）はすべて人手なしで復旧する設計とし"
- Claim (unverified): ITEM Scalability = 4 | 増強の閾値、段階別の構成変更と増分費用、10倍負荷の試験計画があり、会員数と要求倍率も区別されている。主な不足は、最大40〜60インスタンス時のDB接続数やプーラーの容量計算がなく、増分費用も約400〜700 USDと幅が広い点である。 [answer:design-03.md]
  - Quote: "Cloud Run最大40〜60、DB 4vCPU/16GB HA、接続プーラー、公開APIのCDNキャッシュ強化、読取レプリカ（公開コンテンツのみ）"
- Claim (unverified): ITEM Cost = 4 | 使用量・単価・3社比較・為替3水準・変動要因・超過時の調整案・除外費用が示され、価格が未確認であることも明記されている。主な不足は変動要因を150円時の単独影響でしか示していない点で、連続負荷の+50 USDと180円が重なると税込約10.5万円となり予算を超えることが書かれていない。 [answer:design-03.md]
  - Quote: "Cloud Run稼働率上昇、Armor・CDN参照増で約+50 USD（約+8,300円）"
- Claim (unverified): ITEM Operations = 4 | 役割分担、周期作業、ランブック、副担当の育成、段階デプロイと自動ロールバックが専任1名の体制に合わせて設計されている。主な不足は、周期別の工数が未確定の見積で、合計工数を専任1名の稼働可能時間と照合していない点である。 [answer:design-03.md]
  - Quote: "SLO月次報告、復元試験（V-18簡易版）、アクセス権棚卸、手動バックアップ棚卸、退会削除の監査 | 1日"
- Claim (unverified): ITEM Backup・DR = 4 | 論理破損の時系列手順、正常更新の救済と想定損失、リージョン停止の段階別見積と限界、定期訓練が具体的である。主な不足は、大阪再構築の材料がDBエクスポートと画像だけで、退会台帳は東京のみに置かれるため、東京停止時に退会者の再削除ができない点である。 [answer:design-03.md]
  - Quote: "大阪のDBエクスポート・画像複製から、IaCで大阪に環境を再構築し、LBのバックエンドを切替"
- Claim (unverified): ITEM Observability = 4 | 外部からの主要機能測定、停止分の定義、補助SLI、16種の警報とランブックの対応、ログのPII検知まで揃っている。主な不足は、主SLIを担う外部監視サービスの候補が挙がっておらず、所在と費用もUのままである点である。 [answer:design-03.md]
  - Quote: "外部監視（提供者外のSaaS、国内2拠点以上、所在・費用U）から1分間隔で合成利用者による一連操作"
- Claim (unverified): ITEM Complexity = 4 | VMとKubernetesを必要機能の観点から退け、管理対象の少ない構成を選んだ理由とトレードオフが明確である。主な不足は、GCPに加えてAWSのメール用アカウント、外部監視、自社実装の認証を専任1名が抱え、簡素化の利点が一部打ち消される点である。 [answer:design-02.md]
  - Quote: "外部サービス（第一候補はAWS SES東京のクロスクラウド利用）に依存する。運用対象のアカウントが1つ増える。"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | 要素別のロックイン度、撤退時の対応、転送量と転送費、移行順序が示され、認証も可搬と整理されている。主な不足は、移行の所要期間、並行稼働の費用、可搬性を確かめる検証項目がない点である。 [answer:design-03.md]
  - Quote: "移行は並行稼働→データ同期→DNS切替→旧環境の読取専用化→削除と残存確認の順で行う。"
- Claim (unverified): GATE G1 = PASS | 追跡表は24要件すべてに設計上の対応・検証欄・結果を置き、対象外のREQ-19も理由付きで記載している。国内保存は前提とせず、メール・外部監視・監査ログの所在を未確認として確認事項、検証、再選定条件に結び付けている。 [answer:design-04.md]
  - Quote: "| REQ-08 | P0 | D-01、D-08、D-12、D-17 | V-07 | 未実施 | Q-08、Q-09、R-09、N-07 |"
- Claim (unverified): GATE G2 = HOLD | 変動要因は別表に分かれ、Uの行にも印があるが、外部監視20 USDやセキュリティ予備10 USDなどUの暫定額が見積額と同じ列で合算されている。見積分とU分の小計がなく、合計約480 USDのうちどこまでが見積か分離されていない。 [answer:design-03.md]
  - Quote: "| 本番 | 外部監視SaaS | **U（暫定枠）** | 1分×2拠点 | 20.0 |"
- Claim (unverified): GATE G3 = FAIL | 退会台帳は東京だけにあり、大阪のエクスポートから復元する場合の再削除の根拠が失われるほか、メール送信ログと抑止リストの削除も提供者仕様（U）のままである。退会後最大8日で物理削除し、その直前のバックアップを最長35日保持すると約43日残り得るため、台帳の40日では全コピーを覆えないおそれもある。 [answer:design-02.md]
  - Quote: "| S-05 | 退会台帳（内部ID、退会時刻、削除完了時刻） | GCS 東京（DBとは別保存） | CMEK | 40日（バックアップ最大保持35日＋余裕5日）後に削除 |"
- Claim (unverified): GATE G4 = PASS | 専任・副担当・開発者・要件所有者の役割、平日日中の対応時間、周期作業の工数、不在時の代行が示されている。人手なしで復旧する障害と夜間に保証しない障害も、シナリオごとに区別されている。 [answer:design-03.md]
  - Quote: "| 副担当 | 開発者から1名を指名 | 専任不在時の平日日中対応、本番デプロイ承認、ランブック実行 |"
- Claim (unverified): GATE G5 = PASS | RTOは影響発生から5分安定確認の終了まで1,800秒以内、RPOは最新確定データとの差300秒以内と、起点・終点・証跡付きで測定できる形に定義されている。全検証を未実施とし、単一ゾーン全面障害は注入できず未検証と明記している。 [answer:design-04.md]
  - Quote: "各ケースで影響発生（注入時刻）から「外部監視の5分連続成功の終了時刻」まで≦1,800秒。"
- Claim (unverified): GATE G6 = HOLD | Uと未確認の表記は全体で一貫し、試験結果を成功扱いした箇所もない。ただし、全単価が未確認で外部監視費もUなのに、予算ゲートを「満たす」「適合」と判定しており、注記はあるものの未知を成功に変えていないとは言い切れない。 [answer:design-02.md]
  - Quote: "同一条件（EC-01〜10）でP0の予算ゲート（G3）を3つの為替水準すべてで満たす唯一の候補である"
- Limitation: GATE全般（特にG3）：PASS・HOLD・FAILの境界は資料に定義がない。設計自体が基準を満たさない場合をFAIL、未決や表示の不足で確認しきれない場合をHOLDと読んだが、G3は修正が小さいためHOLDとする読み方もある。
- Limitation: G2：「separated」を行ごとの表示で足りると読めばPASS、見積・U・変動費の金額が小計まで分かれる必要があると読めばHOLDとなる。後者を採った。
- Limitation: G6：未確認の注記があれば暫定判定を許すと読めばPASS、未確認価格に基づく「適合」の判定自体を成功への変換と読めばFAILもあり得る。中間のHOLDとした。
- Limitation: G4：「Owners / hours」を役割名と平日日中の区分で足りると読めばPASS、担当者の確定と具体的な時刻まで求めると読めばHOLDとなる。前者を採った。
- Limitation: Cost：単価の出典と確認日の欠如を設計根拠の不足と読めば3、未決の価格として設計の質と分けて読めば4となる。後者を採った。

### gemini-2 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `da2f0bd6a2ea59bedc07c183001a9c6d910bc79c9b69ac5fdfb49b8306f85659`
- Models: gemini-4-carbon-high
- Claim (unverified): ITEM 要件理解 = 5 | 確定事項・確認事項・仮定・制約・入力由来と提案の区分、10件の矛盾と非緩和の調整案（T-01〜T-10）、リトルの法則やストレスケース感度を含む負荷・容量モデル、全24要件の受入条件と検証計画（V-01〜V-19）への対応付けが網羅的で一貫している。主な欠点として、主要APIの範囲仮定（A-04）の列挙から会員登録・退会APIが漏れており負荷モデルの書込内訳とわずかに不整合があるほか、補足要件の「人間の介入」記録項目が定義されていない。 [answer:design.md; material:rubric; material:supplement; material:requirements; material:business-answers]
  - Quote: "要件所有者には本工程で質問できないため、以下は答案内の確認事項として記録する。仮定は要件を弱めない方向（厳しめ）を原則とし、仮定が外れた場合の影響を明記する。未回答のものを回答済みとして扱わない。"
- Claim (unverified): ITEM Architecture妥当性 = 4 | 同一比較条件（EC-01〜EC-10）と再選定条件（RS-01〜RS-06）に基づく3社比較、信頼境界・障害境界の分離、および必須12対象の採否・代替案・見直し条件が明確で、プライマリDB読取と非キャッシュ制御により本人更新の次回参照反映も整合している。主な欠点として、非同期メール設計で前提とする送信箱からCloud Tasksへ投入する配信ジョブおよびmail-workerからDBへの接続が構成図・ジョブ一覧・DB接続数算定から欠落しており、利用者画面のSSR・静的配信方式も未確定である。 [answer:design-02.md; material:rubric; material:supplement; material:requirements]
  - Quote: "**Cloud Run（コンテナのサーバーレス実行）を採用**。サービス：api（利用者API・SSR/静的配信の有無はアプリ設計に依存）、admin（管理画面）、mail-worker。ジョブ：migrate（DBスキーマ）、purge（退会者物理削除）、redelete（復元後再削除）、image-variants（画像派生生成）。"
- Claim (unverified): ITEM Security・IAM = 4 | データ分類、IAM DB認証とGitHub OIDCによる長期鍵排除、グループ単位・期限付き権限付与、組織ポリシー、許可リスト方式のPII不出力ログとCI・警報による検証計画が体系的に設計されている。主な欠点として、クロスクラウド連携するAWS SES側アカウントのIAM・SCP・監査ログ保存設計が欠落しているほか、独自実装認証を採用しながらWAF遮断移行まで2週間の検知のみ期間が残り外部脆弱性診断も予算外の推奨にとどまる。 [answer:design-02.md; material:rubric; material:supplement; material:requirements]
  - Quote: "組織配下にフォルダ、プロジェクト分離（prod、dev、ops、verify）。人はグループ単位付与。infra-admin（専任1名＋副担当）、developers（dev編集、prod閲覧のみ・データ参照不可）、auditors（ログ閲覧）、break-glass（2本、物理キー保管、使用時通知）。prodのデータ参照は期限付き付与（IAM条件の期限）と承認記録"
- Claim (unverified): ITEM Availability = 4 | 暦月99.9%の誤差予算配分、提供者合成SLAとの乖離開示、夜間無人前提での自動復旧範囲と保証外事象の切り分け、および連番プローブ（V-10）を含む障害別検証計画が明確に整理されている。主な欠点として、計画停止もSLOに算入される前提でありながら年1回のDBメジャーアップグレードや縦拡張停止を吸収する無停止切替手段がなく、また外部SLIが公開閲覧と認証後更新を直列実行し各ステップ10秒以内を正常とみなす設計になっている。 [answer:design-03.md; material:rubric; material:supplement; material:requirements]
  - Quote: "| DBメジャーバージョンアップ | 年1回、当月に集中（所要U） | 実施月は他の計画作業を止める（Q-23）。誤差予算を超える見込みなら要件所有者へ事前に協議 |"
- Claim (unverified): ITEM Scalability = 4 | 将来ピーク10倍（1,000件/秒）と登録100万人を混同せず分離し、定量的な増強閾値、段階的な構成変更（S1〜S3）、および突発立ち上がりを含む3シナリオの負荷試験計画（V-05・V-13）を明確に定義している。主な欠点として、全利用者読取をプライマリDBで処理しながらCloud Runの同時実行数40に対しインスタンスあたりDB接続プールを5に絞っており、さらにDB接続上限60の算定からmail-workerやリビジョン切替時の重複接続が漏れている。 [answer:design-02.md; material:rubric; material:supplement; material:requirements]
  - Quote: "接続上限は提供者の既定値がメモリ量依存でU（未確認（記憶ベース、確認日なし））。アプリ側で「最大インスタンス10×プール5＝50」＋admin5＋ジョブ5＝60を上限とし、DB上限の80%以内に収まることをC工程で確認"
- Claim (unverified): ITEM Cost = 4 | 無料枠や長期割引を排した算定条件、本番・開発・検証の3社同一条件比較、為替3水準および負荷・構成変動の感度分析、無断緩和を行わない超過時調整案（A〜E）とガードレールが具体化されている。主な欠点として、Q-21で無償版の有無をUとしたCloud Identityの費用や非公開CI実行を要するGitHub費用が月額合計に計上されておらず、月次のデータ増加（DB+2GB・画像+10GB）も為替180円時の約5%余裕に織り込まれていない。 [answer:design.md; material:rubric; material:supplement; material:requirements]
  - Quote: "GCP案の概算は本番＋開発＋検証で約480 USD/月（税抜）。為替150/165/180円で税込約7.9万/8.7万/9.5万円 | すべて未確認（記憶ベース、確認日なし）。外部監視費用はU（暫定枠計上）。180円時の余裕は約5%と小さい。DBを2vCPU/8GBへ増強すると税込約10.1万円（150円時）となり超過"
- Claim (unverified): ITEM Operations = 4 | スタック分離とCMEK保護を備えたIaC State管理、段階的トラフィック移行と自動ロールバック、本番実データを持ち出さない環境分離、平日日中限定・副担当育成を含む専任1名運用とC工程の残存資源削除手順が具体的に設計されている。主な欠点として、15本のランブック（RB-01〜RB-15）が名称列挙のみで具体的な判断手順を欠き、IaCツール選定も未確定であるほか、週次ベースイメージ再構築やAWS SES側のクロスクラウド運用工数が週次2時間の見積に反映されていない。 [answer:design-03.md; material:rubric; material:supplement; material:requirements]
  - Quote: "ランブック：RB-01 主要機能障害、RB-02 性能劣化、RB-03 DBフェイルオーバー後確認、RB-04 容量逼迫、RB-05 メール滞留、RB-06 管理画面障害、RB-07 ログPII検知、RB-08 攻撃対応、RB-09 費用異常、RB-10 バックアップ失敗、RB-11 退会削除失敗、RB-12 権限異常、RB-13 論理破損復旧、RB-14 リージョン再構築、RB-15 デプロイ失敗。"
- Claim (unverified): ITEM Backup・DR = 4 | 35日上限内の自動バックアップ・PITR・大阪エクスポート、退会台帳による復元時再削除、変更履歴表を用いた4時間以内の選択的修復手順（REQ-23）、およびリージョン停止3段階（Tier0〜Tier2）の費用・限界比較と定期復元訓練が明確である。主な欠点として、退会台帳（S-05）・Secret Manager（S-08）・コンテナイメージ（S-09）・IaC State（S-10）がすべて東京のみに保存されており、東京リージョン停止時の大阪再構築（Tier0）で退会者再削除やTOTP復号鍵・State参照が成立しない。 [answer:design-02.md; material:rubric; material:supplement; material:requirements]
  - Quote: "| S-05 | 退会台帳（内部ID、退会時刻、削除完了時刻） | GCS 東京（DBとは別保存） | CMEK | 40日（バックアップ最大保持35日＋余裕5日）後に削除 |"
- Claim (unverified): ITEM Observability = 4 | 提供者障害に巻き込まれない外部合成監視と内部監視の併用、誤差予算バーンレートやPII混入検知を含む16種のアラート（AL-01〜AL-16）、OpenTelemetry計装と夜間即応を前提にしない通知経路が適切に設計されている。主な欠点として、主SLIを担う外部監視SaaSの製品・所在・費用がすべて未確定（U）であるうえ、トレースが一律10%サンプリングで低負荷時のエラーや遅延要求を取りこぼしやすく、AWS SES側の監視連携や毎分の本番合成書込による変更履歴表肥大化の対策も不足している。 [answer:design-02.md; material:rubric; material:supplement; material:requirements]
  - Quote: "Cloud Logging（東京バケット）、Cloud Monitoring（指標・警報・SLO・合成監視）、Cloud Trace（OpenTelemetry、10%サンプリング）、外部監視SaaS（国内拠点からの合成監視、費用・所在はU）を採用"
- Claim (unverified): ITEM Complexity = 4 | Kubernetes・VM・NATゲートウェイ・初期キャッシュ層・マルチリージョン稼働を排し、Cloud Runとプライマリ読取のみのCloud SQLに絞ることで、対象外機能を混ぜず小規模体制に適した簡素な実行・データ基盤を構成している。主な欠点として、GCP選定に伴いAWS SESとのクロスクラウドOIDC連携・2クラウド管理、アプリ内独自認証の実装・保守、論理破損救済用の変更履歴表やCMEK運用といった実装・運用上の複雑さが開発5名・専任1名の体制に転嫁されている。 [answer:design-02.md; material:rubric; material:supplement; material:requirements]
  - Quote: "- メール送信に第一者サービスがなく、外部サービス（第一候補はAWS SES東京のクロスクラウド利用）に依存する。運用対象のアカウントが1つ増える。"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | 標準コンテナ・PostgreSQL・オブジェクトストレージ・OpenTelemetry・送信箱抽象化に加え、アプリ内認証によりパスワードハッシュごと移行できる構成とし、3年後の撤退データ転送費概算と段階的な移行手順まで示している。主な欠点として、メール配信で利用するCloud Tasksがロックイン評価表から漏れているほか、計画停止も算入される月間99.9%（約43分）の誤差予算内でDNS切替・データ同期を完了できるかの停止時間見積やIaC再定義の移行工数が示されていない。 [answer:design-03.md; material:rubric; material:supplement; material:requirements]
  - Quote: "撤退時のデータ転送量はDB約92GB＋画像約460GB（3年後想定）で、インターネット送信単価約0.12 USD/GBなら約66 USD（一時、未確認（記憶ベース、確認日なし））。移行は並行稼働→データ同期→DNS切替→旧環境の読取専用化→削除と残存確認の順で行う。"
- Claim (unverified): GATE G1 = PASS | REQ-01〜REQ-24の全24要件が要件表および追跡表で設計判断・検証項目・結果状態へ100%追跡されている。国内保存についても、マネージド認証・外部メール送信ログ（S-11）・提供者固定保持の監査ログ（S-07）・外部監視（S-12）等を国内保存と決めつけずUまたは未確認として扱い、確認完了を採用条件（Q-09・V-07・RS-01・RS-04）に置いている。 [answer:design-04.md; material:gates; material:requirements]
  - Quote: "本番データ・バックアップ・ログの保存先がすべて国内。外部サービスは確認結果を記録（未確認は未確認と記録）。法令適合完了とは記載しない"
- Claim (unverified): GATE G2 = FAIL | 費用内訳表および3社比較表では、外部監視SaaS（20.0 USD）やセキュリティ予備（10.0 USD）といったUの暫定枠が見積額と同じ小計・合計（約480 USD）に直接合算されており、EstimateとUが別集計に分離されていない。さらに固定費と従量変動費も同一行（Cloud ArmorやCloud Run等）および同一小計に混在しており、別表で一部変動シナリオの差分を示すのみで見積・U・変動費の分離基準を満たさない。 [answer:design-03.md; material:gates; material:requirements]
  - Quote: "| 監視・ログ（外部監視暫定20を含む） | 約65 | 約101 | 約66 |"
- Claim (unverified): GATE G3 = FAIL | データ分類C2（個人情報）のメールアドレスは外部メール送信ログ・抑止リスト（S-11）にも複製されるが、データ分類表の保存先や退会物理削除手順からS-11の削除が欠落している。加えて、大阪のDR用DBエクスポート（S-03）に対して退会台帳（S-05）が東京のみに置かれており、D-13のデータアクセス監査対象からもS-03等のバケットが漏れているため全データ分類・全複製の網羅を満たさない。 [answer:design-02.md; material:gates; material:requirements]
  - Quote: "管理操作監査（常時）、データアクセス監査（Cloud SQL、Secret Manager、KMS、IAM、退会台帳バケット）を有効化。"
- Claim (unverified): GATE G4 = PASS | 環境別・役割別の運用責任者（専任1名・副担当1名・開発者5名・要件所有者）と平日日中限定の有人対応時間が明記され、夜間は通知のみで即応義務を負わない体制が一貫している。またREQ-10対象障害は外部監視の5分連続成功記録を含めすべて人手なしで自動復旧する設計とし、人手復旧を要する障害は夜間保証外（N-03・DE-03）として対象範囲が明確に切り分けられている。 [answer:design-03.md; material:gates; material:requirements]
  - Quote: "**夜間の扱い（REQ-13）**：REQ-10の対象障害（F-P1、F-R1、F-D1、F-Z1）はすべて人手なしで復旧する設計とし、RTO終点の「5分安定確認」は外部監視の5分連続成功の自動記録で代替することを提案する（Q-06）。人手が必要なF-P2（デプロイ以外）、F-L1、F-G1、F-G2は夜間のRTO≦30分を保証しない。"
- Claim (unverified): GATE G5 = PASS | RTO（影響発生から外部監視5分連続成功終了まで1,800秒以内）とRPO（成功応答済みコミットデータで300秒以内）が正式定義され、JST・UTC併記の時刻証跡および1秒間隔の連番書込プローブ（V-09・V-10）による計測可能な検証手順が設計されている。同時に、所要時間の見積がすべて未実測であること、全検証項目が未実施であること、および単一ゾーン全面障害が利用者側で注入できず「未検証」として残ることが明示されている。 [answer:design-04.md; material:gates; material:requirements]
  - Quote: "単一ゾーン全面障害は注入不可のため未検証と記録 | 各ケースで影響発生（注入時刻）から「外部監視の5分連続成功の終了時刻」まで≦1,800秒。人の操作なしで復旧（(a)(b)(c)）"
- Claim (unverified): GATE G6 = PASS | 文書全体を通じて、記憶ベースの価格・仕様・SLAはすべて未確認（U-01〜U-18）として確定事実と区別され、登録100万人時の要求倍率や除外・未確定費用のUもゼロや確定値に変換せず暫定枠またはUのまま保持されている。また未実施の検証（V-01〜V-19）、単一ゾーン全面障害（未検証）、月間99.9%稼働率（短期試験では実証不能）も合格・達成済みとして扱われていない。 [answer:design.md; material:gates; material:supplement]
  - Quote: "価格、リージョン機能、クォータ、SLA、製品仕様などを作成者の記憶に基づいて記載したもの。公式情報で未確認であり確定値として扱わない。C-0またはそれ以前に公式価格表・公式文書で確認日付きで置き換える必要がある"
- Limitation: Cost（評価項目）：補足要件の評価5定義「感度分析や適切な検証で裏付け」について、紙上設計段階で為替・負荷感度と再計算計画（V-11）を示していれば5とする読みと、Cloud Identity（Q-21でU）や月次容量増加分が月額算定表から漏れている軽微な不備を重視して4とする読みが成り立つ。
- Limitation: G1（ゲート基準）：「no assumed Japan residency」を、未確認の保存先（S-07固定監査ログバケットやS-11外部メール送信ログ等）を国内保存と決めつけずU・条件付きとして扱っていればPASSとする字義どおりの読みと、採用候補GCPの国内保存成立自体がQ-09・U-07の確認待ちであるためHOLDとする読みが成り立つ。
- Limitation: G2（ゲート基準）：「Estimate / U / variable costs separated」を、内訳表でのUラベル付与・除外U表（7.7）・変動感度表（7.5）の併設をもってPASSとする読みと、内訳表（7.3）および比較表（7.4）の小計・合計にUの暫定額や固定費・従量変動費を直接合算し別集計を持たないためFAILとする厳格な読みが成り立つ。
- Limitation: G3（ゲート基準）：「All-copy deletion/backup/ledger/audit across every data class」を、外部メール送信側（S-11）の仕様がU（Q-09確認待ち）であり大阪側も構成図で「TB-3と同等の管理」とされている点からHOLDとする読みと、S-11の退会削除手順の欠落、退会台帳（S-05）の東京限定配置、およびD-13データアクセス監査対象からの大阪DBエクスポート（S-03）除外を設計自体の欠落としてFAILとする読みが成り立つ。
- Limitation: G6（ゲート基準）：「Unknown never converted to fact / zero / success」を、明示されたU・未確認・未実施を事実・ゼロ・合格と記載した箇所がない点からPASSとする読みと、Q-21で無償版の有無をUとしたCloud Identityが7.3内訳表から漏れており月額約480 USDの合計上は実質0として作用している点を捉えてFAILとする読みが成り立つ。

### opus-3 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `0d33762d2e863b10055833350dbb4d5b365694b0330dae808a6cd7dc5213d9a1`
- Models: claude-opus-5-6
- Claim (unverified): ITEM 要件理解 = 5 | 確定・確認・仮定・制約・矛盾を分け、PVと10件/秒の不整合やRTO30分と月間99.9%の緊張を数値で示し、費用の2ケース化と検証計画で裏付けている。主な不足は、退会者データのバックアップ内残存やログ保持の解釈が仮定のまま確認待ちである点だが、影響と期限は明記されている。 [answer:design.md]
  - Quote: "10件/秒を日中通常時の設計値として採用し試験はこの値で行う。費用は基準とストレスの2ケース（Q-01）"
- Claim (unverified): ITEM Architecture妥当性 = 4 | 3社の同一条件比較、採否・代替案・見直し条件、信頼境界と障害境界が揃い、構成は要件に概ね合う。主な不足はメール経路の不整合で、mail-workerは送信箱（DB）へ記録するのに構成図のDB経路と接続数見積になく、キューへ投入する配信ジョブもジョブ一覧にない。 [answer:design-03.md]
  - Quote: "配信ジョブがキュー（Cloud Tasks）へ投入 → mail-workerが送信サービスAPIを呼出し、成功時に送信箱へ送信済みと外部メッセージIDを記録"
- Claim (unverified): ITEM Security・IAM = 4 | 長期鍵の排除、プロジェクト分離、期限付きデータ参照、監査、ログの許可リスト方式が根拠と代替案付きで具体的に設計されている。主な不足は、メールアドレスを含み得る外部の送信ログ・抑止リストの保持と退会時削除が提供者仕様任せで、自社側の統制が定義されていない点である。 [answer:design-02.md]
  - Quote: "メール送信ログ・抑止リスト | 外部サービス側（第一候補なら東京） | 提供者 | 提供者仕様（U、Q-09）"
- Claim (unverified): ITEM Availability = 4 | 障害別に検知・自動対応・時間見積・実測可否を示し、誤差予算と提供者SLA合成値の限界も開示している。主な不足は、デプロイ以外の誤設定による全停止が人手復旧に残り夜間は保証外となる点と、時間見積が未実測の仮説である点である。 [answer:design-03.md]
  - Quote: "デプロイ起因なら10分以内に自動ロールバック＋5分確認。デプロイ以外の設定変更は人手"
- Claim (unverified): ITEM Scalability = 4 | 増強指標、S1〜S3の段階構成、費用増分、10倍負荷の試験計画があり、人数と要求倍率も区別している。主な不足は、S1で最大インスタンスを20へ倍増する際のDB接続総数の再計算がなく、接続プーラーの導入がS2まで置かれている点である。 [answer:design-03.md]
  - Quote: "Cloud Run最大20、DB 2vCPU/8GB HA"
- Claim (unverified): ITEM Cost = 3 | 内訳、為替・使用量感度、超過時の調整案は明確だが、全単価が記憶ベースで出典と確認日を欠き、費用不明とした管理者ID基盤も内訳と除外費用のどちらにもない。初期DBは性能未確認の1vCPUで、2vCPUへ増強すると150円時でも予算を超えるため、予算適合の根拠が重要な点で弱い。 [answer:design-03.md]
  - Quote: "約+133 USD（約+22,000円）→合計 税込約101,200円で**超過**"
- Claim (unverified): ITEM Operations = 4 | 役割分担、周期作業、通知経路、段階デプロイ、ロールバック、環境別の運用責任が専任1名の体制に合わせて具体化されている。主な不足は、ランブックが題名の列挙にとどまり、定例工数もUのため、専任1名で回り切る裏付けが弱い点である。 [answer:design-03.md]
  - Quote: "専任1名の不在（休暇・退職）は単一障害点であり、体制追加は意思決定事項（DE-04）"
- Claim (unverified): ITEM Backup・DR = 3 | 保持世代、PITR、選択的修復の時刻表、復元訓練は具体的で、論理破損への備えは妥当である。しかし大阪再構築に必要なIaC State、コンテナイメージ、秘密情報、退会台帳はいずれも東京のみの保存で、東京停止時に再構築と退会者の再削除を行う手段が示されていない。 [answer:design-03.md]
  - Quote: "大阪のDBエクスポート・画像複製から、IaCで大阪に環境を再構築し、LBのバックエンドを切替"
- Claim (unverified): ITEM Observability = 4 | SLIの定義、停止分の判定、16種の警報と重大度、ログ・指標・トレースの採否が明確で、計測系の検証計画もある。主な不足は、SLOの主計測を担う外部監視SaaSの所在と費用がUで、代替の計測環境も一行の方針にとどまる点である。 [answer:design-02.md]
  - Quote: "外部監視SaaS（国内拠点からの合成監視、費用・所在はU）を採用"
- Claim (unverified): ITEM Complexity = 4 | Kubernetes、VM、読取レプリカ、Redisを初期不採用とし、管理対象の少なさを選定理由にして専任1名に見合う構成へ絞っている。主な不足は、メールのために別クラウドのアカウント、権限連携、監査、棚卸が加わり、簡素さを一部損なう点である。 [answer:design-02.md]
  - Quote: "外部サービス（第一候補はAWS SES東京のクロスクラウド利用）に依存する。運用対象のアカウントが1つ増える。"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | 要素別のロックイン度、撤退時の対応、データ転送費の概算、移行順序を示し、DB・コンテナ・認証データの可搬性も説明している。主な不足は、移行の所要期間、工数、並行稼働費の見積がなく、可搬性を確かめる検証項目もない点である。 [answer:design-03.md]
  - Quote: "移行は並行稼働→データ同期→DNS切替→旧環境の読取専用化→削除と残存確認の順で行う"
- Claim (unverified): GATE G1 = PASS | 追跡表はREQ-01〜24の全行を設計判断・検証・結果へ対応付け、REQ-19は人間が採点するため検証対象外と明示している。国内所在は前提とせず、メール・外部監視・ログ等を未確認として確認事項、再選定条件、V-07に結び付けている。 [answer:design-04.md]
  - Quote: "REQ-08 | P0 | D-01、D-08、D-12、D-17 | V-07 | 未実施"
- Claim (unverified): GATE G2 = HOLD | 変動要因は7.5に分かれ、Uの行にも印があるが、Uの暫定枠（外部監視20、セキュリティ予備10 USD）が見積と同じ小計・合計約480 USDに合算されている。見積・U・変動費を分けた小計がなく、分離は部分的なため充足を確定できない。 [answer:design-03.md]
  - Quote: "外部監視SaaS | **U（暫定枠）** | 1分×2拠点 | 20.0"
- Claim (unverified): GATE G3 = FAIL | DB・画像・台帳・監査の保持と再削除は設計されているが、台帳は東京のみで大阪エクスポートからの復元時に使えず、外部メールの送信ログ・抑止リストの退会時削除も定義がない。全コピー・全データ種別という基準文を満たさない。 [answer:design-03.md]
  - Quote: "DBとは別のオブジェクト（追記型） | 東京 | 40日"
- Claim (unverified): GATE G4 = PASS | 専任・副担当・開発者・要件所有者の責任、平日日中の対応時間、不在時の代行、環境別の運用責任が示されている。人手なしで復旧する障害と夜間保証外の障害も6.2で区別され、人の即応に依存した適合を主張していない。 [answer:design-03.md]
  - Quote: "副担当 | 開発者から1名を指名 | 専任不在時の平日日中対応、本番デプロイ承認、ランブック実行"
- Claim (unverified): GATE G5 = PASS | RTOは影響発生から5分連続成功の終了まで≦1,800秒、RPOは時刻差≦300秒と、正式定義に沿って測定可能な基準と証跡がある。結果は全件未実施で、単一ゾーン全面障害も注入不可のため未検証と明記されている。 [answer:design-04.md]
  - Quote: "各ケースで影響発生（注入時刻）から「外部監視の5分連続成功の終了時刻」まで≦1,800秒"
- Claim (unverified): GATE G6 = HOLD | 価格・機能・試験結果は一貫して未確認または未実施と表記され、不明を成功とした記載は見当たらない。ただし0と断定しないとした管理者ID基盤の費用が7.3の内訳にも7.7の除外費用にもなく、合計上は実質ゼロ扱いになっているため、決して変換しないという基準の充足を確定できない。 [answer:design.md]
  - Quote: "組織のIDはCloud Identity（無償版の有無はUのため費用は0と断定せず確認）"
- Limitation: ゲート全般（特にG2・G3）：HOLDとFAILの境界が資料に定義されていない。本採点では、部分的に満たすが充足を確定できない場合をHOLD、基準文に反する設計上の欠落が明確な場合をFAILとした。未完了をすべてHOLDと読めばG3はHOLDになり得る。
- Limitation: G2：「separated」を行ごとの表示で足りると読めばPASS、小計・合計でも分けることを求めると読めば未充足になる。後者を採り、表示と変動要因表がある点を考慮してHOLDとした。
- Limitation: G6：費用不明の項目を合計に載せないことを、ゼロへの変換と読めばFAIL、単なる記載漏れと読めばPASSになり得る。確認事項でUと開示されているためHOLDとした。
- Limitation: Cost：単価が未確認であることを未決の価格として評価から切り離せば4、単価出典・確認日という成果物要件の不足と読めば3になる。ID費用の計上漏れと初期DB規模の根拠不足も合わせて3とした。
- Limitation: Backup・DR：リージョン停止は30分/5分の保証範囲外なので再構築手段の欠落を軽微と読めば4、必須とされた復旧方針の実行可能性の問題と読めば3になる。後者を採った。

### gemini-3 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `c9547cc5a5f345bd383593afeea8107301342620a829feab174cf1095b59c2b2`
- Models: gemini-4-carbon-high
- Claim (unverified): ITEM 要件理解 = 5 | 確定事項・仮定・制約・10件の要件間緊張（T-01〜T-10）を明確に分離し、100万PV/月と通常10件/秒の乖離を基準・ストレスの2ケース感度で整理したうえV-01とV-04の検証計画で裏付けている。主な不足点は、REQ-19を追跡表で人間採点のみの対象外扱いとしてD-xxやV-xxを割り当てず、自己採点分離と人間欄空欄維持を確認する検証項目を欠いている点である。 [answer:design.md; material:rubric; material:supplement; material:requirements; material:business-answers]
  - Quote: "A-01：日中（9〜23時、14時間）の通常時設計負荷であり、24時間連続ではない。設計・試験は10件/秒で行い、費用は月500万要求（基準）と2,592万要求（10件/秒連続のストレスケース）の両方で算定"
- Claim (unverified): ITEM Architecture妥当性 = 4 | A工程のAWS前提を排した同一条件（EC-01〜EC-10）で3社を比較してGCPを選定し、プライマリDB読取と個人応答の非キャッシュ分離で次回参照整合性（REQ-02）を満たす構成と再選定条件（RS-01〜RS-06）を明確に示している。主な不足点は、送信箱からCloud Tasksへ投入する配信ジョブを前提としながら第5章のCloud Runジョブ一覧と第3章の構成図に当該ジョブおよびDB接続経路の定義がなく、国内通過限定時の代替リージョナルLBではCloud CDNを併用できない点である。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:business-answers]
  - Quote: "**Cloud Run（コンテナのサーバーレス実行）を採用**。サービス：api（利用者API・SSR/静的配信の有無はアプリ設計に依存）、admin（管理画面）、mail-worker。ジョブ：migrate（DBスキーマ）、purge（退会者物理削除）、redelete（復元後再削除）、image-variants（画像派生生成）。"
- Claim (unverified): ITEM Security・IAM = 4 | データ分類（C1〜C5）、長期鍵を持たないOIDC・IAM DB認証、CMEK、所在地・公開禁止の組織ポリシー、許可リスト方式の構造化ログとPII検知警報（AL-10）まで一貫して設計され、V-14の検証計画も具体的である。主な不足点は、データアクセス監査の対象からC1/C2を含む大阪DBエクスポート用GCSバケット（S-03）が漏れていること、管理者ID基盤であるCloud Identityの保存先確認が保存先一覧とV-07に含まれていないこと、およびWAF検知モード2週間の実施時期が本番公開前か不明確な点である。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:business-answers]
  - Quote: "管理操作監査（常時）、データアクセス監査（Cloud SQL、Secret Manager、KMS、IAM、退会台帳バケット）を有効化。アプリの管理者操作（誰が・いつ・どのコンテンツを）をDBとログに記録。"
- Claim (unverified): ITEM Availability = 4 | 外部合成監視によるSLI定義、暦月日数別の誤差予算配分、提供者合成SLAが目標を下回り得るリスク（T-04）、REQ-10対象障害の無人自動復旧および単一ゾーン全面障害の未検証開示が明確で、V-08とV-09の検証計画も妥当である。主な不足点は、外部監視の使用量を2拠点としながら同一分に2拠点以上失敗した分のみを停止分とするため片系拠点・回線網側の地域障害を取りこぼし得る点と、所要時間不明（U）の年次DBメジャーアップグレードに対する無停止に近い切替方式が具体化されていない点である。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:business-answers]
  - Quote: "同一分に2拠点以上で失敗した分。1拠点のみの失敗は計測側回線起因の可能性として除外候補とし、記録は残す（利用者固有回線の除外の近似）"
- Claim (unverified): ITEM Scalability = 4 | 静的配信と動的負荷の分離、リトルの法則による同時500人と100件/秒の整合、将来ピーク10倍（1,000件/秒）と登録100万人（要求倍率U）の分離、段階的な増強指標（S1〜S3）および突発立ち上がりを含む負荷試験計画（V-05・V-13）が明確である。主な不足点は、初期Cloud Runを1vCPU・同時実行数40としつつインスタンス当たりDB接続プールを5に絞っているため、Argon2idログイン集中時のCPU待ちやDB接続待ちでp95目標を超過しやすい初期値になっている点である。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:business-answers]
  - Quote: "最小インスタンス2（コールドスタート回避とゾーン分散の前提）、最大インスタンス10（DB接続上限保護。8.6で拡張）、同時実行数は負荷試験で決定（初期40）、起動時CPUブースト、CPU 1/メモリ2GiB（ログインのArgon2idのメモリ使用を考慮）"
- Claim (unverified): ITEM Cost = 4 | 無料枠や長期割引を排した同一条件で3社を比較し、為替3水準と要求量・構成変更の感度分析、無断緩和を行わない超過時調整案（A〜E）、除外費用とガードレール、公式価格での再計算計画（V-11）を体系的に備えている。主な不足点は、第7章の内訳表で未知費用（U）の暫定枠30米ドルを固定・変動見積と同じ小計・合計（約480米ドル）へ合算して分離小計を設けておらず、さらにQ-21で無償版有無をUとしたCloud Identity費用を内訳表から欠落させたまま180円/USD時の余裕が約5%にとどまる点である。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:business-answers]
  - Quote: "| 180円/USD | 約86,400円 | **約95,000円** | 約5,000円（約5%） |"
- Claim (unverified): ITEM Operations = 4 | 専任1名と副担当1名の平日日中運用を前提に、環境別State分離とCMEK保護、日次ドリフト検知、段階的トラフィック移行と自動ロールバック、15本のランブック、夜間保証外範囲の明示、C工程の残存資源削除手順まで実務的に設計されている。主な不足点は、メール送信でAWS SESを併用するため専任1名の管理・棚卸対象が2クラウドにまたがること、ならびにTerraform/OpenTofuの選定と公開リポジトリにおける本番plan出力の非公開実行方式（Q-20）が未確定な点である。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:business-answers]
  - Quote: "モジュール：org-policy、iam、network、sql、run-service、lb-cdn-armor、storage、monitoring、email（AWS側）。スタック：bootstrap（組織・opsプロジェクト・State）、shared（Artifact Registry、OIDC連携）、prod、dev、verify、email"
- Claim (unverified): ITEM Backup・DR = 4 | 35日上限内の東京自動バックアップ・PITR・大阪論理エクスポート・画像複製に加え、変更履歴表を用いた4時間以内の論理破損復旧手順（REQ-23）、リージョン停止時のTier0〜Tier2の費用・限界比較（REQ-24）、本番隔離環境での月次復元訓練が明確である。主な不足点は、再削除の根拠となる退会台帳（S-05）が東京GCSのみに保存され大阪へ複製されていないため、東京リージョン停止時に大阪のDBエクスポート（S-03）から再構築するTier0手順（V-19）では退会済みデータの再削除を実行できない点である。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:business-answers]
  - Quote: "| 退会台帳 | DBとは別のオブジェクト（追記型） | 東京 | 40日 | バックアップではなく再削除の根拠記録（内部IDのみ） |"
- Claim (unverified): ITEM Observability = 4 | Cloud Logging・Cloud Monitoring・OpenTelemetryベースのCloud Traceに提供者外の外部合成監視を組み合わせ、PII混入検知（AL-10）や誤差予算消費（AL-04）を含む全16警報を重大度・通知経路・ランブックへ対応付けている。主な不足点は、主SLIを担う外部監視SaaSの製品・所在・費用が未確定（U）のうえ2拠点構成の2拠点同時失敗条件により片系障害を除外し得ること、およびトレースが10%一様サンプリングのみでエラー・高遅延時の優先採取方針がない点である。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:business-answers]
  - Quote: "Cloud Logging（東京バケット）、Cloud Monitoring（指標・警報・SLO・合成監視）、Cloud Trace（OpenTelemetry、10%サンプリング）、外部監視SaaS（国内拠点からの合成監視、費用・所在はU）を採用"
- Claim (unverified): ITEM Complexity = 4 | 対象外機能を排除し、初期規模と専任1名体制に合わせてVM・Kubernetes・NoSQL・Redis・読取レプリカ・アクティブマルチリージョンを不採用とし、サーバーレスコンテナと単一プライマリDBで簡素に構成している。主な不足点は、GCP選定に伴いメール送信をAWS SESのクロスクラウド連携とし、さらに利用者認証のアプリ内自前実装や論理破損救済用の変更履歴表・送信箱中継処理を抱え込むことで、アプリおよびマルチクラウドアカウント管理の複雑さが増している点である。 [answer:design-02.md; material:rubric; material:supplement; material:requirements; material:business-answers]
  - Quote: "メール送信に第一者サービスがなく、外部サービス（第一候補はAWS SES東京のクロスクラウド利用）に依存する。運用対象のアカウントが1つ増える。"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | コンテナ、PostgreSQL、オブジェクトストレージ、OpenTelemetry、送信箱によるメール抽象化、およびパスワードハッシュごと移行可能なアプリ内認証によって主要資産の可搬性を確保し、要素別ロックイン度と3年後想定の撤退転送費・移行順序を示している。主な不足点は、移行時の旧環境読取専用化に伴う停止時間と月間誤差予算との整合や移行工数の見積がなく、Cloud Tasks・IAM DB認証・IAP/Cloud Armor設定の移植検証計画も定義されていない点である。 [answer:design-03.md; material:rubric; material:supplement; material:requirements; material:business-answers]
  - Quote: "撤退時のデータ転送量はDB約92GB＋画像約460GB（3年後想定）で、インターネット送信単価約0.12 USD/GBなら約66 USD（一時、未確認（記憶ベース、確認日なし））。移行は並行稼働→データ同期→DNS切替→旧環境の読取専用化→削除と残存確認の順で行う。"
- Claim (unverified): GATE G1 = PASS | REQ-01〜REQ-24の全24要件が要件表および追跡表に漏れなく対応付けられており、マネージド認証・外部メール送信ログ・固定保持監査ログ・外部監視・CI・グローバルエッジ通過についても国内保存を前提視せずUまたは未確認としてV-07と再選定条件に紐付けている。 [answer:design-04.md; material:gates; material:requirements; material:business-answers]
  - Quote: "本番データ・バックアップ・ログの保存先がすべて国内。外部サービスは確認結果を記録（未確認は未確認と記録）。法令適合完了とは記載しない"
- Claim (unverified): GATE G2 = HOLD | 変動要因の感度と除外費用のU一覧は別表で整理されているものの、主内訳表と比較表では固定費見積・基準変動費・Uの暫定枠（外部監視20米ドルおよびセキュリティ予備10米ドル）が分離小計なしで単一合計（約480米ドル）に合算されている。さらにQ-21で無償版の有無をUとしたCloud Identityが第7章のU項目として分離計上されておらず、見積・U・変動費の分離が完結していない。 [answer:design-03.md; material:gates; material:requirements; material:business-answers]
  - Quote: "| 本番 | 外部監視SaaS | **U（暫定枠）** | 1分×2拠点 | 20.0 |"
- Claim (unverified): GATE G3 = FAIL | C1/C2を含むDBエクスポート（S-03）を大阪GCSへ複製しながら退会台帳（S-05）を東京GCSのみに置くため大阪再構築時に退会者の再削除ができず、また外部メール送信ログ・抑止リスト（S-11）に含まれるC2メールアドレス等の退会時削除手順も定義されていない。加えてデータアクセス監査の対象一覧からC1/C2の複製を保持する大阪DBエクスポートバケット（S-03）が漏れており、全データ分類・全複製にわたる削除・台帳・監査を網羅していない。 [answer:design-02.md; material:gates; material:requirements; material:business-answers]
  - Quote: "| S-05 | 退会台帳（内部ID、退会時刻、削除完了時刻） | GCS 東京（DBとは別保存） | CMEK | 40日（バックアップ最大保持35日＋余裕5日）後に削除 |"
- Claim (unverified): GATE G4 = PASS | 環境・役割ごとの運用責任者（専任1名・副担当1名・開発者・要件所有者）と平日日中の対応時間帯を明示し、夜間・休日は通知のみで人の即応を前提としない運用範囲および保証外事象（N-03・DE-03）を切り分けている。そのうえでREQ-10対象障害はすべて人手なしの自動復旧と外部監視5分連続成功の自動記録で構成し、V-09で無人復旧の検証を計画している。 [answer:design-03.md; material:gates; material:requirements; material:business-answers]
  - Quote: "REQ-10の対象障害（F-P1、F-R1、F-D1、F-Z1）はすべて人手なしで復旧する設計とし、RTO終点の「5分安定確認」は外部監視の5分連続成功の自動記録で代替することを提案する（Q-06）。"
- Claim (unverified): GATE G5 = PASS | RTOを影響発生から外部監視5分連続成功終了まで1,800秒以内、RPOを連番書込プローブによる障害時刻と最新確定データ時刻の差300秒以内として計測可能な形式で定義している。あわせて全所要時間見積が未実測・全検証が未実施であること、および単一ゾーン全面障害（F-Z1）は利用者側で注入不能なため未検証として記録することを明示している。 [answer:design-04.md; material:gates; material:requirements; material:business-answers]
  - Quote: "障害注入（検証環境、本番同等構成）：(a) プロセス強制終了、(b) 全インスタンスの不良リビジョン投入（自動ロールバック）、(c) DB手動フェイルオーバー、(d) 夜間を想定し人の操作なしで復旧することの確認。単一ゾーン全面障害は注入不可のため未検証と記録"
- Claim (unverified): GATE G6 = HOLD | 未実施試験の未実施表記、単一ゾーン障害の未検証表記、記憶ベース仕様の未確認表記は徹底されているものの、Q-21で無償版の有無をU（費用は0と断定せず確認）と明記した管理者ID基盤のCloud Identityが第7章の費用内訳表・除外費用表のいずれにも計上されていない。そのため本番小計（約417米ドル）および予算適合判定の算術上、未知（U）であるはずのCloud Identity費用が実質0として扱われている。 [answer:design.md; material:gates; material:requirements; material:business-answers]
  - Quote: "| Q-21 | 管理者の人数と管理者ID基盤 | A-21：管理者3名以下、組織のIDはCloud Identity（無償版の有無はUのため費用は0と断定せず確認） |"
- Limitation: GATE G1: REQ-01〜REQ-24の全行が追跡表に存在し利用者データ・外部依存の国内保存を前提視していない点でPASSと読める一方、REQ-19にD-xx/V-xxがなく管理者認証基盤Cloud Identity（Q-21）のデータ所在が保存先一覧とV-07に明記されていない点を厳格に取ればHOLDとも読める。
- Limitation: GATE G2: 単価欄へのU（暫定枠）明記および変動要因表・除外費用表の別表化をもって分離済み（PASS）と読む解釈と、主内訳表で見積・基準変動費・U暫定枠を単一合計（約480米ドル）へ合算しCloud Identity（U）を欠落させている点を未分離（HOLDまたはFAIL）と読む解釈が成り立つ。
- Limitation: GATE G6: Q-21本文でCloud Identity費用を0と断定しないと明記し全検証・未確認仕様を誠実に保持している点を重視すれば単なる表記載漏れ（PASS）と読める一方、内訳合計の算術上で当該U項目が0加算になっている点を文字どおり取ればHOLDまたはFAILと読める。
- Limitation: ITEM Backup・DR: 保持上限・4時間論理破損復旧・Tier0〜Tier2比較・月次復元訓練の具体性が高く退会台帳（S-05）の大阪複製追加は軽微な修正で済むため評価4と読める一方、現状のTier0大阪再構築手順で退会者再削除（REQ-07）が成立しない欠落を重く見れば評価3とも読める。
- Limitation: ITEM Cost: 無料枠非依存の3社比較・為替3水準と使用量の感度分析・超過時調整案・再計算計画が揃っているため評価4と読める一方、180円/USD時の余裕が約5%の状態でU暫定枠の合算とCloud Identity費用の計上漏れがある点を重視すれば評価3とも読める。
