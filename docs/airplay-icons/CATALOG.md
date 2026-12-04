# Каталог иконок AirPlay

**[Единый список моделей, иконок и групп с полями и уровнем подтверждения](UNIFIED-PICKER-CATALOG.md)** — основная таблица для выбора профиля.

Основной каталог описывает системные символы выбора маршрута iOS 27.2: 29 имён, непосредственно возвращаемых обработчиком отдельных устройств и групп. Для символов показаны SVG без подложки из [папки исходных символов](picker-symbols-svg/). Отдельно приведены известные соответствия моделей. Этот список не исчерпывает динамические и фотореалистичные изображения.

Отдельная [таблица всех моделей из прежнего списка](DEVICE-MODEL-CATALOG.md) связывает каждую строку с найденными системными изображениями и уровнем подтверждения.

Правила ниже имеют приоритет над [архивом прежних наблюдений](LEGACY-OBSERVATIONS.md), где могли быть ошибки. Различайте объявленную модель, внутренний тип устройства и конечный символ: модель и состав группы могут изменить результат. Значок не доказывает совместимость AirPlay.

## Поле `at` для одного маршрута

| TXT `at` | Системная классификация | Основная ветвь значка |
|---:|---|---|
| 1 | Телевизор стороннего производителя | `tv` |
| 2 | Приставка стороннего производителя | `tv.and.mediabox` |
| 3 | ТВ-стик стороннего производителя | `mediastick` |
| 4 | Mac | Символ модели, иначе `macbook` |
| 5 | Устройство iOS | Символ модели или категории устройства |
| 6 | Устройство visionOS | Символ модели, иначе `vision.pro.fill` |
| 7 | Домашний аксессуар | Символ модели и состава группы |

Если `at` отсутствует или не распознан, учитываются префиксы `model`, затем биты `features` 26, 51 и 49. Приоритеты и исключения приведены в [разборе выбора](SELECTION-AND-COVERAGE.md).

## Группы и приоритет

Вначале для одиночного устройства проверяются символы модели и продукта. Для групп раньше общих категорий обрабатываются специальные составы домашних аксессуаров, затем обозначения группы колонок и телевизора с колонкой. Далее проверяются сочетания HomePod/Hi-Fi/Apple TV и только после них — отдельные категории. Пикер использует готовые символы сочетаний, а не произвольное наложение значков.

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

Для HomePod и домашних аксессуаров существуют дополнительные ветви с разрешением типа и варианта; не все их конечные имена и условия уже расшифрованы.

В этих ветвях системные графические варианты используют маски `0x2` (`fill`), `0x400000` (`homepod`), `0x800000` (`homepodmini`) и `0x1000000` (`appletv`). Например, Apple TV + HomePod запрашивает тип Apple TV с вариантом `homepod` и заполнением. Эти маски относятся к выбору изображения и не передаются в TXT как `at` или `features`.

## Системные символы маршрутов и групп

Ниже — имена, которые возвращает механизм выбора символов iOS 27.2. Указано основное условие ветви; ранние проверки и состав всей группы могут иметь приоритет. Эти изображения не подтверждают возможность соединения или совместимость конкретной модели. Для каждого доступного имени указан SVG без подложки.

