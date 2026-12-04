# 交付清單參考

交付流程宣告在應用程式自己的 `Cargo.toml` 裡，位於 `[package.metadata.shun]`
——即 cargo-deb / cargo-wix 的慣例。產品身份預設取 `[package]`（`name`、
`version`），表格內其餘欄位客製化交付流程。

```toml
[package.metadata.shun]
product = "ShunDemo"                       # 預設：套件名稱
publisher = "celestia-island"              # ARP Publisher 欄位
logo = "docs/logo.webp"                    # 殼的 logo 資產
payload = "examples/demo_payload"          # 打包進發行物的目錄
main-exe = "bin/shun-demo.exe"             # payload 內進入點

[[package.metadata.shun.attachments]]
key = "models"
title = "2D/3D model pack"
dest = "models"
[package.metadata.shun.attachments.online]
url = "https://example.test/models.shun"   # 可選附件資源（精簡版在安裝時下載）

[package.metadata.shun.install]            # install target（預設）
local = true                               # 註冊安裝（ARP、解除安裝器、捷徑）
portable = true                            # 可攜模式（.shun-portable 標記，零登錄檔）
portable-marker = ".shun-portable"          # 可攜副本寫入的標記檔名（應用程式偵測自有標記時可覆寫）
desktop-shortcut = "ask"                   # always | never | ask（精靈核取方塊，預設勾選；無頭執行按捷徑是否存在解析 ask）
start-menu-shortcut = "always"             # always | never | ask（預設 always，精靈只詢問桌面那份）
scope = "ask"                              # user（預設）| machine | ask
deep-links = ["shundemo"]                  # 應用程式持有的 URL scheme（myapp://…）
root-dir-folder = "ShunDemo"              # 僅舊墊層通道生效（forbid-drive-root = false）：裸磁碟根目錄下墊的資料夾（D:\ → D:\ShunDemo；預設取產品名）
# forbid-drive-root = true                 # 直接拒絕裸磁碟根目錄目標（預設行為——見「根磁碟保護」）；false 恢復上面的墊層通道
# forbid-non-empty = true                  # 全新安裝拒絕非空目錄（預設行為——見「安裝位置規則」）；false 恢復從前不設防的軌道
# non-empty-allowlist = ["desktop.ini", "Thumbs.db", ".DS_Store"]  # 非空拒絕忽略的垃圾檔名（不區分大小寫）
# [[package.metadata.shun.install.dir-rules]]  # 宣告式安裝位置規則（見「安裝位置規則」）
# files = ["WorldOfWarships.exe"]              # 觸發檔名，按目標目錄與其直接子目錄的直接子項檢查
# action = "block"                             # block（預設）| relocate
# message = "This folder holds the game client."  # 英文原因，原樣顯示
# [package.metadata.shun.install.dir-rules.message-locales]  # 按精靈語言覆寫（命中優先於 message）
# zh-Hans = "该目录是游戏客户端。"

[package.metadata.shun.install.post-install-launch]  # 安裝後執行一次載荷自帶的伴隨程式（見「安裝後伴隨啟動」）
exe = "bin/provision.exe"                     # 載荷相對的可執行檔（不得絕對、不得越出載荷）
args = ["setup", "--endpoint", "https://api.example.test"]  # 固定 argv，一個元素一個參數，不經 shell
policy = "with-app"                        # with-app（預設：隨應用啟動一併執行）| always | never

[[package.metadata.shun.install.verbs]]    # 右鍵選單動詞（Explorer 動詞 / 桌面動作）
key = "open-data"                          # 穩定的動詞 id
display = "Open data folder"               # 選單文字
target = "data-folder"                     # data-folder | uninstall | app
# arguments = "--safe"                     # 僅 app 目標：額外 CLI 參數

[package.metadata.shun.webview2]           # 僅 Windows
type = "skip"                              # skip | evergreen-installer | fixed-version
# path = "WebView2Runtime"                 # fixed-version 專用：解壓後的執行時目錄
# silent-install = true                    # evergreen-installer：無執行階段的機器上執行
                                           #   自帶的安裝器（預設開啟——精靈先詢問，
                                           #   headless 靜默執行）
# download-url = "https://…"               # evergreen-installer：不攜帶安裝器時，安裝期透過網路取得
                                           #   Evergreen 安裝器（與自帶安裝器同一同意流程）
# download-sha256 = "…"                    # evergreen-installer + download-url：執行前下載位元組
                                           #   必須吻合的 sha256（預設用 shun 內建的微軟永久
                                           #   連結固定值；兩者皆無則拒絕執行）
# warn-missing = true                      # skip / evergreen-installer：egui 降級介面在開始
                                           #   與結束時警告並附微軟官方下載頁連結（預設開啟）

[[package.metadata.shun.steps]]            # 有序的精靈管線（可選）
columns = 2              # 可選：模式網格欄數；預設每個模式一欄
kind = "mode"                              # mode | scope | license | content | install
align = "center"                           # 按步驟覆寫：center | start（預設由 kind 決定）

[[package.metadata.shun.steps]]
kind = "content"
title = "Release notes"                    # content 步驟帶有標題…
markdown = "notes.md"                      # …與文件，建置期內嵌

[[package.metadata.shun.steps]]
kind = "install"                           # 恰好一個 install 步驟

[package.metadata.shun.flash]              # flash target（可選）
require-removable = true                   # 拒絕非可移除裝置
```

