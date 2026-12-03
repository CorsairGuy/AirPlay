# Формат трассы обмена (JSONL)

Срез: 3 декабря 2026. Одна строка — одно событие. Формат пишут ядро
(`services/media/src/wire.rs`) и Windows-приложение (`airplay/src/wire.rs`);
строку-фикстуру проверяют оба теста, поэтому расхождение ловится сборкой, а
не глазами.

Включается переменной окружения `AIRPLAY_TRACE=<путь>`; без неё вызовы — no-op.
Файл открывается на дозапись, поэтому прогоны можно накапливать, а `seq`
начинается с нуля в каждом процессе.

## Строка

```json
{"v":1,"seq":0,"ts":1764752400123,"up_ms":12.500,"src":"core","ev":"rtsp.request","sess":null,"f":{"method":"GET","path":"/info","peer":"127.0.0.1","body_len":0,"body":"cbf29ce484222325"}}
```

| Ключ | Тип | Значение |
| --- | --- | --- |
| `v` | число | версия формата, сейчас `1` |
| `seq` | число | порядковый номер в процессе, с нуля |
| `ts` | число | миллисекунды эпохи UTC; форматирование оставлено потребителю |
| `up_ms` | число | миллисекунды от старта процесса, три знака |
| `src` | строка | `core` — ядро, `win` — Windows-приложение |
| `ev` | строка | вид события, см. ниже |
| `sess` | число или `null` | идентификатор медиасессии ядра |
| `f` | объект | поля события; порядок ключей сохраняется |

## События

| `ev` | Кто пишет | Поля |
| --- | --- | --- |
| `rtsp.request` | ядро | `method`, `path`, `peer`, `body_len`, `body`, значения безопасных заголовков `h.*` |
| `rtsp.response` | ядро | `method`, `path`, `status`, `dur_us`, `body_len`, `body`, `h.*` |
| `info.card` | ядро | `features`, `features_txt`, `status_flags`, `model`, `srcvers`, `accessory_type` |
| `session.state` | ядро | `from`, `to`, `reason` |
| `timing.anchor` | ядро | `rate`, `rtp`, `network_ns`, `timeline`, `playing`, `rtp_from_request` |
| `media.group` | ядро | `peers`, `grouped` |
| `app.receiver` | Windows | `state`, `port`, `model`, `features`, `status_flags`, `srcvers` |
| `app.lifecycle` | Windows | `component`, `action` |
| `app.viewer` | Windows | `state`, `pid` |

`body` — 16 шестнадцатеричных цифр FNV-1a 64 от тела. Это отпечаток для
корреляции, не криптографический хеш и не доказательство содержимого:
одинаковое тело даёт одинаковую строку, разные тела почти всегда разные.

## Что в трассу не попадает

- Тела запросов и ответов. Пишутся только длина и отпечаток.
- Значения заголовков сопряжения и идентичности: `Authorization`,
  `Apple-Challenge`, `Apple-Response`, `X-Apple-HKP`, `X-Apple-CloudKX`,
  `X-Apple-Session-ID`, `X-Apple-StreamID`, `X-Apple-Device-ID`, cookies.
- Значения прочих заголовков: для них пишется `present`, значение — только
  для белого списка (`Content-Type`, `Content-Length`, `CSeq`,
  `ProtocolVersion`, `X-Apple-ProtocolVersion`, `X-Apple-ET`,
  `Audio-Latency`, `Public`, `Server`, `RTP-Info`).

## Какой прогон что проверяет

| Вопрос реестра | Что смотреть в трассе |
| --- | --- |
| R-04: набор методов и путей | `rtsp.request` / `rtsp.response`: пары `method path` и статусы; отчёт сравнивает их со списками HomePod и LG |
| C-01: открытый и шифрованный AP1 | `ANNOUNCE` и его статус: 200 — открытый принят, 501 — шифрованный отклонён |
| C-03, C-04, U-01: объявленные биты | `info.card`: `features`, `features_txt`, `status_flags`; отчёт раскладывает биты 15/16/17/27 |
| R-06: состояния сессии | `session.state` и `pair.complete` |
| R-08: якорь и часы | `timing.anchor`: `rate`, `rtp`, `network_ns`, `timeline` |
| Группа | `media.group`: `peers`, `grouped` |
| Windows-сторона | события `src=win`: что именно запущено и на каком порту |

Трасса показывает, что произошло в этом прогоне. Она не доказывает
совместимость: ответ 200 означает, что приёмник ответил, а не что отправитель
принял результат.

## Прогон

```bash
# независимый клиент без сторонних пакетов
python tools/interop.py

# тот же прогон с pyatv: pip install "pyatv==0.14.5" "srptools==1.0.1"
python tools/interop.py --client pyatv

# отчёт по уже снятой трассе
python tools/wire_report.py /tmp/airplay-interop-1234.jsonl
python tools/wire_report.py trace.jsonl --require GET /info
```

На этой машине `cargo` по умолчанию собран под MSVC, а ядро собирается
GNU-инструментарием MSYS2:

```bash
export PATH="/c/msys64/ucrt64/bin:$PATH"
export INTEROP_CARGO="rustup run stable-x86_64-pc-windows-gnu cargo"
```

`python tools/interop.py` возвращает 0, только если клиент получил успешные
ответы, трасса разобралась и `--require` выполнены.
