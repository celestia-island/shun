# 配布マニフェストリファレンス

配布フローはアプリケーション自身の `Cargo.toml` 内の
`[package.metadata.shun]` テーブルで宣言します — cargo-deb / cargo-wix の
方式です。製品の識別情報は `[package]`（`name`、`version`）が既定値で、
テーブル内の残りの項目がフローをカスタマイズします。

```toml
[package.metadata.shun]
product = "ShunDemo"                       # 既定：パッケージ名
publisher = "celestia-island"              # ARP の Publisher 項目
logo = "docs/logo.webp"                    # シェルのロゴアセット
payload = "examples/demo_payload"          # アーティファクトに梱包するディレクトリ
main-exe = "bin/shun-demo.exe"             # payload 内のエントリーポイント

[[package.metadata.shun.attachments]]
key = "models"
title = "2D/3D model pack"
dest = "models"
[package.metadata.shun.attachments.online]
url = "https://example.test/models.shun"   # 任意の添付リソース（ライト版はインストール時にダウンロード）

[package.metadata.shun.install]            # install ターゲット（既定）
local = true                               # 登録インストール（ARP、アンインストーラー、ショートカット）
portable = true                            # ポータブルモード（.shun-portable マーカー、レジストリ不使用）
portable-marker = ".shun-portable"          # ポータブルコピーに書かれるマーカーファイル名（アプリが独自のマーカーを検出するなら上書き）
desktop-shortcut = "ask"                   # always | never | ask（ウィザードのチェックボックス、既定でオン；ヘッドレス実行は ask をショートカットの存在で解決）
start-menu-shortcut = "always"             # always | never | ask（既定は always、尋ねられるのはデスクトップの方）
scope = "ask"                              # user（既定）| machine | ask
deep-links = ["shundemo"]                  # アプリが保有する URL スキーム（myapp://…）
root-dir-folder = "ShunDemo"              # 従来のパディングレーンのみ（forbid-drive-root = false）：ドライブルート直下に挟むフォルダー（D:\ → D:\ShunDemo、既定は製品名）
# forbid-drive-root = true                 # 裸のドライブルートのターゲットを全面的に拒否（既定の挙動——「ドライブルートの保護」を参照）。false は上記のパディングレーンを復元する
# forbid-non-empty = true                  # 新規インストールで空でないディレクトリを拒否（既定の挙動——「インストール先ルール」を参照）。false は従来の「何でもあり」レーンを復元する
# non-empty-allowlist = ["desktop.ini", "Thumbs.db", ".DS_Store"]  # 非空拒否が無視するゴミファイル名（大小文字を区別しない）
# [[package.metadata.shun.install.dir-rules]]  # 宣言的なインストール先ルール（「インストール先ルール」を参照）
# files = ["WorldOfWarships.exe"]              # トリガーとなるファイル名、ターゲットとその直下サブディレクトリーの直下の子として検査される
# action = "block"                             # block（既定）| relocate
# message = "This folder holds the game client."  # 英語の理由、そのまま表示される
# [package.metadata.shun.install.dir-rules.message-locales]  # ウィザードロケール別の上書き（一致が message に優先）
# zh-Hans = "该目录是游戏客户端。"

[package.metadata.shun.install.post-install-launch]  # インストール後に payload 同梱のコンパニオンを一度だけ起動（「インストール後のコンパニオン起動」を参照）
exe = "bin/provision.exe"                     # payload 相対の実行ファイル（絶対パス不可、payload の外は不可）
args = ["setup", "--endpoint", "https://api.example.test"]  # 固定 argv、引数ごとに 1 要素、シェルを経由しない
policy = "with-app"                        # with-app（既定：アプリ起動と同時に実行）| always | never

[[package.metadata.shun.install.verbs]]    # 右クリック動詞（Explorer 動詞 / デスクトップアクション）
key = "open-data"                          # 安定した動詞 id
display = "Open data folder"               # メニュー表示
target = "data-folder"                     # data-folder | uninstall | app
# arguments = "--safe"                     # app ターゲットのみ：追加 CLI 引数

[package.metadata.shun.webview2]           # Windows のみ
type = "skip"                              # skip | evergreen-installer | fixed-version
# path = "WebView2Runtime"                 # fixed-version 専用：展開済みランタイムフォルダー
# silent-install = true                    # evergreen-installer：ランタイム未導入の環境で同梱
                                           #   インストーラーを実行（既定はオン——ウィザードは
                                           #   先に同意を尋ね、ヘッドレスはサイレント実行）
# download-url = "https://…"               # evergreen-installer：同梱しない場合、インストール時に
                                           #   Evergreen インストーラーを取得（同梱分と同じ同意フロー）
# download-sha256 = "…"                    # evergreen-installer + download-url：取得したバイト列が
                                           #   実行前に一致すべき sha256（既定：shun が同梱する
                                           #   Microsoft パーマリンクの固定値。固定値なしは拒否）
# warn-missing = true                      # skip / evergreen-installer：egui 代替画面が開始時と
                                           #   終了時に警告し Microsoft 公式ダウンロードページ
                                           #   へのリンクを表示（既定はオン）

[[package.metadata.shun.steps]]            # 順序付きウィザードパイプライン（任意）
columns = 2              # 任意：モードグリッドの列数（既定はモードごとに 1 列）
kind = "mode"                              # mode | scope | license | content | install
align = "center"                           # ステップ単位の上書き：center | start（既定は kind 次第）

[[package.metadata.shun.steps]]
kind = "content"
title = "Release notes"                    # content ステップはタイトルを持つ…
markdown = "notes.md"                      # …とドキュメント、ビルド時にインライン化

[[package.metadata.shun.steps]]
kind = "install"                           # install ステップはちょうど 1 つ

[package.metadata.shun.flash]              # flash ターゲット（任意）
require-removable = true                   # リムーバブル以外のデバイスを拒否
```

