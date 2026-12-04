# 9. Управление, метаданные и Companion

## 9.1. Три канала управления

| Канал | Транспорт | Назначение |
| --- | --- | --- |
| RTSP `SET_PARAMETER` / `GET_PARAMETER` | TCP AirPlay-сессии | Громкость, прогресс, DMAP, обложка. |
| MRP (MediaRemote) | TCP-поток типа 130 | Очередь, now playing, команды, громкость, HID, route PIN. |
| Companion | Отдельный TCP | Пульт Apple TV: кнопки, тачпад, клавиатура, медиакоманды. |

**Достоверный источник.** Это независимые каналы. MRP не является
Companion, а Companion не передаёт аудио/видео. Нельзя использовать
`SET_PARAMETER` для команд, которые ожидаются в MRP, и наоборот.

## 9.2. MRP: транспортный кадр

Заголовок кадра — 32 байта; за ним следует тело переменной длины:

| Смещение | Размер | Поле | Значение |
| --- | --- | --- | --- |
| 0..4 | 4 | `len` | Длина всего кадра BE, включая заголовок. |
| 4..8 | 4 | вид | ASCII `sync` или `rply`. |
| 8..16 | 8 | — | Нули. |
| 16..20 | 4 | `cmnd` | Фиксированный ASCII-маркер `cmnd` у `sync`, нули у `rply`; не команда и не protobuf. |
| 20..28 | 8 | `seq` | Номер кадра u64 BE. |
| 28..32 | 4 | — | Нули. |

**Достоверный источник.** Тело — plist:
`{ params: { data: <protobuf>, ... } }`. `data` — обязательное поле.
На каждый входящий `sync` отвечают пустым `rply` с тем же `seq`;
содержательный ответ приходит отдельным `sync` с тем же `identifier`.
Подтверждение доставки и ответ на команду — разные кадры.

## 9.3. Protobuf

| Wire type | Значение |
| --- | --- |
| 0 | varint |
| 1 | fixed64 |
| 2 | length-delimited (строки и вложенные сообщения) |
| 5 | fixed32 |
| 3/4 | группы; отклоняются |

Тег = `(field << 3) | wire_type`. Отрицательные числа кодируются как
varint от дополнения до 64 бит; `timestamp` и `position` читаются как u64.
**Достоверный источник.** `sint`/zigzag не используются.

### Конверт `ProtocolMessage`

| Номер | Поле | Назначение |
| --- | --- | --- |
| 1 | `type` | Номер kind. |
| 2 | `identifier` | Корреляция запрос/ответ. |
| 3 | `authenticationToken` | Токен авторизации. |
| 4 | `errorCode` | Код ошибки. |
| 5 | `timestamp` | u64, микросекунды. |
| 78 | `errorDescription` | Текст ошибки. |
| 85 | `uniqueIdentifier` | UID. |

**Достоверный источник.** Номер kind и номер поля-расширения не совпадают.
Например, `DEVICE_INFO` имеет `type=15`, а тело лежит в поле 20. Это главный
источник ошибок при разборе.

### Основные расширения

| Поле | Сообщение |
| --- | --- |
| 6 | `sendCommandMessage` |
| 7 | `sendCommandResultMessage` |
| 9 | `setStateMessage` |
| 16 | `notificationMessage` |
| 20 | `deviceInfoMessage` |
| 22 | `volumeControlAvailabilityMessage` |
| 52 | `modifyOutputContextRequestMessage` |
| 53/54 | `getVolumeMessage` / result |
| 55 | `setVolumeMessage` |
| 56 | `volumeDidChangeMessage` |
| 63 | `promptForRouteAuthorizationMessage` |
| 64 | `promptForRouteAuthorizationResponseMessage` |
| 65 | `presentRouteAuthorizationStatusMessage` |
| 69 | `updateOutputDeviceMessage` |

**Достоверный источник** для номеров; полный список — в справочнике полей.

## 9.4. Ключевые сообщения

### `DEVICE_INFO` (15)

Приёмник объявляет:

- `name`, `modelID`, `localizedModelName`;
- `deviceUID` и `uniqueIdentifier` — идентификаторы устройства;
- `groupUID` — группа текущей конечной точки;
- `airPlayGroupID` — AirPlay-группа;
- `systemMediaApplication`;
- `protocolVersion`;
- `lastSupportedMessageType`.

