# Kneko 1.0-b7.8 — Mochi (Open Sea)

**Kneko 1.0-b7.8** blocks companies that follow you around the web, puts both blockers beside the address bar, and fixes saved logins that lost the user name.

> **Channel:** **Open Sea** (`Pre-release`) · **Codename:** **Mochi** · **Technical SemVer:** `1.0.0-beta.7.8`.

---

## Highlights

### New in this version
Press "Check for updates" under Customize to get it. Versions up to 1.0-b7.4 don't have that button and need one last download by hand.

- **Tracker blocker:** a company that recognizes you on three websites is blocked from then on. Kneko learns this from the sites you visit and keeps it on your computer, so a new profile starts with nothing blocked.
- **Two buttons beside the address bar:** the shield is the ad blocker and the eye is the tracker blocker, on the New Tab page too. Coloured means on, grey means off. Click one to turn it off for the site you are on or for every site.
- **Saved logins:** on some login pages the user name disappeared after you picked a saved login, and the site refused it. Kneko now makes sure that it stays.
- **The list of saved logins** no longer takes the keyboard: you can go on typing, and it closes by itself.

### From 1.0-b7.7
This version closed five security flaws.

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
| `kneko-v1.0.0-beta.7.8-windows-x64-setup.exe` | **Installer (recommended)** — per-user by default (no admin required), optional Default Browser registration. |
| `kneko-v1.0.0-beta.7.8-windows-x64-portable.zip` | Portable archive — extract anywhere and run `kneko.exe`. |
| `kneko-v1.0.0-beta.7.8-windows-x64.exe` | Standalone release executable. |

`SHA256SUMS.txt` has the checksum of every file. Nothing has a commercial signature, so Windows SmartScreen or an antivirus may show a warning: **More info**, then **Run anyway** opens it.

---

**License:** MIT · **Repository:** https://github.com/balbuties/kneko

<!-- pt-BR
**Kneko 1.0-b7.8** bloqueia empresas que seguem você pela web, põe os dois bloqueadores ao lado da barra de endereço e corrige logins salvos que perdiam o nome de usuário.

- **Bloqueador de rastreadores:** uma empresa que reconhece você em três sites passa a ser bloqueada em todos. O Kneko aprende isso no seu computador.
- **Dois botões ao lado da barra de endereço:** o escudo bloqueia anúncios e o olho bloqueia rastreadores. Um clique mostra como desligar cada um, no site aberto ou em todos.
- **Logins salvos:** em algumas páginas o nome de usuário sumia depois de você escolher um login salvo. Agora ele fica.
- **A lista de logins salvos** não tira mais o teclado da página: continue digitando e ela se fecha.
- **Arquivos de configurações de outras pessoas:** os scripts de sites que vêm neles chegam desligados. Ligue só os que você confia.
-->

<!-- fr
**Kneko 1.0-b7.8** bloque les entreprises qui vous suivent sur le web, place les deux bloqueurs à côté de la barre d’adresse et corrige les identifiants enregistrés qui perdaient le nom d’utilisateur.

- **Bloqueur de traqueurs :** une entreprise qui vous reconnaît sur trois sites est ensuite bloquée partout. Kneko l’apprend sur votre ordinateur.
- **Deux boutons à côté de la barre d’adresse :** le bouclier bloque les publicités et l’œil les traqueurs. Un clic permet de les désactiver pour le site ouvert ou « sur tous les sites ».
- **Identifiants enregistrés :** sur certaines pages, le nom d’utilisateur disparaissait après le choix d’un identifiant enregistré. Il reste maintenant en place.
- **La liste des identifiants** ne prend plus le clavier à la page : continuez à écrire, elle se ferme.
- **Fichiers de paramètres d’autres personnes :** les scripts de sites qu’ils contiennent arrivent désactivés. N’activez que ceux auxquels vous faites confiance.
-->

<!-- ru
**Kneko 1.0-b7.8** блокирует компании, которые следят за вами в сети, выносит оба блокировщика рядом с адресной строкой и исправляет сохранённые пароли, при которых пропадало имя пользователя.

- **Блокировщик трекеров:** компания, которая узнала вас на трёх сайтах, дальше блокируется везде. Kneko узнаёт это на вашем компьютере.
- **Две кнопки рядом с адресной строкой:** щит блокирует рекламу, а глаз — трекеры. Щелчок по кнопке позволяет отключить защиту для открытого сайта или «на всех сайтах».
- **Сохранённые логины:** на некоторых страницах имя пользователя пропадало после выбора сохранённого логина. Теперь оно остаётся.
- **Список сохранённых логинов** больше не отбирает клавиатуру у страницы: продолжайте печатать, и он закроется сам.
- **Чужие файлы настроек:** скрипты сайтов из них появляются выключенными. Включайте только те, которым доверяете.
-->
