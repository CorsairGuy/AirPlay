# Маршрутизация, очередь HomePod и стереопары

Срез: iOS 27.2 и HomePod mini audioOS 27.2. **Достоверная информация** в этом документе ограничена указанными связями и наличием интерфейсов. Названия методов сами по себе не определяют формат сетевых сообщений и не доказывают, что вызываются в каждом сценарии.

## Кнопка в карточке воспроизведения

Обработчик `MRUNowPlayingViewController.didSelectRoutingButton:` передаёт управление `presentRoutingControlsFromSourceView:`. У контроллера есть отдельный `createRoutingViewController`; `MRURoutingViewController` получает события выбора строк, изменений доступных и выбранных маршрутов и изменений сессии группы. В нём отдельно хранятся отображаемый endpoint, доступные маршруты, выбранные маршруты, ожидающие выбора маршруты и сгруппированные элементы.

`MRUOutputDeviceRoutingDataSource` содержит endpoint и discovery-сессии, флаги `supportsMultipleSelection`, `supportsQueueHandoff`, `detachesRoutesToGroup`, а также операции `addRouteToGroup:completion:`, `removeRouteFromGroup:completion:`, `addRoutesToGroup:completion:` и `createGroupFromOutputDevices:queue:completion:`. Наличие отдельных pending/optimistic и подтверждённых состояний означает, что интерфейс может обновляться до окончательного результата операции; точные условия требуют дополнительной проверки.

Это не доказывает, что нажатие само запускает аудиопоток: оно открывает управление маршрутами; выбор, изменение топологии и фактический транспорт — отдельные действия. Наличие кнопки и её условия видимости по этим интерфейсам не восстановлены.

### Добавление выбранных маршрутов

В `addRoutesToGroup:completion:` сначала вызывается `outputDevicesForRoutes:`. При положительном результате `_shouldAddPredictedDeviceToOuputDevices:` в список дополнительно включается `predictedDevice`. Затем проверяется `supportsQueueHandoff`: если он включён, выбирается `migrateToOrAddOutputDevices:initiator:withReplyQueue:completion:`. Если выключен, дополнительно проверяется `activeActivityExistsForBundle:` для приложения, показывающего карточку: при положительном результате выбирается та же операция, иначе — `addOutputDevices:initiator:withReplyQueue:completion:`. Обе операции получают `initiator`, очередь ответа и completion.

`createGroupFromOutputDevices:queue:completion:` обращается к `createEndpointWithOutputDeviceUIDs:queue:completion:`. Эти ветви относятся к управлению маршрутизацией; из них нельзя вывести формат передачи аудио, содержимое команды устройству или гарантию сохранения очереди при миграции.

### Поля описания устройства

В `DeviceInfoMessage` установлены номера protobuf-полей: `supportsSharedQueue` **14**, `sharedQueueVersion` **17**, `logicalDeviceCount` **22**, `tightlySyncedGroup` **23**, `groupUID` **26**, `groupName` **27**, повторяемый `groupedDevices` **28**, `isGroupLeader` **29**, `clusterID` **35**, `clusterLeaderID` **36**, `airPlayGroupID` **42** и `configuredClusterSize` **51**. Значения и обязательность этих полей для разных устройств и состояний не установлены.

В отдельном `AVOutputDeviceDescriptor` подтверждены `isGroupable` **9**, `isDeviceGroupable` **19**, `canRelayCommunicationChannel` **20** и `groupContainsGroupLeader` **28**. Номера относятся к разным сообщениям: например, **28** в `DeviceInfoMessage` — список устройств, а **28** в дескрипторе — булево поле. `canRelayCommunicationChannel` не следует автоматически трактовать как возможность ретрансляции аудио.

В текущей реализации проекта `device_info` выставляет `logicalDeviceCount=1`, `supportsSharedQueue=false`; `topology` выставляет `isGroupable=false` и `canRelayCommunicationChannel=false`. Это установленные значения реализации проекта, а не проверенная причина отсутствия кнопки или инструкция изменить флаги без реализации соответствующего поведения.

## Группы и маршрутизация на HomePod