## 欄位

| 欄位 | 型別 | 預設 | 含義 |
| --- | --- | --- | --- |
| `product` | string | 套件 `name` | 標題、ARP 顯示名稱、燒錄標籤 |
| `publisher` | string | — | ARP Publisher 欄位 |
| `logo` | path | — | 殼的 logo 資產（相對清單檔案） |
| `payload` | path | — | 打包進發行物的目錄 |
| `main-exe` | path | — | payload 內進入點（捷徑目標） |
| `install` | table | 雙模式全開 | `local` / `portable` 開關、`portable-marker` 標記檔名、`desktop-shortcut` / `start-menu-shortcut` / `launch-after-install` 策略、`default-dir`（環境變數展開的預設位置覆寫）、`verbs`、`deep-links`、`aumid`、`icon`、`forbid-drive-root`（拒絕裸磁碟根目錄目標；預設開啟——見「根磁碟保護」）、`root-dir-folder`（退出拒絕後墊層通道裡墊在裸磁碟根目錄下的資料夾，預設取產品名）、`forbid-non-empty`（全新安裝拒絕非空目錄；預設開啟）、`non-empty-allowlist`（非空拒絕忽略的垃圾檔名）、`dir-rules`（宣告式安裝位置規則——見「安裝位置規則」） |
| `install.post-install-launch` | table | 無 | 安裝成功後執行一次載荷自帶的伴隨程式：`exe`（載荷相對，已校驗）、`args`（固定 argv）、`policy`（`with-app` / `always` / `never`）——見「安裝後伴隨啟動」 |
| `attachments` | 表格陣列 | 無 | 選用附件資源（資產包）：`key` / `title` / `dest` / `online.url`；精簡版在安裝時下載 |
| `update` | table | 無 | 更新監視：`sources`（鏡像根 URL，按順序探測）+ `files`，解析到第一個可達源之下 |
| `webview2` | table | `skip` | Windows 執行階段策略 |
| `steps` | 表格陣列 | 預設管線 | 有序精靈管線（`mode`/`scope`/`license`/`content`/`install`，自由排序；恰好一個 `install`） |
| `script` | table | 無 | payload 指令碼鉤子：`runner` + `hooks[]`（`phase`/`script`）——見指令碼設計筆記 |
| `variant` | 表格陣列 | 無 | 由 `shun build --variant` 選取的命名建置設定 |
| `signing` | table | 不簽署 | 套用於建置產物的 Authenticode / codesign 設定 |
| `license-sysl` | table | 無 | 從 SySL 儲存庫打包授權與官方譯文 |
| `msix.logo-background` | 顏色 | `transparent` | 透明 MSIX 圖示底下的底板色 |
| `flash` | table | — | 宣告燒錄目標 |

## 捷徑策略

`install.desktop-shortcut` 與 `install.start-menu-shortcut` 按軌道解析。
精靈各面顯示核取方塊（預設勾選——NSIS 慣例）；無頭軌道（`--silent`）按
**存在性**解析 `ask`：已存在的捷徑原位重新整理，缺失的不憑空建立。靜默
更新絕不能撒出使用者沒有要過的圖示——AV/EDR 啟發式盯的正是這種行為，
而且使用者刪掉的捷徑必須保持刪除。`always` / `never` 在所有軌道固定
取值；明示 `--shortcut-desktop` / `--shortcut-menu` 旗標（更新器契約）
壓過一切。解除安裝無條件移除捷徑。

## 安裝後啟動

`install.launch-after-install` 決定完成頁的慣例：`ask`（預設）跟隨
精靈的核取方塊——即 NSIS 的「安裝完成後立即啟動」開關，無頭執行
視為勾選；沒有該選項的殼可用 `always` / `never` 固定取值。

安裝流程本身從不啟動任何東西，由殼在安裝成功後呼叫
`shun::targets::install::launch`：它在安裝目錄內以游離方式啟動設定
的 `main-exe`（不等待，安裝器行程隨即可以退出）；當
`InstallContext::launch_after_install` 解析為 false、或未宣告進入
點時，呼叫是空操作。進入點已宣告但檔案缺失時，照常回傳
`MissingEntry` 錯誤。

## 安裝後伴隨啟動

有些產品會在應用旁邊附帶一個**只需跑一次的引導程式**——透過系統瀏覽器
讓本機登入的閘道配對器、啟用助手、首啟遷移工具——應用可用之前必須讓它
先跑一次。`install.post-install-launch` 在清單裡宣告這次交接；shun 只
知道程式**在載荷的哪裡**、**收到哪些固定參數**、以及**什麼時候啟動**。

