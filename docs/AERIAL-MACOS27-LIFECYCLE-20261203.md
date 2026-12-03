# Aerial на macOS 27.2: где кончается расширение и начинается хост

Срез: macOS 27.2, сборка `26B123`, расширение
`/System/Library/ExtensionKit/Extensions/WallpaperAerialsExtension.appex`,
`CFBundleVersion 313.1.14.401`, extension point `com.apple.wallpaper`,
`CFBundlePackageType XPC!`, `LSMinimumSystemVersion 27.2`.

Метод: чтение `Info.plist`, JSON-манифеста `Contents/Resources/entries.json`,
списка загружаемых библиотек и таблицы символов/строк бинарника расширения,
плюс launchd-описания системных служб из того же среза. Сетевой обмен,
дизассемблирование тел функций и runtime-наблюдение не выполнялись.

**Главный вывод, на котором держится всё остальное:** расширение Aerial не
декодирует и не показывает видео. Оно выбирает файлы, следит за их наличием в
кэше и отдаёт список в приватный `WallpaperExtensionKit`, который и владеет
воспроизведением, композитингом и переходами. Всё, что касается «почему
плавно» и «как именно сменяются кадры», находится по ту сторону этой границы,
и в данном срезе этой стороны нет.

## 1. Что расширение линкует, а что нет

Список зависимостей бинарника (LC_LOAD_DYLIB) содержит только:
`WallpaperExtensionKit`, `WallpaperFoundation`, `Wallpaper`, `WallpaperTypes`,
`WallpaperAnalytics`, `Foundation`, `CoreFoundation`, `CoreGraphics`, `Combine`,
`ExtensionFoundation`, `Network`, `CoreAnalytics`, `CoreUtils`, `libarchive`,
`libobjc`, `libSystem` и Swift-оверлеи.

**AVFoundation, VideoToolbox, CoreMedia в списке отсутствуют.** Нет и вызовов
`AVPlayer*`, `AVSampleBufferDisplayLayer`, `CALayer`, `CAContext`, `IOSurface`
в таблицах символов и селекторов. То есть в процессе расширения нет ни
декодера, ни слоя вывода, ни собственного источника кадров.

Оговорка про графику: в списке есть `libswiftSceneKit`, `libswiftSpriteKit`,
`libswiftMetalKit`, `libswiftModelIO`, `libswiftQuartzCore`, `libswiftsimd` и
`__swift_FORCE_LOAD_$_swiftMetal*`. Это autolink от импортированных
Swift-модулей `Wallpaper*` (типы «графической» обоями), а не доказательство
того, что код расширения рисует. Собственных обращений к этим фреймворкам в
символах расширения не найдено, поэтому приписывать ему рендеринг нельзя.

## 2. Контракт, который расширение реализует

Восстановлено по demangled Swift-символам (`$s21WallpaperExtensionKit...`).

| Элемент | Сигнатура / поля | Что означает |
| --- | --- | --- |
| `Wallpaper` (протокол) | `make(request: WallpaperCreationRequest, host: WallpaperHostProxy) async throws -> Wallpaper` | Единственная точка входа: хост просит создать обои и даёт прокси для обратных вызовов |
| `VideoWallpaper` | `request(_:host:shouldLoop:) async throws -> VideoWallpaper`; `setVideos(_ videos: [Video]) async` | Видео-обои: зацикленность задаётся флагом при создании, набор файлов передаётся отдельно |
| `ShuffleWallpaper` | `request(request:host:cyclerFactory:items:trigger:shuffler:shouldPersistAndRestoreOrder:loader:backgroundColor:make:)` | Обои-ротация: элементы, триггер смены, шаффлер, загрузчик, фабрика на каждый элемент |
| `ShuffleWallpaper.Environment` | `destination: WallpaperDestination`, `presentationMode: WallpaperPresentationMode`, `activityState: WallpaperActivityState` | Каждому элементу ротации хост сообщает, где он и в каком состоянии |
| `ShuffleTrigger` | `.onContentEnd`, `.afterDuration(Duration)` | Смена привязана к концу клипа либо к таймеру |
| `WallpaperCreationRequest` | `descriptor`, `cacheDirectory`, `destination`, `isPreview`, `presentationMode`, `activityState`, `systemAppearance`, `debugBackgrounds` | Полный набор контекста, который хост передаёт при создании |
| `Video` | `variants: [Variant]`, `default: Variant`, `allURLs` | Один логический Aerial = набор вариантов |
| `Video.Variant` | `url`, `orientation`, `systemAppearance`, `solar: SolarPosition?`, `videoGravity` | Ключ выбора варианта |
| `Video.SolarPosition` | `altitude`, `azimuth` (Double, Double) | Позиция солнца как ключ варианта |
| `Video.VideoGravity` | `.resize`, `.resizeAspectFit`, `.resizeAspectFill` | Режим вписывания кадра |
| `AerialsChoiceConfiguration` | `assetID`, `encode()/decode()` | Сохранённый выбор — идентификатор ассета, а не URL |
| `Video.Configuration` | `videos: [Video]`, `encode() -> Data` | Набор видео сериализуется в `Data` для хоста/сохранения |