**Достоверный источник.** Отправитель кэширует это и показывает имя в
списке устройств. `groupUID` и `airPlayGroupID` — разные поля; их нельзя
менять местами или подменять несуществующим `groupID`.

### `SET_STATE` (4)

Основной носитель «сейчас играет»:

- `displayID`;
- `playbackState`;
- `nowPlayingInfo`:
  - title, artist, album;
  - duration, elapsedTime;
  - contentIdentifier;
  - artworkIdentifier;
- `supportedCommands`;
- `playbackQueue`.

**Достоверный источник.** Приёмник отвечает тем же сообщением с
`identifier` из запроса. `elapsedTime` — не время прихода кадра, а позиция
воспроизведения.

### `SEND_COMMAND` (1) и результат (2)

Тело:

- `command` — enum;
- `options`: `sourceId`, `mediaType`, `externalPlayerCommand`.

| Код | Команда | Код | Команда |
| --- | --- | --- | --- |
| 0 | Unknown | 18 | SkipForward |
| 1 | Play | 19 | SkipBackward |
| 2 | Pause | 20 | ChangePlaybackRate |
| 3 | TogglePlayPause | 21 | RateTrack |
| 4 | Stop | 22 | LikeTrack |
| 5 | NextTrack | 23 | DislikeTrack |
| 6 | PreviousTrack | 24 | BookmarkTrack |
| 7 | AdvanceShuffleMode | 45 | SeekToPlaybackPosition |
| 8 | AdvanceRepeatMode | 46 | ChangeRepeatMode |
| 9 | BeginFastForward | 47 | ChangeShuffleMode |
| 10 | EndFastForward | 53 | EnableLanguageOption |
| 11 | BeginRewind | 54 | DisableLanguageOption |
| 12 | EndRewind | | |
| 13/14 | Rewind/FastForward 15 с | | |
| 15/16 | Rewind/FastForward 30 с | | |

**Достоверный источник.** Ответ `SEND_COMMAND_RESULT` не повторяет `command`:
он содержит `commandID`, `sendError` и/или `commandResult.statuses`.
`sendError` — отдельный enum; `0` — NoError. Остальные значения:
ApplicationNotFound, ConnectionFailed, Ignored, CouldNotLaunchApplication,
TimedOut, OriginDoesNotExist, InvalidOptions, NoCommandHandlers,
ApplicationNotInstalled, NotSupported. Коды `statusCode` внутри
`commandResult.statuses` — ещё один enum, его нельзя смешивать с `sendError`.

### Громкость

| Тип | Поле | Тело |
| --- | --- | --- |
| 49/50 | 53/54 | `GET_VOLUME`: запрос с `outputDeviceUID`, результат — `volume`. |
| 51 | 55 | `SET_VOLUME`: `volume` 0..1, `outputDeviceUID`. |
| 52 | 56 | `VOLUME_DID_CHANGE`. |
| 17 | 22 | `VOLUME_CONTROL_AVAILABILITY`. |
| 62/63/64 | — | Capabilities: запрос, результат, изменение. |

**Достоверный источник.** `SET_VOLUME` без `outputDeviceUID` относится к самому устройству; с uid — к конкретному выходу. Шкала 0..1 не равна децибелам
`SET_PARAMETER`.

### Выходы и контекст

`UPDATE_OUTPUT_DEVICE` (`type=65`, extension 69) объявляет:

- `uid`, `name`, `modelID`, `deviceType`;
- `isClusterLeader`, `supportsVolume`, `clusterID`.

`MODIFY_OUTPUT_CONTEXT_REQUEST` (тип 48, тело в поле 52) содержит два независимых списка:
устройства и кластеры, каждый с операциями add/remove/set. **Достоверный
источник.** Пустое повторяемое поле не означает сброс.

### Route PIN (59/60/61)

| Тип | Поле | Тело |
| --- | --- | --- |
| 59 | 63 | `PROMPT_FOR_ROUTE_AUTHORIZATION`: `route`, `inputType`. |
| 60 | 64 | Ответ: `response` — код строкой. |
| 61 | 65 | `PRESENT_ROUTE_AUTHORIZATION_STATUS`: `route`, `status`. |

`status`: 0 — `Ok`, 2 — `AuthenticationFailed`, 5 — `UnknownError`.
**Достоверный источник.** Это отдельный PIN, не HAP PIN. Без `identifier`
ответ не сопоставить.