```toml
[package.metadata.shun.install.post-install-launch]
exe = "bin/provision.exe"
args = ["setup", "--endpoint", "https://api.example.test"]
policy = "with-app"
```

- **`exe`**——載荷相對的可執行檔，在安裝目錄內解析。宣告在**建置時**
  校驗：`shun build` 透過 `resolve_steps` 組裝殼的 stamp 容器，因此越界
  宣告會讓建置失敗，任何安裝包都無法攜帶它出廠。執行期在**兩個啟動點**
  再校驗一次：完成頁的確認與無頭通道都會在啟動任何行程之前複查，所以
  透過其他途徑進入執行中殼的設定同樣被拒絕（失敗即拒絕，絕不靜默跳過）。
  絕對路徑、Windows 磁碟機前綴（`C:…`）、UNC 前綴（`\\\\server\\share`、
  `//server/share`）在任何宿主上都拒絕，含 `..` 的成分按上溯目錄拒絕。
  清單只能點名投放自身放進來的東西——絕不會是解譯器或系統二進位。
- **`args`**——**固定參數向量**，一個元素一個參數。它原樣交給行程：
  沒有 shell、沒有命令列字串、沒有分詞、沒有變數展開，shun 也不做任何
  插值。根本不存在 shell：啟動就是一次持有已解碼 `argv` 的 `Command`。帶空格、引號或 `$(…)` 的參數仍**恰好是一個**參數。
- **`policy`**——`with-app`（預設）**隨應用啟動一併執行**：勾選完成頁
  的啟動框 → 應用 + 伴隨程式；取消勾選 → 兩者都不啟動；無頭通道從不
  啟動它（沒有完成頁可以掛載應用啟動）。`always` 在每次成功投遞後
  啟動，無頭通道與無人值守更新也一樣。`never` 在任何通道都不啟動。

伴隨程式**每次成功安裝只跑一次**，在完成頁確認時觸發
（`apply_finish_checked` → `finish_launch_targets` /
`launch_finish_targets_checked`）：先啟動應用，再啟動伴隨程式，都以游離
方式啟動（不等待，安裝器隨即可以退出）。完成頁只有**一個**啟動決定，
伴隨程式的策略折疊在其上：`with-app` 跟隨核取方塊，而 `always` /
`never` 與核取方塊無關地固定伴隨程式。

伴隨程式缺失時報錯並點名它在載荷中的路徑（`bin/provision.exe`，絕不
暴露隱藏的暫存寫法），並歸類為「可執行檔缺失」——與應用啟動對未投放的
`main-exe` 所報告的是同一個 `MissingExecutable` 家族、同一篇「檔案缺失」
指南。

修復與解除安裝**永不**觸發。修復只是在同一目錄上重新解包——重新解包
不是新的配對時刻——解除安裝路徑上已經沒有任何東西可啟動。需要在修復後
重新執行引導程式的產品，可從自己的應用裡提供該入口，或固定
`policy = "always"`——無頭通道每次投遞都會尊重這個開關。

程式本身做什麼完全屬於載荷；shun 從不接觸它交換的憑證，也不會知道
程式拿這些憑證做了什麼。

## 根磁碟保護

裸檔案系統根目錄目標——選中的磁碟（如 `D:\`，`D:`、UNC 共享根
`\\server\share`、POSIX 的 `/` 同理）——不會接收載荷。自 0.6.30 起，
預設行為是**直接拒絕**該位置：`install.forbid-drive-root`（預設
`true`）讓共用的目錄防護將其拒於門外——精靈各面會在行內標出該路徑
並鎖住「下一步」按鈕，無頭執行則大聲失敗——因為投放到根目錄的載荷
會把檔案撒滿整個磁碟根，解除安裝也會試圖清空整顆碟。設定
`forbid-drive-root = false` 可恢復 0.6.30 之前的墊層通道：
`InstallContext::apply_config` 會在根目錄下自動墊一層資料夾，預設取
產品名，可用 `install.root-dir-folder` 自訂，精靈視窗也會在選取或
輸入根目錄的當下改寫路徑框。

## 目錄預檢鉤子

`check-dir` 指令碼階段（見指令碼設計筆記）執行在同一批防護之內、
任何寫入之前，且**僅針對全新安裝**：目錄裡已有本產品的安裝（磁碟
清單或主程式存在）即為升級——其位置決定在落地時已經做出，現在再
否決會把靜默更新晾在半空。鉤子把 `SHUN_DIR_BLOCKED` 設為人類可讀
的原因即可否決該位置；精靈原樣顯示該值，指令碼因此可透過
`SHUN_LANGUAGE` 做在地化。鉤子出錯時，檢查連同其錯誤文字一起
失敗。宣告式 `dir-rules` 表（見「安裝位置規則」）與該階段並行
執行、**先於**鉤子——最具體的否決先答；鉤子本身沒有變化。

## 安裝位置規則

各位置防護形制一致：目標越空，交付越安全。預設集合是上面的
根磁碟保護加上**非空拒絕**——`install.forbid-non-empty`（預設
`true`）讓全新安裝拒絕已裝有外來檔案的目標目錄，因為在它們
旁邊交付會把產品攪在一起：更新時的原子交換會把整個目錄挪開，
解除安裝清掃也會走進其中。升級（磁碟清單或主程式存在）恆放行
——其位置決定在落地時已經做出，再否決會把靜默更新晾在半空。
`install.forbid-non-empty = false` 恢復從前來者不拒的軌道；
`install.non-empty-allowlist`（預設 `["desktop.ini", "Thumbs.db",
".DS_Store"]`，不區分大小寫）列出拒絕邏輯忽略的系統垃圾檔名，
於是只裝著垃圾的資料夾視同空目錄。

`[[package.metadata.shun.install.dir-rules]]` 是 `check-dir`
鉤子的資料化兄弟——對「這個位置不對」的宣告式回答，出身於
WoWSP：玩家把外掛裝在遊戲用戶端旁邊，更新的目錄交換差點把
整個遊戲資料夾挪開：

```toml
[[package.metadata.shun.install.dir-rules]]
files = ["WorldOfWarships.exe"]     # 觸發檔名，按目標目錄與其直接子目錄的直接子項檢查
action = "block"                    # block（預設）| relocate
message = "This folder holds the game client — pick another location."  # 英文原因，原樣顯示

