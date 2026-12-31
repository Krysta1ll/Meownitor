"""Writes sample.json (the state every place is drawn with) for made-up machines: python3 machines.py <notebook|small|large> <out>"""
import json, math, sys

G = 1 << 30
M = 1 << 20
kind = sys.argv[1]
course = lambda f, gap=0: [None] * gap + [round(max(0, f(i)), 2) for i in range(60 - gap)]
wave = lambda mid, a, b: lambda i: mid + a * math.sin(i * .24) + b * math.sin(i * .61)
said = lambda name, s, v=0: dict(name=name, said=s, value=v)

cores, memory, disks, nets, gpus, battery = dict(
    notebook=(18, 36, [("Macintosh HD", 1858, 1190)], ["Wi-Fi"], 1, True),
    small=(8, 8, [("Macintosh HD", 228, 214)], ["Wi-Fi"], 1, False),
    large=(32, 512, [("Macintosh HD", 7450, 3120), ("影片", 14900, 14100), ("備份 2026", 18600, 9000), ("SD", 119, 12)], ["乙太網路", "Thunderbolt 橋接", "Wi-Fi"], 2, False))[kind]


def panel(id, name, unit, value, wide=1, high=1, shape="course", **k):
    return dict(id=id, name=name, unit=unit, value=value, wide=wide, high=high, shape=shape, **k)


