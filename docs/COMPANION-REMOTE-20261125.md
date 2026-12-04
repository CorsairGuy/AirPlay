# Companion Link: пульт и клавиатура — 25 ноября 2026

Этот документ объединяет исторические заметки о пульте, сессии и тачпаде. Разделы относятся к разным датам и веткам, поэтому ранние ограничения могли измениться. Текущее состояние проверяйте по коду; совместимость с устройством отдельно не подтверждена.

> Историческая заметка о реализации. Сведения о базе ветки и тестах ниже относятся к моменту написания; текущее состояние — в [STATUS](STATUS.md).

При интеграции добавлены проверка финального ответа pair-verify до выдачи ключей, ограничения буфера/распаковки OPACK и защита от переполнения nonce. Реальная совместимость с устройством остаётся непроверенной.

Ветка `feat/companion-remote` от `main` (`847fe38`). Закрывает пункт очереди
«Companion-пульт» и строку D13 плана (сверка с референсами), опираясь на
D41, D42, L-52, L-61, L-80.

## Что сделано в коде

`crates/companion` (до этого — только doc-комментарий):

| Модуль | Содержимое |
|---|---|
| `opack` | Сборка/разбор OPACK: bool, null, целые (короткие и 1/2/4/8 байт), float32/64, строки и данные с расширенной длиной, UUID, массивы/словари до `0x0F` элементов и «бесконечные» с терминатором `0x03`, ссылки `0xA0..0xC4`. Предел вложенности 64. |
| `frame` | Кадры Companion: 4-байтовый заголовок (вид + длина u24 BE), 17 видов (`PairSetupStart=3` … `FamilyIdentityUpdate=34`), ChaCha20-Poly1305 с 12-байтовым nonce-счётчиком LE и заголовком в AAD, длина включает тег 16 байт; пустые кадры не шифруются. |
| `auth` | Клиентский pair-verify: TLV8 в ключе `_pd`, X25519, проверка подписи приёмника, ChaCha20 `PV-Msg02`/`PV-Msg03`, вывод ключей канала `ClientEncrypt-main` (запись) и `ServerEncrypt-main` (чтение) через HKDF-SHA512 с пустой солью. |
| `commands` | Конверты `{_i,_t,_c,_x}`, `_sessionStart`/`_sessionStop`, `TVRCSessionStart` (L-80), `_hidC` (19 HID-команд), `_mcc` (13 команд), громкость `_vol` как доля 0..1, перемотка `_skpS` (double — отрицательные целые OPACK не кодирует), `_interest`, `_tiStart`/`_tiStop`, `FetchAttentionState` и разбор `SystemStatus`. |
| `link` | Сборка/разбор без транспорта: выдача `_x`, кадр `E_OPACK`, буфер и разбор OPACK из кадра. TCP подключает вызывающий. |

Тестов: **27** (`cargo test -p companion`), включая золотые байты OPACK,
разбор ссылок, шифрованный обмен двумя экземплярами, отказ при подмене
кадра, чужом приёмнике и ошибке `_pd`. Clippy `--all-targets -D warnings` и
`cargo fmt --check` чистые.

## Wire-факты и провенанс

Формат восстановлен по открытым референсам, код не портирован — сверялись
только байты:

- **D42 / apple-opack, pyatv `support/opack.py`** — теги и длины OPACK.
  Замечание: референсный сборщик дедуплицирует повторяющиеся значения в
  ссылки `0xA0..`, а декодер понимает ссылки длиной 1–4 байта (`0xC1..0xC4`),
  хотя сборщик пишет для `0xC3` четыре байта. Мы ссылки не порождаем; при
  разборе следуем декодеру (1/2/3/4 байта).
- **D41 / rust-atv, pyatv `protocols/companion`** — виды кадров, заголовок,
  направление ключей, значения `_auTy: 4`, `_hBtS: 1/2`, `_mcc`, `_vol`,
  `_skpS`, `_sid` = `(remote << 32) | local`.
- **L-61 / AppleTVr**, **L-52 / atv-core** — независимое подтверждение
  «4-байтовый заголовок + OPACK», SRP/Ed25519 и команд `_hidC`.
- **L-80** — `TVRCSessionStart` с `ProtocolVersionKey: "1.2"` до
  `FetchAttentionState` на tvOS 26; `SystemStatus`/`TVSystemStatus` — источник
  состояния питания.

## Что НЕ сделано и почему

- **Companion pair-setup по PIN** (PS-кадры 3/4, SRP-6a) не реализован: в
  проекте уже есть `crypto::srp` и `pair::hap::PairSetup`, но сквозной
  Companion-вариант (TLV `_pd` + `_pwTy`) требует отдельной проверки на
  устройстве. Сейчас поддерживается только pair-verify по уже сохранённым
  HAP-креденшелам — это и есть путь pyatv для настроенного пульта.
- **Touch/HID-события** `_hidT` и текстовый ввод через keyed archiver
  (`_tiC`) не реализованы: нужен архиватор NSKeyedArchiver, это отдельный
  слой, а не wire-команда.