Из этого следуют два важных факта о lifecycle:

1. **Расширение не опрашивает систему.** Ни таймера простоя, ни подписки на
   блокировку экрана, ни чтения состояния дисплея в символах нет. Всё, что
   расширение знает о своём положении, приходит параметрами
   (`destination`, `presentationMode`, `activityState`) в запросе и в
   `Environment` для каждого элемента ротации.
2. **Решение «что делать при смене состояния» принимает не расширение.** У
   него нет кода, который мог бы остановить декодер, снять стоп-кадр или
   показать его. Значит пауза, заморозка и возобновление выполняются внутри
   `VideoWallpaper`, то есть в `WallpaperExtensionKit`.

## 3. Хост: кто вызывает расширение

Из launchd-описаний того же среза:

| Файл | Label | Program | MachServices |
| --- | --- | --- | --- |
| `LaunchAgents/com.apple.wallpaper.plist` | `com.apple.wallpaper.agent` | `/System/Library/CoreServices/WallpaperAgent.app/Contents/MacOS/WallpaperAgent` | `com.apple.wallpaper`, `.public`, `.CacheDelete`, `.debug.service`, делегат уведомлений |
| `LaunchDaemons/com.apple.wallpaper.export.plist` | `com.apple.wallpaper.export` | `/usr/libexec/wallpaperexportd` | `com.apple.wallpaper.export` |

Агент стартует как `Aqua`-сессионный (`LimitLoadToSessionType = Aqua`), с
`KeepAlive.AfterInitialDemand` и `POSIXSpawnType = App`. То есть обои живут в
отдельном процессе пользовательской сессии, а не в приложении и не в
WindowServer-расширении; расширение — XPC-гость этого агента.

**Обновление 3 декабря 2026.** Сам агент с тех пор извлечён из того же
расшифрованного APFS-тома вместе с `wallpaperexportd` и разобран: см.
`WALLPAPER-LIFECYCLE.md` и `extracted-wallpaper/` в репозитории артефактов
`devices/apple/macos/27.2-26B123`. Бинарников `WallpaperExtensionKit`,
`Wallpaper` и `WallpaperTypes` по-прежнему нет: они лежат в dyld shared
cache, а каталогов `/System/Library/dyld` и
`/System/Library/Caches/com.apple.dyld` на системном томе этого образа не
существует. Поэтому известны имена API, которые агент вызывает
(`acquire(request:host:)`, `update(request:)`, `invalidate()`,
`snapshot() -> WallpaperSnapshot(surface:)`, `layer: CALayer`), но не их
реализация и не порядок вызовов.

### 3.1 Что установлено по агенту

Всё ниже — классы, импортируемые символы и строки логов `WallpaperAgent`
(версия `313.1.14.401`); исполнение не снималось.

- Режимы презентации, названные в логах: `default`, `locked`, `idle`.
  Разрешает их `GlobalPresentationModeResolver` по утверждениям дисплеев
  (`displayAssertionsToPresentationModes`), рассылает
  `PresentationModeObserver`.
- Обновление — diff по полям, а не пересоздание: строки
  `needsWallpaperUpdate: Presentation Mode | Activity State | System
  Appearance | Display Descriptor | Debug Backgrounds: '%s' -> '%s'`,
  плюс отдельная ветка `Updating shared wallpaper for properties only
  change`.