## 9.5. Последовательность MRP

```mermaid
sequenceDiagram
    participant C as Отправитель
    participant R as Приёмник
    C->>R: SETUP type=130
    R-->>C: dataPort
    C->>R: RECORD
    C->>R: DEVICE_INFO (15)
    R-->>C: DEVICE_INFO + rply
    C->>R: CLIENT_UPDATES_CONFIG (16)
    C->>R: SET_CONNECTION_STATE (38) state=2
    C->>R: SET_NOW_PLAYING_CLIENT (46) / PLAYER (47)
    C->>R: SET_STATE (4) / UPDATE_CLIENT (55)
    R-->>C: те же + rply
    C->>R: SET_VOLUME (51)
    R-->>C: VOLUME_DID_CHANGE (52)
    C->>R: SEND_COMMAND (1)
    R-->>C: SEND_COMMAND_RESULT (2)
```

**Достоверный источник.** Порядок подтверждён для проверенного профиля.
**Требует проверки:** обязателен ли `SET_NOW_PLAYING_CLIENT` до `SET_STATE`
для всех отправителей; как выбирается `SET_STATE` vs `UPDATE_CLIENT`.

## 9.6. Now Playing и очередь

`nowPlayingInfo` может содержать:

- заголовок, исполнителя, альбом;
- длительность и текущую позицию;
- `contentIdentifier`;
- `artworkIdentifier`;
- метаданные для карточки.

Обложка передаётся отдельно (artwork), а не внутри `nowPlayingInfo`.
**Достоверный источник.** Очередь (`playbackQueue`) — отдельная структура;
нельзя считать, что `nowPlayingInfo` содержит весь список треков.

**Требует проверки:** формат `playbackQueue` для видео, правила
кеширования обложек и размеры запрашиваемого окна.

## 9.7. Companion

### Назначение

Companion — отдельное TCP-соединение для пульта Apple TV:

- кнопки;
- тачпад;
- клавиатура/текстовый ввод;
- медиакоманды;
- состояние системы.

**Достоверный источник.** Companion не является медиатранспортом и не
использует `shk`/`ekey` AirPlay.

### Кадр

| Смещение | Размер | Поле |
| --- | --- | --- |
| 0 | 1 | тип кадра |
| 1..4 | 3 | длина payload BE, включая 16-байтный тег |
| 4.. | — | OPACK payload |

**Достоверный источник.** Предел payload — 4 MiB. Типы:

| Тип | Значение |
| --- | --- |
| 1 | NoOp |
| 3/4 | PairSetupStart / Next |
| 5/6 | PairVerifyStart / Next |
| 7 | Unencrypted |
| 8 | Encrypted |
| 9 | Plain |
| 10/11 | PairingRequest / Response |
| 16/17 | SessionStart / Response |
| 18 | SessionData |
| 32/33/34 | FamilyIdentity |

### Шифрование

После pair-verify:

- ключ записи — `ClientEncrypt-main`;
- ключ чтения — `ServerEncrypt-main`;
- nonce — 8-байтный счётчик кадра little-endian, дополненный слева 4 нулями;
- AAD — 4-байтный заголовок;
- тег — 16 байт в конце;
- ChaCha20-Poly1305.

**Достоверный источник.** Nonce обнуляется на новом соединении, а не на
новом кадре. Несовпадение тега — ошибка кадра, а не пропуск.

### OPACK

OPACK — компактный формат:

| Тег | Значение |
| --- | --- |
| `0x01`/`0x02` | true/false |
| `0x04` | null |
| `0x05` + 16 | UUID |
| `0x06` + 8 | абсолютное время, 8 байт LE |
| `0x08..0x2F` | целое 0..39 |
| `0x30..0x33` | целое 1/2/4/8 байт LE |
| `0x35`/`0x36` | float 4/8 байт LE |
| `0x40..0x60` | строка до 32 байт |
| `0x61..0x64` | строка с длиной 1/2/3/4 байта |
| `0x70..0x90` | данные до 32 байт |
| `0x91..0x94` | данные с длиной 1/2/4/8 байт |
| `0xD0..0xDF` | массив |
| `0xE0..0xEF` | словарь |
| `0xA0..0xC4` | ссылка |