| Имя символа | Основное условие | SVG без подложки |
|---|---|---|
| `hifispeaker.2` | Обнаружена группа колонок (`speakerGroupCount > 0`). | ![hifispeaker.2](picker-symbols-svg/hifispeaker.2.svg) |
| `tv.and.hifispeaker.fill` | Телевизор с колонкой (`tvAndSpeakerCount > 0`). | ![tv.and.hifispeaker.fill](picker-symbols-svg/tv.and.hifispeaker.fill.svg) |
| `hifispeaker.and.appletv.fill` | Apple TV и Hi-Fi колонка. | ![hifispeaker.and.appletv.fill](picker-symbols-svg/hifispeaker.and.appletv.fill.svg) |
| `hifispeaker.and.homepod.fill` | HomePod и Hi-Fi колонка. | ![hifispeaker.and.homepod.fill](picker-symbols-svg/hifispeaker.and.homepod.fill.svg) |
| `hifispeaker.and.homepodmini.fill` | HomePod mini и Hi-Fi колонка. | ![hifispeaker.and.homepodmini.fill](picker-symbols-svg/hifispeaker.and.homepod.mini.fill.svg) |
| `hifispeaker.2.fill` | Две или более Hi-Fi колонок. | ![hifispeaker.2.fill](picker-symbols-svg/hifispeaker.2.fill.svg) |
| `hifispeaker.fill` | Одна или более Hi-Fi колонок. | ![hifispeaker.fill](picker-symbols-svg/hifispeaker.fill.svg) |
| `tv.and.mediabox` | Приставка (`setTopCount > 0`, в частности тип `at=2`). | ![tv.and.mediabox](picker-symbols-svg/tv.and.mediabox.svg) |
| `mediastick` | TV stick (`tvStickCount > 0`, в частности `at=3`). | ![mediastick](picker-symbols-svg/mediastick.svg) |
| `tv` | Телевизор (`tvCount > 0`, в частности `at=1`). | ![tv](picker-symbols-svg/tv.svg) |
| `macbook` | Mac без разрешённого индивидуального символа. | ![macbook](picker-symbols-svg/macbook.svg) |
| `person.2.fill` | Более одной пары наушников. | ![person.2.fill](picker-symbols-svg/person.2.fill.svg) |
| `headphones` | Наушники. | ![headphones](picker-symbols-svg/headphones.svg) |
| `speaker.bluetooth.fill` | Bluetooth-колонка. | ![speaker.bluetooth.fill](picker-symbols-svg/speaker.bluetooth.fill.svg) |
| `carplay` | CarPlay. | ![carplay](picker-symbols-svg/carplay.svg) |
| `car.fill` | Автомобиль. | ![car.fill](picker-symbols-svg/car.fill.svg) |
| `beatslogo` | Устаревший тип Beats; актуальное имя ресурса `beats.logo`. | ![beatslogo](picker-symbols-svg/beats.logo.svg) |
| `vision.pro.fill` | Vision без разрешённого индивидуального символа. | ![vision.pro.fill](picker-symbols-svg/vision.pro.fill.svg) |
| `display` | Дисплей. | ![display](picker-symbols-svg/display.svg) |
| `hearingdevice.ear` | Слуховой аппарат. | ![hearingdevice.ear](picker-symbols-svg/hearingdevice.ear.svg) |
| `earpods` | EarPods. | ![earpods](picker-symbols-svg/earpods.svg) |
| `smartphone` | Телефон. | ![smartphone](picker-symbols-svg/smartphone.svg) |
| `ipad` | Планшет. | ![ipad](picker-symbols-svg/ipad.svg) |
| `watchface.applewatch.case` | Носимое устройство. | ![watchface.applewatch.case](picker-symbols-svg/watchface.applewatch.case.svg) |
| `desktopcomputer` | Настольный компьютер. | ![desktopcomputer](picker-symbols-svg/desktopcomputer.svg) |
| `laptopcomputer` | Ноутбук. | ![laptopcomputer](picker-symbols-svg/laptopcomputer.svg) |
| `gamecontroller.fill` | Игровая консоль. | ![gamecontroller.fill](picker-symbols-svg/gamecontroller.fill.svg) |
| `globe.fill` | Веб-маршрут. | ![globe.fill](picker-symbols-svg/globe.fill.svg) |
| `speaker.wave.2.fill` | Запасной символ, когда конкретное имя не получено. | ![speaker.wave.2.fill](picker-symbols-svg/speaker.wave.2.fill.svg) |

Управление через `model`, `at` и `features`, порядок проверок и границы подтверждения описаны в [разборе выбора](SELECTION-AND-COVERAGE.md).

## Символы модельного реестра

Ниже — символы, указанные для моделей в системном реестре iOS 27.2 или у их родительского типа. Для маршрута `at=4` ветвь Mac передаёт `modelID` в разрешение символа одиночного устройства. Файлы ниже — SVG соответствующих имён без подложки. Таблица **не утверждает**, что именно этот вариант всегда показан: разрешение может учитывать варианты символа, состав маршрута и путь фотореалистичного изображения.

| `model` | Имя в реестре → актуальное имя | Системный вариант |
|---|---|---|
| `AudioAccessory5,1` | `homepodmini` → `homepod.mini` | [SVG](picker-symbols-svg/homepod.mini.fill.svg) |
| `Device1,8218` | `beats.pill.fill` | [SVG](picker-symbols-svg/beats.pill.fill.svg) |
| `iPhone1,2` | `iphone.gen1` | [SVG](picker-symbols-svg/iphone.gen1.svg) |
| `iPhone15,2` | `iphone.gen3` | [SVG](picker-symbols-svg/iphone.gen3.svg) |
| `iPad1,1` | `ipad.homebutton` → `ipad.gen1` | [SVG](picker-symbols-svg/ipad.gen1.svg) |
| `iPod2,1` | `ipodtouch` → `ipod.touch` | [SVG](picker-symbols-svg/ipod.touch.svg) |
| `Mac16,10`, `Mac16,11` | `macmini.gen3.fill` | [SVG](picker-symbols-svg/macmini.gen3.fill.svg) |
| `Watch1,1` | `applewatch` | [SVG](picker-symbols-svg/applewatch.svg) |
| `RealityDevice14,1` | `visionpro` → `vision.pro` | [SVG](picker-symbols-svg/vision.pro.svg) |

Исходные SVG без подложки находятся в каталоге `picker-symbols-svg`. Для остальных моделей из каталога прямое соответствие имени пока не установлено: отсутствие строки в таблице не означает отсутствие символа.
