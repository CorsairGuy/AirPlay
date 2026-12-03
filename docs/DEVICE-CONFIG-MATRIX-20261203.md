# Матрица устройств и конфигов AirPlay

Срез: 3 декабря 2026. Сравниваются четыре извлечённых образа; всё ниже —
статические артефакты, а не поведение в рантайме.

| Устройство | Сборка | Корень артефактов |
| --- | --- | --- |
| iPhone 17 | 24B119 (iOS 26.x) | `work/Hack/devices/apple/iphone-17/24B119` |
| HomePod mini | 24K122 | `work/Hack/devices/apple/homepod-mini/24K122` |
| Apple TV 4K (3-е поколение) | 24K122 | `work/Hack/devices/apple/apple-tv-4k-3/24K122` |
| macOS | 27.2, 26B123 | `work/Hack/devices/apple/macos/27.2-26B123` |

Что извлечено в этой сессии дополнительно: `FeatureFlags/*AirPlay*`,
`Rapport`, `CompanionServices`, `MediaRemote`, `NanoMediaRemote`,
`NPKCompanionAgent` и `Info.plist` шести AirPlay-фреймворков из образов iPhone
(`config-airplay/`, 12 файлов) и macOS (`config-airplay/`, 10 файлов); скрипт —
`work/ios/extract-airplay-configs.py`, манифест с sha256 — в каждом
`config-airplay/manifest.json`.

## 1. Сводка по компонентам

| Компонент | iPhone | Apple TV | HomePod mini | macOS |
| --- | --- | --- | --- | --- |
| `airplayd` | `/usr/libexec/airplayd` | `/usr/libexec/airplayd` | `/usr/libexec/airplayd` | нет файла: живёт в dyld-кэше; вместо него `AirPlayXPCHelper` |
| `tvairplayd` | — | — | `/usr/libexec/tvairplayd` (HomePod-профиль) | — |
| `fairplayd` | `fairplayd.H2` | `fairplayd.T2` | `fairplayd.T2` | не извлечён |
| `fairplaydeviceidentityd` | есть | есть | не извлечён | есть |
| `companiond` | есть | есть | не извлечён | есть |
| `rapportd` | есть | есть | не извлечён | есть |
| `sharingd` | есть | есть | есть | есть |
| `AirPlayReceiver` / `Sender` / `Support` | есть | есть | есть (в образе — `binaries/`) | есть |
| `AirPlayReceiverKit` / `SenderKit` | есть | `ReceiverKit` нет, `SenderKit` есть | `ReceiverKit` нет | есть |
| `AirPlayRoutePrediction` | есть | есть | есть | есть |
| Версия фреймворков | `1005.13.1.1` | не извлечена | не извлечена | `1005.13.1` |
| FeatureFlags `AirPlay.plist` | 55 ключей | 63 ключа | 63 ключа (файл побайтно равен tvOS) | 59 ключей |

Побайтное совпадение `HomePod:config/AirPlay.plist` и
`AppleTV:FeatureFlags/Domain/AirPlay.plist` подтверждено sha256
`80bca722…67d76`: одна и та же таблица флагов, разные места в образе.

## 2. Feature flags: полная таблица

`Y` — `Enabled = true`, `FC` — `DevelopmentPhase = FeatureComplete`
(флаг включён на этапе разработки, но не помечен как «включён везде»), `—` —
ключа в файле нет.