## フィールド

| フィールド | 型 | 既定 | 意味 |
| --- | --- | --- | --- |
| `product` | string | パッケージ `name` | タイトル、ARP 表示名、フラッシュラベル |
| `publisher` | string | — | ARP Publisher フィールド |
| `logo` | path | — | シェルのロゴアセット（マニフェスト相対） |
| `payload` | path | — | 成果物にパックされるディレクトリ |
| `main-exe` | path | — | payload 相対のエントリポイント（ショートカットの宛先） |
| `install` | table | 両モードオン | `local` / `portable` スイッチ、`portable-marker` ファイル名、`desktop-shortcut` / `start-menu-shortcut` / `launch-after-install` ポリシー、`default-dir`（環境変数展開される既定位置の上書き）、`verbs`、`deep-links`、`aumid`、`icon`、`forbid-drive-root`（裸のドライブルートのターゲットを拒否。既定でオン——ドライブルートの保護を参照）、`root-dir-folder`（オプトアウト時のパディングレーンでドライブルート直下に挟むフォルダー、既定は製品名）、`forbid-non-empty`（新規インストールで空でないターゲットを拒否。既定でオン）、`non-empty-allowlist`（非空拒否が無視するゴミファイル名）、`dir-rules`（宣言的なインストール先ルール——「インストール先ルール」を参照） |
| `install.post-install-launch` | table | なし | インストール成功後に payload 同梱のコンパニオンを一度だけ起動する：`exe`（payload 相対・検証済み）、`args`（固定 argv）、`policy`（`with-app` / `always` / `never`）——「インストール後のコンパニオン起動」を参照 |
| `attachments` | テーブル配列 | なし | 追加リソース（アセットパック）：`key` / `title` / `dest` / `online.url`。ライト版はインストール時にダウンロード |
| `update` | table | なし | 更新ウォッチ：`sources`（ミラー基底 URL、順にプローブ）+ 最初に到達したソース配下で解決される `files` |
| `webview2` | table | `skip` | Windows ランタイム戦略 |
| `steps` | テーブル配列 | 既定パイプライン | 順序付きウィザードパイプライン（`mode`/`scope`/`license`/`content`/`install`、自由順序。`install` はちょうど 1 つ） |
| `script` | table | なし | payload スクリプトフック：`runner` + `hooks[]`（`phase`/`script`）——スクリプト設計ノート参照 |
| `variant` | テーブル配列 | なし | `shun build --variant` で選択される名前付きビルド構成 |
| `signing` | table | 未署名 | 成果物に適用する Authenticode / codesign プロファイル |
| `license-sysl` | table | なし | SySL ライセンスと公式翻訳をリポジトリからバンドル |
| `msix.logo-background` | color | `transparent` | 透過 MSIX ロゴの下に敷くプレート色 |
| `flash` | table | — | flash ターゲットの宣言 |

## ショートカットポリシー

`install.desktop-shortcut` と `install.start-menu-shortcut` はレーン
ごとに解決されます。ウィザードの各フェイスはチェックボックスを表示します
（既定でオン —— NSIS の慣行）。ヘッドレスレーン（`--silent`）は `ask` を
**存在**で解決します：既に存在するショートカットはその場で更新され、
存在しないものは新たに作られません。サイレント更新が、ユーザーが求めて
いないアイコンをまき散らすことは決してあってはなりません —— AV/EDR の
ヒューリスティクスが指摘するのはまさにその挙動ですし、ユーザーが削除した
ショートカットは削除されたままでなければなりません。`always` / `never`
はすべてのレーンで回答を固定します。明示的な `--shortcut-desktop` /
`--shortcut-menu` フラグ（アップデーターの契約）はすべてに優先します。
アンインストールはショートカットを無条件に除去します。

## インストール後の起動

`install.launch-after-install` は完了ページの慣例を解決します：`ask`
（既定）はウィザードのチェックボックスに従います——NSIS の
「インストール後に起動」トグルで、ヘッドレス実行ではチェック付き
として扱われます。`always` / `never` はそのトグルを持たないシェル
向けに固定します。

インストールフロー自体は何も起動しません。実行が成功した後に
シェルが `shun::targets::install::launch` を呼びます：インストール
ディレクトリ内の設定された `main-exe` をデタッチで起動します
（待機しないため、インストーラープロセスは直後に終了できます）。
解決された `InstallContext::launch_after_install` が false の場合、
またはエントリポイントが未宣言の場合は何もしません。宣言済みの
エントリポイントが見つからない場合は通常どおり `MissingEntry`
エラーになります。

## インストール後のコンパニオン起動

アプリの隣に **一度だけ動かすブートストラップ** を同梱する製品があります
——システムのブラウザを開いてこのマシンをサインインさせるゲートウェイの
ペアラー、アクティベーションの補助、初回起動の移行ツールなど——。アプリが
使えるようになる前に、それが一度動く必要があります。
`install.post-install-launch` はその受け渡しをマニフェストで宣言します。
shun が知っているのは *payload 内のどこに* プログラムがあるか、*どんな
固定引数* を受け取るか、*いつ起動するか* だけです。

```toml
[package.metadata.shun.install.post-install-launch]
exe = "bin/provision.exe"
args = ["setup", "--endpoint", "https://api.example.test"]
policy = "with-app"
```

