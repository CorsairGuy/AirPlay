# Иконки AirPlay: модели, поля и группы

Единый список включает модели из прежнего каталога и системные значки маршрутов и групп iOS 27.2. Значения ниже обозначают **обоснованную классификацию или кандидат для проверки**, а не гарантированное изображение на любом отправителе. `model` и `at` влияют на тип маршрута; окончательный результат зависит также от особенностей устройства, разрешения модели и состава группы.

Значки показаны как векторные символы из ресурсов iOS 27.2 в одинаковом поле 28 × 28 пикселей. Это вариант вектора regular; пикер может применять иной размер, вес или фотореалистичное изображение. Фотоподобные изображения и символы могут различаться в пикере. На сравнении `macstudio.fill` отличается от `macmini.gen3.fill`; второй соответствует форме с двумя отверстиями справа.

Статусы: **код** — ветвь выбора установлена; **iOS-реестр** — имя символа связано с моделью в реестре iOS; **macOS-реестр** — кандидат из реестра macOS, не подтверждённый на iOS; **открыто** — нужное сочетание полей или символ не установлены. Знак `—` означает неизвестное значение, а не инструкцию убрать поле.

| Системное изображение и символ | `model` | `at` | Условия и достоверность |
|---|---|---:|---|
| <img src="picker-symbols-svg/tv.svg" alt="tv" width="28" height="28"> `tv` | `—` | 1 | **Код:** классификация по `at`; конкретная модель стороннего устройства не установлена. Более ранние проверки могут изменить результат. |
| <img src="picker-symbols-svg/tv.and.mediabox.svg" alt="tv.and.mediabox" width="28" height="28"> `tv.and.mediabox` | `—` | 2 | **Код:** классификация по `at`; конкретная модель стороннего устройства не установлена. Более ранние проверки могут изменить результат. |
| <img src="picker-symbols-svg/mediastick.svg" alt="mediastick" width="28" height="28"> `mediastick` | `—` | 3 | **Код:** классификация по `at`; конкретная модель стороннего устройства не установлена. Более ранние проверки могут изменить результат. |
| <img src="picker-symbols-svg/appletv.fill.svg" alt="appletv.fill" width="28" height="28"> `appletv.fill` | `AppleTV3,2` | нет | **Код + кандидат:** `model` с префиксом `AppleTV`, без распознанного `at` → класс Apple TV; символ для конкретного маршрута не подтверждён. |
| <img src="picker-symbols-svg/homepod.fill.svg" alt="homepod.fill" width="28" height="28"> `homepod.fill` | `AudioAccessory1,1` | нет | **Код + кандидат:** без распознанного `at` префикс даёт класс HomePod; точный вариант зависит от модели и ресурса. |
| <img src="picker-symbols-svg/homepod.mini.fill.svg" alt="homepodmini.fill" width="28" height="28"> `homepodmini.fill` | `AudioAccessory5,1` | нет | **Код + кандидат:** без распознанного `at` префикс даёт класс HomePod; точный вариант зависит от модели и ресурса. |
| <img src="picker-symbols-svg/beats.pill.fill.svg" alt="beats.pill.fill" width="28" height="28"> `beats.pill.fill` | `Device1,8218` | — | **iOS-реестр / открыто:** символ модели известен, корректные сетевые поля и условия появления не установлены. |
| <img src="picker-symbols-svg/airpods.svg" alt="airpods" width="28" height="28"> `airpods` | `AirPods1,1` | — | **macOS-реестр / открыто:** кандидат символа известен, корректные сетевые поля и результат на iOS не установлены. |
| <img src="picker-symbols-svg/airpods.pro.gen1.svg" alt="airpods.pro.gen1" width="28" height="28"> `airpods.pro.gen1` | `AirPodsPro1,1` | — | **macOS-реестр / открыто:** кандидат символа известен, корректные сетевые поля и результат на iOS не установлены. |
| <img src="picker-symbols-svg/airpods.max.svg" alt="airpodsmax" width="28" height="28"> `airpodsmax` | `AirPodsMax1,1` | — | **macOS-реестр / открыто:** кандидат символа известен, корректные сетевые поля и результат на iOS не установлены. |
| <img src="picker-symbols-svg/beats.fitpro.svg" alt="beats.fit.pro" width="28" height="28"> `beats.fit.pro` | `BeatsFitPro1,1` | — | **macOS-реестр / открыто:** кандидат символа известен, корректные сетевые поля и результат на iOS не установлены. |
| <img src="picker-symbols-svg/beats.headphones.svg" alt="beats.headphones" width="28" height="28"> `beats.headphones` | `BeatsSolo3,1` | — | **macOS-реестр / открыто:** кандидат символа известен, корректные сетевые поля и результат на iOS не установлены. |
| <img src="picker-symbols-svg/beats.studiobuds.svg" alt="beats.studiobuds" width="28" height="28"> `beats.studiobuds` | `BeatsStudioBuds1,1` | — | **macOS-реестр / открыто:** кандидат символа известен, корректные сетевые поля и результат на iOS не установлены. |
| <img src="picker-symbols-svg/beats.earphones.svg" alt="beats.earphones" width="28" height="28"> `beats.earphones` | `BeatsX1,1` | — | **macOS-реестр / открыто:** кандидат символа известен, корректные сетевые поля и результат на iOS не установлены. |
| <img src="picker-symbols-svg/beats.powerbeats3.svg" alt="beats.powerbeats3" width="28" height="28"> `beats.powerbeats3` | `PowerBeats3,1` | — | **macOS-реестр / открыто:** кандидат символа известен, корректные сетевые поля и результат на iOS не установлены. |
| <img src="picker-symbols-svg/beats.powerbeats.svg" alt="beats.powerbeats" width="28" height="28"> `beats.powerbeats` | `PowerBeats4,1` | — | **macOS-реестр / открыто:** кандидат символа известен, корректные сетевые поля и результат на iOS не установлены. |
| <img src="picker-symbols-svg/iphone.gen1.svg" alt="iphone.gen1" width="28" height="28"> `iphone.gen1` | `iPhone1,2` | 5 | **iOS-реестр:** для класса iOS подходит `at=5`; соответствие конкретного варианта пикеру нужно проверить. |
| <img src="picker-symbols-svg/iphone.gen2.svg" alt="iphone.gen2" width="28" height="28"> `iphone.gen2` | `iPhone10,6` | 5 | **macOS-реестр / кандидат:** `at=5` задаёт класс iOS; символ конкретной модели на iOS не подтверждён. |
| <img src="picker-symbols-svg/iphone.gen3.svg" alt="iphone.gen3" width="28" height="28"> `iphone.gen3` | `iPhone15,2` | 5 | **iOS-реестр:** для класса iOS подходит `at=5`; соответствие конкретного варианта пикеру нужно проверить. |
| <img src="picker-symbols-svg/ipad.gen1.svg" alt="ipad.homebutton" width="28" height="28"> `ipad.homebutton` | `iPad1,1` | 5 | **iOS-реестр:** для класса iOS подходит `at=5`; соответствие конкретного варианта пикеру нужно проверить. |
| <img src="picker-symbols-svg/ipad.gen2.svg" alt="ipad.gen2" width="28" height="28"> `ipad.gen2` | `iPad13,1` | 5 | **Визуальный кандидат:** соответствует изображению UI-15 в прежнем списке; выбор по модели на iOS не подтверждён. |
| <img src="picker-symbols-svg/ipod.touch.svg" alt="ipodtouch" width="28" height="28"> `ipodtouch` | `iPod2,1` | 5 | **iOS-реестр:** для класса iOS подходит `at=5`; соответствие конкретного варианта пикеру нужно проверить. |
| <img src="picker-symbols-svg/macbook.gen2.svg" alt="macbook.gen2" width="28" height="28"> `macbook.gen2` | `MacBookPro18,3` | 4 | **macOS-реестр / кандидат:** `at=4` задаёт класс Mac; символ конкретной модели на iOS не подтверждён. |
| <img src="picker-symbols-svg/macbook.gen1.svg" alt="macbook.gen1" width="28" height="28"> `macbook.gen1` | `MacBook10,1` | 4 | **Визуальный кандидат:** соответствует изображению UI-24; выбор по модели не подтверждён. |
| <img src="picker-symbols-svg/desktopcomputer.svg" alt="desktopcomputer" width="28" height="28"> `desktopcomputer` | `iMacPro1,1` | 4 | **macOS-реестр / кандидат:** `at=4` задаёт класс Mac; символ конкретной модели на iOS не подтверждён; системный общий вариант для категории настольного компьютера. |
| <img src="picker-symbols-svg/macstudio.fill.svg" alt="macstudio.fill" width="28" height="28"> `macstudio.fill` | `Mac13,1` | 4 | **macOS-реестр / кандидат:** `at=4` задаёт класс Mac; символ конкретной модели на iOS не подтверждён. |
| <img src="picker-symbols-svg/macmini.gen2.fill.svg" alt="macmini.gen2.fill" width="28" height="28"> `macmini.gen2.fill` | `Mac14,3` | 4 | **открыто:** `at=4` задаёт класс Mac, но это визуальный кандидат, точное соответствие модели не подтверждено. |
| <img src="picker-symbols-svg/macmini.gen3.fill.svg" alt="macmini.gen3.fill" width="28" height="28"> `macmini.gen3.fill` | `Mac16,10`, `Mac16,11` | 4 | **iOS-реестр:** `at=4` задаёт класс Mac; конкретный вариант зависит от разрешения модели. |
| <img src="picker-symbols-svg/macpro.gen2.svg" alt="macpro.gen2" width="28" height="28"> `macpro.gen2` | `MacPro6,1` | 4 | **macOS-реестр / кандидат:** `at=4` задаёт класс Mac; символ конкретной модели на iOS не подтверждён. |
| <img src="picker-symbols-svg/macpro.gen3.svg" alt="macpro.gen3" width="28" height="28"> `macpro.gen3`<br><img src="picker-symbols-svg/macpro.gen3.server.svg" alt="macpro.gen3.server" width="28" height="28"> `macpro.gen3.server` | `MacPro7,1` | 4 | **macOS-реестр / кандидат:** `at=4` задаёт класс Mac; символ конкретной модели на iOS не подтверждён. |
| <img src="picker-symbols-svg/macpro.gen1.svg" alt="macpro.gen1" width="28" height="28"> `macpro.gen1` | `ADP2,1` | 4 | **macOS-реестр / кандидат:** `at=4` задаёт класс Mac; символ конкретной модели на iOS не подтверждён. |
| <img src="picker-symbols-svg/airport.express.svg" alt="airport.express" width="28" height="28"> `airport.express` | `AirPort4,102` | — | **macOS-реестр / открыто:** кандидат символа известен, корректные сетевые поля и результат на iOS не установлены. |
| <img src="picker-symbols-svg/airport.extreme.svg" alt="airport.extreme" width="28" height="28"> `airport.extreme` | `AirPort10,115` | — | **Визуальный кандидат:** соответствует изображению UI-28; выбор по модели и сетевые поля не подтверждены. |
| <img src="picker-symbols-svg/applewatch.svg" alt="applewatch" width="28" height="28"> `applewatch` | `Watch1,1` | — | **iOS-реестр / открыто:** имя символа известно, подходящий сетевой тип и условия появления в пикере не установлены. |
| <img src="picker-symbols-svg/vision.pro.svg" alt="visionpro" width="28" height="28"> `visionpro` | `RealityDevice14,1` | 6 | **iOS-реестр:** `at=6` задаёт класс visionOS; конкретный вариант зависит от разрешения модели. |
| <img src="picker-symbols-svg/hifispeaker.2.svg" alt="hifispeaker.2" width="28" height="28"> `hifispeaker.2` | — | — | **Код:** Обнаружена группа колонок (`speakerGroupCount > 0`). Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/tv.and.hifispeaker.fill.svg" alt="tv.and.hifispeaker.fill" width="28" height="28"> `tv.and.hifispeaker.fill` | — | — | **Код:** Телевизор с колонкой (`tvAndSpeakerCount > 0`). Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/hifispeaker.and.appletv.fill.svg" alt="hifispeaker.and.appletv.fill" width="28" height="28"> `hifispeaker.and.appletv.fill` | — | — | **Код:** Apple TV и Hi-Fi колонка. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/hifispeaker.and.homepod.fill.svg" alt="hifispeaker.and.homepod.fill" width="28" height="28"> `hifispeaker.and.homepod.fill` | — | — | **Код:** HomePod и Hi-Fi колонка. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/hifispeaker.and.homepod.mini.fill.svg" alt="hifispeaker.and.homepodmini.fill" width="28" height="28"> `hifispeaker.and.homepodmini.fill` | — | — | **Код:** HomePod mini и Hi-Fi колонка. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/hifispeaker.2.fill.svg" alt="hifispeaker.2.fill" width="28" height="28"> `hifispeaker.2.fill` | — | — | **Код:** Две или более Hi-Fi колонок. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/hifispeaker.fill.svg" alt="hifispeaker.fill" width="28" height="28"> `hifispeaker.fill` | — | — | **Код:** Одна или более Hi-Fi колонок. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/macbook.svg" alt="macbook" width="28" height="28"> `macbook` | — | 4 | **Код:** Mac без разрешённого индивидуального символа. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/person.2.fill.svg" alt="person.2.fill" width="28" height="28"> `person.2.fill` | — | — | **Код:** Более одной пары наушников. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/headphones.svg" alt="headphones" width="28" height="28"> `headphones` | — | — | **Код:** Наушники. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/speaker.bluetooth.fill.svg" alt="speaker.bluetooth.fill" width="28" height="28"> `speaker.bluetooth.fill` | — | — | **Код:** Bluetooth-колонка. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/carplay.svg" alt="carplay" width="28" height="28"> `carplay` | — | — | **Код:** CarPlay. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/car.fill.svg" alt="car.fill" width="28" height="28"> `car.fill` | — | — | **Код:** Автомобиль. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/beats.logo.svg" alt="beatslogo" width="28" height="28"> `beatslogo` | — | — | **Код:** Устаревший тип Beats; актуальное имя ресурса `beats.logo`. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/vision.pro.fill.svg" alt="vision.pro.fill" width="28" height="28"> `vision.pro.fill` | — | 6 | **Код:** Vision без разрешённого индивидуального символа. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/display.svg" alt="display" width="28" height="28"> `display` | — | — | **Код:** Дисплей. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/hearingdevice.ear.svg" alt="hearingdevice.ear" width="28" height="28"> `hearingdevice.ear` | — | — | **Код:** Слуховой аппарат. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/earpods.svg" alt="earpods" width="28" height="28"> `earpods` | — | — | **Код:** EarPods. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/smartphone.svg" alt="smartphone" width="28" height="28"> `smartphone` | — | — | **Код:** Телефон. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/ipad.svg" alt="ipad" width="28" height="28"> `ipad` | — | — | **Код:** Планшет. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/watchface.applewatch.case.svg" alt="watchface.applewatch.case" width="28" height="28"> `watchface.applewatch.case` | — | — | **Код:** Носимое устройство. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/laptopcomputer.svg" alt="laptopcomputer" width="28" height="28"> `laptopcomputer` | — | — | **Код:** Ноутбук. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/gamecontroller.fill.svg" alt="gamecontroller.fill" width="28" height="28"> `gamecontroller.fill` | — | — | **Код:** Игровая консоль. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/globe.fill.svg" alt="globe.fill" width="28" height="28"> `globe.fill` | — | — | **Код:** Веб-маршрут. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |
| <img src="picker-symbols-svg/speaker.wave.2.fill.svg" alt="speaker.wave.2.fill" width="28" height="28"> `speaker.wave.2.fill` | — | — | **Код:** Запасной символ, когда конкретное имя не получено. Для групп важен состав маршрута; конкретные значения полей определены не для всех случаев. |