- **Аппаратная проверка невозможна**: Apple TV в наличии нет. Ни один обмен
  с настоящим устройством не выполнялся, поэтому `_sessionStart`,
  `TVRCSessionStart` и `FetchAttentionState` помечены как непроверенные —
  успешная сборка кадра не доказывает совместимость.
- Companion не подключён к `services/remote` и CLI: это следующий шаг после
  появления устройства для проверки.

## Проверки

```
cargo test --offline -p companion          # 27 passed
cargo clippy --offline -p companion --all-targets -- -D warnings
cargo fmt -p companion -- --check
```

Прогон: MSYS2/UCRT64, `stable-x86_64-pc-windows-gnu`, offline.

---

<a id="companion-session"></a>
## Companion: жизненный цикл сессии и сбои соединения

**Исправления при интеграции:** pair-verify передаётся кадрами `PairVerifyStart`/`PairVerifyNext` с OPACK payload напрямую, как в закреплённом pyatv; предыдущий loopback ошибочно использовал `_pairVerify` в обычном запросе. Отмена, ошибка или таймаут записи закрывают сессию; тест покрывает зависшую и отменённую запись. Запросы ограничены общим сроком записи и чтения. Аппаратная проверка остаётся открытой.

26 ноября 2026. Ветка `feat/companion-session` от `origin/main` `b612eb4`.

Референсы: план v12 D13/D41/D42, L-61/L-80; **pyatv 0.18.0, коммит
`b277a4c8222ecdcbaab8a24e3e713ca44765adb4`** (`Release 0.18.0`, 19.06.2026),
файлы `pyatv/protocols/companion/api.py` и
`pyatv/protocols/companion/__init__.py`. Код pyatv не копировался: сверены
последовательность обмена и форма полей.

Аппаратной проверки нет: Apple TV недоступен.

### Что было и чего не было

В `main` уже были OPACK, кадры с ограничением размера (`MAX_PAYLOAD` 4 МиБ) и
12-байтным LE nonce из счётчика, pair-verify (кадры с `_pd`, X25519,
ChaCha20-Poly1305 `PV-Msg02`/`PV-Msg03`, подтверждение состояния 4) и сборка
команд. Сетевого слоя не было: [`companion::Link`] только кодировал кадры, а
вызывающий сам решал, чем ответить на обрыв и как сопоставить ответ.

### Добавлено

`crates/companion/src/session.rs` — `Session<S>` поверх `AsyncRead + AsyncWrite`:

- `Session::connect` — pair-verify открытым текстом, затем замена канала на
  зашифрованный (`Link::encrypted`); до подтверждения приёмника зашифрованных
  кадров не отправляется;
- `request` — корреляция строго по `_x`: кадры с чужим `_x` (события без `_x`,
  запоздавшие ответы) пропускаются, ответ с другим `_i` или запрос вместо ответа
  — `Error::Session`, тишина дольше дедлайна — `Error::Timeout`;
- `next_frame` — балансирует `read`/`feed`/`poll`, при EOF или ошибке чтения
  помечает сессию закрытой: следующие запросы сразу дают `Error::Closed` и не
  пишут в мёртвый поток;
- `open_remote`/`close_remote` — `_sessionStart` с `{_srvT, _sid}` и
  `_sessionStop`; `SessionId::wire()` = `(remote << 32) | local`;
- `shutdown` — закрытие потока без обмена; `close_remote` гасит поток в любом
  случае, как и референс.

### Сверка с pyatv 0.18.0

- `_sessionStart`: `{_srvT: "com.apple.tvremoteservices", _sid: <локальный 32-бит>}`;
  ответ даёт `_c._sid` приёмника, а pyatv склеивает `(remote_sid << 32) | local_sid`
  и эту склейку отправляет в `_sessionStop`. Наш прежний `commands::session_stop`
  брал `sid` как есть — исправлено введением `SessionId`; тест проверяет именно
  склейку.
- `_send_command` в pyatv кладёт `_t: 2` (request) — совпадает с нашим
  `commands::REQUEST`.
- Порядок подключения pyatv: `_systemInfo` (с непустым `_i`, иначе приёмник не
  шлёт `TVSystemStatus`) → `_touchStart` → `_sessionStart` → `TVRCSessionStart`
  → `_tiStart` → подписка `_iMC`; отключение — снятие подписок →
  `_sessionStop` → `_touchStop` → `_tiStop`, ошибки глотаются. Наша сессия
  покрывает только транспортный уровень и `_sessionStart`/`_sessionStop`; порядок
  высокоуровневых запросов остаётся за `services/remote`.
- `_hidT` в pyatv несёт `_ns`, `_tFg: 1`, `_cx`, `_cy`, `_tPh` — совпадает с
  нашими командами касания (проверено тестами `commands`).

### Тесты (`crates/companion/tests/session.rs`, локальный TCP-сервер)

- `replies_are_correlated_and_stale_frames_are_ignored` — событие без `_x` и
  запоздавший ответ чужого `_x` не подменяют ответ на наш запрос;