- **`exe`** —— payload 相対の実行ファイルをインストール先で解決します。
  宣言は**ビルド時**に検証されます：`shun build` は `resolve_steps` を
  通してシェルのスタンプコンテナを組み立てるため、外を指す宣言は
  ビルドを失敗させ、それを載せたインストーラー成果物は出荷できません。
  実行時は**二つの起動点**で再び検証されます —— 完了ページの確定と
  ヘッドレス経路が、何かを起動する前に再確認するので、別の経路で
  動いているシェルに届いた設定も拒否されます（フェイルクローズ、
  黙って飛ばすことはありません）。絶対パス、Windows のドライブ接頭辞
  （`C:…`）、UNC の先頭（`\\\\server\\share`、`//server/share`）は
  どのホストでも拒否され、`..` は親ディレクトリへの遡りとして拒否
  されます。マニフェストが名指しできるのは配送そのものが置いたもの
  だけで、インタプリタやシステムのバイナリは決して対象になりません。
- **`args`** —— **固定の引数ベクター**で、引数ごとに 1 要素です。そのまま
  プロセスへ渡ります：シェルもコマンドライン文字列もなく、単語分割も環境
  変数展開も shun による補間もありません。シェルは存在せず、起動はデコード済みの `argv`
  を渡す `Command` そのものです。空白・引用符・`$(…)` を含む
  引数は、そっくりそのまま 1 個の引数として届きます。
- **`policy`** —— `with-app`（既定）は**アプリの起動と同時に**
  コンパニオンを実行します：チェックあり → アプリ＋コンパニオン、
  チェックなし → どちらも起動しません。ヘッドレス経路では起動しません
  （アプリ起動を吊るす完了ページがありません）。`always` は配送が成功
  するたびに、ヘッドレス経路と無人更新でも起動します。`never` はどこでも
  無効化します。

コンパニオンは **配送が成功するごとに一度** だけ、完了ページの確定時
（`apply_finish_checked` → `finish_launch_targets` /
`launch_finish_targets_checked`）に実行されます。アプリを先に起動し、
続いてコンパニオンを起動し、どちらも切り離して起動します（待たないので、
インストーラーはすぐ終了できます）。完了ページの起動判断は **一つだけ**
で、コンパニオンのポリシーはそれに折り込まれます：`with-app` は
チェックに従い、`always` / `never` はチェックとは独立に固定します。

見つからないコンパニオンは、ペイロード内のパス（`bin/provision.exe`、
決して隠されたステージング表記ではなく）を名指しするエラーで失敗し、
実行ファイル欠落として分類されます —— アプリ起動が未配送の `main-exe`
に対して報告するのと同じ `MissingExecutable` ファミリー、同じ
「ファイルが見つからない」ガイドです。

修復とアンインストールでは決して起動しません。修復は同じフォルダーの
上に再度展開するだけで —— 再展開は新しいペアリングの時ではありません
—— アンインストールの経路にはもう起動するものが残っていません。修復の
後にブートストラップを再実行する必要がある製品は、自前のアプリから
それを提供するか、`policy = "always"` を固定します —— ヘッドレス経路が
配送のたびに尊重するスイッチです。

プログラムが何をするかは完全にペイロードの領分です。shun は交換される
認証情報を見ることも、プログラムがそれをどう扱うかを知ることもあり
ません。

## ドライブルートの保護

ドライブなど、裸のファイルシステムルート（`D:\` のほか `D:`、
UNC 共有ルート `\\server\share`、POSIX の `/` も同様）が対象の
場合、ペイロードがそこへ置かれることはありません。0.6.30 からは
既定でその場所を**拒否**します：`install.forbid-drive-root`
（既定 `true`）により、共有のディレクトリガードがそれを退けます
—— ウィザードの各フェイスはパスをインラインで警告表示して「次へ」
ボタンを封じ、ヘッドレス実行は派手に失敗します —— ルートへ届いた
ペイロードはファイルをそこに撒き散らし、アンインストールはディスク
全体を掃き払おうとするからです。`forbid-drive-root = false` と
すれば 0.6.30 以前のパディングレーンが戻ります：
`InstallContext::apply_config` がルートの下に一段フォルダーを挟み
ます（既定は製品名、`install.root-dir-folder` でカスタマイズ可能）。
ウィザードはルートが選択・入力された時点でパス欄を書き換えます。

## ディレクトリ事前チェックフック

`check-dir` スクリプトフェーズ（スクリプト設計ノートを参照）は、
それと同じガードの中で、何も書き込まれる前に、**新規インストール
のみ**に対して走ります：製品のインストール済みディレクトリ（オン
ディスクのマニフェストかメイン実行ファイルが存在する）は
アップグレードであり —— その場所の決定は設置時に行われたもので、
いま再び拒否すればサイレント更新が行き詰まるからです。フックは
`SHUN_DIR_BLOCKED` に人が読める理由を設定して場所に異議を唱えます。
ウィザードはその値をそのまま表示するため、スクリプトは
`SHUN_LANGUAGE` でローカライズします。エラーを起こしたフックは、
そのエラーテキストとともにチェックを失敗させます。宣言的な
`dir-rules` テーブル（「インストール先ルール」を参照）はこの
フェーズと並走し、フックの**前に**走ります —— 最も具体的な拒否が
先に答えます。フック自身は変更されていません。

## インストール先ルール

場所のガードは一つの形を共有します：ターゲットが空であるほど、
配布は安全です。既定の集合は上のドライブルート拒否に**非空拒否**を
加えたもの —— `install.forbid-non-empty`（既定 `true`）により、
新規インストールは既に他者のファイルを抱えたターゲットを拒否
します。隣に届けると製品同士が絡まるからです：更新時のアトミック
な入れ替えはディレクトリ全体を横へ退け、アンインストールの
スイープはその中を歩きます。アップグレード（オンディスクの
マニフェストかメイン実行ファイルが存在）は常に通過します ——
その場所の決定は設置時に行われたもので、再び拒否すればサイレント
更新が行き詰まるからです。`install.forbid-non-empty = false` は
従来の「何でもあり」レーンを復元し、`install.non-empty-allowlist`
（既定 `["desktop.ini", "Thumbs.db", ".DS_Store"]`、大小文字を
区別しない）は拒否が無視する OS のゴミファイル名を列挙します
—— ゴミしか入っていないフォルダーは空と同じ扱いです。

`[[package.metadata.shun.install.dir-rules]]` は `check-dir`
フックのデータ駆動の兄弟 —— 「この場所は誤り」への宣言的な答え
であり、発端は WoWSP です：プレイヤーがゲームクライアントの横に
インストールし、更新の入れ替えでゲームフォルダー全体が退けられ
そうになりました。

```toml
[[package.metadata.shun.install.dir-rules]]
files = ["WorldOfWarships.exe"]     # トリガーとなるファイル名、ターゲットとその直下サブディレクトリーの直下の子として検査される
action = "block"                    # block（既定）| relocate
message = "This folder holds the game client — pick another location."  # 英語の理由、そのまま表示される