## Дополнительные значки пар и сочетаний

Ниже — векторные ресурсы iOS 27.2. Имена описывают изображение; само наличие ресурса не доказывает, что оно используется для конкретной стереопары или каждого маршрута. Код содержит отдельные представления стереопар HomePod и ветви вариантов HomePod/Apple TV, но окончательное соответствие каждого имени условиям пикера требует проверки на устройстве. Строка с разными HomePod показывает сочетание устройств и не утверждает, что они образуют совместимую стереопару.

| Изображение | Состав / статус |
|---|---|
| <img src="picker-symbols-svg/homepod.2.fill.svg" alt="homepod.2.fill" width="28" height="28"> `homepod.2.fill`<br><img src="picker-symbols-svg/homepod.2.svg" alt="homepod.2" width="28" height="28"> `homepod.2` | Два HomePod — кандидат для стереопары или группы. |
| <img src="picker-symbols-svg/homepod.mini.2.fill.svg" alt="homepod.mini.2.fill" width="28" height="28"> `homepod.mini.2.fill`<br><img src="picker-symbols-svg/homepod.mini.2.svg" alt="homepod.mini.2" width="28" height="28"> `homepod.mini.2` | Два HomePod mini — кандидат для стереопары или группы. |
| <img src="picker-symbols-svg/homepod.and.appletv.fill.svg" alt="homepod.and.appletv.fill" width="28" height="28"> `homepod.and.appletv.fill`<br><img src="picker-symbols-svg/homepod.and.appletv.svg" alt="homepod.and.appletv" width="28" height="28"> `homepod.and.appletv` | HomePod и Apple TV — кандидат для ветви сочетания. |
| <img src="picker-symbols-svg/homepod.mini.and.appletv.fill.svg" alt="homepod.mini.and.appletv.fill" width="28" height="28"> `homepod.mini.and.appletv.fill`<br><img src="picker-symbols-svg/homepod.mini.and.appletv.svg" alt="homepod.mini.and.appletv" width="28" height="28"> `homepod.mini.and.appletv` | HomePod mini и Apple TV — кандидат для ветви сочетания. |
| <img src="picker-symbols-svg/homepod.and.homepod.mini.fill.svg" alt="homepod.and.homepod.mini.fill" width="28" height="28"> `homepod.and.homepod.mini.fill`<br><img src="picker-symbols-svg/homepod.and.homepod.mini.svg" alt="homepod.and.homepod.mini" width="28" height="28"> `homepod.and.homepod.mini` | HomePod и HomePod mini — изображение сочетания. |
| <img src="picker-symbols-svg/airport.extreme.tower.svg" alt="airport.extreme.tower" width="28" height="28"> `airport.extreme.tower` | AirPort Extreme в корпусе tower — отдельный системный символ; модель и условия появления не установлены. |

