# Указатель документации

Список охватывает все текстовые документы в `docs`. Датированные планы, отчёты и результаты тестов относятся к указанному срезу; перед работой проверяйте текущий код. Исследование протокола содержит подтверждённые сведения и открытые вопросы, а не полную спецификацию.

Для начала: [основная навигация](README.md), [протокол по темам](PROTOCOL-RESEARCH/README.md), [статус](STATUS.md), [открытые вопросы](PROTOCOL-RESEARCH/13-OPEN-QUESTIONS.md).

## Протокол и исследования

- [AirPlay 1/2 — консолидированный wire reference](AIRPLAY-WIRE-SPEC.md)
- [AirPlay: границы защиты и совместимость приёмника](AIRPLAY-PROTECTION-BOUNDARIES.md)
- [AirPlay 1/2: протокол и состояние реализации](PROTOCOL.md)
- [Реестр исправлений и неизвестных данных протоколов](PROTOCOL-ERRATA-AND-OPEN-QUESTIONS.md)
- [Сверка эталонов — 25 ноября 2026](REFERENCE-AUDIT-20261125.md)
- [План исследования](RESEARCH-PLAN.md)
- [Чего не хватает AirPlay-ядру: аудит полей по коду](AIRPLAY-FIELD-GAP-20261203.md)
- [FairPlay: уровни, режимы, байты и последовательности](FAIRPLAY-MODES-20261203.md)
- [FairPlay v2 (SAPv2.5): что нужно приёмнику](FAIRPLAY-V2.md)
- [MRP (MediaRemote): кадр, protobuf, каталог сообщений и последовательности](MRP-PROTOCOL-COMPLETE-20261203.md)
- [Companion Link: кадры, OPACK, pair-verify, сессии и команды](COMPANION-PROTOCOL-COMPLETE-20261203.md)
- [Зеркалирование вместе с AirPlay 2: исследование](MIRRORING-AIRPLAY2-RESEARCH.md)
- [Маршрутизация, очередь HomePod и стереопары](ROUTING-HOMEPOD-GROUPS.md)
- [Матрица устройств и конфигов AirPlay](DEVICE-CONFIG-MATRIX-20261203.md)
- [Свежие внешние референсы AirPlay — 2025–2026](new-reference-audit/2026-external-airplay-references.md)

## Архитектура и состояние

- [Архитектура ядра](ARCHITECTURE.md)
- [Компоненты, протоколы и имена](COMPONENTS-AND-NAMING.md)
- [Состояние ядра — 27 ноября 2026](STATUS.md)
- [Границы профилей AirPlay и каналов управления](SESSION_PROFILES.md)
- [Формат трассы обмена (JSONL)](WIRE-TRACE-FORMAT.md)
- [Профили сборки](BUILD_PROFILES.md)
- [Security](SECURITY.md)
- [Передача работы — 26 ноября 2026](HANDOFF.md)

## Аудио и кодеки