- Смена содержимого анимируется отдельно от смены свойств:
  `Updating shared wallpaper for content change using animation for display
  %s`. Старый экземпляр не снимается сразу: `SharedWallpaper` +
  `SharedWallpaperLifeCycleState` + `SharedWallpaperRemovalScheduler`,
  `Marking shared wallpaper … as inactive. Will be purged in next
  resolution.`, отмена и `reactivate` при новом обновлении.
- Композитинг — на стороне агента: `LayerMultiplexer`, `LayerObserver(s)`,
  `updateLayers(displayAssertions:debugOverlays:)`, а расширение отдаёт
  только `layer: CALayer`.
- Дорогой пересчёт эффектов рабочего стола на время анимации
  приостанавливается: `DesktopEffectsCalculationUpdater` вызывает приватный
  `_SLSTransactionSetDesktopEffectsCalculationIsEnabled` (entitlement
  `com.apple.private.skylight.desktop-effects`), состояние видно в строках
  `Disabling desktop effects calculations (locked|idle presentation mode)` /
  `Enabling … (default presentation mode)`, возврат отложен:
  `Scheduling timer to defer enabling desktop effects calculations until
  animations complete.`
- Снимок — `IOSurface`, а не картинка: `WallpaperSnapshot(surface:)`,
  `snapshotAllSpaces(sender:)`, `AnnotatedSnapshot(space:display:snapshot:)`.
- Экспорт для окна входа — отдельный демон: `ExportedWallpaperController` →
  `wallpaperexportd` → `/var/db/Wallpapers` + Preboot
  (`ExportUpdatePrebootTask`).

Чего это не даёт: конкретной длительности и кривой перехода, и того, делает
ли crossfade агент или фреймворк. `CABasicAnimation`,
`animationWithKeyPath:`, `setDuration:`, `animationDuration` и
`LegacyDesktopPictureConfiguration(changeDuration:…)` показывают, что
Core Animation у агента используется, но какое свойство анимируется в каждом
случае, из строк не следует.

## 4. Dynamic desktop: что реально в манифесте

`entries.json`: `version 2`, `initialAssetCount 4`, 164 ассета, 6 категорий.

Категория `dynamic-aerials` (`AerialCategoryDynamic`) содержит ровно четыре
записи — по одной на комбинацию:

| shotID | `variant.appearance` | `variant.orientation` | Файл | `videoGravity` |
| --- | --- | --- | --- | --- |
| `GG_LM_H` | light | landscape | `GG_LM_H_v063_240fps-TSA.mov` | resize |
| `GG_LM_V` | light | portrait | `GG_LM_V_v016_40fps-TSA.mov` | resize |
| `GG_DM_H` | dark | landscape | `GG_DM_H_v062_240fps-TSA.mov` | resize |
| `GG_DM_V` | dark | portrait | `GG_DM_V_v016_240fps-TSA.mov` | resize |

Подкатегория `17647EAB-…` (`AerialSubcategoryDescriptionGoldenGateGraphical`)
имеет `combineVariants: true`; все четыре ассета ссылаются на неё,
`includeInShuffle: false`, `showInTopLevel: true`, `preferredOrder` 0/2/3/4.
`url-*` ключ во всём файле один — `url-4K-SDR-240FPS`.

Отсюда подтверждается механизм «динамических» обоев этой сборки: это **не
смена по времени суток**, а один логический выбор, внутри которого хост
подставляет нужный файл по двум осям — `systemAppearance` (light/dark) и
`orientation` (landscape/portrait). Ровно эти два поля есть и в
`Video.Variant`, и в `WallpaperCreationRequest`; строки бинарника
`Unsupported appearance value: %s` и `Unsupported orientation value: %s`
показывают, что значения манифеста разбираются и проверяются расширением.

Про `solar`: `Video.SolarPosition` в API существует, но в манифесте 27.2 нет
ни одного поля с `solar`/`altitude`/`azimuth` (0 вхождений). Поэтому
солнечный выбор варианта в этом наборе данных не задействован; его наличие в
API — возможность платформы, а не описание текущего поведения.

Про время суток: `GG_A_SUNSET`, `GG_A_DAY`, `GG_A_EVENING`, `GG_A_NIGHT` —
это **четыре отдельных ассета** в категории Landscapes (подкатегория Golden
Gate), с `includeInShuffle: true`. Это разные клипы в ротации, а не фазы
одного «динамического» выбора.