[package.metadata.shun.install.dir-rules.message-locales]  # 按精靈語言覆寫
zh-Hans = "该目录是游戏客户端，请另选位置。"
```

- `block`（預設）**僅否決全新安裝**——已住在那裡的安裝繼續原地
  更新（「絕不晾在半空」規則）。
- `relocate` 標記該位置不宜**共享**：全新選擇像 `block` 一樣被
  否決，且已存在的安裝會被標記——靜默軌道移交互動式精靈，不再
  原地更新。
- `message-locales` 取代鉤子指令碼自己的 `SHUN_LANGUAGE` 分支：
  命中的條目優先於 `message`，後者是英文後備。

全新安裝的防護求值順序——最具體的否決先答：**dir-rules →
check-dir 指令碼鉤子 → 非空拒絕**；空路徑門禁與根磁碟保護先於
它們作答，可寫性檢查無條件執行。升級時只有 `relocate` 動作的
規則能讓位置出錯。

### 升級交換的安全底線

2026-10 的一次事故之後，原子交換本身多了兩道硬底線——當時一個
與遊戲用戶端同住父目錄的 WoWSP 安裝，整個目錄（連同遊戲）被
改名挪進了備份槽，隨後備份清掃把它摧毀：

- 本機模式的升級**拒絕交換**任何持有 shun 從未交付之內容的
  目錄——帳面以磁碟清單、清單檔案本身、便攜標記、複製的
  解除安裝器與白名單垃圾檔案為準——遞迴、任意深度；讀不了的目錄、解析不了的
  清單都算外來內容，`relocate` 規則向下探一層命中的樁檔案
  （共享遊戲根形狀）同樣算。安裝會響亮地失敗，而不是搬走
  外來內容——拒絕時順帶清走自己暫存的 payload——而下方的外來
  內容移交會把無人值守更新遇到的這次拒絕轉成搬遷精靈：出路
  由上面的搬遷車道或另選全新位置給出。便攜
  安裝豁免——可執行檔旁邊放資料正是該模式的設計。
- 被換出的備份**只有在 shun 能帳清其中每一個檔案（任意深度）時才會
  刪除**。任何外來內容都會原地保留並給出點名警告；擋住備份
  槽的陳舊 `.shun-old` 會被改名挪到帶時間戳的兄弟位置而不是
  被摧毀；刪除失敗會以警告形式報告，絕不靜默吞掉。

### 搬遷

靜默軌道（`--silent --dir=<舊目錄>`）經規則發現被標記的安裝後，
以 `--relocate-from <舊目錄>` 重新拉起互動式精靈（新的殼 CLI
旗標；它隱含互動軌道並與 `--silent` 互斥）。移交本身會列印原因並以結束碼 `0` 結束、不安裝任何
東西——更新器契約看到的是成功，使用者眼前接手的互動式精靈才是
結果的主人。

同一移交也回答無規則的形狀：安裝目錄裡持有 shun 從未交付的
內容（即上面的交換安全拒絕——沒有任何 `dir-rules` 條目點名
這位鄰居，比如玩家自己丟進來的資料夾）。靜默軌道在安裝之前
先探一遍清單帳面，於是本會被交換拒絕的無人值守更新轉而暫停
成這個精靈、主動要求換一個新的空資料夾；互動式位置步驟也會
在任何解壓之前以同一口徑拒絕該共享目錄——另選一個資料夾即
可繼續，而外來檔案無論走哪條路都留在原地。

已知限制：完全無互動的工作階段（沒有使用者桌面）發
起的靜默更新會拉起一個無人看見的精靈，這類安裝只能停在舊版本，
直到有人互動登入。精靈直接在位置步驟
開啟，附在地化提示說明舊位置已不再有效，被標記的目錄也會從
快捷候選中剔除。新安裝落地後，只有產品自己的清單所列檔案——
外加磁碟清單、可攜標記與複製的解除安裝器——會被清掃出舊目錄；
外來檔案（比如宿主遊戲）絕不被碰觸，舊目錄本身只在清空後
移除。註冊資訊（ARP、捷徑）跟隨新位置——清掃從不註銷任何東西。
取消精靈則舊安裝保持已安裝、繼續在舊版本上執行——只是再也無法
靜默原地更新：此後每一次靜默更新都會重新觸發搬遷移交、精靈再次
開啟，直到使用者完成搬遷。「絕不晾在半空」規則依然成立——安裝
絕不會被弄壞，只是靜默更新在等待搬遷。

## 安裝位置解析

一次執行的起始目標 —— 精靈視窗預選的路徑，以及命令列未攜帶
`--dir` 時無介面通道的安裝目標 —— 遵循統一的優先順序：產品的
**已註冊安裝位置**（ARP 的 `InstallLocation`，先查 HKCU 再查
HKLM）在其目錄仍然存在時領跑候選鏈；其後是清單設定的
`install.default-dir`，再後是常規候選鏈（每使用者 appdata、
Program Files、每個固定碟各一資料夾）。於是升級會落在上一版
本實際所在的目錄，而不是把自訂路徑的安裝搬遷到釘選的預設
位置；顯式 `--dir`（更新器契約）依然壓倒一切。目錄已不存在的
註冊位置會被忽略 —— 被刪掉的安裝不得錨定下一次安裝。

## WebView2 策略

| `type` | 攜帶物 | 前提 | 說明 |
| --- | --- | --- | --- |
| `skip` | 無 | 系統 WebView2 | 標準發行物 |
| `evergreen-installer` | Evergreen 離線安裝器（約 127 MB） | 安裝時提權 | 註冊系統級執行階段 |
| `fixed-version` | 解壓後的執行階段目錄 | 無 | 私有副本由殼與已裝應用共享，橫跨安裝與可攜模式 |

實測（2026-09，v151 x64）：fixed-version 執行階段**壓縮約 293 MB /
解壓約 661 MB**——已接受的成本，與其他打包器相當。發行物只內嵌
**一份**副本：殼把 payload 的執行階段子樹暫存到
`%LOCALAPPDATA%\shun\<product>\webview2` 並把
`WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` 指向那裡以完成自舉；解壓感知
雜湊，重新安裝與既有檔案會被沿用而非重寫（「Reusing」進度事件）
——同一引擎不會出現第二份。

### 無執行階段機器的降級

面階梯永遠不會因缺少執行階段而死亡——只會降級。階梯解析前，殼用
載入器自身的判定（`wry::webview_version()`，正是 tauri 建立
webview 前的同一道門禁）探測執行階段，登錄檔殘值再也無法把
webview 面送進 tauri 那個英文 "Could not find the WebView2
Runtime" 彈框：

- `evergreen-installer` + `silent-install`（預設 `true`）：執行階段
  的取得位於安裝步驟——初始化只解碼並暫存自帶的安裝器（按
  payload 的 `webview2/` 前綴發現）到使用者級快取，面階梯解析前
  不執行任何安裝。精靈執行會先停在同意詢問（「安裝執行階段 /
  跳過，僅安裝主程式」），僅在同意後才可見地執行取得——安裝器以
  自身視窗執行，其清單要求提權時走 UAC。無頭軌道以
  `silent-install` 作為同意，以 `/silent /install` 靜默執行。取得
  成功即原地升級機器——穩定後載入器即回報執行階段可用。
- 不攜帶安裝器但宣告了 `download-url` 的建置，會在安裝步驟的同一
  取得流程中、經同一同意之後從該位址連網取得 Evergreen 安裝器
  （無頭執行仍由 `silent-install` 把關）——lite 版透過網路而非
  自帶 payload 升級機器。慢網或斷網永遠不會阻塞首個介面：取得
  發生在安裝流程內，降級橫幅也會說明執行階段即將到來。
- 每次下載都會在執行前做摘要校驗：清單給了 `download-sha256` 就用它，
  否則用 shun 內建的、針對官方 Evergreen 永久連結的固定值。兩者皆無
  的位址一律拒絕——不執行任何東西，安裝日誌寫明期望摘要與實際摘要，
  執行階段按「缺失」回報。上游輪換永久連結是一次響亮的失敗，絕不會
  靜默回退成「來什麼跑什麼」。
- 無論結果如何，機器仍無執行階段則落到 egui 面。`warn-missing`
  （預設 `true`）且未攜帶安裝器時，該面在精靈開始與結束處各警告
  一次，並內嵌跳轉到微軟官方 WebView2 下載頁的連結。兩個開關
  均可按產品關閉：

```toml
[package.metadata.shun.webview2]
type = "evergreen-installer"
silent-install = false                  # 永不自動執行自帶的安裝器
warn-missing = false                    # 靜默降級，不帶警告橫幅
```

一個值得了解的上游限制：tauri 的執行階段門禁不讀取
`WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`，因此「僅 fixed-version、未安裝
Evergreen」的機器即便本可建立 webview，也會落到 egui 面——殼優先
選擇一定能渲染的面。

## MSIX 圖示底板

Windows 會在每個忽略 `BackgroundColor="transparent"` 的表面上，把
打包桌面應用的圖示墊在預設系統藍（`#0078D7`）上——App Installer
對話框就是其中之一。`msix.logo-background` 接受 `#RRGGBB` 顏色：
shun CLI 把透明圖示合成到該色上作為套件資產，並把它宣告為
`BackgroundColor`，品牌由此掌控每個表面的底板色：

