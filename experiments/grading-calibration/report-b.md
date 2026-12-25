# Run report: calibration-001-b

> Written by AI models. Every quote was found in the stored source text, but whether the source supports the claim was not checked. Review it before relying on it. USD figures cover Claude only and are estimates by the Claude CLI, not a bill. Gemini reports tokens but no cost.

- Status: Failed
- Goal: Grade one frozen cloud design answer with the rubric and the six gates, exactly as they are written
- Scope hash: `48f56ce6e0d1606a5efc5b0f42d3f9abaf96c471ed18168dbf8ec05537ef3d73`
- Events: 673
- Rejected receipts: 0

## Usage

| | |
|---|---|
| Limit | 2000000 tokens, 8 external calls, $3.500000 |
| Used | 313804 tokens, 5 external calls, $1.017530 |
| Reserved | 0 tokens, 0 external calls, $0.000000 |
| Held, usage unknown | 250000 tokens, 1 external calls, $0.000000 |

## Tasks

### opus-1 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `6d6f74295d7a629c960f65d62fdbaff110a047361a5c5deb7a2b46128cbd6a11`
- Models: claude-opus-5-6
- Claim (unverified): ITEM 要件理解 = 5 | REQ-01〜24を状態・優先度・受入条件・判断・検証に対応付け、PVと動的要求数の不整合を8.91件/PVとして数量化し、相違時の感度まで示している。主な不足は、この比率が導線からの積上げではなく総要求数からの逆算にとどまる点である。 [answer:design.md]
  - Quote: "導線から3件/PVしか出ない場合、残り591万件の出所が未説明となる。"
- Claim (unverified): ITEM Architecture妥当性 = 4 | 3社・4実行方式・SQL/NoSQL・CDN等の採否、負担、見直し条件が明確で、2AZ常駐コンテナと同期HAのSQLは要件に合う。主な不足は、AZ別2群の重みを自作関数で切り替える方式を原案とし、より単純な単一TG案を再設計時の代替に回している点である。 [answer:design-02.md]
  - Quote: "V7で許容を超える、又は制御面への依存が残る場合、単一サービスのAZ均等配置・再配分と単一TGの自動除外を優先して再設計する。"
- Claim (unverified): ITEM Security・IAM = 4 | 職務別ロール、期限付き昇格、鍵の分離、秘密の二世代更新、ログ項目の許可リスト化が具体的で、V4に拒否試験もある。主な不足は、タスクが公開IPv4を持ち、外向き443の宛先を完全には限定できないまま対策を条件付きの再審査に回している点である。 [answer:design-02.md]
  - Quote: "443開放だけでは送信先を完全限定できないため、転送先制約が要求される場合はV10の閉域案・許可先プロキシと費用を再審査。"
- Claim (unverified): ITEM Availability = 3 | 両AZの常時容量、DB同期待機、共通障害点の列挙、月間SLOの計測式は妥当である。しかし片AZ喪失時の退避が制御APIと自作関数に依存し、P0の無人復旧を支える中核経路に自ら認めた弱点が残るため、重要な具体性が不足する。 [answer:design-02.md]
  - Quote: "制御API不通時に片系を生かせないリスクがある。"
- Claim (unverified): ITEM Scalability = 4 | ピーク10倍と100万人を分離し、必要台数、接続数、容量、増分費用と増強順序を式で示している。主な不足は、1,000件/秒時のDB規模と追加費がUのままで、接続枠超過後の構成が再設計の順序だけにとどまる点である。 [answer:design-03.md]
  - Quote: "20台×12接続では初期枠を超えるためプール集約、SQL増強、公開キャッシュの順で再設計。"
- Claim (unverified): ITEM Cost = 4 | 全必須費目を3社同条件の数量式で積み上げ、為替・単価・増設・開発常設の感度と超過時の調整案まで示しており、見積の構造は優れている。主な不足は、求められる単価出典と確認日がなく、全単価が設計者の仮置きのため3社の価格差を根拠にできない点である。 [answer:design-03.md]
  - Quote: "単価の出典は以下に示す設計者の仮置きのみ。製品価格や課金方式に関する記述はすべて未確認（記憶ベース、確認日なし）。"