Числа, которые обычно объясняют плавность, здесь тоже видны, но их роль
ограничена: файлы объявлены как 4K SDR 240 fps (портретный light-вариант —
40 fps), `videoGravity = resize`, `initialAssetCount = 4` (предзагрузка
только четырёх динамических вариантов, остальные 160 — по требованию).
240 fps источника — факт манифеста; как именно хост использует эти кадры для
переходов, из манифеста не следует.

## 5. Смена клипов: что известно и что нет

Механика ротации видна по контракту `ShuffleWallpaper`:

- `items` — набор элементов (по `ShuffleItemLoader` и `Video`), из которых
  строится очередь;
- `trigger` — `.onContentEnd` (смена на границе клипа) или
  `.afterDuration(Duration)` (по таймеру);
- `RandomItemShuffler` — случайный порядок;
- `shouldPersistAndRestoreOrder` — порядок сохраняется и восстанавливается
  между запусками;
- `loader: ShuffleItemLoader` с `load(for:allowsNetworkAccess:)`, то есть
  элемент может быть локальным или сетевым, и это решается отдельно;
- `make` — замыкание, создающее обои на каждый элемент, получая
  `Environment` с `destination`/`presentationMode`/`activityState`.

Подтверждённая часть про «плавность на границе»: смена привязана к концу
клипа (`onContentEnd`), а не к произвольному моменту, и следующий элемент
может быть уже локальным — у расширения есть полноценный слой загрузки и
кэша: `DownloadHandler` (`download`, `pause`, `resume`, `cancel`, `remove`,
`isChoiceDownloaded`), `DownloadConditionsMonitor.shared`
(`isNetworkReachable`, `allowsBackgroundDownloads`), `progressCache`,
`resumeDataCache`, `CacheDeleteManager`, `manifestVideoStorageURL`,
`ActiveAerialWallpaperRegistry`/`WeakVideoWallpaper` и строка
`Re-downloading ... in-use video(s) whose URL changed`, которая означает, что
занятые сейчас файлы не удаляются и не подменяются вслепую.

**Чего в этом срезе нет:** реализации самого перехода. Ни `crossfade`, ни
`dissolve`, ни `CAMediaTimingFunction`, ни работы с двумя слоями в бинарнике
расширения не найдено, и это ожидаемо: расширение отдаёт массив `Video` в
`setVideos`, а показывает их framework. Поэтому утверждать конкретный
алгоритм (например «второй клип проявляется поверх первого за N мс») нельзя.
Максимум, что подтверждается: два клипа существуют одновременно как элементы
очереди, следующий файл доступен локально, источник — 240 fps, и смена
происходит на границе содержимого. Совпадение этих условий и даёт
наблюдаемую плавность, но точный compositing-механизм не установлен.

## 6. Старт заставки и «стоп-кадр в фоне»

Что подтверждается:

- `WallpaperDestination` — отдельный тип, и в бинарнике присутствуют
  сигнатуры с парой `desktop`/`screenSaver` (mangled-фрагменты
  `7desktop_AA11screenSavert…`). То есть desktop и screen saver — два
  назначения одного и того же механизма обоев, а не два разных расширения.
- `WallpaperCreationRequest.presentationMode`, `.activityState`,
  `.destination`, `.isPreview` и `ShuffleWallpaper.Environment` с теми же
  полями — единственный найденный канал, по которому расширение узнаёт о
  смене режима. Других подписок (на `com.apple.screenIsLocked`, на питание
  дисплея, на idle-таймер) в расширении нет.
- `Info.plist` расширения объявляет только `EXExtensionPointIdentifier =
  com.apple.wallpaper`. Отдельной декларации «screensaver» в нём нет.
- Каталог `/Library/Application Support/com.apple.idleassetsd/` и
  `TVIdleScreenStrings.bundle` в строках — это пути данных/локализации
  tvOS-наследия, а не код запуска заставки.