В `mediaremoted` существуют:

- `MRDAVRoutingServer._prepareGroupForPlaybackWithOutputDeviceUIDs:playerPath:timeout:requestIdentifier:intentCreationDate:originatingBundleID:completion:` и `_predictGroupLeaderForOutputDeviceIDs:options:details:`;
- `MRDCreateRemoteHostedEndpointRequest.createRemoteHostedEndpointWithGroupLeaderOutputDeviceUID:withOutputDeviceUIDs:timeout:details:completion:`;
- `MRDAVOutputContextExternalDevice.modifyTopologyWithRequest:withReplyQueue:completion:` и `removeFromParentGroup:queue:completion:`;
- `MRDAVRemoteControlClusterOutputDevice._createStereoPairRepresentationFrom:`.

Эти интерфейсы различают конечную точку, идентификаторы устройств, лидера и изменение топологии. Имена не доказывают формат запроса, алгоритм выбора лидера, способ распределения аудиопакетов или наличие конкретной сетевой команды при нажатии кнопки.

Отдельные `MRDGroupSession` и `MRDGroupSessionManager` содержат лидера, участников, ожидающих участников, методы approve/deny и уведомления начала, окончания, присоединения и выхода. Нельзя считать эту модель тождественной любой AirPlay-группе или постоянной HomePod-стереопаре только по совпадению названий.

## Очередь собственного источника

`MRDNowPlayingPlayerClient` хранит `playbackQueue`, `playbackQueueCapabilities`, подписки и методы обновления очереди и отдельных элементов. `MRDNowPlayingPlaybackQueueServer` содержит `handlePlaybackQueueRequest:fromClient:`, `relayPlaybackQueueRequest:withMessage:toNowPlayingClient:backToXpcClient:completion:` и отдельный запрос обложек. `MRDNowPlayingServer` объявляет обработчики установки очереди и уведомления об изменениях, включая отдельные события состава, обложек и возможностей.

`MRDPlaybackQueue` предоставляет `createPlaybackQueueForRequest:cachingPolicy:playerPath:partiallyCachedItems:capabilities:` и `updatePlaybackQueueWithContentItems:fromRequest:`; обложки хранятся в отдельном `MRDPlaybackQueueArtworkCache`, который умеет находить подходящий размер и очищать записи. Это подтверждает раздельные запросы содержимого и изображений в данной модели; правила наполнения и размера запрашиваемого окна ещё не установлены.

Это показывает модель: плеер и его очередь представлены отдельно от клиентского интерфейса; запросы и уведомления проходят через сервер управления воспроизведением. По наличию методов нельзя заключить, что iPhone всегда владеет очередью или что HomePod всегда получает полный список разом. Форматы сообщений, обработка следующего трека, источники контента и разрешения остаются открытыми.

## Стереопара и временная группа

Apple описывает постоянную пару двух HomePod одной модели в одной комнате: создание через «Дом», назначение левого и правого каналов, их обмен и последующее разъединение. В паре только одна колонка отвечает на Siri, воспроизводит будильники и работает как громкая связь. [Инструкция Apple](https://support.apple.com/guide/homepod/set-up-a-homepod-stereo-pair-apd1ed62a52a/homepod).

Временный выбор нескольких выходов воспроизведения в AirPlay — отдельный пользовательский сценарий; Apple позволяет выбрать несколько колонок для синхронного звука. [Инструкция Apple](https://support.apple.com/en-gb/105068). Точные постоянные идентификаторы стереопары, способ сохранения настроек, выбор ведущего после отказа и сетевые поля создания и удаления пары здесь пока не установлены.

## Что проверять дальше

Сопоставить вызовы обработки выбора маршрута с операциями модификации endpoint и фактическими ответами. Для воспроизведения — сравнить переключение источника, запрос очереди, добавление трека, переход к следующему и восстановление после разрыва. Для стереопары — отдельно сравнить создание, смену L/R, перезагрузку одной колонки, разъединение и повторное создание; фиксировать версии и идентификаторы на обоих устройствах. Данных для полного определения полей и алгоритма пока недостаточно.