```toml
[package.metadata.shun.msix]
# identity-name / publisher / display-name / executable ...
logo-background = "#0F172A"
```

## 離線殼

安裝殼除了 hikari webview UI 之外，還內嵌一個 egui 離線 UI。它由
同一份清單與 payload 驅動（一份流程，三個渲染器），不渲染特效，
並在 Windows 缺少 WebView2 時被選中（橫幅會明確說明缺失的環境）
或手動強制：

```bash
shun-installer --no-webview   # 同一精靈，離線渲染器（--fallback 為舊拼寫）
```

兩個 UI 都支援離線截圖——視窗內容以 `PrintWindow` 擷取，無需桌面
自動化，存檔後行程即退出：

```bash
shun-installer --screenshot=ui.png                 # hikari（webview）UI
shun-installer --no-webview --screenshot=ui.png    # egui 離線 UI
```

## 殼 UI

`[package.metadata.shun.shell]`（獨立文件中使用 `shell` 鍵）配置執行時殼：

```toml
[shell]
timeline = "left"          # top（頂部橫排）| left（左側直排）
log-level = "all"          # all（預設）| files | scripts | off
log-order = "newest"      # newest（預設，最新在頂）| oldest（追加在尾部）
language = "auto"          # auto | en | zh-Hans | zh-Hant | ja | ko | fr | ru | es | de | pt
faces = ["webview", "egui", "tui"]  # 本產品殼可呈現的介面（預設三項全開）
silent-progress = false   # 為 --silent 執行顯示被動進度小窗（預設關閉）
guides = "embedded"      # embedded（預設，內建短文）| online（直接開啟官方頁面）

[shell.theme]
mode = "system"            # system | light | dark
accent = [34, 211, 238]    # RGB 色頻——覆寫 --color-primary
```