**Что дал извлечённый агент.** Заставка — отдельная ветка `WallpaperCore`, а
не тот же экземпляр, что на рабочем столе: `ScreenSaverWallpaper`
(`WallpaperCore/ScreenSaverWallpaper.swift`) с логами
`ScreenSaverWallpaper: starting animation` и `… stopping animation`,
`ScreenSaverWallpaperProvider(Discovery)`, `WallpaperScreenSaverWindow`
(поверх унаследованного `ScreenSaverWindow` из `ScreenSaver.framework`),
плюс хостинг легаси-модулей (`ScreenSaverModules`, `ScreenSaverView`,
`loadModule:frame:isPreview:`, `/System/Library/Screen Savers/`,
`Random.saver`). Политика одного выбора на два режима видна в
`useAsDesktopWallpaperAndIdleWallpaper` и в отказе
`Deny using system screen saver as both wallpaper and screen saver for '%s'`.
То есть заставка — тот же провайдер обоев, показанный в другом окне с другим
режимом презентации, и анимацию ей включают методы `ScreenSaverWallpaper`.

Чего по-прежнему нет: ни `loginwindow`, ни `WindowServer`, ни бинарника
`WallpaperExtensionKit`. Хук `snapshot` при этом существует — в API
`WallpaperProxy` и в протоколе агента (`snapshotAllSpaces`), отсутствовал не
он, а реализация. Строк, описывающих «остановить анимацию рабочего стола →
снять стоп-кадр → скрыть окна → запустить заставку», в агенте не найдено:
`starting animation` относится к запуску анимации объекта заставки, а не к
предшествующей заморозке стола. Поэтому составная последовательность
**не выводится**; отрисовка окна блокировки, снимок для Mission Control и
момент подмены поверхности остаются кодом хоста и оконного сервера.

Отдельно: `AerialActivityScheduler`, `NSBackgroundActivityScheduler`,
идентификаторы `com.apple.wallpaper.aerialactivity.update` и
`com.apple.wallpaper.aerials.background-activity`, а также
`XPC_ACTIVITY_REQUIRE_NETWORK_CONNECTIVITY` /
`_REQUIRE_INEXPENSIVE_NETWORK_CONNECTIVITY` относятся к фоновому обновлению
манифеста, а не к запуску заставки. Наличие этих имён не означает, что они
участвуют в переходе.

## 7. Что нужно снять, чтобы закрыть оставшиеся вопросы

Перечислено по убыванию ценности; все пункты требуют живой macOS 27.2 и не
выполнялись.

| Вопрос | Что даст ответ |
| --- | --- |
| Реализация перехода между клипами | Дизассемблирование `WallpaperExtensionKit`/`VideoWallpaper` (в этом образе отсутствует: dyld shared cache не входит в системный том) либо покадровая запись экрана на границе двух Aerial с таймстампами |
| Числа в переходе агента (длительность, кривая, какое свойство) | Дизассемблирование `SharedWallpaper`/`LayerMultiplexer`/`DesktopEffectsCalculationUpdater` в уже извлечённом `WallpaperAgent`: в строках только имена, без констант |
| Какие XPC-вызовы и в каком порядке шлёт агент | Имена API уже есть (`acquire`/`update`/`invalidate`/`snapshot`/`provideSettingsViewModels`); нужна трасса XPC «агент ↔ расширение» |
| Что приходит в `presentationMode`/`activityState` при блокировке и старте заставки | Логирование значений в точке входа `make(request:host:)` на живой системе |
| Кто вызывает `snapshot` и что делает с `IOSurface` | Хук в API есть; нужна трасса вызовов агента и потребителя снимка (Mission Control, экспорт) |
| Откуда берётся «стоп-кадр» рабочего стола | Порядок вызовов в `WallpaperAgent` + наблюдение за поверхностями; из расширения это не видно |

## 8. Что из этого следует для сторонних реализаций

Расширение — тонкий слой: манифест, выбор варианта, кэш, ротация. Если
повторять механизм, то воспроизводимы именно эти части (список `Video` с
`systemAppearance`/`orientation`/`gravity`, триггер `onContentEnd`,
персистентный порядок, предзагрузка следующего файла, защита занятых файлов
от удаления). Не воспроизводимы по этому срезу: композитинг, кривая
перехода, момент заморозки и handoff в заставку — они принадлежат приватному
фреймворку и оконному серверу. Любое утверждение о «точной формуле
плавности» без дизассемблирования `WallpaperExtensionKit` будет гипотезой.
