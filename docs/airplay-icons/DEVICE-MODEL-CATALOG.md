# Каталог иконок по моделям и сочетаниям

Для каждой строки сохранены исходные значения `model` и `at`; показаны системные изображения, а не уменьшенные иллюстрации интерфейса. Символы модельного реестра — возможный результат разрешения модели, а не подтверждение идентичности отображаемому изображению при любых настройках. Приоритеты выбора и ограничения описаны в [разборе](SELECTION-AND-COVERAGE.md).

**Уровень данных:** «тип маршрута» — ветвь iOS 27.2; «реестр iOS» — имя модели или её родителя в iOS; «реестр macOS» — соответствие на macOS, применимость к iOS не подтверждена; «не установлено» — пока не найдено надёжное соответствие. Состояние группы, модель и другие поля могут менять результат.

`at` числовой; `нет` означает отсутствие поля в соответствующей записи.

## Телевизоры и приставки

| Системный символ | `model` | `at` | Статус и условия |
|---|---|---:|---|
| ![tv](picker-symbols-svg/tv.svg) `tv` | `AppleTV3,2` | 1 | Тип маршрута iOS; при отсутствии более приоритетных условий. |
| ![tv.and.mediabox](picker-symbols-svg/tv.and.mediabox.svg) `tv.and.mediabox` | `AppleTV3,2` | 2 | Тип маршрута iOS; при отсутствии более приоритетных условий. |
| ![mediastick](picker-symbols-svg/mediastick.svg) `mediastick` | `AppleTV3,2` | 3 | Тип маршрута iOS; при отсутствии более приоритетных условий. |
| ![appletv.fill](picker-symbols-svg/appletv.fill.svg) `appletv.fill` | `AppleTV3,2` | нет | Префикс даёт класс Apple TV в iOS; `appletv` указан для этого класса в реестре macOS. Конечный символ iOS не подтверждён. |

## Колонки

| Системный символ | `model` | `at` | Статус и условия |
|---|---|---:|---|
| ![homepod.fill](picker-symbols-svg/homepod.fill.svg) `homepod.fill` | `AudioAccessory1,1` | нет | Префикс даёт класс HomePod в iOS; `homepod` указан для этого класса в реестре macOS. Конечный символ iOS не подтверждён. |
| ![homepodmini.fill](picker-symbols-svg/homepod.mini.fill.svg) `homepodmini.fill` | `AudioAccessory5,1` | нет | Реестр iOS; конечный вариант и условия отображения требуют проверки. |
| ![beats.pill.fill](picker-symbols-svg/beats.pill.fill.svg) `beats.pill.fill` | `Device1,8218` | 4 | Реестр iOS; конечный вариант и условия отображения требуют проверки. |

## Наушники

| Системный символ | `model` | `at` | Статус и условия |
|---|---|---:|---|
| ![airpods](picker-symbols-svg/airpods.svg) `airpods` | `AirPods1,1` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |
| ![airpods.pro.gen1](picker-symbols-svg/airpods.pro.gen1.svg) `airpods.pro.gen1` | `AirPodsPro1,1` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |
| ![airpodsmax](picker-symbols-svg/airpods.max.svg) `airpodsmax` | `AirPodsMax1,1` | 5 | Реестр macOS; результат пикера iOS не подтверждён. |
| ![beats.fit.pro](picker-symbols-svg/beats.fitpro.svg) `beats.fit.pro` | `BeatsFitPro1,1` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |
| ![beats.headphones](picker-symbols-svg/beats.headphones.svg) `beats.headphones` | `BeatsSolo3,1` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |
| ![beats.studiobuds](picker-symbols-svg/beats.studiobuds.svg) `beats.studiobuds` | `BeatsStudioBuds1,1` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |
| ![beats.earphones](picker-symbols-svg/beats.earphones.svg) `beats.earphones` | `BeatsX1,1` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |
| ![beats.powerbeats3](picker-symbols-svg/beats.powerbeats3.svg) `beats.powerbeats3` | `PowerBeats3,1` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |
| ![beats.powerbeats](picker-symbols-svg/beats.powerbeats.svg) `beats.powerbeats` | `PowerBeats4,1` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |

## iPhone и телефон

| Системный символ | `model` | `at` | Статус и условия |
|---|---|---:|---|
| — | `OLED55C4RLA.DRUQLJP` | 5 | Не установлено; нужен разбор разрешения модели. |
| ![iphone.gen1](picker-symbols-svg/iphone.gen1.svg) `iphone.gen1` | `iPhone1,2` | 4 | Реестр iOS; конечный вариант и условия отображения требуют проверки. |
| ![iphone.gen2](picker-symbols-svg/iphone.gen2.svg) `iphone.gen2` | `iPhone10,6` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |
| ![iphone.gen3](picker-symbols-svg/iphone.gen3.svg) `iphone.gen3` | `iPhone15,2` | 4 | Реестр iOS; конечный вариант и условия отображения требуют проверки. |

## iPad и iPod