`shell.faces` 限定本產品殼可呈現的介面——`webview` / `egui` /
`tui`；缺省即三項全開。headless CLI 面（`--silent`、ARP 解除安裝
字串）是基底，無法停用。請求被停用的介面是錯誤；自動選擇會跳過
被停用的面。

`shell.silent-progress` 讓無頭通道帶上被動進度小窗：`--silent` 執行會額外渲染一個置頂小窗，同步 stdout 正在報告的內容（當前步驟、有進度時的百分比）——沒有頁面、沒有點擊，stdout 原樣不變。面向由更新器無人值守拉起安裝器的產品：慢機器上安裝不再被讀成「什麼都沒發生」，也就沒有人會把舊版本啟動進正在交換的目錄。這扇小窗走的是殼自身的設計語言：優先由 webview 車道渲染——無人值守更新所在的機器按定義已具備 WebView2（被取代的應用正需要它）——帶自訂標題列、主題權杖與在地化文案；當 webview 車道起不來（執行階段缺失、face 被停用、顯式 `--no-webview`）時，由同樣造型的 egui 小窗接手。沒有桌面工作階段的環境（服務、CI）自動保持純主控台。

`shell.guides` 決定安裝器怎麼解釋已歸類的失敗。`embedded`（預設）會針對具體故障開啟一篇內建短文——文章隨安裝器一起發布，視窗底部還帶官方頁面連結。`online` 則完全不開啟內建文章，幫助動作直接開啟官方頁面：Windows 開微軟的說明，macOS 開蘋果的說明，Linux 依正在執行的發行版開啟對應文件。在意安裝包體積，或更願意讓使用者看官方頁面時選 `online`。
### 精靈語言