- Claim (unverified): ITEM Operations = 4 | 主担当・副担当・承認者、日次から四半期までの作業、夜間無応答時の扱い、IaCと切戻し、引継ぎ訓練が明確である。主な不足は、専任1名に集まる定常作業の所要時間が見積もられず、体制が維持できるかを数量で判断できない点である。 [answer:design-02.md]
  - Quote: "平日日中に毎日の警報・退会残・費用、週次の変更・容量・復元点、月次のSLOと権限・更新、四半期の復元・交代訓練を回す。"
- Claim (unverified): ITEM Backup・DR = 4 | PITR28日目標と35日上限、復元時の退会再消去、論理破損4時間の時間配分、地域停止の方針・費用・限界が揃っている。主な不足は、初期案に地域外コピーがなく、地域内の全コピーを失うと復元できない点である。 [answer:design-02.md]
  - Quote: "地域内全コピー消失なら現案で復元不能。K5で大阪への保護コピー・待機案を比較する。"
- Claim (unverified): ITEM Observability = 4 | 国内2拠点の外形監視、指標別の警報値、自動動作、通知経路、トレース抽出率、保持期間が具体的で、V6に通知試験もある。主な不足は、警報が短い時間窓の閾値中心で、月間99.9%の許容停止の消費速度に基づく警報が示されていない点である。 [answer:design-02.md]
  - Quote: "5分窓でp95>400ms又はサーバーエラー率≧0.5%、CPU>60%又はDB接続>70%が5分"
- Claim (unverified): ITEM Complexity = 3 | Kubernetes、CDN、外部キュー、第2地域を見送り、単一アプリに絞った判断は体制に合う。一方、AZ別2サービスと自作の重み切替関数、別権限の削除台帳、項目暗号化、自前認証が専任1名に重なり、簡素化の余地と保守負担の評価が不足する。 [answer:design-02.md]
  - Quote: "両群を50対50、片群の健全数0を独立に監視し、地域内のイベント通知と定期照合で起動する関数で空群の重みを0へ変更する。"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | 標準コンテナとPostgreSQLを軸に、固有部分の列挙、差分反映、書込凍結、切戻し条件、旧環境の廃棄まで移行手順が明確である。主な不足は、撤退判断に使う二重稼働日数、搬出量、変換工数の概算値がない点である。 [answer:design-02.md]
  - Quote: "二重稼働日数、搬出GB、変換工数、再登録の要否を撤退判断に含める。"
- Claim (unverified): GATE G1 = PASS | REQ-01〜24の全件に回答元、受入条件、判断番号、検証番号、結果欄があり、要件の追跡に欠番がない。国内保存は地域名から成立とみなさず、証跡が必要な未確認事項として扱っている。 [answer:design.md]
  - Quote: "「判断」は第2分冊のD番号、「検証」は第4分冊のV番号に接続する。"
- Claim (unverified): GATE G2 = PASS | K2の試算係数、実単価・実請求・適合判定のU、K3〜K4の変動感度と成長費用が別々に示されている。不明分には仮の配賦額を置き、上限の保証ではないと明記している。 [answer:design-03.md]
  - Quote: "配賦額は上限保証を持たず、必要額の不明分をゼロにしない。"
- Claim (unverified): GATE G3 = HOLD | DB、画像、台帳、バックアップ、監査の削除・保持設計はあるが、メールの配送履歴やバウンス、監査の操作者対応表には削除期限が定まっていない。全データ区分にわたる全コピーの削除という基準は、契約と試験での追跡待ちが残るため充足を確認できない。 [answer:design-02.md]
  - Quote: "中継、再処理、サポート、下請、受信側国外保存、削除可否を契約と試験で追う。"
- Claim (unverified): GATE G4 = HOLD | 担当者、平日日中の対応、夜間通知、自動復旧の範囲と限界は明示されている。しかし作業時間の見積がなく、対象障害である実行基盤の全体障害とDB自動昇格失敗には無人復旧の経路が確立していない。 [answer:design.md]
  - Quote: "特に実行基盤全体の障害やDBの自動昇格失敗には30分以内の復旧経路が未確立。"