| Флаг | iPhone | Apple TV | HomePod | macOS |
| --- | --- | --- | --- | --- |
| `APAT_Buffered` | — | FC | FC | — |
| `APAT_LLA` | — | FC | FC | — |
| `APAT_Multicast` | — | FC | FC | — |
| `APAT_NLAL` | — | FC | FC | FC |
| `APAT_RAM` | — | FC | FC | FC |
| `APAT_Terminus` | — | FC | FC | — |
| `AVConferenceBasedScreenMirroring` | FC | FC | FC | FC |
| `AVMetrics` | FC | FC | FC | FC |
| `AirPlayPerf_BufferedDeliveryTracking` | FC | FC | FC | FC |
| `AirPlayPerf_BufferedTransportBatching` | FC | FC | FC | FC |
| `AirPlayPerf_DisableOdeonStereoClockLink` | FC | FC | FC | FC |
| `AirPlayPerf_EarlyKeyExchangeSessionStart` | FC | FC | FC | FC |
| `AirPlayPerf_LocalStereoPairClusterPersistentConnection` | FC | FC | FC | FC |
| `AirPlayPerf_PrioritizeSlowReceivers` | FC | FC | FC | FC |
| `AirPlayPerf_ReceiverReadIndexManagement` | FC | FC | FC | FC |
| `AsyncPTPClockConfig` | FC | FC | FC | FC |
| `BrokeredDiscovery` | FC | FC | FC | FC |
| `BrokeredDiscoveryRouteSuggestionSupport` | FC | FC | FC | FC |
| `BufferedAPAC` | FC | FC | FC | FC |
| `BufferedBadgingAndCapabilities` | FC | FC | FC | FC |
| `BufferedCriticalTransportQoS` | FC | FC | FC | FC |
| `BufferedMixedSampleRates` | Y | Y | Y | Y |
| `BufferedNW` | FC | FC | FC | FC |
| `BufferedPassthrough` | Y | Y | Y | Y |
| `BufferedPassthroughDDP` | Y | Y | Y | Y |
| `BufferedPassthroughEncrypted` | Y | Y | Y | Y |
| `CarPlayVideoPlayback_ClimateControls` | FC | FC | FC | FC |
| `CarPlayVideoPlayback_DestinationBanner` | FC | FC | FC | FC |
| `CarPlayVideoPlayback_Notifications` | FC | FC | FC | FC |
| `CarPlayVideoPlayback_OnBoardingFlows` | FC | FC | FC | FC |
| `CarPlayVideoPlayback_TempatedTVApp` | FC | FC | FC | FC |
| `CarPlay_WiFiQuickReconnect` | FC | FC | FC | FC |
| `CombinedGetInfoWithControlSetup` | FC | FC | FC | FC |
| `CombinedGetInfoWithPairing` | FC | FC | FC | FC |
| `ConnectionSharing` | FC | FC | FC | FC |
| `CoordinatedMultiViewPlayback` | FC | FC | FC | FC |
| `FlexibleNAN_AutoPair` | FC | FC | FC | FC |
| `FlexibleNAN_InfraRelayAvoidance` | — | FC | FC | FC |
| `FlexibleNAN_ResponsiveAudioReceiver` | — | FC | FC | — |
| `FlexibleNAN_ResponsiveAudioSender` | — | — | — | FC |
| `HDRMacOS` | FC | FC | FC | FC |
| `HDRMacOSForTCP` | FC | FC | FC | FC |
| `HomeTheaterSurround` | FC | FC | FC | FC |
| `MediaPresentationMode` | FC | FC | FC | FC |
| `NANSharedSecret` | FC | FC | FC | FC |
| `PWDReceiver` | — | FC | FC | FC |
| `PWDSender` | FC | FC | FC | FC |
| `PairingGroup` | FC | FC | FC | FC |
| `RemoteHALPluginLoad` | — | — | — | FC |
| `SetMRInfo` | FC | FC | FC | FC |
| `SetupAssistant` | FC | FC | FC | FC |
| `SetupAssistantCaptivePortalMitigation` | FC | FC | FC | FC |
| `SetupAssistantMultipleWiFiSupport` | FC | FC | FC | FC |
| `SetupAssistantWiFiQRCode` | FC | FC | FC | FC |
| `SkipRecord` | FC | FC | FC | FC |
| `SystemReceiverApp` | FC | FC | FC | FC |
| `TCPPacing` | FC | FC | FC | FC |
| `Terminus_ExplicitNANControl` | FC | FC | FC | FC |
| `Terminus_MeshRegistration` | — | FC | FC | — |
| `Terminus_NANBringUpOptimization` | FC | FC | FC | FC |
| `WHAInstantDiscovery_Caching` | FC | — | — | — |
| `WHAInstantDiscovery_ThrottleReduction` | FC | FC | FC | FC |
| `WHAParallelSetupProcessing` | FC | FC | FC | FC |
| `WHAPrimingOptimization` | FC | FC | FC | FC |
| `airplayd` | FC | FC | FC | — |
| `allowOpenNANSender` | FC | — | — | FC |
| `ugl` | FC | FC | FC | FC |

## 3. Что означают группы флагов

Это чтение имён, а не подтверждённая семантика; в скобках — единственное, что
доказывается таблицей: где флаг присутствует.

- `APAT_*` (`Buffered`, `LLA`, `Multicast`, `NLAL`, `RAM`, `Terminus`) — только
  tvOS и HomePod; у iPhone и macOS (кроме `NLAL`, `RAM`) ключей нет. Это
  приёмная часть буферизованного аудиотранспорта (APAT =
  AirPlay Audio Transport), то есть «толстый» приёмник, а не телефон.
