# 12. Схемы последовательностей

Схемы упрощены: показаны обязательные шаги проверенного профиля. Реальные
отправители могут пропускать, повторять или переставлять шаги; это отмечено
в разделах.

## 12.1. Обнаружение и выбор профиля

```mermaid
sequenceDiagram
    participant C as Отправитель
    participant M as mDNS
    participant R as Приёмник
    C->>M: PTR _airplay._tcp
    M-->>C: экземпляры
    C->>M: SRV/TXT/A/AAAA
    M-->>C: порт, features, deviceid
    C->>M: PTR _raop._tcp
    M-->>C: экземпляры RAOP
    C->>C: объединить по deviceid
    C->>R: GET /info
    R-->>C: plist с возможностями
    C->>C: выбрать профиль или отказаться
```

**Достоверный источник.** `GET /info` не обязателен для всех сценариев, но
без него решение о профиле опирается только на TXT.

## 12.2. HAP PIN

```mermaid
sequenceDiagram
    participant C as Контроллер
    participant R as Приёмник
    C->>R: POST /pair-setup State=1
    R-->>C: State=2 Salt/PublicKey
    C->>R: State=3 PublicKey/Proof
    R-->>C: State=4 Proof
    C->>R: State=5 EncryptedData
    R-->>C: State=6 EncryptedData
    Note over C,R: SRP + Ed25519
    C->>R: POST /pair-verify State=1
    R-->>C: State=2 PublicKey/EncryptedData
    C->>R: State=3 EncryptedData
    R-->>C: State=4
    Note over C,R: шифрованный канал
```

## 12.3. Transient

```mermaid
sequenceDiagram
    participant C as Контроллер
    participant R as Приёмник
    C->>R: POST /pair-setup State=1, Flags=0x10
    R-->>C: State=2 Salt/PublicKey
    C->>R: State=3 PublicKey/Proof
    R-->>C: State=4 Proof
    Note over C,R: PIN 3939, ключи канала
    C->>R: SETUP
```

**Достоверный источник.** M5/M6 отсутствуют; доверие не сохраняется.

## 12.4. AP2 realtime

```mermaid
sequenceDiagram
    participant C as Отправитель
    participant R as Приёмник
    C->>R: pair-verify
    C->>R: SETUP timingProtocol=NTP/PTP
    R-->>C: eventPort, timingPort
    C->>R: SETUP streams=[{type:96, shk, audioFormat}]
    R-->>C: dataPort, controlPort, latencyMin
    C->>R: RECORD
    R-->>C: 200 Audio-Latency:0
    C->>R: SETRATEANCHORTIME rtpTime/networkTime/rate
    C->>R: RTP 96 (ChaCha20-Poly1305)
    R->>C: retransmit request 0x55 при потере
    C-->>R: 0xd6 + исходный пакет
    C->>R: TEARDOWN
```

## 12.5. AP2 buffered

```mermaid
sequenceDiagram
    participant C as Отправитель
    participant R as Приёмник
    C->>R: pair-verify
    C->>R: SETUP timingProtocol=NTP/PTP
    R-->>C: eventPort, timingPeerInfo
    C->>R: SETUP streams=[{type:103, shk, audioBufferSize}]
    R-->>C: dataPort (TCP), controlPort
    C->>R: RECORD
    C->>R: TCP [len u16, включая 2 байта][RTP и защищённая нагрузка]
    C->>R: FLUSHBUFFERED flushFromTS/UntilTS
    C->>R: TEARDOWN
```

## 12.6. Зеркалирование

```mermaid
sequenceDiagram
    participant C as Отправитель
    participant R as Приёмник
    C->>R: pair-verify
    C->>R: SETUP timingProtocol
    C->>R: SETUP streams=[96 без shk, 110]
    R-->>C: audio data/control, video dataPort
    C->>R: RECORD
    C->>R: TCP video [128][payload]
    C->>R: UDP audio 96 (AES-CBC)
    C->>R: TEARDOWN
```