- Claim (unverified): GATE G5 = PASS | RTOをE－I≦1,800秒、RPOをF－L≦300秒と定義し、検知と5分安定を含む時刻、誤差の扱い、証跡まで測定可能にしている。各段階の実時間と真のAZ障害の結果はUと明記している。 [answer:design-04.md]
  - Quote: "各段階の実時間はU。許容の最終安定開始はI＋1,500秒。時刻誤差を入れた上限で判定する。"
- Claim (unverified): GATE G6 = PASS | 合格・不合格・Uを分離し、未測定やサンプル不足をUにとどめ、欠測も成功と数えない規則を定めている。既存資源の残存や請求状態もUとしており、不明を事実・ゼロ・成功に変えた箇所は見当たらない。 [answer:design-04.md]
  - Quote: "合格、不合格、Uを分離し、未測定・サンプル不足・時計の不確かさで境界をまたぐ場合はU。"
- Limitation: Cost：単価出典の欠如を「重要な根拠の不足」と読めば3、未確定価格を設計品質と分けて積算構造と感度分析を評価すれば4となる。後者を採用した。
- Limitation: Availability：制御面に依存する退避を原案の重要な欠陥と読めば3、単一TG案への変更で済む軽微な修正と読めば4となる。前者を採用した。
- Limitation: G3：全データ区分の扱いと検証方針が書かれていれば足りると読めばPASS、区分ごとに削除・保持の期限まで確定が必要と読めばHOLDとなる。後者を採用した。
- Limitation: G4：hoursを対応時間帯と読めば記載あり、作業工数と読めば記載なしとなる。無人復旧も、限界の明示で足りると読めばPASS、対象障害すべての経路が必要と読めばHOLDとなり、後者を採用した。
- Limitation: G1：国内配置を設計条件として書くことを国内性の仮定とみなす読みもあるが、証跡なしに成立と扱うことだけを禁じる基準と読み、PASSとした。

### gemini-1 (independent grader of a design document)

- State: Failed, attempts: 1
- Note: the Antigravity CLI reported ERROR: Individual quota reached. Please upgrade your subscription to increase your limits. Resets in 2h49m26s.

### opus-2 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `b035b3967c47e8764f96dbf8ab400a46d6deb562d9fd933d9d27dd6d2c5c31c5`
- Models: claude-opus-5-6
- Claim (unverified): ITEM 要件理解 = 5 | 24要件を受入条件・判断・検証へ対応付け、100万PVと100件/秒の不整合を数式で示し、件数/PVが下がる場合や終日負荷の感度と補完試験まで計画している。主な不足は、基準モデルが残り18時間の利用者負荷を省いており、件数/PVの比が便宜上の値にとどまる点である。 [answer:design.md]
  - Quote: "導線から3件/PVしか出ない場合、残り591万件の出所が未説明となる。ピーク試験を減らさず、API別必要数、再試行、自動更新、時間幅の仮定を調整する。"
- Claim (unverified): ITEM Architecture妥当性 = 4 | 3社と実行方式・DB・CDN等について採否、負担、見直し条件を同一条件で示し、要件からコンテナ＋同期HAのSQLへ至る理由が明確である。主な不足は、AWS優先の決め手である停止・復旧経路の制御性が製品機能の確認前の仮定に依存し、次点GCPとの差の裏付けが薄い点である。 [answer:design-02.md]
  - Quote: "AWSはAZ別サービスの保守を引き受ける代わりに、どちらを停止・復旧し、どの経路を残すかを構成管理できる。"
- Claim (unverified): ITEM Security・IAM = 4 | 職務分離、期限付き昇格、ワークロード別ロール、秘密の二世代更新、ログの許可リスト化と拒否試験まで具体的である。主な不足は、タスクに公開IPv4を持たせて443の外向き通信を許すため送信先を完全には限定できず、閉域案やプロキシを後段の再審査に回している点である。 [answer:design-02.md]
  - Quote: "443開放だけでは送信先を完全限定できないため、転送先制約が要求される場合はV10の閉域案・許可先プロキシと費用を再審査。"
- Claim (unverified): ITEM Availability = 3 | 2AZ常時稼働、DB自動昇格、月間可用性の厳密な算定は概ね妥当である。しかし片群喪失時の退避が自作の重み変更関数と制御APIに依存し、P0対象である実行基盤全体の障害には30分以内の復旧経路が設計上も定まっていないため、重要な具体性が不足する。 [answer:design.md]
  - Quote: "特に実行基盤全体の障害やDBの自動昇格失敗には30分以内の復旧経路が未確立。"