rows = [("rustc", 412, 3.1), ("Xcode", 88, 4.2), ("Google Chrome Helper (Renderer)", 41, 1.8), ("Safari", 24, 1.2), ("WindowServer", 12, .6), ("Podcasts", 3, .18), ("Finder", 2, .2), ("mds_stores", 1.4, .4), ("Notes", .8, .3), ("Music", .6, .35), ("kernel_task", .5, .9), ("coreaudiod", .4, .05)] + [(f"helper {i}", 0, .01 * i) for i in range(1, 42)]
top = [dict(name=n, value=c, said=f"kill:{400 + i * 37}") for i, (n, c, _) in enumerate(rows)]
u = memory * .62
panels = [
    panel("cpu", "處理器", "percent", 37, 2, 2, note="程式 28%  系統 9%  負載 5.2", course=course(lambda i: 37 + 12 * math.sin(i * .24 - 14.1) + 40 * math.exp(-(i - 22) ** 2 / 14)), most=100, limits=[88]),
    panel("top", "最忙的程式", "percent", None, 1, 2, "bars", rows=top, limits=[100], opens="go:field"),
    panel("cores", "核心", "percent", None, 1 + (cores > 24), 1, "columns", values=[max(1, 92 * math.exp(-i / (cores / 4)) + 8 * math.sin(i * 2.1)) for i in range(cores)], groups=[said("效率", "", cores // 3), said("效能", "", cores - cores // 3)], note=f"{cores} 個"),
]
panels += [panel(f"gpu{i}", "顯示晶片" + (f" {i + 1}" if gpus > 1 else ""), "percent", 14 + 30 * i, course=course(wave(14 + 30 * i, 8, 4)), most=100, ink="green") for i in range(gpus)]
panels += [panel("memory", "記憶體", "bytes", u * G, 2, 1, note=f"全部 {memory} GB", course=course(wave(u * G, .2 * G, 0)), most=memory * G, limits=[.88 * memory * G], whole=memory * G,
                 parts=[said("使用中", "", u * .55 * G), said("固定", "", u * .2 * G), said("壓縮", "", u * .25 * G)], facts=[said("交換", "1.2 GB"), said("壓力", "正常")])]
panels += [panel("net.down", "下載", "rate", 1.8 * M, course=course(wave(1.6 * M, 1.2 * M, .6 * M)), ink="green", note="今天 3.2 GB"), panel("net.up", "上傳", "rate", 84 * 1024, course=course(wave(90e3, 5e4, 0)), note="今天 410 MB")]
if len(nets) > 1:
    panels += [panel(f"net.{i}", n, "rate", 9 * M / (i + 1), course=course(wave(9 * M / (i + 1), 2 * M, 0)), ink="green") for i, n in enumerate(nets)]
panels += [panel(f"disk.{i}", n, "bytes", (t - used) * G, shape="split", note="可用", whole=t * G, parts=[said("用了", "", used * G)], facts=[said("用了", f"{used} GB"), said("全部", f"{t} GB")], alarm=(t - used) < 50, opens="go:store") for i, (n, t, used) in enumerate(disks)]
if battery:
    panels += [panel("battery", "電池", "percent", 78, course=course(lambda i: 52 + i * .44), most=100, ink="green", note="充滿還要 48 分", more="充電 54 W  充電器 96 W  33 °C"), panel("warmth", "電池溫度", "celsius", 33.4, course=course(lambda i: 30 + i * .06, 8), least=10, most=50, ink="red"),
               panel("battery.health", "電池健康", "percent", 97, shape="split", note="正常", whole=100, parts=[said("還有", "", 97)], facts=[said("循環", "40 次"), said("容量", "6012 mAh")])]
panels += [panel("power.mac", "整機用電", "W", 41.2, course=course(wave(38, 9, 4)), ink="red"),
           panel("power.chip", "晶片用電", "W", 18.4, course=course(wave(17, 8, 3)), ink="red", more="處理器 14.2 W  顯示晶片 3.1 W"),
           dict(panel("wifi.signal", "Wi-Fi 訊號", "dBm", -61, note="夠用", least=-90, most=-30, more="連線 573 Mbps  頻道 132  5 GHz"), course=[round(-61 + 4 * math.sin(i * .3), 1) for i in range(60)]),
           panel("net.delay", "網路延遲", "ms", 58, course=course(wave(58, 9, 5)), ink="gold", note="今天斷線 1 次", more="上次 14:32  共 3 分")]

R = lambda id, name, kind, **k: dict(id=id, name=name, kind=kind, **k)
L = lambda id, name, value, note='', red=False: dict(id=id, name=name, value=value, note=note, red=red)
days = [dict(day=str(i + 1), credit=max(.05, .5 + .4 * math.sin(i * .7)), paid=.12 if i in (20, 21) else 0) for i in range(30)]
most = max(d['credit'] + d['paid'] for d in days)
days = [dict(d, credit=d['credit'] / most, paid=d['paid'] / most, value='NT$%.2f' % (184 * (d['credit'] + d['paid']) / most)) for d in days]
sacks = [("web-shop/target", 1, 11.2, 0), ("engine/target", 1, 8.4, 0), ("Xcode DerivedData", 2, 6.1, 0), ("下載", 0, 3.2, 1), ("app/build", 3, 2.4, 0), ("cargo registry", 1, 2.2, 0), ("影片", 6, 1.9, 1), ("node_modules", 4, 1.3, 0), ("Google Chrome", 5, .92, 0), ("shop/.build", 2, .41, 0), ("Homebrew", 5, .31, 0), ("mise", 5, .12, 0)]
apps = [("Android Studio", "2026.2", 3.1), ("Blender", "5.1", 1.1), ("CapCut", "6.2", 1.9), ("Figma", "126.1", .32), ("Google Chrome", "144.0", 1.3), ("LINE", "9.9", .61), ("Notion", "4.1", .44), ("OBS", "32.0", .6), ("QQ", "6.9", .82), ("Raycast", "1.99", .19), ("Slack", "4.47", .52), ("Spotify", "1.2", .41), ("Steam", "", .02), ("Telegram", "12.1", .2), ("Visual Studio Code", "1.112", .72), ("WeChat", "4.1", 1.0), ("Zoom", "6.8", .3)]
A = [dict(id=n, name=n, version=v, size=int(g * G)) for n, v, g in apps]
cargo = [("CapCut.app", "/Applications/CapCut.app", "本體", 1.9, 1), ("com.lemon.lvoverseas", "/Users/me/Library/Containers/com.lemon.lvoverseas", "容器", .8, 1), ("CapCut", "/Users/me/Library/Application Support/CapCut", "資料", .32, 1), ("com.lemon.lvoverseas", "/Users/me/Library/Caches/com.lemon.lvoverseas", "快取", .11, 1), ("com.lemon.lvoverseas.plist", "/Users/me/Library/Preferences/com.lemon.lvoverseas.plist", "設定", .00001, 0), ("CapCut", "/Users/me/Library/Logs/CapCut", "紀錄", .002, 1), ("com.lemon.agent.plist", "/Users/me/Library/LaunchAgents/com.lemon.agent.plist", "自動啟動", .00001, 1)]
panes = [("Downloads", "~/Downloads", 1, 0), ("shop", "~/Projects/shop", 0, 0), ("Downloads", "~/Downloads", 0, 1), ("Applications", "/Applications", 0, 0), ("release-2.2", "~/Projects/shop/release/2.2", 0, 0)]
wagons = ["Launchpad", "Safari", "Mail", "Messages", "Notes", "", "Xcode", "Android Studio", "Blender", "Sketch", "", "Claude", "Figma", "Spotify", "LINE", "Steam", "Terminal", "設定"]
cloths = [("Raycast", 1, 1), ("1Password", 1, 1), ("Bartender", 0, 1), ("CleanShot X", 0, 1), ("Google Drive", 0, 1), ("Dropbox", 0, 1), ("Claude", 0, 0), ("Google Chrome", 0, 0), ("LINE", 0, 0), ("Spotify", 0, 0), ("Tailscale", 0, 1), ("WeChat", 0, 0), ("Xcode", 0, 0)]
W = lambda n, q, f=True: dict(name=n, path=q, folder=f)
taste = dict(bits=False, fahrenheit=False)
rule = lambda id, name, unit, value, most, limit, over=True, **k: dict(id=id, name=name, unit=unit, value=value, least=0, most=most, limit=limit, over=over, seconds=30, does="通知", on=True, **k)
state = dict(
    mood=dict(busy=.37, alarm=None, alarms=2),
    overview=dict(about=f"Mac · {memory} GB · 開機 3 天 4 時", panels=panels, spans=["2 分鐘", "10 分鐘", "1 小時", "24 小時"], span=0, step=2, taste=taste, editing=False, others=[dict(id=i, name=n) for i, n in [("disk.read", "磁碟讀取"), ("disk.write", "磁碟寫入"), ("swap", "交換"), ("heat", "散熱"), ("bill.left", "帳單餘額"), ("load", "負載")]]),
    disks=[dict(name=n, used=used * G, total=t * G, free=(t - used) * G, low=t - used < 50) for n, t, used in disks],
    programs=dict(rows=[dict(id=400 + i * 37, name=n, path=f"/Applications/{n}.app/Contents/MacOS/{n}", cpu=c, memory=int(m * G)) for i, (n, c, m) in enumerate(rows)], sort=0, total=len(rows)),
    balance='NT$3,342.00', coins=.64,
    bill=dict(ready=True, month='2026-12', earlier=True, later=False, account='我的帳單帳戶', source='BigQuery', synced='12 分鐘前同步', low=False, runway='照這樣用，還能撐 42 天',
              sums=[L('1', '贈送', '+NT$3,000.00'), L('2', '用掉', 'NT$2,914.20'), L('3', '折扣', '-NT$120.00'), L('4', '抵免', '-NT$2,794.20'), L('5', '日均', 'NT$97.14'), L('6', '月底估計', 'NT$3,010.00'), L('7', '實付', 'NT$0.00')],
              alerts=[L('low', '抵免額快到期', '', '促銷 剩 NT$521，還有 9 天')], days=days, day_most='NT$184.00',
              projects=[dict(name='weather', value='NT$1,820.10', part=.62), dict(name='shop', value='NT$1,094.10', part=.38)], kinds=['全部', '伺服器', 'AI', '儲存', '網路'], kind=0,
              services=[dict(name='Compute Engine', value='NT$1,480.00', note='抵免 -NT$1,480  實付 NT$0', part=.51, items=[L('a', 'E2 Instance Core running in Taiwan', 'NT$980.00', 'weather  744 hour'), L('b', 'Storage PD Capacity', 'NT$500.00', 'weather  100 GiB')]), dict(name='Gemini API', value='NT$902.40', note='抵免 -NT$902  實付 NT$0', part=.31, items=[L('a', 'Generate content input tokens', 'NT$902.40', 'shop  18.2 M')]), dict(name='Cloud Storage', value='NT$310.80', note='抵免 -NT$191  實付 NT$120', part=.11, red=True), dict(name='BigQuery', value='NT$81.00', note='抵免 -NT$81  實付 NT$0', part=.02)],
              fresh=[L('g', '每月抵免額', 'NT$3,000.00', '12-05 入帳，2027-12-05 到期')], fresh_sum='+NT$3,000.00',
              grants=[dict(id='g1', name='每月抵免額', status='新入帳', fresh=True, left='NT$2,821.00', note='原本 NT$3,000.00  之前 NT$0.00  這個月 NT$179.00', until='2026-12-05 到 2027-12-05，還有 340 天', before=0, now=.05, rest=.95, mine=True), dict(id='g2', name='促銷', status='快到期', warn=True, left='NT$521.00', note='原本 NT$3,000.00  之前 NT$1,700.00  這個月 NT$779.00', until='2026-01-08 到 2027-01-08，還有 9 天', before=.52, now=.23, rest=.25, mine=True), dict(id='g3', name='試用', status='用完', left='NT$0.00', note='原本 NT$9,000.00', until='已過期', before=1, mine=True)],
              rules=[dict(id='r1', name='每月抵免額', note='5 號入帳 NT$3,000，12 個月', on=True)], found='找到 2 張帳單表', tables=[L('0', 'billing.export.gcp_billing_export_v1_0000', '', 'US')],
              rows=[R('account', '帳單帳戶', 'text'), R('project', '專案', 'text'), R('dataset', '資料集', 'text'), R('table', '帳單表', 'text'), R('region', '地區', 'text'), R('currency', '幣別', 'text'), R('auth', '登入方式', 'pick', words=['自動', '憑證檔', 'gcloud']), R('every', '自動同步', 'pick', words=['15 分', '30 分', '1 小時', '2 小時'], at=1)],
              options=[R('bill.limit', '低於就提醒', 'slide', part=.1, value='NT$1,000'), R('bill.paid', '要自己付錢時提醒', 'switch', at=1)]),
    store=dict(items=[dict(name=n, path="/Users/me/" + n, word=["資料夾", "Rust", "Swift", "Android", "Node", "快取", "資料夾"][k], hue=k, size=int(g * G), locked=False, on=i % 3 != 1, kept=n == "Homebrew", busy="Google Chrome" if n == "Google Chrome" else "", after="Google Chrome 正在用。先結束它，再重新掃描" if n == "Google Chrome" else "編譯過的結果都在這裡。清掉後，每個專案第一次編譯都要從頭來", age="38 天沒動過") for i, (n, k, g, l) in enumerate(x for x in sacks if not x[3])],
               scanned='3:26', tab="free", tabs=[dict(id=i, name=n, size=int(g * G)) for i, n, g in [("free", "可以清", 33.6), ("app", "應用", 4.1), ("web", "瀏覽器", .92), ("dev", "開發", 27.3), ("log", "紀錄", .1), ("install", "安裝檔", 1.2), ("left", "殘留", .06), ("look", "自己決定", 5.1)]], chosen=int(21.4 * G), chosen_count=7, trashed=int(3.2 * G), freed=int(48 * G)),
    pier=dict(apps=A, blind=True, picked=A[2], about='com.lemon.lvoverseas', cargo=[dict(id=str(i), name=n, path=q, kind=k, size=int(g * G), on=bool(o), main=i == 0) for i, (n, q, k, g, o) in enumerate(cargo)]),
    house=dict(panes=[dict(id=i, title=t, path=q, front=bool(f), twice=bool(x)) for i, (t, q, f, x) in enumerate(panes)], options=[R('house.address', '常駐路徑列', 'switch', at=1), R('house.merge', '自動合成分頁', 'switch', at=1), R('house.strip', '自動出現速切列', 'switch')]),
    station=dict(wagons=[dict(id=f"a{i}", name=x or "空白", path=f"/Applications/{x}.app", spacer=not x, broken=x == "Sketch") for i, x in enumerate(wagons)], options=[R('dock.grow', '放大', 'switch', at=1), R('dock.hide', '自動隱藏', 'switch', at=1), R('dock.fast', '馬上出現', 'switch', at=1), R('dock.recent', '最近使用', 'switch'), R('dock.dim', '隱藏的變淡', 'switch', at=1), R('dock.running', '只留執行中', 'switch'), R('dock.size', '圖示', 'slide', part=.36, value='44'), R('dock.large', '放大到', 'slide', part=.28, value='62')], presets=[dict(id='slim', name='平常藏著'), dict(id='stay', name='一直看得到')], saved=True, changed=True),
    washing=dict(cloths=[dict(id=x, name=x, pinned=bool(a), quiet=bool(b)) for x, a, b in cloths], hidden=3, preview='37% · 22.3 GB · NT$3,342.00', shown=[dict(id=p['id'], name=p['name'], said='', bar=i == 0, clock=i % 3 == 1, island=False) for i, p in enumerate(panels) if p['shape'] in ('course', 'split')], access=False),
    tower=dict(alarms=[dict(title='處理器超過 88%', message='96%，連續 30 秒', at='14:32', grave=True), dict(title='記憶體超過 88%', message='33.1 GB', at='11:05')], taste=taste,
               rules=[rule('1', '處理器', 'percent', 37, 100, 88), rule('2', '記憶體', 'bytes', u * G, memory * G, .88 * memory * G), rule('3', disks[0][0], 'bytes', (disks[0][1] - disks[0][2]) * G, disks[0][1] * G, 50 * G, False, ringing=disks[0][1] - disks[0][2] < 50)] + ([rule('4', '乙太網路', 'rate', 9 * M, 100 * M, 80 * M)] if len(nets) > 1 else []),
               keys=[R('disk', '完整磁碟', '', at=1), R('access', '輔助使用', ''), R('notes', '通知', '', at=1), R('apps', '管理 App', '', at=1, off=True)], options=[R('look', '', 'pick', words=['跟著系統', '白天', '晚上'])]),
    clock=dict(course=panels[0], facts=[p for p in panels if p['id'] in ('memory', 'disk.0', 'battery', 'net.down', 'net.up')], taste=taste, step=2),
    tags=[said('處理器', '37%')],
    path=dict(path='~/Projects/shop', at=1, marks=[W('個人', '~'), W('下載', '~/Downloads'), W('應用程式', '/Applications')], rows=[W('shop', '~/Projects/shop'), W('engine', '~/Projects/engine'), W('Notes', '~/Documents/Notes')]))
json.dump(state, open(sys.argv[2], 'w'), ensure_ascii=False)