**Достоверный источник.** Видео и звук — разные потоки; нельзя считать
наличие `SETUP` 110 доказательством, что звук уже настроен.

## 12.7. HLS с прямым URL

```mermaid
sequenceDiagram
    participant C as Отправитель
    participant R as Приёмник
    participant H as HLS-источник
    C->>R: POST /play Content-Location=https://...
    R->>H: GET master.m3u8
    H-->>R: master
    R->>H: GET media.m3u8
    H-->>R: media
    R->>H: GET segment
    R-->>C: 200
    C->>R: GET /playback-info
    R-->>C: duration/position/rate/ready
    C->>R: POST /scrub?position=...
    C->>R: POST /stop
```

## 12.8. HLS + FCUP

```mermaid
sequenceDiagram
    participant C as Отправитель
    participant R as Приёмник
    C->>R: POST /reverse
    R-->>C: 101 Upgrade PTTH/1.0
    C->>R: POST /play mlhls://.../master.m3u8
    R->>C: POST /event (FCUP_Response_URL, RequestID)
    C->>R: POST /action (FCUP_Response_Data)
    R->>C: POST /event (media)
    C->>R: POST /action
    R->>R: локальный master/media
    R-->>C: 200 на /play
    C->>R: GET /playback-info
```

## 12.9. MRP

```mermaid
sequenceDiagram
    participant C as Отправитель
    participant R as Приёмник
    C->>R: SETUP type=130
    R-->>C: dataPort
    C->>R: RECORD
    C->>R: DEVICE_INFO
    R-->>C: rply + DEVICE_INFO
    C->>R: SET_CONNECTION_STATE Connected
    C->>R: SET_NOW_PLAYING_CLIENT/PLAYER
    C->>R: SET_STATE / UPDATE_CLIENT
    R-->>C: rply + ответ
    C->>R: SET_VOLUME
    R-->>C: VOLUME_DID_CHANGE
    C->>R: SEND_COMMAND
    R-->>C: SEND_COMMAND_RESULT
```

## 12.10. Группа и Home Theater

```mermaid
sequenceDiagram
    participant H as HomeKit
    participant A as Apple TV
    participant P as HomePod
    participant G as Группа
    H->>H: создать медиасистему
    H->>P: конфигурация и роли
    A->>A: выбрать HomePod как выход
    A->>G: сессия, часы, задержка
    G-->>A: готовность
    A->>G: системный/игровой звук
    Note over A,G: обычный AirPlay-приёмник сюда не входит
```

**Достоверный источник** для пользовательского сценария; **Гипотеза** для
порядка внутренних сообщений.

## 12.11. NTP

```mermaid
sequenceDiagram
    participant C as Отправитель
    participant R as Приёмник
    C->>R: timing request (t1)
    R-->>C: reply (origin=t1, receive=t2, transmit=t3)
    C->>C: t4, RTT, offset
    C->>R: повтор 8 раз
    C->>C: выбрать минимальный RTT
```

## 12.12. PTP

```mermaid
sequenceDiagram
    participant M as Мастер
    participant S as Участник
    M->>S: Announce (priority, GM)
    M->>S: Sync (two-step)
    M->>S: Follow_Up (точная метка)
    S->>M: Delay_Req
    M->>S: Delay_Resp
    S->>S: offset, якорь
    Note over M,S: Пример профиля ядра: 125 мс Sync, 1 с Announce
```

## 12.13. Потеря и восстановление

```mermaid
sequenceDiagram
    participant C as Отправитель
    participant R as Приёмник
    C->>R: RTP
    Note over C,R: пакет потерян
    R->>C: retransmit request 0x55
    C-->>R: 0xd6 + исходный пакет
    Note over C,R: обрыв TCP
    C->>R: новое соединение + pair-verify
    C->>R: SETUP заново
```

**Достоверный источник.** Старые ключи канала не переиспользуются; после
обрыва нужен новый `pair-verify` и новый `SETUP`.