**Достоверный источник.** Строки — UTF-8; ключи словаря тоже OPACK-строки.

### Pair-verify и сессия

Внутри OPACK-кадра — TLV8 под ключом `_pd`:

1. `PairVerifyStart` с эфемерным X25519-ключом.
2. Ответ с ключом и шифрованным блоком.
3. Общий секрет X25519.
4. HKDF-SHA512, info `Pair-Verify-Encrypt-Info`.
5. ChaCha20-Poly1305 с nonce `PV-Msg02`/`PV-Msg03`.
6. Ключи канала: `ClientEncrypt-main`, `ServerEncrypt-main`.

**Достоверный источник.** Подпись проверяется долговременным ключом пары
Ed25519 из pair-setup.

Конверт:

| Ключ | Значение |
| --- | --- |
| `_i` | Идентификатор команды. |
| `_t` | 1 — событие, 2 — запрос, 3 — ответ. |
| `_c` | Содержимое. |
| `_x` | Идентификатор обмена. |
| `_em` | Метка ошибки. |

`_sessionStart` содержит `_srvT` и `_sid`; ответ приносит `_sid` приёмника.
`_sessionStop` собирает `_sid` как `(remote << 32) | local`.

### Команды

HID (`_hidC`):

| Код | Кнопка | Код | Кнопка |
| --- | --- | --- | --- |
| 1 | Up | 11 | Screensaver |
| 2 | Down | 12 | Sleep |
| 3 | Left | 13 | Wake |
| 4 | Right | 14 | PlayPause |
| 5 | Menu | 15 | ChannelIncrement |
| 6 | Select | 16 | ChannelDecrement |
| 7 | Home | 17 | Guide |
| 8 | VolumeUp | 18 | PageUp |
| 9 | VolumeDown | 19 | PageDown |
| 10 | Siri | | |

Медиакоманды (`_mcc`):

| Код | Команда | Код | Команда |
| --- | --- | --- | --- |
| 1 | Play | 8 | FastForwardBegin |
| 2 | Pause | 9 | FastForwardEnd |
| 3 | NextTrack | 10 | RewindBegin |
| 4 | PreviousTrack | 11 | RewindEnd |
| 5 | GetVolume | 12 | GetCaptionSettings |
| 6 | SetVolume | 13 | SetCaptionSettings |
| 7 | SkipBy | | |

Тачпад:

- `_touchStart` с `_height=1000.0`, `_width=1000.0`, `_tFl=0`;
- `_hidT` с `_ns`, `_tFg`, `_tPh`, `_cx`, `_cy`;
- фазы: 1 Press, 3 Hold, 4 Release, 5 Click;
- координаты 0..1000, начало — левый верхний угол.

**Достоверный источник.** `_height`/`_width` — Double, не Int.

## 9.8. Состояние ядра

**Реализовано:**

- MRP-кадр, plist, protobuf;
- `DEVICE_INFO`, `SET_STATE`, `SEND_COMMAND`, громкость, route PIN,
  output context;
- now playing и обложка;
- Companion-кадр, OPACK, pair-verify, HID/тач/медиа;
- `_sessionStart`/`_sessionStop`.

**Расходится:**

- не все MRP-kind имеют обработчики;
- `playbackQueue` для видео неполный;
- Companion `PairingRequest/Response` и `FamilyIdentity` не используются;
- несколько одновременных Companion-сессий не проверены.

**Отсутствует:**

- полный каталог 609 полей с семантикой;
- голосовой ввод и game controller;
- `PLAYBACK_SESSION_*`;
- `CONFIGURE_CONNECTION`.

**Как проверять:**

1. MRP: `DEVICE_INFO`, `SET_STATE`, play/pause/seek, громкость.
2. Обложка и очередь: отдельные запросы, кеш.
3. Route PIN: запрос, ввод, статус; отдельно от HAP PIN.
4. Companion: pair-verify, `_sessionStart`, HID, тач, `_sessionStop`.
5. Обрыв MRP/Companion: очистка состояния и новое соединение.
6. Два пульта одновременно: конфликт `_sid`.

## 9.9. Что нужно для закрытия пробелов

- полный `playbackQueue` и правила кеширования;
- поведение при занятой Companion-сессии;
- формат `_captionSettings`;
- все MRP-kind вне реализованных сценариев;
- сравнение MRP и Companion на Apple TV одной версии.
