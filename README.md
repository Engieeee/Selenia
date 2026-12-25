# Selenia

Минималистичный десктопный клиент для Windows в стиле **AMOLED + Optical Liquid Glass** на базе **Tauri v2 (Rust + React)** и **Xray-core**.

## Как собрать `Selenia.exe` в облаке (без установки программ на ПК)

1. Создай **приватный** репозиторий на [GitHub](https://github.com/new) — например, `selenia`.
2. Распакуй архив `Selenia.zip` у себя на компьютере.
3. На странице пустого репозитория нажми **uploading an existing file**, перетащи все файлы и папки из распакованного архива (включая `.github`) и нажми **Commit changes**.
   > Если браузер не загрузил скрытую папку `.github`, нажми **Add file → Create new file**, введи путь `.github/workflows/build.yml` и вставь содержимое файла `build.yml` из архива.
4. Перейди во вкладку **Actions** → выбери **Build Selenia** → нажми **Run workflow** (если сборка не запустилась сама).
5. Через 5–8 минут в блоке **Artifacts** появятся два готовых файла:
   - **Selenia-Installer** — установщик `Selenia_1.0.0_x64-setup.exe`
   - **Selenia-Portable** — портативная версия (`Selenia.exe`)