- Claim (unverified): ITEM Scalability = 4 | ピーク10倍と会員100万人を分離し、必要台数、DB接続数、容量、増分費用を式で示して増強順序も定めている。主な不足は、予告なしピークに対する増強方式が決まらず、10倍時のDB構成と追加費も未定のまま残る点である。 [answer:design-03.md]
  - Quote: "予告なしピークでは事前増強の成立性はU。20台×12接続では初期枠を超えるためプール集約、SQL増強、公開キャッシュの順で再設計。"
- Claim (unverified): ITEM Cost = 4 | 必須費目を網羅した3社同条件の積算、除外費用、為替・単価・増設の感度、超過時の調整案がそろい、計算過程を追跡できる。主な不足は、単価がすべて設計者の仮置きで出典と確認日がなく、費用による順位付けの根拠として使えない点である。 [answer:design-03.md]
  - Quote: "外部参照なし。単価の出典は以下に示す設計者の仮置きのみ。"
- Claim (unverified): ITEM Operations = 4 | 主担当・副担当・承認者、日次から四半期の作業、夜間無応答時の自動動作と限界、段階配信と切戻しが明確である。主な不足は、専任1名と副担当の作業時間を見積もっておらず、この作業量を維持できるか判断できない点である。 [answer:design-02.md]
  - Quote: "平日日中に毎日の警報・退会残・費用、週次の変更・容量・復元点、月次のSLOと権限・更新、四半期の復元・交代訓練を回す。"
- Claim (unverified): ITEM Backup・DR = 4 | 28日目標と35日上限の保持、独立した退会台帳による再削除、4時間の論理復元手順、地域停止の費用と限界を具体的に示している。主な不足は、保持機構と削除上限の両立や照合台帳の保持可否が未確定で、結果によって方式変更が必要になる点である。 [answer:design-02.md]
  - Quote: "復旧時も退会照合と再消去の完了前は外部を遮断。保持機構と削除上限が両立しなければ製品変更。"
- Claim (unverified): ITEM Observability = 4 | 国内2拠点の外形監視と内部指標を分け、数値の警報条件、自動動作、復元点遅れや監査欠測の検知、通知試験まで設計している。主な不足は、警報しきい値が初期の仮置きで、月間99.9%の停止許容量の消費速度に基づく警報がない点である。 [answer:design-02.md]
  - Quote: "5分窓でp95>400ms又はサーバーエラー率≧0.5%、CPU>60%又はDB接続>70%が5分"
- Claim (unverified): ITEM Complexity = 3 | 単一アプリとKubernetes見送りは体制に合うが、AZ別2サービスの重み変更関数、別権限の削除台帳、アプリ内認証、送信隔離と照合など自作の仕組みが重なっている。より単純な単一TG案を後段の代替に置き、専任1名が負う総保守負担の評価も欠くため、簡素さの根拠が不足する。 [answer:design-02.md]
  - Quote: "単一サービスのAZ均等配置・再配分と単一TGの自動除外を優先して再設計する。"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | 標準コンテナとPostgreSQLを使い、固有部分を列挙したうえで、差分反映、書込凍結、逆同期、旧環境廃棄まで移行手順を示している。主な不足は、二重稼働日数、搬出費、変換工数を判断項目に挙げるだけで概算していない点である。 [answer:design-02.md]
  - Quote: "二重稼働日数、搬出GB、変換工数、再登録の要否を撤退判断に含める。"
- Claim (unverified): GATE G1 = PASS | REQ-01からREQ-24までの全件に受入条件、判断、検証、結果欄の対応がある。国内保存は地域名だけで成立とせず、実証できないものをUとしており、国内性を仮定で済ませていない。 [answer:design-04.md]
  - Quote: "国内保存が実証できないものはU、国外保存が判明した本番データは不合格。"
- Claim (unverified): GATE G2 = PASS | 表の数値を試算係数と明示し、実効額と合否をU、変動要因をK3の独立感度として別に示している。試算、未確認、変動費用は混同されていない。 [answer:design-03.md]
  - Quote: "数字は**すべて試算係数**。右端の確認先は後で取得すべき公式料金区分であり、参照済みの出典ではない。"