精靈會在**第一步**詢問語言：選擇器列出全部十個支援的語言，每項都以
自身語言標注（English、简体中文、日本語……）。切換後 UI 文案與授權
文件立即跟著切換——授權文件按 `license-locales` / `locale-paths`
跟隨所選語言——而且該選擇會記入每使用者偏好檔，下次執行自動沿用
（`<本機應用程式資料目錄>/<產品>/installer-prefs.json`，例如
`%LOCALAPPDATA%\ShunDemo\installer-prefs.json`，內容形如
`{ "language": "zh-Hans" }`）。可攜執行只把選擇保存在記憶體中——
可攜副本不寫任何系統狀態。`shell.language` 仍是設定層面的固定項，
但記住的選擇優先於它，其後才是系統語言。

所選語言還會隨安裝流程傳遞：payload 指令碼透過 `SHUN_LANGUAGE`
環境變數取得它，同時它也被寫入磁碟上的安裝清單（修復/更新等後續
流程可以讀取）。要往已安裝應用程式自身的設定裡寫什麼由 payload 的
指令碼決定——shun 只匯出事實。

## Payload 來源

`[package.metadata.shun.source]` 選擇安裝時 payload 的來源：

```toml
[source]
type = "embedded"          # payload 封存內嵌於安裝器本體
```

```toml
[source]
type = "online"            # 安裝器自行下載 payload
url = "https://github.com/<org>/<repo>/releases/latest/download/ShunDemo.shun"
```

線上安裝器以單次流水線完成 **下載 → 解壓 → 校驗**：位元組到達即按清單校驗，
進度事件同時回報下載與解壓兩個階段（多層進度）。把 `url` 指向發布源
（GitHub Releases 或任意 HTTP 主機），發布新套件即完成安裝器更新。

## 更新監視

`[package.metadata.shun.update]`（獨立文件中使用 `update` 鍵）宣告
殼探測更新用的鏡像源，以及解析到鏡像之下的檔案：

```toml
[update]
sources = [                                # 鏡像根 URL，按順序嘗試
  "https://mirror.example.test/shun-demo",
  "https://releases.example.test/shun-demo",
]
files = ["latest", "app-setup.exe"]
```

執行時殼呼叫 `shun::update::resolve`：對每個源做一次短探測（GET
第一個檔案，10 秒逾時），第一個應答 `200` 的源贏得整輪解析，宣告
的每個檔案都解析到獲勝源之下的 URL（`<source>/<file>`）。不可達
或非 200 的源以警告記錄跳過；全部無應答則什麼都不解析。隨後殼自行
拉取解析出的 URL——`latest` 版本標記以文字讀取（`fetch_text`），
產物下載走線上 payload 流水線（`OnlinePayload`：下載 → 解壓 →
校驗）。

## 建置變體

`[[package.metadata.shun.variant]]`（單數——表格陣列慣用法）宣告
`shun build --variant <name>` 旗標選取的命名產物設定——安裝器矩陣
的各條軸（架構與系統來自 `--target`，資源包跟隨 payload 目錄）：

```toml
[[package.metadata.shun.variant]]
name = "lite"                        # id + 產物名後綴
payload = "payload-lite"             # payload 目錄覆寫
faces = ["egui", "tui"]              # 該變體殼的介面覆寫

[package.metadata.shun.variant.env]  # 傳遞給殼的 cargo 建置
SHUN_FLAVOR = "lite"                 # （及其 build.rs）——風味標記
```

套用變體會替換 payload 目錄與殼的介面清單；`env` 隨殼建置傳遞，
風味可藉此嵌入標記。未知名稱是錯誤。


## 預建構 shell

`shun build` 預設從原始碼編譯安裝器 shell。GENERIC 預設打破了這一
耦合:shun 自己的 release 按每個 tag 發布一份產品中立的 shell,
`shun build --shell <exe>` 無需編譯即可把它變成任意產品的安裝器:

```bash
SHUN_SHELL_PRESET=generic cargo build --release -p shun_installer   # 每個 shun tag 一次
shun build --manifest shun.toml --variant lite --shell shun-installer-windows-x64.exe
```

蓋章後的 exe 在檔案尾部攜帶產品的 manifest——設定、精靈步驟、各語言
授權文件、logo、payload——存放於一段經 sha256 驗證的附加容器中(格式
規範見 `shun::stamp` 模組文件);Windows 版本資源與圖示則由作業系統
自帶的資源編輯器補寫為產品身份。shell 執行時優先讀取容器而非編譯期
內嵌,因此從原始碼編譯的通道保持不變;`--shell` 與 `--shell-src`、
`--target` 互斥。

消費方的 release 任務下載與其鎖定的 shun tag 對應的 shell 資產(驗證
`.sha256` 附屬檔案)並蓋章——shell 編譯從此退出每一次發版。原始碼編譯
通道仍保留為 shell 熱修的兜底。shell 二進位與 `shun` CLI 請取自同一
發布:容器格式帶有修訂號,不匹配會在建置時報錯。

Authenticode 簽署在蓋章之後進行:憑證落在 trailer 之後,shell 會跨過它定位 trailer。
## 程式碼簽署