- `a_response_for_another_request_is_rejected` — ответ с нашим `_x`, но другим
  `_i` — `Error::Session`;
- `a_timeout_is_reported_and_the_session_stays_usable` — молчание 250 мс при
  дедлайне 50 мс даёт `Error::Timeout`, сессия остаётся живой и следующий
  запрос проходит;
- `a_disconnect_is_reported_and_blocks_further_requests` — обрыв даёт
  `Error::Closed`, повторный запрос тоже `Closed` без сетевого ввода-вывода;
- `pair_verify_enables_the_encrypted_channel_and_reconnect_starts_over` — полный
  pair-verify против mock-приёмника (M2/M4), зашифрованный `_sessionStart`,
  `_sessionStop` со склейкой SID; второй цикл — новое TCP-соединение и новые
  счётчики nonce;
- `pair_verify_rejection_leaves_nothing_behind` — отказ приёмника на M2 не даёт
  сессии.

```
cargo test --offline -p companion          36 lib + 6 session passed
cargo clippy -p companion --all-targets -D warnings   чисто
```

### Ограничения

- Обмен с настоящим Apple TV не выполнялся; совместимость не заявляется.
- `TVRCSessionStart`, `_systemInfo`, подписки на события, `_touchStart`/`_tiStart`
  и их порядок в сессии не реализованы — это уровень приложения.
- Ответы, пришедшие после истечения дедлайна, остаются в буфере кадра и будут
  отброшены по `_x` при следующем запросе; отдельной очереди «поздних» ответов
  нет.
- Смена ключей на лету и повторный pair-verify внутри одной TCP-сессии не
  поддерживаются: переподключение создаёт новый `Session` и новый `Link`.

---

<a id="companion-touch"></a>
## Companion: тачпад `_hidT` — 25 ноября 2026

> Историческая заметка о реализации. Сведения о базе ветки и тестах ниже относятся к моменту написания; текущее состояние — в [STATUS](STATUS.md).

Ветка `feat/companion-touch` от `feat/companion-remote` (`ba9b91c`):
слой Companion уже содержит конверты, OPACK и HID-кнопки, здесь добавлен
тачпад. В `main` пакета `companion` нет, поэтому ветка стековая.

### Источники wire-фактов

- pyatv, `pyatv/protocols/companion/api.py` (`hid_event`, `swipe`, `action`)
  и `docs/documentation/protocols.md` — захваты запросов `_hidC`/`_hidT`.
- `jxgedouard/remote-me`, `docs/apple-remote-protocol.md` — `_touchStart`
  (`{_width, _height, _tFl}`) и `_touchStop`.

Код референсов не портировался: взяты имена полей, единицы и порядок
событий.

### Что сделано (`crates/companion/src/commands.rs`, `link.rs`)

- **`TOUCHPAD_MAX = 1000`** — обе оси, начало в левом верхнем углу.
- **`TouchPhase`** — `Press = 1`, `Hold = 3`, `Release = 4`, `Click = 5`.
- **`touch_start(xid)`** — `_touchStart` с `_width`/`_height` как `Double`
  1000.0 и `_tFl = 0`; **`touch_stop(xid)`** — `_touchStop`.
- **`touch(x, y, phase, ns, xid)`** — событие `_hidT`: конверт `_t = 1`
  (event), но с `_x`, как в захватах pyatv; `_c = {_ns, _tFg: 1, _tPh,
  _cx, _cy}`; координаты прижимаются к `0..=1000`, а не отбрасываются.
- **`tap(xid, ns)`** — `_hidC` Select down, Select up и `_hidT` `Click`
  в (1000, 1000); три значения с последовательными `_x`.
- **`swipe_points(from, to, steps)`** — равномерные точки свайпа с
  сохранением обоих концов (интерполяция вызывающего, без задержек).
- **`Link::touch(...)`** — выдаёт новый `_x`, шлёт один шифрованный
  OPACK-кадр и возвращает его байты.
- `_ns` — наносекунды с момента установления соединения (так его считает
  pyatv от `_base_timestamp`); вызывающий передаёт значение сам.

### Проверки

```
cargo test --offline -p companion     # 34 passed (было 27)
cargo clippy --offline -p companion --all-targets -- -D warnings
cargo fmt -p companion -- --check
```

Новые тесты (7): поля и `_t`/`_x` события, значения фаз, прижатие
координат, `_touchStart`/`_touchStop`, последовательность тапа,
концы свайпа, кадр `Link::touch` (тип кадра, длина, OPACK-roundtrip).

### Границы

- Текстовый ввод (RTI, `_tiStart`/`_tiC` с NSKeyedArchiver) **не сделан**:
  без захвата архива полей не угадываем; в `commands` пока только
  `text_input_start`/`text_input_stop`.
- Ответ `_touchStart` (идентификатор устройства касания) не разбирается —
  поле в захватах названо косвенно.
- Свайп — только точки; темп (~20 мс на событие) и удержание задаёт
  вызывающий.
- Аппаратной проверки нет: ни один жест не отправлялся на Apple TV;
  проверены только кодирование и roundtrip OPACK/кадра.
