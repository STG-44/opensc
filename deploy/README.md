# Launcher 0.4.6 — 2026-12-27

The [download page](https://shadow-test.zaikinagroup.ru/#downloads)
lists ten distribution files for Windows x64, Linux x64, macOS Intel and
macOS Apple Silicon. Map `site/index.html` to the root, `updates/index.html`
to `/updates/` and `zero-mandate/index.html` to `/downloads/zero-mandate/`.
Keep the existing Still Water screenshot in the latter directory.

[Build 52025513180](https://github.com/STG-44/opensc/actions/runs/52025513180)
produced the artifacts from `f73ef5763f795c6415dd579fc1ae3bd2c1050904`.
Follow the [signing and migration procedure](../docs/LAUNCHER-UPDATES.md).
Preserve the old index and payloads. The three game channels use separate
manifests. A launcher publication must leave them unchanged.

## Zero Mandate Test — 2026-12-31

[Run 52923333734](https://github.com/STG-44/opensc/actions/runs/52923333734)
produced the five native game packages for `0.1.0-zm-test.20261231.1`.
The launcher remains at 0.4.6 on its four platforms. Linux ARM64
players can use the [standalone archive](https://shadow-test.zaikinagroup.ru/downloads/zero-mandate/0.1.0-zm-test.20261231.1/zero-mandate-linux-arm64.tar.gz)
and [SHA-256 file](https://shadow-test.zaikinagroup.ru/downloads/zero-mandate/0.1.0-zm-test.20261231.1/zero-mandate-linux-arm64.tar.gz.sha256.txt).

When updating Test, archive the verified Linux ARM64 package under
`zero-mandate/` with its executable bit set. Keep its versioned download
and checksum together. Check both over HTTPS before changing the links on
all three pages. The promotion script fills the platform and version spans.
Update the direct archive links and the two Test records in
`updates/status.json` separately. Include those files in the rollback copy.

## Platform labels on the download pages

The homepage shows the availability of launcher 0.4.6 separately from game
support. The campaign and updates pages use the same Test platform labels.
Use the current `scripts/publish_engine_channel.py` when promoting a new Test
manifest. For a document root containing `updates/`, it fills the marked
`data-zm` spans from validated entrypoints and version, without client-side
scripts. The same operation restores the previous pointer and pages on
a write failure, preserving intervening edits. After promotion verify the
three pages over HTTPS. When redeploying HTML separately, render the pages
against the live Test release first to avoid restoring outdated labels.

## Historical deployment notes

# Тестовое обновление — 3 ноября 2026

Лаунчер **0.4.1**, движок **0.1.0-test.20261103.1**.
[Тестовый канал](https://shadow-test.zaikinagroup.ru/) обновляет игру отдельно
от лаунчера. В игре — нижняя панель инвентаря по оригиналу, текущие оружие,
патроны и гранаты под портретом, окно навыков и просмотр бойцов. Исправлены
правый зазор сетки, зеркальная задняя надпись GRANITE, сброс режима бега при
взаимодействиях. Добавлены анимация размещения тела и столкновения с геометрией
предметов. Обход препятствий, обмен снаряжением и запасные магазины ещё в разработке.

Проверки перед переключением канала: пять сборок движка, совпадение исходников
и SHA-256 пакетов, установка отдельного кандидата по HTTPS, нативные сценарии
HD/21:9, затем автоматическое обновление профиля лаунчера 0.4.1 и запуск игры.
Подписанный индекс самообновления лаунчера и его установщики сохраняются.
Резервная копия указателей: `/mnt/data/shadow-company/deployments/engine-0.1.0-test.20261103.1/backup`.
Оригинальные данные, настройки и улучшения остаются вне версий движка.
[Инвентарь](../engine/docs/INVENTORY-UI-RU.md),
[движение и столкновения](../engine/docs/MOVEMENT-COLLISION-RU.md).

# Предыдущий выпуск — 27 октября 2026

Лаунчер **0.4.1** и движок **0.1.0-test.20261027.1** опубликованы на
[shadow-test.zaikinagroup.ru](https://shadow-test.zaikinagroup.ru/).
Лаунчер автоматически копирует оригинальные ресурсы из папки игры, MDF/MDS или ISO
в постоянную библиотеку OpenSC. URL манифеста скрыт в интерфейсе; подпись языка —
«Русский / English». Подробнее: [импорт ресурсов](../docs/IMPORTING-RU.md).

[CI лаунчера](https://github.com/STG-44/opensc/actions/runs/40494469513) проверил
четыре платформы, 33 теста Rust, Clippy, форматирование и установщики.
Опубликованы десять установщиков/архивов и подписанное Ed25519 обновление лаунчера.
Для 0.4.0 работает автоматический переход на 0.4.1; с 0.3.0 нужно один раз
установить новый лаунчер вручную. Манифест движка при этом выпуске не менялся.

Раздача: `/mnt/data/shadow-company/public`. Резервная копия указателей перед
0.4.1: `/mnt/data/shadow-company/deployments/launcher-0.4.1/backup`.
Сначала загружены и проверены файлы версий, затем проверен подписанный кандидат
по HTTPS, после чего атомарно заменены страницы и индекс обновления.
Traefik, DNS и контейнер при публикации лаунчера не менялись.

Сервер багрепортов 0.2.0 хранит SQLite вне публичной папки; ежедневное резервное
копирование включено. Исходные файлы оригинальной игры не публикуются.
[Интеграция движка](../docs/ENGINE-INTEGRATION-RU.md).

Ниже сохранены сведения об исходной настройке сервера и предыдущих выпусках.

# Публикация OpenSC на существующем сервере

Страница `site/index.html` предназначена для `https://shadow-test.zaikinagroup.ru/`.
Она работает как статический HTML без Node.js, внешних шрифтов и JavaScript.
Traefik, DNS и сертификат уже настроены; для этой публикации нужен доступ к папке,
которую раздаёт существующий веб-сервер.

Сайт опубликован 16 октября 2026 года. Корневая папка на сервере:
`/mnt/data/shadow-company/public`. С 18 октября её раздаёт Rust/Axum-сервис `opensc_web`,
подключающий папку в `/srv/shadow` только для чтения. Изменение статических файлов
на хосте не требует перезапуска контейнера. Конфигурация сервиса находится в
`/opt/shadow-company/web.yml`, маршрут — в `/opt/traefik/data/dynamic/shadow-company.yml`.
Старый Nginx `shadow_company_files` сохранён для отката; его Compose-файл и конфигурация
не изменены. Подробности защиты, лимитов и сборки — в [server/README.md](../server/README.md).
Резервная копия перед первой публикацией хранится вне публичной папки, в каталоге
`/mnt/data/shadow-company/deployments/opensc-0.1.0-4xgScYP9/backup-before.tar.gz`.
Обновление 0.2.0 опубликовано 17 октября 2026 года; копия состояния 0.1.0 перед
обновлением: `/mnt/data/shadow-company/deployments/opensc-0.2.0-rkmYHv2h/backup-before.tar.gz`.
Перед переходом на Rust сохранены страница и маршрут в
`/mnt/data/shadow-company/deployments/opensc-web-sK38zzqU/backup`.

Образ Rust-сервера: `opensc-web:31a108ca74451ca5`, исходный коммит
`26046f6f99a3cfa070746c2579b995db1436117b`,
версия `0.1.1`, [успешная CI-сборка](https://github.com/STG-44/opensc/actions/runs/39115779194).

Перед обновлением сервера до 0.1.1 сохранена его конфигурация в
`/mnt/data/shadow-company/deployments/opensc-web-56v2Cu69/backup`.
Исправлено применение лимитов к адресам с повторяющимися слешами.

## Файлы раздачи

В каталоге сайта должны находиться:

```text
index.html
downloads/
  opensc-launcher-0.2.0-macos-aarch64.dmg
  opensc-launcher-0.2.0-macos-aarch64.zip
  opensc-launcher-0.2.0-macos-x86_64.dmg
  opensc-launcher-0.2.0-macos-x86_64.zip
  opensc-launcher-0.2.0-windows-x86_64-setup.exe
  opensc-launcher-0.2.0-windows-x86_64.zip
  opensc-launcher-0.2.0-linux-x86_64.AppImage
  opensc-launcher-0.2.0-linux-x86_64.pkg.tar.zst
  opensc-launcher-0.2.0-linux-x86_64.deb
  opensc-launcher-0.2.0-linux-x86_64.tar.gz
  SHA256SUMS.txt
  build-info.json
assets/
  operation-map.jpg
  launcher-preview.png
robots.txt
updates/
  index.html
  manifest-v1.json
```

Лаунчер не содержит движок и игровой набор данных для запуска. Из переданных
ресурсов игры используется декоративная карта для оформления сайта и окна.
При первом размещении `updates/manifest-v1.json` содержал `release: null`. Сейчас в нём опубликован выпуск движка; установщики лаунчера находятся отдельно в `/downloads/`.

Сборки 0.2.0 получены из успешно завершённого
[запуска Build launcher #4](https://github.com/STG-44/opensc/actions/runs/38971704860),
исходный коммит `b9813dadda27117e2ca607ea979d1bde8a1029d1`.
Перед подготовкой раздачи SHA-256 внешних ZIP-артефактов сверены с GitHub.
Каждый артефакт содержит готовые установщики и архивы; публикуются внутренние файлы.
SHA-256 публикуемых файлов и размеры указаны в `downloads/build-info.json`.
Сами двоичные файлы и вычисленные для них метаданные исключены из Git.

## Обновление работающей раздачи

1. Определить корневую папку существующего сайта и сохранить её резервную копию.
   Если сайт работает в контейнере, проверить его bind mount или volume.
2. Загрузить содержимое `downloads/`, сверить SHA-256 на сервере.
   Имена файлов версий сохранять неизменными. Другие файлы раздачи не удалять.
3. Если манифеста ещё нет, положить `updates/manifest-v1.json` из этого каталога.
   Уже опубликованный манифест движка не заменять пустым.
4. Загрузить HTML во временное имя рядом с действующим `index.html`, затем
   переименовать его в `index.html`. Так кнопки станут видны после загрузки архивов.
5. Проверить главную страницу по HTTPS, все десять загрузок, контрольные суммы
   скачанных файлов и JSON манифеста. Убедиться, что HTTP перенаправляет на HTTPS.

Для обновления нужно получить успешные CI-артефакты и подготовить
`SHA256SUMS.txt` и `build-info.json` с исходным коммитом и результатами проверок.
Карты, снимок окна и загрузки публикуются до атомарной замены главной страницы.
Старые файлы 0.1.0 сохраняются. В архиве раздачи нет конфигурации Traefik или ключей доступа.
Не распаковывать архив поверх неизвестной корневой папки без проверки её назначения.

## Подпись приложений

macOS-приложение имеет ad-hoc подпись без Developer ID и нотариализации Apple;
Windows-приложение не подписано. Это обозначено на странице как тестовый выпуск.
Для 0.2.0 прошли проверки DMG на обоих типах Mac, тихой установки и удаления Setup.exe,
запуска AppImage, распаковки DEB и установки/удаления Arch-пакета через pacman в контейнере Arch Linux.
Linux-сборки требуют glibc 2.39 или новее. Формат `.pkg.tar.zst` предназначен
для CachyOS и Arch Linux; DEB — для современных Debian/Ubuntu.