## Сверка с исходной картинкой

Все обозначения UI-1–UI-36 и два Mac mini из [исходного списка](LEGACY-OBSERVATIONS.md) сопоставлены ниже с текущими изображениями. Для UI-15, UI-24 и UI-28 это визуальные кандидаты. Исторические сочетания `model` и `at` в исходном списке не следует воспринимать как проверенные настройки пикера; в частности UI-7 и UI-8 показывают типовые изображения телефона и Vision, а не подтверждённые значки телевизора LG.

| Исходная запись | Изображение в этом каталоге |
|---|---|
| UI-1 | <img src="picker-symbols-svg/tv.svg" alt="tv" width="28" height="28"> `tv` |
| UI-2 | <img src="picker-symbols-svg/tv.and.mediabox.svg" alt="tv.and.mediabox" width="28" height="28"> `tv.and.mediabox` |
| UI-3 | <img src="picker-symbols-svg/mediastick.svg" alt="mediastick" width="28" height="28"> `mediastick` |
| UI-4 | <img src="picker-symbols-svg/homepod.fill.svg" alt="homepod.fill" width="28" height="28"> `homepod.fill` |
| UI-5 | <img src="picker-symbols-svg/homepod.mini.fill.svg" alt="homepod.mini.fill" width="28" height="28"> `homepod.mini.fill` |
| UI-6 | <img src="picker-symbols-svg/macbook.gen2.svg" alt="macbook.gen2" width="28" height="28"> `macbook.gen2` |
| UI-7 | <img src="picker-symbols-svg/smartphone.svg" alt="smartphone" width="28" height="28"> `smartphone` |
| UI-8 | <img src="picker-symbols-svg/vision.pro.fill.svg" alt="vision.pro.fill" width="28" height="28"> `vision.pro.fill` |
| UI-9 | <img src="picker-symbols-svg/airpods.svg" alt="airpods" width="28" height="28"> `airpods` |
| UI-10 | <img src="picker-symbols-svg/airpods.pro.gen1.svg" alt="airpods.pro.gen1" width="28" height="28"> `airpods.pro.gen1` |
| UI-11 | <img src="picker-symbols-svg/airpods.max.svg" alt="airpods.max" width="28" height="28"> `airpods.max` |
| UI-12 | <img src="picker-symbols-svg/appletv.fill.svg" alt="appletv.fill" width="28" height="28"> `appletv.fill` |
| UI-13 | <img src="picker-symbols-svg/applewatch.svg" alt="applewatch" width="28" height="28"> `applewatch` |
| UI-14 | <img src="picker-symbols-svg/ipad.gen1.svg" alt="ipad.gen1" width="28" height="28"> `ipad.gen1` |
| UI-15 | <img src="picker-symbols-svg/ipad.gen2.svg" alt="ipad.gen2" width="28" height="28"> `ipad.gen2` — визуальный кандидат |
| UI-16 | <img src="picker-symbols-svg/iphone.gen1.svg" alt="iphone.gen1" width="28" height="28"> `iphone.gen1` |
| UI-17 | <img src="picker-symbols-svg/iphone.gen2.svg" alt="iphone.gen2" width="28" height="28"> `iphone.gen2` |
| UI-18 | <img src="picker-symbols-svg/ipod.touch.svg" alt="ipod.touch" width="28" height="28"> `ipod.touch` |
| UI-19 | <img src="picker-symbols-svg/desktopcomputer.svg" alt="desktopcomputer" width="28" height="28"> `desktopcomputer` |
| UI-20 | <img src="picker-symbols-svg/macstudio.fill.svg" alt="macstudio.fill" width="28" height="28"> `macstudio.fill` |
| UI-21 | <img src="picker-symbols-svg/macmini.gen2.fill.svg" alt="macmini.gen2.fill" width="28" height="28"> `macmini.gen2.fill` |
| UI-22 | <img src="picker-symbols-svg/macpro.gen2.svg" alt="macpro.gen2" width="28" height="28"> `macpro.gen2` |
| UI-23 | <img src="picker-symbols-svg/macpro.gen3.svg" alt="macpro.gen3" width="28" height="28"> `macpro.gen3` |
| UI-24 | <img src="picker-symbols-svg/macbook.gen1.svg" alt="macbook.gen1" width="28" height="28"> `macbook.gen1` — визуальный кандидат |
| UI-25 | <img src="picker-symbols-svg/iphone.gen3.svg" alt="iphone.gen3" width="28" height="28"> `iphone.gen3` |
| UI-26 | <img src="picker-symbols-svg/macpro.gen1.svg" alt="macpro.gen1" width="28" height="28"> `macpro.gen1` |
| UI-27 | <img src="picker-symbols-svg/airport.express.svg" alt="airport.express" width="28" height="28"> `airport.express` |
| UI-28 | <img src="picker-symbols-svg/airport.extreme.svg" alt="airport.extreme" width="28" height="28"> `airport.extreme` — визуальный кандидат |
| UI-29 | <img src="picker-symbols-svg/beats.fitpro.svg" alt="beats.fitpro" width="28" height="28"> `beats.fitpro` |
| UI-30 | <img src="picker-symbols-svg/beats.headphones.svg" alt="beats.headphones" width="28" height="28"> `beats.headphones` |
| UI-31 | <img src="picker-symbols-svg/beats.pill.fill.svg" alt="beats.pill.fill" width="28" height="28"> `beats.pill.fill` |
| UI-32 | <img src="picker-symbols-svg/vision.pro.svg" alt="vision.pro" width="28" height="28"> `vision.pro` |
| UI-33 | <img src="picker-symbols-svg/beats.studiobuds.svg" alt="beats.studiobuds" width="28" height="28"> `beats.studiobuds` |
| UI-34 | <img src="picker-symbols-svg/beats.earphones.svg" alt="beats.earphones" width="28" height="28"> `beats.earphones` |
| UI-35 | <img src="picker-symbols-svg/beats.powerbeats3.svg" alt="beats.powerbeats3" width="28" height="28"> `beats.powerbeats3` |
| UI-36 | <img src="picker-symbols-svg/beats.powerbeats.svg" alt="beats.powerbeats" width="28" height="28"> `beats.powerbeats` |
| Mac-mini-M4 | <img src="picker-symbols-svg/macmini.gen3.fill.svg" alt="macmini.gen3.fill" width="28" height="28"> `macmini.gen3.fill` |
| Mac-mini-M4-Pro | <img src="picker-symbols-svg/macmini.gen3.fill.svg" alt="macmini.gen3.fill" width="28" height="28"> `macmini.gen3.fill` |

Без распознанного `at` классификация проверяет префиксы `AppleTV`, `AudioAccessory`, `HomeAccessory`, затем биты `features` 26, 51 и 49. Приоритеты и исключения, в том числе графические варианты HomePod, приведены в [разборе выбора](SELECTION-AND-COVERAGE.md).

В двух старых строках модель телевизора LG сочеталась с `at=5` и `at=6`. Эти значения классифицируют маршрут как iOS и visionOS соответственно, поэтому строки не используются как рекомендации для телевизора. Для телевизионной ветви используйте `at=1`; конкретная модель LG и остальные необходимые поля требуют проверки.