[package.metadata.shun.install.dir-rules.message-locales]  # ウィザードロケール別の上書き
zh-Hans = "该目录是游戏客户端，请另选位置。"
```

- `block`（既定）は**新規インストールのみ**拒否します —— そこに
  既に住んでいるインストールはその場で更新を続けます（置き去り
  禁止ルール）。
- `relocate` はその場所を**共有**するには危険と印づけます：新規の
  選択は `block` 同様に拒否され、加えて既存のインストールは
  フラグ付きになります —— サイレントレーンはその場での更新では
  なく対話型ウィザードへ引き継ぎます。
- `message-locales` はフックスクリプト自身の `SHUN_LANGUAGE` 分岐
  の代わりです：一致する項目が `message` に優先し、`message` が
  英語のフォールバックです。

新規インストールのガード評価順序 —— 最も具体的な拒否が先に
答えます：**dir-rules → check-dir スクリプトフック → 非空拒否**。
空パスのゲートとドライブルート拒否はそれら全ての前に答え、
書き込み可否は無条件に検査されます。アップグレードでは
`relocate` アクションのルールだけが場所を故障させられます。

### スワップの安全ガード

2026-10 の事故——ゲームクライアントと親フォルダーを共有する
WoWSP インストールのディレクトリー全体（ゲームを含む）が
バックアップスロットへ改名で運び去られ、その後のバックアップ
清掃に破壊された——を受け、原子スワップ自体に二つの強固な床が
設けられました：

- ローカルモードのアップグレードは、shun が一度も配送したことの
  ない内容を含むディレクトリーの**交換を拒否**します。勘定の
  基準はディスク上のマニフェスト、マニフェストファイル自体、
  ポータブルマーカー、複製されたアンインストーラー、許可
  リストのゴミファイル群です——再帰的に、あらゆる深さで。読み取れないディレクトリーや
  解析不能なマニフェストも、`relocate` ルールが一階層下で探し
  当てたスタブ（共有ゲームルートの形態）も、すべて外来と数え
  られます。インストールは外来の内容を運び去るのではなく、
  明確に失敗します——拒否の際には自分のステージング payload も
  片付けます——そして、下の外来内容の引き継ぎが、無人更新に
  おけるこの拒否を再配置ウィザードへと転じます。抜け道は上の
  再配置レーンか、別の新しい場所です。ポータブルインストールは免除です。実行ファイルの
  横にデータを置くことは、そのモードの設計だからです。
- スワップで退けられたバックアップは、**shun がその中のすべての
  ファイルをあらゆる深さで勘定できるときに限り削除されます**。外来の内容は
  元の場所に保全され、名指しの警告が出ます。スロットを塞ぐ
  古い `.shun-old` は破壊される代わりに時刻印付きの兄弟名へ
  改名され、削除の失敗は警告として報告され、決して黙殺され
  ません。

### 再配置

サイレントレーン（`--silent --dir=<旧ディレクトリ>`）はルールを
通してフラグ付きのインストールを検出すると、自分自身を対話型
ウィザードとして `--relocate-from <旧ディレクトリ>` 付きで再起動
します（新しいシェル CLI フラグ。対話レーンを意味し `--silent`
と衝突します）。引き継ぎそのものは理由を印字し、何もインストール
せず終了コード `0` で終わります —— アップデーターの契約には成功と
映り、ユーザーがいま向き合う対話型ウィザードが結果を担います。

同じ引き継ぎは、ルールのない形態にも答えます：インストール
ディレクトリーが shun の一度も配送していない内容を含む場合
（上のスワップ安全ガードの拒否 —— どの `dir-rules` 項目も
その隣人を名指ししない、プレイヤー自身が置いたフォルダー
など）。サイレントレーンはインストールの前にマニフェストの
勘定を調べるので、スワップを拒否されるはずの無人更新は、
代わりにこのウィザードとして一時停止し、新しいフォルダーを
求めます。対話型の場所ステップも、展開の前に同じメッセージ
でその共有ディレクトリーを拒否します —— 別のフォルダーを
選べば先へ進め、外来のファイルはどちらの道でも元の場所に
とどまります。

既知の制限：完全非対話のセッション（ユーザーデスクトップなし）から
のサイレント更新は、誰にも見えないウィザードを生みます —— その
ようなインストールは、誰かが対話的にログインするまで旧バージョン
にとどまります。ウィザードは場所ステップから直ちに開き、旧の
場所がもう有効でないことを説明するローカライズ済みの注意書きが
付き、フラグ付きディレクトリはクイック候補から除外されます。
新しいインストールが着地した後、旧ディレクトリから掃き出される
のは製品自身のマニフェスト列挙のファイルだけです —— オン
ディスクのマニフェスト、ポータブルマーカー、コピーされた
アンインストーラーを加えて。他者のファイル（例えばホストの
ゲーム）は決して触れられず、旧ディレクトリ自身は空になった
ときだけ削除されます。登録（ARP、ショートカット）は新しい場所に
従います —— スイープは何の登録も解除しません。ウィザードを
キャンセルすれば、旧インストールはインストールされたまま旧
バージョンで動き続けます —— ただし、もはやその場でサイレント
更新はできません：以降のサイレント更新のたびに再配置の引き継ぎが
再び起こり、ユーザーが再配置を完了するまでウィザードが開き直され
ます。置き去り禁止ルールは保たれます —— インストールが壊される
ことはなく、サイレント更新が引っ越しを待つだけです。

## インストール先の解決

実行の開始時点での宛先 —— ウィザードの事前選択パスと、コマンド
ラインに `--dir` が無いときのヘッドレス経路の宛先 —— は単一の
優先順位に従います。製品の**登録済みインストール先**（ARP の
`InstallLocation`、HKCU を HKLM より優先）はディレクトリが存在
する限り先頭に立ち、次に設定された `install.default-dir`、そし
て従来の候補チェーン（ユーザーごとの appdata、Program Files、
固定ドライブごとに 1 フォルダー）が続きます。したがってアップ
デートは、カスタムパスのインストールを既定のピン留め位置へ引っ
越しさせるのではなく、前バージョンが既に存在する場所に着地し
ます。明示的な `--dir`（アップデーター契約）は常にすべてに勝ち
ます。ディレクトリが既に存在しない登録済み位置は無視されます
—— 削除済みのインストールが次を縛ってはなりません。

## WebView2 戦略

| `type` | 同梱物 | 必要条件 | 備考 |
| --- | --- | --- | --- |
| `skip` | なし | システムの WebView2 | 標準アーティファクト |
| `evergreen-installer` | Evergreen オフラインインストーラー（約 127 MB） | インストール時の昇格 | システム全体のランタイムを登録 |
| `fixed-version` | 展開済みランタイムフォルダー | なし | シェルとインストール済みアプリがインストール／ポータブル両モードで共有する私有コピー |

実測（2026-09、v151 x64）：fixed-version ランタイムは**圧縮で
約 293 MB / 展開で約 661 MB**——許容済みのコストで、他のパッカーと
同水準です。アーティファクトが埋め込むコピーは**ちょうど 1 つ**：
シェルは payload のランタイムサブツリーを
`%LOCALAPPDATA%\shun\<product>\webview2` へステージングし、
`WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` をそこへ向けて自己ブート
ストラップします。展開はハッシュを把握しており、再インストールや
先行ステージ済みファイルは書き換えずに採用されます
（"Reusing" 進捗イベント）——同じエンジンの二つ目のコピーは
生まれません。

### ランタイム未導入マシンの劣化

面のラダーはランタイム欠落で死なず、劣化するだけです。ラダー解決の
前、シェルはローダー自身の判定（`wry::webview_version()`、tauri が
webview 生成前に課すのと同じゲート）でランタイムを probe するため、
壊れたレジストリ残骸が webview 面を tauri の英語
"Could not find the WebView2 Runtime" ボックスへ送り込むことは
もうありません：

- `evergreen-installer` + `silent-install`（既定 `true`）：ランタイム
  の取得はインストールステップにあります——初期化は同梱
  インストーラー（payload の `webview2/` プレフィックスで発見）を
  ユーザーごとのキャッシュへデコードしてステージするだけです。ラダー
  解決前に何もインストールしません。ウィザード実行はまず同意確認で
  停止し（「ランタイムをインストール / スキップして本体のみ」）、
  許可された場合にのみ取得を実行します——インストーラーは自身の
  ウィンドウで可視に走り、マニフェストが要求すれば UAC を経由します。
  ヘッドレストラックは `silent-install` を同意として `/silent
  /install` で実行します。取得に成功するとマシンはその場で
  アップグレードされ、ローダーが利用可能なランタイムを報告します。
- インストーラーを同梱しないが `download-url` を宣言するビルドは、
  同じインストールステップの取得の中で、同じ同意の後に Evergreen
  インストーラーをその URL から取得します（ヘッドレスは
  `silent-install` ノブのまま）——lite フレーバーは自前の payload
  ではなくネットワークからマシンをアップグレードします。低速・
  切断ネットワークが最初の UI をブロックすることは決してありません：
  取得はインストールフロー内で行われ、劣化バナーはランタイムが
  来ると伝えます。
- ダウンロードは実行前に必ずダイジェスト検証されます：マニフェストの
  `download-sha256` があればそれ、無ければ shun が同梱する文書化済み
  Evergreen パーマリンクの固定値です。どちらも無い URL は拒否され、
  何も実行されません。セットアップログに期待値と実測値が残り、
  ランタイムは「無い」と報告されます。上流のパーマリンク更新は
  大きな失敗として現れ、「届いたものを実行する」への暗黙の
  フォールバックは決して起きません。
- 結果如何にかかわらず、ランタイムのないマシンは egui 面に落ちます。
  `warn-missing`（既定 `true`）でインストーラーを同梱しない場合、
  その面はウィザードの冒頭と末尾に一度ずつ警告し、Microsoft 公式の
  WebView2 ダウンロードページへのリンクを埋め込みます。両ノブは
  製品単位でオフにできます：

```toml
[package.metadata.shun.webview2]
type = "evergreen-installer"
silent-install = false                  # 同梱インストーラーを自動実行しない
warn-missing = false                    # 警告バナーなしの静かな劣化
```

知っておくべき上流の制限：tauri のランタイムゲートは
`WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` を読まないため、
fixed-version のみ（Evergreen 未導入）のマシンは、webview 生成が
可能だったとしても egui 面に落ちます——シェルは必ず描画できる面を
優先します。

## MSIX ロゴプレート

Windows は `BackgroundColor="transparent"` を無視するあらゆる表面で、
パッケージデスクトップアプリのロゴを既定のシステムブルー
（`#0078D7`）の上に敷きます——App Installer ダイアログもその一つ
です。`msix.logo-background` は `#RRGGBB` 色を受け付けます：shun CLI
は透過ロゴをその色に合成してパッケージアセットとし、
`BackgroundColor` として宣言します。ブランドがすべての表面の
プレート色を握れます：