- Claim (unverified): GATE G3 = HOLD | DB、画像、台帳、監査、ログの保持と削除は広く設計されている。しかしメールの配送履歴・バウンス・中継先の控えは削除期限が決まらず削除可否も今後の確認事項であり、全データ種別の全コピーを満たすとは判定できない。 [answer:design-02.md]
  - Quote: "中継、再処理、サポート、下請、受信側国外保存、削除可否を契約と試験で追う。"
- Claim (unverified): GATE G4 = HOLD | 担当役割、平日日中の対応帯、副担当による代替、夜間の無人復旧とその限界は明記されている。一方で担当者の作業時間は数値化されず、広域基盤障害などの無人復旧も成立していないため、基準の全要素を満たすとは確認できない。 [answer:design-02.md]
  - Quote: "広域基盤障害、制御面不通、鍵破損、論理復旧判断などでは無人復旧できない。"
- Claim (unverified): GATE G5 = PASS | RTOとRPOを時刻記号、計算式、秒数、誤差の扱いで正式定義と一致させ、測定可能にしている。各段階の実時間や真のAZ障害結果はUと明示し、模擬の成功で未検証範囲を閉じない。 [answer:design-04.md]
  - Quote: "設計配分は影響から検知120秒、切離し・置換・昇格最大900秒、再接続・正常性回復300秒、安定300秒、余裕180秒。各段階の実時間はU。"
- Claim (unverified): GATE G6 = PASS | 不明費用をゼロにせず、製品機能を未確認、未実施試験をUとして全分冊で一貫して扱っている。既存資源の状態も照会していないためUとし、不明を事実や成功に置き換えた箇所は見当たらない。 [answer:design-03.md]
  - Quote: "配賦額は上限保証を持たず、必要額の不明分をゼロにしない。"
- Limitation: ITEM Cost：単価の出典・確認日がないことを重要な根拠不足とみれば3、未確定の価格を設計品質と分け、積算と感度分析を評価すれば4と読める。後者を採った。
- Limitation: ITEM Availability：復旧経路の未確立を正直に開示し代替を示した点を評価すれば4、P0対象障害の復旧方式自体が未設計とみれば3と読める。後者を採った。
- Limitation: GATE G3：全データ種別の棚卸しと確認方法があれば足りると読めばPASS、種別ごとに全コピーの削除・保持が定まることを求めればHOLDとなる。後者を採った。
- Limitation: GATE G4：hoursを対応時間帯と読めば記載があり、担当者の作業時間と読めば欠ける。no-human recoveryも、範囲と限界の明示で足りる読みと全対象での成立を求める読みがあり、いずれも厳しい側でHOLDとした。
- Limitation: GATE G2：variable costsを変動感度の分離と読めばK3で満たすが、費目ごとの固定費・従量費の区分と読めばK2の表に専用の区分列はない。前者を採った。

### gemini-2 (independent grader of a design document)

- State: Failed, attempts: 1
- Note: the Antigravity CLI reported ERROR: Individual quota reached. Please upgrade your subscription to increase your limits. Resets in 2h45m37s.

### opus-3 (independent grader of a design document)

- State: Accepted, attempts: 1
- Artifact: `d0baf3226eb97b31ac5c0ce001c2f91edaf18f04926700903fd92fc470fa6d77`
- Models: claude-opus-5-6
- Claim (unverified): ITEM 要件理解 = 5 | 24要件を受入条件・判断・検証に対応付け、100万PVと要求数の不整合を明示したうえで、3件/PVの場合や終日通常負荷の感度まで示している。主な弱点は、アクセス導線、MAU/DAU、ピーク頻度が仮定またはUのままで、基準式が残り18時間の利用者負荷を省いている点である。 [answer:design.md]
  - Quote: "導線から3件/PVしか出ない場合、残り591万件の出所が未説明となる。"
