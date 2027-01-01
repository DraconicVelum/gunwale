# Gunwale 1.0-b9.1 — Keel (Open Sea)

**Gunwale 1.0-b9.1** is a small fix for 1.0-b9: the chosen icon style now shows on the Windows taskbar, and Linux says which package is missing when videos can’t play. No new features.

> **Channel:** **Open Sea** (`Pre-release`) · **Codename:** **Keel** · **Technical SemVer:** `1.0.0-beta.9.1`. Feedback and bug reports are very welcome in [Issues](https://github.com/Hansolox80/gunwale/issues).

---

## Highlights

- **Icon style on Windows:** the shortcuts now follow the style you choose, so the taskbar (pinned too), the Start menu and the desktop show it. 1.0-b9 changed them only with a separate button.
- **Two limits:** the Microsoft Store copy keeps the Store icon, and on Windows 11 an open window that isn’t pinned changes only after you reopen the browser. Settings says both.
- **YouTube on Linux:** without the codec package videos don’t play. The browser now names the package (`gstreamer1.0-libav` on Debian and Ubuntu; the `.deb` installs it) instead of failing without a word.

---

## Downloads

### Windows (x64)
> **Requirement:** Windows 10 or 11 with the Microsoft Edge WebView2 Runtime (preinstalled on Windows 11).

| File | Description |
|------|-------------|
| `gunwale-v1.0.0-beta.9.1-windows-x64-setup.exe` | **Installer (recommended)** — per-user by default (no admin required), optional Default Browser registration. |
| `gunwale-v1.0.0-beta.9.1-windows-x64-portable.zip` | Portable archive — extract anywhere and run `gunwale.exe`. |
| `gunwale-v1.0.0-beta.9.1-windows-x64.exe` | Standalone release executable. |

### Linux (x86_64)
> **Requirement:** WebKitGTK 4.1 and OpenSSL 3. The `.deb` installs them; for the other files, [one command for your system](https://github.com/Hansolox80/gunwale#what-linux-needs) does.

| File | Description |
|------|-------------|
| `gunwale_1.0.0-beta.9.1_amd64.deb` | Debian / Ubuntu package (`sudo apt install ./gunwale_1.0.0-beta.9.1_amd64.deb`). |
| `Gunwale-v1.0.0-beta.9.1-linux-x86_64.AppImage` | Portable AppImage (`chmod +x` and run). |
| `gunwale-v1.0.0-beta.9.1-linux-x86_64.tar.gz` | Tarball with binary, `.desktop` entry, icons, and docs. |
| `gunwale-v1.0.0-beta.9.1-linux-x86_64` | Standalone release binary. |

### Linux (ARM64)
> **Requirement:** the same as above, on Ubuntu 24.04, Debian 13 or a system as new as those.

| File | Description |
|------|-------------|
| `gunwale_1.0.0-beta.9.1_arm64.deb` | Debian / Ubuntu package. |
| `Gunwale-v1.0.0-beta.9.1-linux-aarch64.AppImage` | Portable AppImage (`chmod +x` and run). |
| `gunwale-v1.0.0-beta.9.1-linux-aarch64.tar.gz` | Tarball with binary, `.desktop` entry, icons, and docs. |
| `gunwale-v1.0.0-beta.9.1-linux-aarch64` | Standalone release binary. |

### macOS
> **Requirement:** macOS 11 or newer.

| File | Architecture | Description |
|------|--------------|-------------|
| `Gunwale-v1.0.0-beta.9.1-macos-arm64.dmg` | Apple Silicon | Disk image installer. |
| `Gunwale-v1.0.0-beta.9.1-macos-arm64.zip` | Apple Silicon | Zipped `.app` bundle. |
| `Gunwale-v1.0.0-beta.9.1-macos-x86_64.dmg` | Intel | Disk image installer. |
| `Gunwale-v1.0.0-beta.9.1-macos-x86_64.zip` | Intel | Zipped `.app` bundle. |

---

## Verify Your Download

The files of this release have **no commercial signature**. The copy in the [Microsoft Store](https://apps.microsoft.com/detail/9ncj4p9cd14q) is signed by Microsoft. For the files here, two checks tell you that a file is ours and arrived whole.

**Where it was built** ([GitHub CLI](https://cli.github.com), signed in):

```sh
gh attestation verify gunwale-v1.0.0-beta.9.1-windows-x64-setup.exe --repo Hansolox80/gunwale
```

**That it arrived whole**, with `SHA256SUMS.txt` in the same folder:

```sh
# Linux
sha256sum -c SHA256SUMS.txt --ignore-missing
# macOS
shasum -a 256 -c SHA256SUMS.txt --ignore-missing
```

```powershell
# Windows (PowerShell): compare with the line of the file in SHA256SUMS.txt
Get-FileHash -Algorithm SHA256 .\gunwale-v1.0.0-beta.9.1-windows-x64-setup.exe
```

### Install Warnings on First Run
- **Windows SmartScreen:** *Windows protected your PC* → **More info → Run anyway** (*Mais informações → Executar assim mesmo*).
- **macOS Gatekeeper:** move the app to Applications and run `xattr -cr /Applications/Gunwale.app` once.

---

## Known Beta Limitations
- A striped or garbled video picture was reported. We could not reproduce it, we don't know the cause, and we don't claim it is fixed.
- Nothing in this version was tried by hand on a Mac. macOS remains the least tested system.
- Installers and binaries have no commercial signature, so Windows SmartScreen, macOS Gatekeeper or an antivirus may show a warning.
- macOS builds pass compilation, lint and automated tests, but have not yet been tested by hand on physical macOS hardware. That includes updates there.
- On macOS, WebKit has no way to send the Global Privacy Control and Do Not Track headers, and the vault key is kept in a protected file.
- On Linux computers with ARM64, *Update and restart* isn't there yet: download the new version from the release page.
- On Linux, films with copy protection (Netflix, Disney+, Prime Video) don't play: the web engine of the distributions has no Widevine.
- Google can refuse the sign-in of an account in browsers built on WebView2, whatever they do: see [Common questions](https://github.com/Hansolox80/gunwale#common-questions).
- On Linux, downloads use one connection and cannot be paused unless you retry them or use *Ask where to save*.
- Pasting a long text copied from a web page can take a few seconds in rich editors such as Gemini, and a whole article can hold the tab for much longer: the editor works through the formatting that comes with the text. On Windows it took no longer than in Microsoft Edge in our tests; on Linux it takes longer than on Windows. Plain text is much faster, for example after passing it through Notepad.
- On Windows keyboards with `AltGr`, such as US-International, `Ctrl+Alt+S` types a letter. Use `Alt+Shift+S` for Split View there.
- A plain `window.open(url)` opens as a tab without `window.opener`; popups with a size and sign-in windows keep it.

---

**License:** MIT · **Repository:** https://github.com/Hansolox80/gunwale

<!-- pt-BR
**Gunwale 1.0-b9.1** é uma correção pequena da 1.0-b9: o estilo de ícone escolhido agora aparece na barra de tarefas do Windows, e o Linux diz qual pacote falta quando os vídeos não tocam. Sem funções novas.

- **Ícone no Windows:** os atalhos agora acompanham o estilo escolhido, então a barra de tarefas (fixado também), o menu Iniciar e a área de trabalho o mostram.
- **Dois limites:** a versão da Microsoft Store mantém o ícone da loja, e no Windows 11 uma janela aberta sem fixar só troca ao reabrir o navegador.
- **YouTube no Linux:** sem o pacote de codecs os vídeos não tocam. O navegador agora diz o nome do pacote; o .deb já o instala.
-->

<!-- fr
**Gunwale 1.0-b9.1** est un petit correctif de la 1.0-b9 : le style d’icône choisi apparaît maintenant dans la barre des tâches de Windows, et sous Linux le paquet manquant est nommé quand les vidéos ne se lisent pas. Aucune nouvelle fonction.

- **Icône sous Windows:** les raccourcis suivent maintenant le style choisi : la barre des tâches (épinglé aussi), le menu Démarrer et le bureau l’affichent.
- **Deux limites:** la version du Microsoft Store garde l’icône du Store, et sous Windows 11 une fenêtre ouverte non épinglée ne change qu’à la réouverture du navigateur.
- **YouTube sous Linux:** sans le paquet de codecs les vidéos ne se lisent pas. Le navigateur nomme maintenant le paquet ; le .deb l’installe.
-->

<!-- ru
**Gunwale 1.0-b9.1** — небольшое исправление 1.0-b9: выбранный стиль значка теперь виден на панели задач Windows, а в Linux браузер называет недостающий пакет, если видео не воспроизводится. Новых функций нет.

- **Значок в Windows:** ярлыки теперь следуют выбранному стилю, поэтому его видно на панели задач (и на закреплённой кнопке), в меню «Пуск» и на рабочем столе.
- **Два ограничения:** копия из Microsoft Store сохраняет значок Store, а в Windows 11 открытое незакреплённое окно меняет значок только после перезапуска браузера.
- **YouTube в Linux:** без пакета кодеков видео не воспроизводится. Теперь браузер называет этот пакет; .deb устанавливает его сам.
-->

<!-- tr
**Gunwale 1.0-b9.1**, 1.0-b9 için küçük bir düzeltmedir: seçilen simge stili artık Windows görev çubuğunda görünüyor ve Linux’ta videolar oynamadığında eksik paket söyleniyor. Yeni özellik yok.

- **Windows’ta simge:** kısayollar artık seçtiğiniz stili izliyor; görev çubuğu (sabitlenmiş düğme de), Başlat menüsü ve masaüstü onu gösteriyor.
- **İki sınır:** Microsoft Store sürümü Store simgesini korur; Windows 11’de sabitlenmemiş açık pencerenin simgesi ancak tarayıcı yeniden açılınca değişir.
- **Linux’ta YouTube:** codec paketi olmadan videolar oynamaz. Tarayıcı artık paketin adını söylüyor; .deb onu kendisi kurar.
-->

<!-- hi
**Gunwale 1.0-b9.1** 1.0-b9 का एक छोटा सुधार है: चुनी हुई आइकन शैली अब Windows टास्कबार पर दिखती है, और Linux पर वीडियो न चलने पर गुम पैकेज का नाम बताया जाता है। कोई नई सुविधा नहीं है।

- **Windows पर आइकन:** शॉर्टकट अब आपकी चुनी शैली अपनाते हैं, इसलिए टास्कबार (पिन किया हुआ भी), Start मेन्यू और डेस्कटॉप पर वही दिखती है।
- **दो सीमाएँ:** Microsoft Store वाली प्रति Store का आइकन रखती है, और Windows 11 पर बिना पिन वाली खुली विंडो का आइकन ब्राउज़र दोबारा खोलने पर ही बदलता है।
- **Linux पर YouTube:** कोडेक पैकेज के बिना वीडियो नहीं चलते। ब्राउज़र अब पैकेज का नाम बताता है; .deb उसे खुद इंस्टॉल करता है।
-->