`[package.metadata.shun.signing]` 設定建置產物的簽署——`shun build`
在流程末尾為安裝器簽署，`shun sign` 為獨立檔案簽署（均可
`--no-sign` 跳過）。缺省即不簽署，本機測試無妨：

```toml
[package.metadata.shun.signing.windows]   # 經 signtool 的 Authenticode
enabled = true
thumbprint = "<憑證指紋>"                 # 從使用者/機器憑證庫選取（/sha1）
# timestamp-url = "http://timestamp.digicert.com"   # RFC 3161（/tr，預設值）

[package.metadata.shun.signing.macos]     # codesign
enabled = true
identity = "<簽署身分>"
```

## 授權與自訂步驟

```toml
license = "docs/LICENSE.md"                # markdown，渲染於授權步驟

[license-locales]                          # 分語言授權覆寫
zh-Hant = "docs/LICENSE.zh-Hant.md"
ja = "docs/LICENSE.ja.md"

[[licenses]]                               # 追加授權文件
title = "Copyright notice"                 # 可選：正文上方的標題
path = "NOTICE.md"                         # markdown，相對清單檔案
[licenses.locale-paths]                    # 該文件的分語言覆寫
zh-Hant = "NOTICE.zh-Hant.md"

[[custom-steps]]                           # 注入 markdown 內容步驟
key = "whats-new"
after = "license"
title = "What's New"
markdown = "docs/whats-new.md"
```

`license` + `license-locales` 是單文件簡寫；表格陣列 `licenses` 宣告
更多授權文件，每份可帶可選 `title` 與自己的 `locale-paths`。兩者可以
同時使用：簡寫文件排在最前，陣列按宣告順序依次排列。符合目前語言的
路徑（`license-locales` 或 `locale-paths`）優先於基礎文件。授權步驟
一次顯示一份文件，多份時以「上一份/下一份」翻頁；唯一的同意核取方塊
涵蓋全部文件。解析後的 JSON 中每份文件存於 `licenses`（title + body），
而舊的 `body` 字串把所有正文用分隔線串接，只讀 `body` 的渲染器也能
完整呈現整份協議。

介面內建十種語言的預設文案（`en`、`zh-Hans`、`zh-Hant`、`ja`、`ko`、`fr`、
`ru`、`es`、`de`、`pt`）；`shell.language = "auto"` 跟隨系統，固定語言可直接指定，
分語言授權覆寫保證本地化協議正常運作。

## 從 SySL 儲存庫取授權

`[package.metadata.shun.license-sysl]` 建置期從授權自己的儲存庫打包
Synthetic Source License 及其官方譯文（需 `online` feature）——
精靈無需在儲存庫裡存放授權檔案即可按使用者語言展示協議：

```toml
[package.metadata.shun.license-sysl]
repo = "celestia-island/sysl"        # 預設
branch = "main"                      # 預設
locales = ["zh-Hans", "ja"]          # 要打包的譯文（根目錄英文始終打包）
```

語言標籤映射到 sysl 儲存庫的 i18n 目錄（`zh-Hans` → `zhs`、
`zh-Hant` → `zht`；`ja`/`ko`/`fr`/`ru`/`es`/`de`/`pt`/`ar` 直接
對應）。打包出的文件像其他授權文件一樣渲染在授權步驟。

## 指令碼鉤子

`[package.metadata.shun.script]` 宣告 payload 相對路徑的執行器
指令碼，交付流程在階段邊界執行它們。每產品一個執行器——目前只
掛載 `duckscript`（內嵌直譯器）：

```toml
[package.metadata.shun.script]
runner = "duckscript"

[[package.metadata.shun.script.hooks]]
phase = "post-install"               # prepare | post-install | pre-uninstall
script = "scripts/post_install.ds"   # payload 相對路徑，隨 payload 打包
```

失敗的鉤子會中斷整個流程。完整契約——階段、鉤子可見的環境（含
`SHUN_LANGUAGE`）與示例——見[指令碼設計筆記](../design/scripting.md)。

## 校驗下載與摘要旁檔

需要下載完整產物的更新用戶端可呼叫 `shun::update::fetch_verified(url, expected_sha256, destination)`：固定大小緩衝串流下載，只有完整 HTTP 200 回應的 SHA-256 與呼叫方指定的小寫摘要一致時才取代目標。任何其他狀態碼（含 206）、傳輸截斷、I/O 錯誤、非法 pin 或摘要不符，都不會改動既有目標，並會清除暫存檔。pin 必須來自簽名發佈清單，不可寫死在舊用戶端設定裡。

`shun build` 在最終簽章後，於安裝器與 `.shun` 套件旁寫入 `<artifact>.sha256`。內文採 `sha256sum` 格式 `<小寫十六進位>  <檔名>` + `\n`（兩個空格、一個 LF）。於下載目錄執行 `sha256sum -c <artifact>.sha256` 即可驗證。這是更新通道的完整性原語，不代表所有產品都已具備無人值守自更新能力。