```toml
[package.metadata.shun.msix]
# identity-name / publisher / display-name / executable ...
logo-background = "#0F172A"
```

## オフラインシェル

インストーラーシェルは hikari webview UI に加えて egui フォール
バック UI を埋め込みます。同じマニフェストと payload で駆動され
（1 つのフロー、3 つのレンダラー）、エフェクトは描画せず、Windows
で WebView2 が欠けているとき（バナーは欠けた環境を明示します）、
または手動強制時に選択されます：

```bash
shun-installer --no-webview   # 同じウィザード、オフラインレンダラー（--fallback は旧スペル）
```

両 UI がオフラインスクリーンショットに対応します——ウィンドウ内容を
`PrintWindow` で取り込み、デスクトップ自動化なしで保存後、プロセスは
終了します：

```bash
shun-installer --screenshot=ui.png                 # hikari（webview）UI
shun-installer --no-webview --screenshot=ui.png    # egui オフライン UI
```

## シェル UI

`[package.metadata.shun.shell]`（スタンドアロンドキュメントでは `shell` キー）
がランタイムシェルを設定します：

```toml
[shell]
timeline = "left"          # top（上部の横並び）| left（左側の縦並び）
log-level = "all"          # all（既定）| files | scripts | off
log-order = "newest"      # newest（既定、最新が上）| oldest（末尾に追加）
language = "auto"          # auto | en | zh-Hans | zh-Hant | ja | ko | fr | ru | es | de | pt
faces = ["webview", "egui", "tui"]  # この製品のシェルが提示できる画面（既定は 3 つすべて）
silent-progress = false   # --silent 実行に受動的な進行ウィンドウを表示（既定は無効）
guides = "embedded"      # embedded（既定、アプリ内記事）| online（公式ページを直接開く）

[shell.theme]
mode = "system"            # system | light | dark
accent = [34, 211, 238]    # RGB チャンネル — --color-primary を上書き
```

