# Kneko 1.0-b7.7 — Mochi (Open Sea)

**Kneko 1.0-b7.7** closes five security flaws. Please update.

> **Channel:** **Open Sea** (`Pre-release`) · **Codename:** **Mochi** · **Technical SemVer:** `1.0.0-beta.7.7`.

---

## Highlights

### New in this version
This version closes five security flaws. **Everyone should update:** press "Check for updates" under Customize. Versions up to 1.0-b7.4 don't have that button and need one last download by hand.

- **Settings files from others:** site scripts in a settings file that you import arrive switched off, and Kneko tells you. Turn on only the ones you trust.
- **Risky downloads:** files that Windows reads as soon as their folder is open, such as `.lnk`, `.scf` and `.url`, are saved with `.download` at the end of their name.
- **Safe all the way:** a download that starts on a secure connection stops when the site passes it on to an insecure one.
- **Your page stays private:** when a file comes from another site, that site learns only the name of the site you were on, not the full address of the page.
- **Site icons** can't make the browser contact devices on your home network any more.

### From 1.0-b7.6
- **Siameselayan, a Siamese cat:** a new character for the New Tab page, with blue eyes that follow the pointer. Pick her under Customize.
- **Pet her:** click her head and she meows, then purrs. Hold the button to go on. "Cat sounds", under Customize, turns her voice off.
- **She falls asleep** when you open a bookmark.