- `Buffered*` — включены (`Y`) на всех четырёх: `MixedSampleRates`,
  `Passthrough`, `PassthroughDDP`, `PassthroughEncrypted`. Это единственные
  четыре флага, которые реально `true` в конфиге.
- `FlexibleNAN_ResponsiveAudioReceiver` — tvOS и HomePod;
  `...Sender` — только macOS; `FlexibleNAN_InfraRelayAvoidance` — везде, кроме
  iPhone. NAN (Neighbor Awareness Networking) — Wi-Fi Aware; набор флагов
  отражает роль устройства (отправитель/приёмник).
- `Terminus_*` — mesh-регистрация (`MeshRegistration`) только у tvOS и
  HomePod; остальные `Terminus`-флаги везде.
- `PWDReceiver` — tvOS, HomePod, macOS; `PWDSender` — везде. «PWD» —
  Proximity/paired wireless display по именам; точная расшифровка `[UNKNOWN]`.
- `WHA*` (Whole-Home Audio): `WHAInstantDiscovery_Caching` — **только iPhone**;
  остальные три — везде.
- `airplayd` — везде, кроме macOS: у macOS AirPlay-приёмник обслуживает
  `AirPlayXPCHelper`, отдельного `airplayd` в конфиге флагов нет.
- `RemoteHALPluginLoad` — только macOS: HAL-плагин подгружается в процесс,
  а не в отдельный демон.
- `AVConferenceBasedScreenMirroring` — везде: зеркалирование через
  AVConference, а не собственный кодек.
- `HDRMacOS`, `HDRMacOSForTCP` — везде, несмотря на имя: флаг не про «только
  macOS», а про HDR-путь, общий для платформ.
- `CarPlay*`, `SetupAssistant*`, `PairingGroup`, `CombinedGetInfo*`,
  `ConnectionSharing`, `CoordinatedMultiViewPlayback`, `HomeTheaterSurround`,
  `MediaPresentationMode`, `SetMRInfo`, `SkipRecord`, `SystemReceiverApp`,
  `TCPPacing`, `ugl`, `BrokeredDiscovery*` — везде одинаково (`FC`).

Практический вывод для приёмника: набор флагов tvOS/HomePod — эталон для
«настоящего» приёмника (APAT, Terminus), macOS ближе к отправителю
(`RemoteHALPluginLoad`, `FlexibleNAN_ResponsiveAudioSender`), iPhone — самый
урезанный приёмник (55 ключей, нет ни одного `APAT`).

## 4. launchd: что и когда запускается

### 4.1. `com.apple.airplayd` (HomePod, из `config/`)

- `KeepAlive = false`, `RunAtLoad = false`, `EnablePressuredExit = true`,
  `ProcessType = Interactive`, `UserName = mobile`, `ThrottleInterval = 5`;
- `LaunchEvents → com.apple.iokit.matching` на USB-подключение:
  `IOProviderClass = IOUSBHostDevice`, `idVendor = 1452` (Apple),
  `idProduct = 4782` и `4781` — то есть `airplayd` поднимается по появлению
  USB-устройства, а не постоянно;
- 16 Mach-сервисов, в том числе `com.apple.airplay.discoverybroker`,
  `com.apple.airplay.endpoint.xpc`, `com.apple.airplay.receiver.services`,
  `com.apple.airplay.autoconnect.services`, `com.apple.airplay.overlays.service`,
  `com.apple.coremedia.endpoint{manager,stream,endpointstreamaudioengine,
  remotecontrolsession,playbacksession}.xpc`,
  `com.apple.coremedia.bufferedairplayglobalroutingregistry.xpc`,
  `com.apple.coremedia.samplebufferconsumer.xpc`,
  `com.apple.coremedia.nerotransportconnectionxpc`,
  `com.apple.coremedia.airplayd.audioprocessingtap.xpc`,
  `com.apple.coremedia.carplayavvc.xpc`, `com.apple.carkit.sessionRequestHandler`.

Это карта ответственности: discovery, endpoint/route management, приём
сессий, buffered audio registry, аудио-тап, CarPlay-мост.

### 4.2. `com.apple.tvairplayd` (HomePod)