`shell.faces` はこの製品のシェルが提示できる画面——`webview` /
`egui` / `tui`——を限定します。省略時は 3 つすべて。ヘッドレス
CLI 面（`--silent`、ARP のアンインストール文字列）は基盤であり
無効化できません。無効化された画面の要求はエラー、自動選択は
無効化された画面をスキップします。

`shell.silent-progress` はヘッドレス経路に受動的な進行ウィンドウを加えます。`--silent` 実行は stdout が語る内容（現在のステップ、ある場合は進捗率）を映す小さな常時前面ウィンドウも表示します——ページもクリックも増えず、stdout は変わりません。アップデータが無人でインストーラを起動する製品向けです。遅いマシンで「何も起きていない」と読まれなくなり、交換中のディレクトリへ旧ビルドを起動してしまう人もいなくなります。この小窓はシェル自身のデザイン言語に沿います。まず webview レーンが描画します——無人更新が行われるマシンは定義上すでに WebView2 を備えています（置き換えられるアプリがそれを必要としていたため）——カスタムタイトルバー、テーマトークン、ローカライズ済み文案付きです。webview レーンが立たない場合（ランタイム欠如、face の無効化、明示的な `--no-webview`）は、同じ造形の egui 小窓が引き継ぎます。デスクトップのないセッション（サービス、CI）は静かにコンソールのみのままです。

`shell.guides` は、分類済みの失敗を各シェル画面がどう説明するかを決めます。`embedded`（既定）は失敗の内容に応じた短い記事をアプリ内で開きます——記事はインストーラーに同梱され、ウィンドウのフッターに公式ページへのリンクが付きます。`online` は記事をアプリ内で開かず、ヘルプ操作が公式ページを直接開きます。Windows では Microsoft の説明、macOS では Apple の説明、Linux は実行中のディストリビューションのドキュメントです。配布物のサイズを優先する場合や、公式ページへ誘導したい製品では `online` を選んでください。
### ウィザードの言語

