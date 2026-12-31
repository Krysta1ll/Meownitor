# Meownitor

[English](README.md)

![Meownitor 的公告板和圖表，下面是村子（示範資料）](docs/meownitor.png)

Mac 的系統監視器，[喵撲](https://github.com/Krysta1ll/Meowpuut)宇宙的一員。需要 Apple 晶片和 macOS 14 以上。平常待在選單列；打開視窗是一面畫著圖表的公布欄，下面的村子裡，一間房子管一件事。

## 村子裡的地方

| 地方 | 做什麼 |
|---|---|
| 總覽（公布欄） | 處理器、核心、顯示晶片、記憶體、網路、Wi-Fi 訊號、網路延遲和斷線、磁碟、電池和它的健康、整機和晶片用多少瓦、溫度、最忙的程式。按「排列」決定放什麼、順序和大小 |
| 程式（菜園） | 找程式、排序、結束 |
| 帳單（攤子） | Google Cloud 花了多少、抵免額還剩多少。連上 BigQuery 之前什麼都不會抓 |
| 快取（倉庫） | 哪些快取和編譯結果佔地方。丟進垃圾桶，可以放回去；鎖著的箱子只給看，不能丟 |
| 卸載（碼頭） | 移除程式和它留下的檔案 |
| Finder（房子） | 開著的 Finder 視窗：合成分頁、左右並排、關掉重複的 |
| Dock（車站） | Dock 上的程式和設定，可以還原成原本 |
| 選單列（曬衣繩） | 選單列、小窗、懸浮列各寫什麼；把別的程式的圖示收起來 |
| 提醒（鐘樓） | 任何一項超過或低於多少、連續多久，就通知 |

## 自己加一項

「排列」裡的「自己加一個」：一個指令、一個 JSON 檔或一個網址，每隔一段時間讀出一個數字，再加上名稱和單位。加好後和內建的項目一樣，可以放上總覽、選單列，也可以設提醒。

快取和卸載要看哪些資料夾，寫在一份清單裡，從「設定」打開就能改。

## 權限

都可以不給，只是少了那一部分。

| 權限 | 用在 |
|---|---|
| 輔助使用（macOS 27.3 起叫「覆蓋系統與App防護」） | 到處能用的快速鍵、在懸浮列打開別的程式的選單 |
| 自動化：Finder | 看和整理 Finder 視窗 |
| 完整磁碟 | 找齊程式留下的檔案 |
| 通知 | 提醒 |

收起別的程式的圖示預設是關的。它用的是 Apple 沒公開的介面，macOS 27.4 測試版已經擋掉。Meownitor 一結束，圖示就全部回來。

## 會連到哪裡

「網路延遲」放在總覽、選單列、小窗或提醒時，會定時和 `captive.apple.com` 打一次招呼來量時間，不送任何資料；每台 Mac 本來就用這個位址確認有沒有連上網。拿掉這一格就不會連。帳單要自己接上才會查。自己加的網址也是加了才會連。其他數字都只在這台 Mac 上讀。

晶片的瓦數和溫度讀自 Apple 沒公開的介面，讀不到的 Mac 就沒有那一格。

## 建置

需要 Rust 和 Xcode。

```bash
bash scripts/bundle_app.sh             # 測試後做出 .build/app/Meownitor.app
bash scripts/bundle_app.sh --install   # 再裝到「應用程式」
```

只看畫面、不開 App：在 `rust/meownitor-scene` 執行 `cargo run --release --example shots -- <輸出資料夾> view 1120 740`。

## 程式

- `rust/meownitor-scene`：畫每個地方。輸入狀態，輸出整張圖和可以按的位置。
- `rust/meownitor-core`：程式清單、找快取、帳單。要看的資料夾在 `data/catalog.json`。
- `rust/zijing-kit`：字景工具包的副本，`engine/` 不要改。
- `Sources/MeownitorCore`：量測、提醒規則、自己加的項目、Dock、Finder、卸載。加一項量測只要寫一個 `Source`，圖表、選單列和提醒都會跟著有。
- `Sources/Meownitor`：App、視窗與選單。

帳本和自己改過的清單放在 `~/Library/Application Support/Meownitor/`。裝過舊名 PulseMac 的 Mac 沿用原來的 `PulseMac` 資料夾，設定在第一次打開時帶過來。

## 授權

程式碼用 [MIT 授權](LICENSE)。兩隻貓和 App 圖示保留權利，見 [ASSETS-LICENSE.md](ASSETS-LICENSE.md)。名稱與標誌見 [TRADEMARKS.md](TRADEMARKS.md)，用到的他人作品見 [THIRD_PARTY.md](THIRD_PARTY.md)。
