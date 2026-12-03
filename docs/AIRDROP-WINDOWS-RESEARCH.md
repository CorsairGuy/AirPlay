# AirDrop и совместимость с Windows

## Что подтверждено

Google описывает двусторонний прямой обмен Quick Share с AirDrop на поддерживаемых устройствах; iPhone использует штатный интерфейс AirDrop. Для приёма на iPhone требуется режим «Для всех на 10 минут» и подтверждение получателя. Доступность зависит от модели и версии ПО. Это совместимая реализация, а не доказанный отдельный обходной протокол без AWDL. [Google](https://blog.google/security/android-quick-share-support-for-airdrop-security/), [инструкция Google](https://support.google.com/pixelphone/answer/9286773).

В `sharingd` обнаружены отдельные классы `SDAirDropAWDLSingleBandManager`, `SDAirDropBLEBroadcaster`, `SDAirDropBLEController`, `SDAirDropBonjourBrowser` и `SDAirDropBonjourServer`. Это указывает на отдельные компоненты AWDL, BLE и Bonjour, но сами имена не устанавливают последовательность сообщений, формат кадров или путь Google. Запрос и ответ согласия представлены `AskRequest` и `AskResponse`; формат и порядок проверяются отдельно.

## Статический разбор `sharingd` iOS 27.2 (24B119)

Метаданные Objective-C дают следующие точки входа. Это объявления методов и полей, а не подтверждённая трасса вызовов:

| Участок | Обнаруженные методы и поля | Что ещё проверить |
|---|---|---|
| Отправитель | `SDAirDropClient.requireAWDL`, `connectionOverP2P:`, `releasePeerToPeerIfPossible:`, `logInterfaceUsedForSending:` | Условия выбора интерфейса и связь с режимом видимости. Само наличие метода `requireAWDL` не доказывает, что AWDL обязателен во всех сценариях. |
| Подготовка запросов | `discoverBodyDataInFormat:`, `askBodyDataInFormat:`, `sendRequest:`, `parseDiscoverResponse:`, `parseAskResponse:` | Состав plist и порядок запросов. Имена методов не устанавливают URL, HTTP-коды и формат полей. |
| Приёмник | `SDAirDropConnection` содержит `_discoverRequest`, `_askRequest`, `_uploadRequest`, `_userAccepted`, `_senderTrusted`, `_contactsOnly`; есть `parseDiscoverRequest`, `handleDiscoverRequest`, `parseAskRequest`, `allowAskRequestFromPerson:`, `handleAskRequest`, `startReceivingFile:error:` | Условия доверия, согласия и допуска загрузки необходимо установить по управляющим переходам и захвату обмена. |
| Сжатие | `SDAirDropCompressor` содержит `executeReadWithAdaptiveCompression`, `executeWriteWithAdaptiveCompression`, `sendOutgoingChunk:length:compressed:` | Нельзя по именам восстановить формат блоков или считать, что сжатие обязательно. |

В строках отправителя отдельно встречаются сообщения `identity not available ... no Apple ID certificate` и `intermediate certificate not available ... no Apple ID certificate`. Они указывают на существование обрабатываемых случаев отсутствия этих сертификатов; по строкам нельзя заключить, какой режим допускает передачу или что проверка доверия отключена. Рядом есть сообщение `receiver is not trusted`, а у приёмника — сообщения о проверке цепочки сертификатов.

В том же бинарнике встречаются `AIRDROP_USING_AWDL`, `AIRDROP_USING_LOCAL_WIFI`, `AIRDROP_USING_WIFI`, `AIRDROP_USING_CELLULAR` и проводные варианты. Их назначение и условия не восстановлены: наличие таких строк само по себе **не доказывает**, что обычный iPhone позволяет стороннему Windows-приёмнику работать через общую точку доступа.

Строки Google `mosey`, `wondertap` и `Quick Share` в проверенном `sharingd` не обнаружены. Это не опровергает совместимость: реализация Google может говорить на протоколе AirDrop без специальной ветви для Android в коде Apple. Определить её конкретный транспорт по Apple-бинарнику пока не удалось.

## Кандидаты для исследования

- [mosey-extended](https://github.com/thelok1s/mosey-extended) описывает Android-службу `mosey_server`, интерфейс `wonder` и зависимость от возможностей драйвера. Это стороннее исследование; указанные там команды и сведения о радиоканале ещё не проверены на имеющемся бинарнике.
- [winawdl](https://github.com/raph559/winawdl) сообщает о двустороннем AirDrop с iPhone на Windows и конкретном Realtek RTL8852CE. Это заявление автора исследовательского проекта, не собственный результат и не гарантия работы с другими адаптерами.
- [Windfall](https://github.com/UvejsGj/Windfall) разделяет прикладной протокол Windows и мост к Linux/OWL; автор отдельно отмечает, что мост поверх AWDL не проверен с iPhone.

## План для приложения

1. Сверить команды и форматы Android-реализации с самостоятельно полученными `mosey_server`, его зависимостями и сопутствующим расширением Quick Share. Сейчас этих файлов в наборе нет; вывод о механизме из Apple-бинарников делать нельзя.
2. Отделить обнаружение BLE, радиоканал AWDL и IPv6/Bonjour от HTTPS, `/Ask`, `/Upload` и представления файлов; проверить каждый этап в обе стороны на iPhone и записать версии устройств.
3. Сравнить нативный драйверный путь Windows с мостом через Linux и совместимый адаптер. Проверить отправку, приём, отмену, большие файлы и поведение подключения к обычной Wi‑Fi сети. Не предполагать, что Wi‑Fi Direct или простой доступ к сети заменяет AWDL.
4. Сохранить подтверждение получателя и ограничить время видимости; режим контактов, доверие к сертификатам и совместимость с последними версиями iOS остаются отдельными задачами.

Предварительно перспективнее собственный модуль AirDrop с переносимым протоколом и сменными радиобэкендами; подход Google полезен для проверки совместимости и требований к радио. Без анализа его бинарников и проверки оборудования выбор окончательной реализации преждевременен.