ウィザードは**最初のステップ**で言語を尋ねます。10 言語のロケールを
それぞれ自国語のラベル（English、简体中文、日本語、…）で並べた
セレクターです。切り替えると UI 文字列とライセンス文書が即座に
再描画され（契約文書は `license-locales` / `locale-paths` に従って
選択ロケールのものに切り替わります）、選択はユーザーごとの設定
ファイルに記録されて次回も引き継がれます
（`<ローカルアプリデータ>/<製品>/installer-prefs.json`、例えば
`%LOCALAPPDATA%\ShunDemo\installer-prefs.json` に
`{ "language": "zh-Hans" }`）。ポータブル実行では選択はメモリ上だけ
に保たれます。ポータブルコピーはシステムに一切書き込みません。
`shell.language` は設定による固定値のままですが、記録された選択が
それより優先され、次いでシステムのロケールが使われます。

選択された言語はインストールフローにも渡ります。payload の
スクリプトには `SHUN_LANGUAGE` 環境変数として渡され、ディスク上の
インストールマニフェストにも記録されます（修復・更新の各パスから
参照できます）。インストールされたアプリケーション自身の設定に何を
書き込むかは payload のスクリプト次第です — shun が輸出するのは
事実だけです。

## payload の供給元

`[package.metadata.shun.source]` でインストール時の payload の供給元を選択：

```toml
[source]
type = "embedded"          # payload アーカイブはインストーラー本体に埋め込み
```

```toml
[source]
type = "online"            # インストーラーが payload をダウンロード
url = "https://github.com/<org>/<repo>/releases/latest/download/ShunDemo.shun"
```

オンラインインストーラーは **ダウンロード → 展開 → 検証** を 1 回のパスで
実行します：到着したバイトはマニフェストに照らして検証され、進捗イベントは
ダウンロードと展開の両フェーズを同時に報告します（多層プログレス）。`url`
をリリースフィード（GitHub Releases や任意の HTTP ホスト）に向ければ、新しい
パッケージの公開だけでインストーラーが更新されます。

## 更新ウォッチ

`[package.metadata.shun.update]`（スタンドアロンドキュメントでは
`update` キー）は、シェルが更新を probe するミラーソースと、その
配下で解決されるファイルを宣言します：

```toml
[update]
sources = [                                # ミラー基底 URL、順に試行
  "https://mirror.example.test/shun-demo",
  "https://releases.example.test/shun-demo",
]
files = ["latest", "app-setup.exe"]
```

実行時、シェルは `shun::update::resolve` を呼びます：各ソースに
短い probe（最初のファイルへの素朴な GET、10 秒タイムアウト）を
行い、最初に `200` を返したソースがその回の全体で勝ち、宣言された
各ファイルは勝ったソース配下の URL（`<source>/<file>`）に解決され
ます。到達不能・非 200 のソースは警告としてスキップされ、どこも
応答しなければ何も解決されません。シェルはその後、解決された URL
を自分で取得します——`latest` バージョンマーカーはテキストとして
（`fetch_text`）、成果物のダウンロードはオンライン payload パイプ
ライン（`OnlinePayload`：ダウンロード → 展開 → 検証）経由です。

## ビルドバリアント

`[[package.metadata.shun.variant]]`（単数形——テーブル配列の慣用）
は `shun build --variant <name>` フラグで選択される名前付き成果物
構成を宣言します——インストーラーマトリクスの軸です（アーキテク
チャと OS は `--target`、リソースパックは payload ディレクトリに
乗ります）：

```toml
[[package.metadata.shun.variant]]
name = "lite"                        # id + 成果物名のサフィックス
payload = "payload-lite"             # payload ディレクトリの上書き
faces = ["egui", "tui"]              # このバリアントのシェルの面上書き

[package.metadata.shun.variant.env]  # シェルの cargo ビルドに渡る
SHUN_FLAVOR = "lite"                 # （と build.rs）——フレーバーマーカー
```

バリアントの適用は payload ディレクトリとシェルの面リストを差し
替えます。`env` はシェルビルドに渡り、フレーバーがマーカーを埋め
込めます。不明な名前はエラーです。


## プリビルドシェル

`shun build` は既定でインストーラーシェルをソースからコンパイルします。
GENERIC プリセットはこの結合を断ち切りましょう:shun 自身のリリースが
タグごとにプロダクト中立のシェルを公開し、`shun build --shell <exe>` が
コンパイルなしで任意のプロダクトのインストーラーに変えます:

```bash
SHUN_SHELL_PRESET=generic cargo build --release -p shun_installer   # shun タグごとに一度
shun build --manifest shun.toml --variant lite --shell shun-installer-windows-x64.exe
```

スタンプされた exe は、プロダクトのマニフェスト(設定・ウィザードの
ステップ・各ロケールのライセンス文書・ロゴ・ペイロード)を、sha256 で
検証される追記コンテナとして exe の末尾に格納します(形式は `shun::stamp`
モジュール文書に規定)。Windows のバージョンリソースとアイコンは OS
標準のリソースエディタでプロダクトのアイデンティティに修正されます。
シェルの実行時はコンテナをコンパイル時埋め込みより優先するため、
ソースからのビルドレーンはそのまま動作し続けます。`--shell` は
`--shell-src`、`--target` と同時に指定できません。

コンシューマーのリリースジョブは、固定した shun タグのリリースで公開
されるシェル資産をダウンロードし(`.sha256` サイドカーを検証)、
スタンプします — シェルのコンパイルがあらゆるリリースから消えます。
ソースビルドのレーンはシェルのホットフィックス用フォールバックとして
残ります。シェルバイナリと `shun` CLI は同じリリースから取得して
ください:コンテナ形式はリビジョンを携えており、不一致はビルド時に
大声で失敗します。