- [Независимые SDP-векторы AirPlay 1 (остаток P1 TX)](AIRPLAY1-TX-20261125.md#sdp-vectors)
- [Отправка аудио: AirPlay 1, задержка и метаданные](AIRPLAY1-TX-20261125.md)
- [Матрица аудиокодеков AirPlay — 25 ноября 2026](AUDIO-RECEIVE-20261125.md#codec-matrix-20261125)
- [Аудио AirPlay: приём, кодеки и потери RTP](AUDIO-RECEIVE-20261125.md)
- [Hardware audio rate estimator](AUDIO_RATE_ESTIMATOR.md)
- [Buffered audio TX: транспорт, соединение, сессия и CLI](BUFFERED-TX.md)
- [Многоканальный звук приёмника](AUDIO-RECEIVE-20261125.md#multichannel-20261125)
- [RAOP-приёмник (AirPlay 1): ANNOUNCE → SETUP → RECORD](RAOP-RX-20261125.md)
- [Потери и восстановление RTP — сценарий S13](AUDIO-RECEIVE-20261125.md#rtp-loss-20261125)
- [Выбор и ограничение задержки аудио](AIRPLAY1-TX-20261125.md#tx-latency)
- [Метаданные трека в sender-пути](AIRPLAY1-TX-20261125.md#tx-metadata)

## Видео, фото и платформы

- [Расширенный экран Mac через AirPlay — 25.11.2026](EXTENDED-DISPLAY-20261125.md)
- [HLS: переходы между сегментами и восстановление](HLS-SEGMENTS-20261126.md)
- [Несколько потребителей зеркалирования — 25 ноября 2026](MIRROR-FANOUT-20261125.md)
- [Mirroring TX: очистка после частичного SETUP](MIRROR-TX-20261125.md#partial-setup-20261126)
- [Отправка зеркалирования AirPlay (TX) — 25.11.2026](MIRROR-TX-20261125.md)
- [Фото через AirPlay — фаза 8](PHOTO-PROFILE-PHASE8-20261125.md)
- [Windows TV receiver candidate](WINDOWS-TV.md)
- [Aerial на macOS 27.2: где кончается расширение и начинается хост](AERIAL-MACOS27-LIFECYCLE-20261203.md)
- [AirDrop и совместимость с Windows](AIRDROP-WINDOWS-RESEARCH.md)
- [iPhone Mirroring и Windows](IPHONE-MIRRORING-WINDOWS.md)

## Устройства, группы, часы и ретрансляция

- [Continuous relay: состояние источника](CONTINUOUS_RELAY.md)
- [Внешние профили устройства](DEVICE-PROFILES-20261125.md)
- [Discovery и выбор профиля AirPlay-получателя](DISCOVERY-PROFILES-20261125.md)
- [Общий PTP для приёма и отправки](DUAL-CLOCK-20261128.md)
- [Кнопка группы/ретрансляции: эксперименты](GROUP-BUTTON-EXPERIMENTS.md)
- [Живая группа и выбор колонок](LIVE-GROUP-20261125.md)
- [Несколько независимых AirPlay-профилей в одном процессе — 25.11.2026](MULTI-PROFILE-20261125.md)
- [Библиотечный host для существующего PCM-tap](PCM_HOST.md)
- [Владение пирами времени: lease и атомарная замена](PEER-OWNER-LEASES-20261126.md)
- [PICKER-DEVICE-CLASSES.md](PICKER-DEVICE-CLASSES.md)
- [Независимые PTP-векторы: Signaling/TLV, Announce, Delay_Req](PTP-WIRE-VECTORS-20261126.md)
- [Relay process IPC v1 (candidate)](RELAY_IPC.md)
- [Переподключение и смена сети — S3, S4, S6](SESSION_PROFILES.md#reconnect-20261125)
- [Политика владения сессией приёмника](SESSION_PROFILES.md#session-ownership-20261125)

## Управление и сопряжение

- [Partial card updates and cached artwork](CARD_UPDATES.md)
- [Companion Link: пульт и клавиатура — 25 ноября 2026](COMPANION-REMOTE-20261125.md)
- [Companion: жизненный цикл сессии и сбои соединения](COMPANION-REMOTE-20261125.md#companion-session)
- [Companion: тачпад `_hidT` — 25 ноября 2026](COMPANION-REMOTE-20261125.md#companion-touch)
- [Карточка воспроизведения и MRP — фаза 6](MRP-CARD-PHASE6-20261125.md)
- [Независимые wire-векторы MRP](MRP-PROTOCOL-COMPLETE-20261203.md#wire-vectors-20261126)
- [Импорт identity/pairing и маркер авто-парирования (G2)](PAIRING-IMPORT-20261126.md)
- [Обратные команды с пульта](REMOTE-CONTROL-20261125.md)
- [Авторизация выбранного устройства](ROUTE_AUTHORIZATION.md)

## Проверки и тестовые стенды

- [Устойчивость к некорректным входящим данным — 25.11.2026](INPUT-ROBUSTNESS-20261125.md)
- [Длительное воспроизведение: ускоренный стенд](LONG-PLAY-STAND-20261126.md)
- [P2: discovery, фото и HLS/URL — аудит и векторы](P2-PROFILES-AUDIT-20261126.md)
- [Ручной прогон: iPhone → Windows](TEST-PLAN-IPHONE-WINDOWS-20261127.md)
- [Единый план проверок Станции и ядра](TESTING.md)
- [Проверки и границы подтверждений](VALIDATION.md)

## Планы и отчёты о работах

- [`agent/integration`: что здесь лежит и что нет](AGENT-INTEGRATION-20261127.md)
- [AGENT-PLAN-AP12-20261112 — v12](AGENT-PLAN-AP12-20261112-v12.md)
- [Задачи агентов ядра AirPlay](AGENT-TASKS.md)
- [Проверка ветки discovery-profile-select — 26 ноября 2026](BRANCH-INTEGRATION-20261126.md)
- [Branch integration and plan v12](BRANCH-PLAN-V12-AUDIT-20261125.md)
- [Сверка документов и вручную загруженных черновиков](DOCUMENT_MIGRATION_20261112.md)
- [Migration checkpoint, 11 November 2026](STATION_MIGRATION_20261111.md)
- [Остаточные возможности Станции в ядре (пункт 4 P1)](STATION-CORE-GAPS-20261126.md)
- [Инвентаризация переноса возможностей Станции в ядро](STATION-CORE-INVENTORY-20261126.md)
- [Станция и граница PCM runtime](STATION-PIPELINE-CONTRACTS-20261127.md)
- [AirPlay: общее ядро и перенос Станции](history/AIRPLAY-ARCHITECTURE-AND-MIGRATION.md)
- [AirPlay 1/2: рабочая спецификация и состояние реализации](history/AIRPLAY-PROTOCOL.md)
- [Передача работы (WIP)](history/HANDOFF.md)

## Иконки

- [Иконки AirPlay: устройства, группы и условия выбора](airplay-icons/UNIFIED-PICKER-CATALOG.md)
- [Выбор иконки и покрытие каталога](airplay-icons/SELECTION-AND-COVERAGE.md)
- [Каталог иконок AirPlay](airplay-icons/CATALOG.md)
- [Каталог иконок по моделям и сочетаниям](airplay-icons/DEVICE-MODEL-CATALOG.md)
- [Архив прежних наблюдений](airplay-icons/LEGACY-OBSERVATIONS.md)

## Сквозное исследование протокола

- [1. Обнаружение устройства](PROTOCOL-RESEARCH/01-DISCOVERY.md)
- [2. Соединение и аутентификация](PROTOCOL-RESEARCH/02-CONNECTION-AUTH.md)
- [3. Сессии AirPlay 1 и AirPlay 2](PROTOCOL-RESEARCH/03-SESSIONS.md)
- [4. Аудио](PROTOCOL-RESEARCH/04-AUDIO.md)
- [5. Видео, зеркалирование и HLS](PROTOCOL-RESEARCH/05-VIDEO-HLS.md)
- [6. Синхронизация времени](PROTOCOL-RESEARCH/06-TIMING.md)
- [7. Группы и управление маршрутами](PROTOCOL-RESEARCH/07-GROUPS-ROUTING.md)
- [8. HomePod и Home Theater](PROTOCOL-RESEARCH/08-HOMEPOD-HOME-THEATER.md)
- [9. Управление, метаданные и Companion](PROTOCOL-RESEARCH/09-CONTROL-COMPANION.md)
- [10. Платформы: iOS, macOS, tvOS, HomePod](PROTOCOL-RESEARCH/10-PLATFORMS.md)
- [11. Матрица реализации](PROTOCOL-RESEARCH/11-IMPLEMENTATION-MATRIX.md)
- [12. Схемы последовательностей](PROTOCOL-RESEARCH/12-SEQUENCES.md)
- [13. Открытые вопросы](PROTOCOL-RESEARCH/13-OPEN-QUESTIONS.md)
- [14. Термины](PROTOCOL-RESEARCH/14-GLOSSARY.md)
- [AirPlay: протоколы и реализация](PROTOCOL-RESEARCH/README.md)

## Данные

- [Профили устройств](profiles/) — plist-файлы для тестов и конфигурации.
- [Ресурсы иконок](airplay-icons/) — исходные SVG, изображения каталогов и используемые оформленные варианты.