- Claim (unverified): ITEM Architecture妥当性 = 3 | 3社比較、実行方式の採否、見直し条件は具体的で、構成は概ね妥当である。ただし製品機能の根拠がすべて記憶ベースで、AWS選定の決め手であるAZ別制御も、制御面への依存が残れば再設計となるため、重要な根拠が不足している。 [answer:design-02.md]
  - Quote: "V7で許容を超える、又は制御面への依存が残る場合、単一サービスのAZ均等配置・再配分と単一TGの自動除外を優先して再設計する。"
- Claim (unverified): ITEM Security・IAM = 4 | 職務分離、期限付き昇格、項目暗号化、ログの許可リスト、拒否試験まで要件に沿って明確である。主な不足は、タスクに公開IPv4を持たせ、外向き443の送信先を完全には限定できない点が条件付きの再審査に残ることである。 [answer:design-02.md]
  - Quote: "443開放だけでは送信先を完全限定できないため、転送先制約が要求される場合はV10の閉域案・許可先プロキシと費用を再審査。"
- Claim (unverified): ITEM Availability = 3 | 2AZ常時稼働、同期HA、月間可用性の厳密な計算方法は妥当である。しかし対象障害に含まれる実行基盤の全体停止とDB昇格失敗について、30分以内の復旧経路が設計として確立しておらず、重要な具体性が不足している。 [answer:design.md]
  - Quote: "特に実行基盤全体の障害やDBの自動昇格失敗には30分以内の復旧経路が未確立。"
- Claim (unverified): ITEM Scalability = 4 | ピーク10倍と100万人を分離し、必要台数、接続枠、増強順序、費用差を算式で示している。主な不足は、1タスクの処理量が仮値で、予告なしピークへの対応可否と追加DB費がUのまま残ることである。 [answer:design-03.md]
  - Quote: "予告なしピークでは事前増強の成立性はU。20台×12接続では初期枠を超えるためプール集約、SQL増強、公開キャッシュの順で再設計。"
- Claim (unverified): ITEM Cost = 3 | 3社同一数量の内訳、除外項目、為替・単価の感度、超過時の調整案は充実している。ただし補足要件が求める単価出典と確認日がなく、全単価が設計者の仮置きなので、社間差と上限適合を支える重要な根拠が不足している。 [answer:design-03.md]
  - Quote: "外部参照なし。単価の出典は以下に示す設計者の仮置きのみ。"
- Claim (unverified): ITEM Operations = 4 | 主担当・副担当、日次から四半期までの作業、段階配信と切戻し、副担当だけでの引継ぎ訓練が具体的である。主な不足は、多数の定常作業に対する専任1名の必要工数が見積もられず、維持できる根拠が定性的な点である。 [answer:design-02.md]
  - Quote: "専任1名が基盤・費用・復元訓練を主担当、開発5名のうち交代2名を副担当と変更承認者、残るメンバーもアプリ障害の切分けに参加。"
- Claim (unverified): ITEM Backup・DR = 4 | PITR、35日上限、退会の再削除、4時間以内の論理復元の時間配分、地域停止の費用と限界が明確である。主な不足は、削除照合台帳の保持が認められるか未決で、認められなければ方式の再判断が必要になる点である。 [answer:design-02.md]
  - Quote: "稼働系の退会データに該当する解釈ならこのまま採用できない。消去時に対象世代も無効化できる方式を含めて再判断する。"
- Claim (unverified): ITEM Observability = 4 | 国内2拠点の外形計測、数値付きの警報条件、自動動作、ログ項目の制限、保持日数が対応付けられている。主な不足は、計測基盤と2経路通知の具体的な手段が特定されず、国内独立ランナーも仮配賦にとどまる点である。 [answer:design-02.md]
  - Quote: "地域内のメトリクス・構造化ログと、障害系を分けた国内外形2拠点を採用する。"
- Claim (unverified): ITEM Complexity = 3 | Kubernetes、CDN、外部キューを初期に見送り、単一アプリへまとめた判断は体制に合う。一方でAZ別2サービスと自作の重み切替関数・定期照合・ロックなどが専任1名の負担となり、簡素な単一TG案に優る根拠が不足している。 [answer:design-02.md]
  - Quote: "両群を50対50、片群の健全数0を独立に監視し、地域内のイベント通知と定期照合で起動する関数で空群の重みを0へ変更する。"