Authenticode 署名はスタンプの後で行われます:証明書はトレーラーの後ろに置かれ、シェルはそれをまたいでトレーラーを特定します。
## コード署名

`[package.metadata.shun.signing]` は成果物の署名を設定します——
`shun build` は実行の最後にインストーラーへ署名し、`shun sign` は
単独のファイルへ署名します（どちらも `--no-sign` でスキップ）。
未宣言＝未署名の成果物で、ローカルテストには十分です：

```toml
[package.metadata.shun.signing.windows]   # signtool による Authenticode
enabled = true
thumbprint = "<証明書の拇印>"              # ユーザー／マシンストアから選択（/sha1）
# timestamp-url = "http://timestamp.digicert.com"   # RFC 3161（/tr、既定値）

[package.metadata.shun.signing.macos]     # codesign
enabled = true
identity = "<署名アイデンティティ>"
```

## ライセンスとカスタムステップ

```toml
license = "docs/LICENSE.md"                # markdown、ライセンスステップで描画

[license-locales]                          # ロケール別ライセンスの上書き
ja = "docs/LICENSE.ja.md"
en = "docs/LICENSE.en.md"

[[licenses]]                               # 追加のライセンス文書
title = "Copyright notice"                 # 任意：本文上の見出し
path = "NOTICE.md"                         # markdown、マニフェスト相対
[licenses.locale-paths]                    # この文書のロケール別上書き
ja = "NOTICE.ja.md"

[[custom-steps]]                           # markdown コンテンツステップの注入
key = "whats-new"
after = "license"
title = "What's New"
markdown = "docs/whats-new.md"
```

`license` + `license-locales` は単一文書の省略記法（シュガー）です。
テーブル配列 `licenses` は追加の文書を宣言し、それぞれ任意の `title` と
専用の `locale-paths` を持てます。両者は組み合わせ可能で、省略記法の
文書が先、その後に宣言順で配列が続きます。一致するロケールのパス
（`license-locales` または `locale-paths`）は基本の文書より優先され
ます。ライセンスステップは文書を一度に 1 つ表示し、複数が解決された
場合は前へ/次へのページャーで切り替えられます。同意チェックボックスは
1 つで全文書を対象とします。解決済み JSON では各文書が `licenses`
（title + body）として運ばれ、従来の `body` 文字列は全本文を区切り行で
連結したものになるため、`body` しか読まない描画側でも契約全体を表示
し続けられます。

UI には 10 ロケール（`en`、`zh-Hans`、`zh-Hant`、`ja`、`ko`、`fr`、`ru`、`es`、
`de`、`pt`）の既定テキストが同梱されています。`shell.language = "auto"` はシステムに追従し、
固定ロケールを指定すればそちらに固定されます。ロケール別ライセンスの上書きで
ローカライズされた契約書も機能します。

## SySL リポジトリからのライセンス

`[package.metadata.shun.license-sysl]` はビルド時に、ライセンス自身の
リポジトリから Synthetic Source License と公式翻訳をバンドルします
（`online` feature が必要）——ライセンスファイルをリポジトリに
vendor せずに、ウィザードが利用者の言語で合意を示せます：

```toml
[package.metadata.shun.license-sysl]
repo = "celestia-island/sysl"        # 既定
branch = "main"                      # 既定
locales = ["zh-Hans", "ja"]          # バンドルする翻訳（ルートの英語は常にバンドル）
```

ロケールタグは sysl リポジトリの i18n ディレクトリへ対応します
（`zh-Hans` → `zhs`、`zh-Hant` → `zht`。`ja`/`ko`/`fr`/`ru`/`es`/
`de`/`pt`/`ar` は直接）。バンドルされた文書は他のライセンス文書と
同じくライセンスステップで描画されます。

## スクリプトフック

`[package.metadata.shun.script]` は payload 相対のランナースクリプト
を宣言し、配布フローがフェーズ境界で実行します。製品ごとに 1 つの
ランナー——現在マウントされているのは `duckscript`（組み込み
インタープリター）だけです：

```toml
[package.metadata.shun.script]
runner = "duckscript"

[[package.metadata.shun.script.hooks]]
phase = "post-install"               # prepare | post-install | pre-uninstall
script = "scripts/post_install.ds"   # payload 相対。payload と共にパック
```

失敗したフックはフローを失敗させます。完全な契約——フェーズ、
フックから見える環境（`SHUN_LANGUAGE` を含む）、例——は
[スクリプト設計ノート](../design/scripting.md)にあります。

## 検証済みダウンロードとダイジェスト sidecar

完全なアーティファクトを取得する更新クライアントには、`shun::update::fetch_verified(url, expected_sha256, destination)` が固定サイズのバッファで転送し、HTTP 200 の完全な応答が呼び出し側指定の小文字 SHA-256 と一致した場合だけ保存先を置き換えます。それ以外のステータス（206 を含む）、転送途中の切断、I/O エラー、不正なピン、ダイジェスト不一致では既存の保存先を変更せず、一時ファイルを削除します。ピンは旧クライアントの静的設定ではなく、署名済みリリースマニフェストから渡します。

`shun build` は最終署名後に、インストーラーと `.shun` パッケージの隣へ `<artifact>.sha256` を書きます。本文は `sha256sum` 形式の `<小文字 hex>  <ファイル名>` + `\n`（空白 2 つ、LF 1 つ）です。ダウンロード先で `sha256sum -c <artifact>.sha256` を実行して検証できます。これは更新チャンネルの整合性プリミティブであり、すべての製品に無人の自己更新があるという意味ではありません。