| Системный символ | `model` | `at` | Статус и условия |
|---|---|---:|---|
| ![ipad.homebutton](picker-symbols-svg/ipad.gen1.svg) `ipad.homebutton` | `iPad1,1` | 4 | Реестр iOS; конечный вариант и условия отображения требуют проверки. |
| — | `iPad13,1` | 4 | Не установлено; нужен разбор разрешения модели. |
| ![ipodtouch](picker-symbols-svg/ipod.touch.svg) `ipodtouch` | `iPod2,1` | 4 | Реестр iOS; конечный вариант и условия отображения требуют проверки. |

## Ноутбуки и моноблоки

| Системный символ | `model` | `at` | Статус и условия |
|---|---|---:|---|
| ![macbook.gen2](picker-symbols-svg/macbook.gen2.svg) `macbook.gen2` | `MacBookPro18,3` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |
| — | `MacBook10,1` | 4 | Не установлено; нужен разбор разрешения модели. |
| ![desktopcomputer](picker-symbols-svg/desktopcomputer.svg) `desktopcomputer` | `iMacPro1,1` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |

## Настольные компьютеры

| Системный символ | `model` | `at` | Статус и условия |
|---|---|---:|---|
| ![macstudio.fill](picker-symbols-svg/macstudio.fill.svg) `macstudio.fill` | `Mac13,1` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |
| ![macmini.gen2.fill](picker-symbols-svg/macmini.gen2.fill.svg) `macmini.gen2.fill` | `Mac14,3` | 4 | Визуальный кандидат; точное соответствие модели не подтверждено. |
| ![macmini.gen3.fill](picker-symbols-svg/macmini.gen3.fill.svg) `macmini.gen3.fill` | `Mac16,10`, `Mac16,11` | 4 | Реестр iOS; конечный вариант и условия отображения требуют проверки. |
| ![macpro.gen2](picker-symbols-svg/macpro.gen2.svg) `macpro.gen2` | `MacPro6,1` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |
| ![macpro.gen3](picker-symbols-svg/macpro.gen3.svg) `macpro.gen3`<br>![macpro.gen3.server](picker-symbols-svg/macpro.gen3.server.svg) `macpro.gen3.server` | `MacPro7,1` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |
| ![macpro.gen1](picker-symbols-svg/macpro.gen1.svg) `macpro.gen1` | `ADP2,1` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |

## AirPort

| Системный символ | `model` | `at` | Статус и условия |
|---|---|---:|---|
| ![airport.express](picker-symbols-svg/airport.express.svg) `airport.express` | `AirPort4,102` | 4 | Реестр macOS; результат пикера iOS не подтверждён. |
| — | `AirPort10,115` | 4 | Не установлено; нужен разбор разрешения модели. |

## Часы и гарнитуры

| Системный символ | `model` | `at` | Статус и условия |
|---|---|---:|---|
| ![applewatch](picker-symbols-svg/applewatch.svg) `applewatch` | `Watch1,1` | 4 | Реестр iOS; конечный вариант и условия отображения требуют проверки. |
| — | `OLED55C4RLA.DRUQLJP` | 6 | Не установлено; нужен разбор разрешения модели. |
| ![visionpro](picker-symbols-svg/vision.pro.svg) `visionpro` | `RealityDevice14,1` | 4 | Реестр iOS; конечный вариант и условия отображения требуют проверки. |

## Сочетания устройств

Ниже — системные символы для известных сочетаний. Более ранние ветви могут иметь приоритет; наличие двух устройств не означает автоматическое создание группы.

| Состав | Системный символ | Изображение |
|---|---|---|
| Группа колонок | `hifispeaker.2` | ![hifispeaker.2](picker-symbols-svg/hifispeaker.2.svg) |
| Телевизор с колонкой | `tv.and.hifispeaker.fill` | ![tv.and.hifispeaker.fill](picker-symbols-svg/tv.and.hifispeaker.fill.svg) |
| Apple TV + Hi-Fi | `hifispeaker.and.appletv.fill` | ![hifispeaker.and.appletv.fill](picker-symbols-svg/hifispeaker.and.appletv.fill.svg) |
| HomePod + Hi-Fi | `hifispeaker.and.homepod.fill` | ![hifispeaker.and.homepod.fill](picker-symbols-svg/hifispeaker.and.homepod.fill.svg) |
| HomePod mini + Hi-Fi | `hifispeaker.and.homepodmini.fill` | ![hifispeaker.and.homepodmini.fill](picker-symbols-svg/hifispeaker.and.homepod.mini.fill.svg) |
| Две или более Hi-Fi колонок | `hifispeaker.2.fill` | ![hifispeaker.2.fill](picker-symbols-svg/hifispeaker.2.fill.svg) |
| Одна Hi-Fi колонка | `hifispeaker.fill` | ![hifispeaker.fill](picker-symbols-svg/hifispeaker.fill.svg) |
| Более одной пары наушников | `person.2.fill` | ![person.2.fill](picker-symbols-svg/person.2.fill.svg) |

Подробный порядок проверок приведён в [разборе](SELECTION-AND-COVERAGE.md).