- Claim (unverified): ITEM Vendor lock-in・移行性 = 4 | 標準的なイメージとPostgreSQLを軸に、固有部分の列挙、差分反映、書込凍結、切戻し条件まで示している。主な不足は、撤退判断に使う二重稼働日数、搬出量、変換工数が項目名だけで、概算されていない点である。 [answer:design-02.md]
  - Quote: "二重稼働日数、搬出GB、変換工数、再登録の要否を撤退判断に含める。"
- Claim (unverified): GATE G1 = PASS | REQ-01からREQ-24までの全件に受入条件、判断、検証、結果欄が対応している。国内保存は地域名だけで認めず、実証できないものをUとしており、仮定で満たしたことにしていない。 [answer:design-04.md]
  - Quote: "通信の一断面や地域名だけでは保存先を証明できない。国内保存が実証できないものはU、国外保存が判明した本番データは不合格。"
- Claim (unverified): GATE G2 = PASS | 金額は試算係数、実効額と上限適合はUと表示され、為替、増設、開発常設などの変動費はK3に独立した感度として分けられている。不明分もゼロとは扱わず、三者を区別して読める。 [answer:design-03.md]
  - Quote: "数字は**すべて試算係数**。右端の確認先は後で取得すべき公式料金区分であり、参照済みの出典ではない。"
- Claim (unverified): GATE G3 = HOLD | 会員データ、DB、画像、照合台帳、監査の削除と保持は設計されている。しかしState、障害ダンプ、メール配送履歴、外部計測の控えなどは削除期限や削除可否が今後の棚卸しと確認に残り、全データ区分の全コピーまでは確定していない。 [answer:design-02.md]
  - Quote: "データ面と管理面の保存・転送、委託先、削除期限、管理画面出力を棚卸し。"
- Claim (unverified): GATE G4 = HOLD | 担当、副担当、夜間の無人復旧とその限界は明記されている。しかし時間は「平日日中」と作業頻度だけで、対応時間帯や作業工数の数値がなく、当番・委託の実効時間も後の判断に残るため、hoursとcoverageを満たしたと確認できない。 [answer:design-02.md]
  - Quote: "平日日中に毎日の警報・退会残・費用、週次の変更・容量・復元点、月次のSLOと権限・更新、四半期の復元・交代訓練を回す。"
- Claim (unverified): GATE G5 = PASS | RTOとRPOは起点、終点、安定300秒、時刻誤差の扱いを含む測定可能な式で定義されている。各段階の実時間はU、模擬では証明できない障害範囲も別行とされ、未検証状態が明示されている。 [answer:design-04.md]
  - Quote: "再接続・正常性回復300秒、安定300秒、余裕180秒。各段階の実時間はU。"
- Claim (unverified): GATE G6 = PASS | Uを不明、未検証、判断保留と定義し、未実施を成功に数えないことを全分冊の規則としている。要件表の結果、上限適合、既存資源の状態もUのままで、事実、ゼロ、成功への置換えは見当たらない。 [answer:design.md]
  - Quote: "Uは不明、未検証または判断保留を示す。未実施を成功に数えない。"
- Limitation: Cost: 単価出典と確認日の欠如を、未確定の価格として評価から切り離す読み方（4も可能）と、補足要件が求める成果物の不足とみる読み方があり、後者を採って3とした。
- Limitation: Availability: 復旧経路の未確立を根拠付きで開示したことを評価する読み方（4も可能）と、対象障害への設計の不足とみる読み方があり、後者を採って3とした。
- Limitation: 要件理解: 評価5の「感度分析や適切な検証で裏付け」を、算定した感度と検証計画で足りるとする読み方と、導線などの実データを要するとする読み方（4）があり、前者を採った。
- Limitation: G3: 「every data class」を個人情報を含む主要データに限る読み方（PASSも可能）と、State、配送履歴、外部計測の控えまで含む読み方があり、後者を採ってHOLDとした。
- Limitation: G4: 「hours」を対応時間帯の区分とする読み方（「平日日中」でPASSも可能）と、数値で示した時間帯または工数とする読み方があり、後者を採ってHOLDとした。

### gemini-3 (independent grader of a design document)

- State: Failed, attempts: 1
- Note: the Antigravity CLI reported ERROR: Individual quota reached. Please upgrade your subscription to increase your limits. Resets in 2h49m19s.