### From 1.0-b7.5
- **Characters to download:** Customize on the New Tab page has "Get more characters", a list with pictures. New in it are Sandrone 1 and 2, Sandrone Bouquet, Nakiri Alice 1 and 2, Senjougahara Hitagi and Dehya, each with her own background by day and by night. Later ones show up in the list without a new version. Made by [Bocchitaa](https://github.com/bocchitaa).
- **Update button:** "Check for updates", also under Customize, downloads a new version, and "Restart now" opens it with your tabs. Nothing is asked before you press it. Settings > About can turn on automatic updates.
- **Sandrone 1 and Sandrone 2** come with the browser and take the place of the old Sandrone, who can be downloaded.

### From 1.0-b7.4
- **Dark websites (Windows):** while Kneko is dark, websites that stay white turn dark too. Sites with a dark design of their own keep it, and Wikipedia uses its own. Settings > Appearance > "Dark websites" turns it off, and the shield in the address bar has a switch for each site. Boxes that a page loads from another company, such as some cookie notices, can stay white.
- **Search engine button:** the address bar at the top and the search bar of the New Tab page both have a button with the logo of the engine. It changes between DuckDuckGo, Google and Yandex. DuckDuckGo is the default.
- **Yandex** is a new search engine, and it takes the place of Hacker News in the default bookmarks. Bookmarks that you changed stay as they are.

### Look
- **Eight characters are included:** Reze, Reze 2, Sandrone 1, Sandrone 2, Siameselayan, Cream, Mint and Night. New people start with Reze; whoever has chosen one keeps her.
- **A pixel character on the New Tab page** in a ring of your bookmarks, by day or by night, with a light that follows the pointer. The Customize button in the corner has all of it.
- **Four colour sets** (Sakura, Matcha, Ramune, Lavender) and eight cats for the window icon.

### Name
- **A browser of its own:** the name, the program file and the addresses of the internal pages are new, so it can be installed next to the browser that it comes from.

### Your data
- **A separate profile:** bookmarks, history, passwords and settings are in a folder of their own. The data of another browser is only read when you import it.

---

## Credits

Made from [Gunwale](https://github.com/Hansolox80/gunwale), copyright (c) 2026 The Gunwale Contributors, under the [MIT License](https://github.com/balbuties/kneko/blob/main/LICENSE).

The pictures of the characters are fan art, made for a hobby and not for money. Reze is a character of the manga *Chainsaw Man* by Tatsuki Fujimoto, Nakiri Alice of the manga *Food Wars!: Shokugeki no Soma* by Yuto Tsukuda and Shun Saeki, Senjougahara Hitagi of the novels *Monogatari* by Nisio Isin, Sandrone and Dehya of the game *Genshin Impact* by HoYoverse. The characters and the artwork they are based on belong to their creators, and the MIT License doesn't cover them. [Tell us](https://github.com/balbuties/kneko/issues) if one is yours and you want it credited or removed.

The shape of Siameselayan follows, bead for bead, a picture of a cat made of fuse beads whose maker we don't know. It belongs to its maker and isn't covered by the MIT License. If it is yours, [tell us](https://github.com/balbuties/kneko/issues) and we will credit you or remove it. Her voice is a real cat's: [Cat Purr & Meow](https://opengameart.org/content/cat-purr-meow) by Kerzoven (CC0).

---

## Downloads

### Windows (x64)
> **Requirement:** Windows 10 or 11 with the Microsoft Edge WebView2 Runtime (preinstalled on Windows 11).

| File | Description |
|------|-------------|
| `kneko-v1.0.0-beta.7.7-windows-x64-setup.exe` | **Installer (recommended)** — per-user by default (no admin required), optional Default Browser registration. |
| `kneko-v1.0.0-beta.7.7-windows-x64-portable.zip` | Portable archive — extract anywhere and run `kneko.exe`. |
| `kneko-v1.0.0-beta.7.7-windows-x64.exe` | Standalone release executable. |

`SHA256SUMS.txt` has the checksum of every file. Nothing has a commercial signature, so Windows SmartScreen or an antivirus may show a warning: **More info**, then **Run anyway** opens it.

---

**License:** MIT · **Repository:** https://github.com/balbuties/kneko

<!-- pt-BR
**Kneko 1.0-b7.7** corrige cinco falhas de segurança. Atualize, por favor.

- **Arquivos de configurações de outras pessoas:** os scripts de sites que vêm neles chegam desligados. Ligue só os que você confia.
- **Downloads arriscados:** arquivos que o Windows lê só de abrir a pasta, como `.lnk` e `.url`, recebem `.download` no fim do nome.
- **Conexão segura até o fim:** um download seguro para quando o site o passa para uma conexão insegura.
- **Mais privacidade:** outro site que envia um arquivo não vê mais o endereço completo da página em que você estava.
- **Ícones dos sites** não conseguem mais fazer o navegador contatar aparelhos da sua rede.
- **Siameselayan:** escolha-a em Personalizar, na Nova guia. Os olhos seguem o ponteiro, um clique na cabeça a faz miar e ronronar, e ela adormece quando você abre um favorito. "Sons da gata" desliga a voz.
-->

<!-- fr
**Kneko 1.0-b7.7** corrige cinq failles de sécurité. Merci de faire la mise à jour.

- **Fichiers de paramètres d’autres personnes :** les scripts de sites qu’ils contiennent arrivent désactivés. N’activez que ceux auxquels vous faites confiance.
- **Téléchargements à risque :** les fichiers que Windows lit dès l’ouverture du dossier, comme `.lnk` et `.url`, reçoivent `.download` à la fin de leur nom.
- **Connexion sûre jusqu’au bout :** un téléchargement sécurisé s’arrête quand le site le fait passer par une connexion non sécurisée.
- **Plus de confidentialité :** un autre site qui envoie un fichier ne voit plus l’adresse complète de la page où vous étiez.
- **Les icônes des sites** ne peuvent plus amener le navigateur à contacter les appareils de votre réseau.
- **Siameselayan :** choisissez-la dans Personnaliser, sur le Nouvel onglet. Ses yeux suivent le pointeur, un clic sur sa tête la fait miauler et ronronner, et elle s’endort quand vous ouvrez un favori. « Sons du chat » coupe sa voix.
-->

<!-- ru
**Kneko 1.0-b7.7** закрывает пять уязвимостей. Пожалуйста, обновитесь.

- **Чужие файлы настроек:** скрипты сайтов из них появляются выключенными. Включайте только те, которым доверяете.
- **Опасные загрузки:** файлы, которые Windows читает сразу при открытии папки, например `.lnk` и `.url`, получают в конце имени `.download`.
- **Защита до конца:** защищённая загрузка останавливается, если сайт переводит её на незащищённое соединение.
- **Больше приватности:** другой сайт, отдающий файл, больше не видит полный адрес страницы, на которой вы были.
- **Значки сайтов** больше не могут заставить браузер обратиться к устройствам вашей сети.
- **Siameselayan:** выберите её в настройке новой вкладки. Её глаза следят за указателем, от щелчка по голове она мяукает и мурлычет, а когда вы открываете закладку, засыпает. «Звуки кошки» отключают голос.
-->