`KeepAlive = true`, `RunAtLoad = true`, `POSIXSpawnType = Interactive`,
`LimitLoadToHardware.machine` — список всех `AudioAccessory*` (1,1 … 99,5), то
есть демон существует только на HomePod-железе. Mach-сервисы:
`com.apple.airplay.receiver.{agent,controller,mediaremote.services,xpc}`.
`com.apple.TVAirPlay.plist` добавляет RunningBoard-гранты (jetsam band 120,
memory grant Active, resistance Interactive, therm ≥ 860, running reason 20806)
и ограничение запуска по entitlement `com.apple.runningboard.TVAirPlay`.

`TVAirPlay.plist` в `config/` — пустой словарь (181 байт): содержательных
ключей нет, в отличие от `com.apple.TVAirPlay.plist` с грантами.

### 4.3. `com.apple.fairplayd.T2` (HomePod)

`KeepAlive = true`, `Program = /usr/sbin/fairplayd.T2`,
`POSIXSpawnType = Interactive`, `UserName = mobile`;
Mach-сервисы: `com.apple.fairplayd.xpc`, `com.apple.fairplayd.versioned`,
`com.apple.unfreed` (`HostSpecialPort = 17`). У `fairplayd.H2` на iPhone тот же
набор XPC, но `KeepAlive` не подтверждён (plist не извлечён).

### 4.4. Прочее

`NamespaceDescriptor.CORE_MEDIA_AIRPLAY_STORE_BAG.plist` указывает на Trial
factors `AirPlaySupport.framework/Trial/default_factors_CORE_MEDIA_AIRPLAY_STORE_BAG_fbs.bin`
— то есть часть параметров приёмника приходит из Trial-факторов, а не только из
`FeatureFlags`.

## 5. Фреймворки: кто за что отвечает

| Фреймворк | Роль по артефактам |
| --- | --- |
| `AirPlayReceiver` | приёмник: RTSP-обработчики (`_airplayReqProcessor_*`), `/fp-setup`, `/fp-setup2`, FPS/PIC, HLS-приём, RAOP |
| `AirPlaySender` | отправка: обнаружение, выбор маршрута, установка сессии |
| `AirPlaySupport` | общие хелперы: keychain/идентичность, crypto, discovery, Trial-факторы |
| `AirPlayReceiverKit` | интеграция приёмника с системным UI/AVKit (нет на tvOS/HomePod в извлечённом) |
| `AirPlaySenderKit` | интеграция отправки с системным UI |
| `AirPlayRoutePrediction` | предсказание маршрута (частота/время использования) |
| `AirPlayHalogen` (только HomePod) | HAL-плагин аудио: устройства вывода для системы |

## 6. Пробелы и как добрать

| Пробел | Почему | Как добрать |
| --- | --- | --- |
| Версии фреймворков tvOS/HomePod | `Info.plist` не извлекались | тот же скрипт по образу tvOS/HomePod |
| `fairplayd.H2` launchd-plist | в дереве iPhone нет `config/` | искать `com.apple.fairplayd.H2.plist` в образе iOS |
| `airplayd` на macOS | бинарь в dyld-кэше | извлечение из `dyld_shared_cache` (не сделано) |
| Плагины `AirPlayReceiver` | `.a2s`-дампы символов, без текстов | только имена селекторов; раскладки — по строкам |
| Проверка флагов в рантайме | статика не показывает реальное значение | `defaults read`/`ffctl` на живом устройстве |

Отдельно: `AirPlay.plist` на iPhone содержит 55 ключей против 63 у tvOS — это
не «урезанная копия», а другой файл (нет `APAT_*`, `PWDReceiver`,
`Terminus_MeshRegistration`, `FlexibleNAN_InfraRelayAvoidance`, но есть
`WHAInstantDiscovery_Caching`). Считать его версией tvOS-файла нельзя.

## 7. Источники

- `work/ios/extract-airplay-configs.py`, `config-airplay/manifest.json` — что и
  откуда извлечено, с sha256;
- `work/Hack/devices/apple/homepod-mini/24K122/config/*.plist` — launchd и
  флаги HomePod;
- `work/Hack/devices/apple/apple-tv-4k-3/24K122/extracted/.../AirPlay.plist` —
  флаги tvOS;
- `work/Hack/devices/apple/homepod-mini/24K122/fairplay.md` — FPS/PIC,
  обфускация в `AirPlayReceiver`;
- строки `airplayd.txt`, `fairplayd.H2.txt` (iPhone) — XPC, entitlements;
- `work/frameworks/AirPlay*.a2s` — карта селекторов.
