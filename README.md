<p align="center">
  <img src="assets/logo.svg" width="96" alt="Logo Legacy Mod Manager">
</p>

<h1 align="center">Legacy Mod Manager</h1>

<p align="center"><b>Les mods Minecraft en un clic, pour Legacy Launcher. Gratuit.</b></p>

<p align="center">
  <a href="https://github.com/Hamidlegardien/legacy-mod-manager/releases/latest"><img alt="Télécharger" src="https://img.shields.io/github/v/release/Hamidlegardien/legacy-mod-manager?style=for-the-badge&label=T%C3%A9l%C3%A9charger&color=10B981"></a>
  <a href="https://github.com/Hamidlegardien/legacy-mod-manager/releases"><img alt="Téléchargements" src="https://img.shields.io/github/downloads/Hamidlegardien/legacy-mod-manager/total?style=for-the-badge&label=T%C3%A9l%C3%A9chargements&color=22D3EE"></a>
  <a href="https://github.com/Hamidlegardien/legacy-mod-manager/stargazers"><img alt="Étoiles" src="https://img.shields.io/github/stars/Hamidlegardien/legacy-mod-manager?style=for-the-badge&logo=github&label=%C3%89toiles&color=f5c518"></a>
  <img alt="Windows 10 / 11" src="https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4?style=for-the-badge">
  <a href="LICENSE"><img alt="Licence MIT" src="https://img.shields.io/badge/Licence-MIT-22C55E?style=for-the-badge"></a>
</p>

<p align="center">
  <a href="https://hamidlegardien.github.io/legacy-mod-manager/"><b>Site du projet</b></a> ·
  <a href="https://github.com/Hamidlegardien/legacy-mod-manager/releases/latest"><b>Dernière version</b></a> ·
  <a href="https://github.com/Hamidlegardien/legacy-mod-manager/issues"><b>Signaler un bug</b></a>
</p>

<p align="center">
  <img src="docs/screenshots/apres/01-recherche.png" width="820" alt="Recherche de mods dans Legacy Mod Manager">
</p>

---

## C'est quoi ?

**Legacy Mod Manager** est une petite application Windows qui télécharge les mods Minecraft pour toi et les range **au bon endroit pour [Legacy Launcher](https://llaun.ch)**. Fini la recherche sur Internet, le téléchargement à la main et la copie dans le dossier `mods`.

> Application indépendante, non affiliée à Legacy Launcher, Modrinth, CurseForge ni Mojang.

## Fonctionnalités

| | |
| --- | --- |
| **Recherche** | Modrinth sans rien configurer, CurseForge avec une clé gratuite |
| **Dossier automatique** | Lit le dossier de jeu de Legacy Launcher et son réglage « Sous-dossiers » |
| **Loader guidé** | Forge, NeoForge, Fabric ou Quilt, avec « Je ne sais pas, choisis pour moi » |
| **Dépendances** | Installées automatiquement, empreintes sha1/sha512 vérifiées |
| **Modpacks** | Plusieurs jeux modés, passe de l'un à l'autre en un clic, tes mods d'origine sont sauvegardés |
| **Ajout manuel** | Glisser-déposer de `.jar`, lecture des infos du mod |
| **Import / export** | `.zip`, `.json` et `.mrpack` (Modrinth) |
| **Mises à jour** | Proposées au démarrage, jamais installées sans ton accord |
| **100 % natif** | Écrit entièrement en Rust (egui), sans navigateur intégré ni WebView2 : démarrage instantané, peu de mémoire |

| Modpacks | Choix du loader | Thème clair « Glace » |
| --- | --- | --- |
| ![Modpacks](docs/screenshots/apres/04-modpacks.png) | ![Choix du loader](docs/screenshots/apres/09-choix-loader.png) | ![Thème clair](docs/screenshots/apres/10-clair-recherche.png) |

## Installation

1. Télécharge **`Legacy-Mod-Manager-Setup-x.y.z.exe`** depuis la [dernière version](https://github.com/Hamidlegardien/legacy-mod-manager/releases/latest).
2. Lance-le. Rien d'autre à installer : l'appli est 100 % native.
3. Au premier lancement, l'appli retrouve le dossier de jeu de Legacy Launcher et te pose trois questions.

> **« Windows a protégé votre ordinateur » ?** L'installeur n'est pas encore signé numériquement, donc Windows SmartScreen ne connaît pas l'éditeur. Ce n'est pas une alerte de virus. Clique sur **Informations complémentaires**, puis **Exécuter quand même**. Le code est public et chaque version est construite par GitHub Actions.

## Apparence

Interface native en panneaux translucides sur un fond aux taches de couleur douces, avec la barre de titre de Windows. Thème **Sombre** (Aurore Émeraude), **Clair** (Glace) ou **Système**, au choix dans *Réglages → Apparence*.

- **Police** : Segoe UI, celle de Windows (aucun téléchargement).
- **Icônes** : [Lucide](https://lucide.dev), intégrées à l'exe.
- **Changer de palette** : toutes les couleurs sont dans [`app/src/ui/theme.rs`](app/src/ui/theme.rs).

## Mises à jour

L'appli cherche une nouvelle version dans les [Releases](../../releases) au démarrage (désactivable dans *Réglages → Mises à jour*). Si une version existe, une carte te propose de l'installer : rien n'est téléchargé sans ton clic. L'installeur est vérifié (SHA-256) avant d'être lancé, puis l'appli se relance toute seule.

## C'est quoi un loader ?

Un **loader** est un programme à installer dans Minecraft pour qu'il sache charger des mods. Un mod ne marche qu'avec le loader pour lequel il a été fait.

| Loader | En une phrase |
| --- | --- |
| **Forge** | Le plus ancien, énormément de gros mods (surtout jusqu'à la 1.20.1). |
| **NeoForge** | Le successeur de Forge, utilisé par la plupart des gros mods récents (1.20.2+). |
| **Fabric** | Léger et rapide, idéal pour les mods d'optimisation et les petites améliorations. |
| **Quilt** | Compatible avec la plupart des mods Fabric. |

Tu ne sais pas lequel prendre ? Clique sur **« Je ne sais pas, choisis pour moi »** : l'appli propose un loader selon ta version de Minecraft et les mods trouvés par ta recherche. Si le loader choisi n'est pas encore installé dans Legacy Launcher, l'appli te l'indique et t'explique comment l'installer (lien vers l'installeur officiel).

## Obtenir une clé API CurseForge (optionnel)

Modrinth marche sans clé. Pour activer CurseForge :

1. Crée un compte gratuit sur <https://console.curseforge.com/>.
2. Génère une clé API (« API keys »).
3. Colle-la dans **Réglages → CurseForge**.

La clé est stockée uniquement sur ton ordinateur (`%APPDATA%\LegacyModManager\settings.json`), jamais dans le code ni sur GitHub.

**Téléchargement manuel requis.** Certains auteurs interdisent la distribution de leurs mods par des outils tiers. L'appli ne contourne jamais cette restriction : elle affiche « Téléchargement manuel requis », ouvre la page du mod dans ton navigateur, et tu glisses ensuite le fichier téléchargé dans l'onglet **Ajouter manuellement**.

## Les deux modes

À choisir dans **Réglages** (modifiable à tout moment).

- **Mode manuel** : les mods vont directement dans le dossier `mods` de Legacy Launcher. L'onglet « Mes mods » liste ce dossier : activer/désactiver (le fichier est renommé en `.jar.disabled`) et supprimer.
- **Mode modpack** : les mods vont dans des modpacks gérés par l'appli (`%APPDATA%\LegacyModManager\modpacks\<nom>\`). À la création d'un modpack, tu choisis la version de Minecraft et le loader ; la recherche est ensuite filtrée sur cette cible et le bon fichier de chaque mod est téléchargé automatiquement.

### « Jouer avec ce modpack »

- **Sous-dossiers activés dans Legacy Launcher** (méthode A) : les mods sont copiés dans le dossier séparé de la version (`<dossier du jeu>/home/<nom>/mods`).
- **Sous-dossiers désactivés** (méthode B, marche toujours) : tes mods actuels sont **déplacés dans une sauvegarde** (`%APPDATA%\LegacyModManager\backups\`), puis les mods du modpack sont copiés. Le bouton **« Restaurer mes mods d'origine »** remet tout en place.

Dans les deux cas, l'appli vérifie que Minecraft n'est pas lancé, ne supprime jamais un fichier qu'elle n'a pas installé (elle les met de côté) et te dit quelle version choisir dans Legacy Launcher.

Les modpacks s'exportent en `.zip` (avec les mods) ou `.json` (liste seule, les mods sont retéléchargés à l'import). Les `.mrpack` Modrinth peuvent être importés.

## Régler les « Sous-dossiers » dans Legacy Launcher

Dans Legacy Launcher : menu **Paramètres** → **Paramètres du launcher et du jeu** → onglet **Minecraft** → **Dossier du jeu**. Trois modes existent :

| Mode du launcher | Où vont les mods |
| --- | --- |
| Ne pas séparer | `<dossier du jeu>/mods` |
| Un dossier par famille | `<dossier du jeu>/home/<famille>/mods` (ex. `Forge-1.12`, `Fabric-1.19`) |
| Un dossier par version | `<dossier du jeu>/home/<version>/mods` (ex. `Forge 1.12.2`) |

L'appli lit ce réglage directement dans Legacy Launcher : rien à reporter. Quand tu installes Forge/Fabric/etc., indique **le même dossier de jeu** que celui de Legacy Launcher (ce dossier est celui que l'icône « dossier » du menu principal du launcher ouvre).

## Limites connues

- **Dossier du jeu** : lu dans les réglages de Legacy Launcher (`%APPDATA%\.tlauncher\legacy\Minecraft\tl.properties`, clés `minecraft.gamedir` et `minecraft.gamedir.separate`). Ce fichier n'est pas documenté officiellement : s'il change, l'appli revient au dossier indiqué dans ses Réglages. Les noms de dossiers « famille » sont **devinés** d'après les exemples de la doc. Le dossier visé reste modifiable avant chaque « Jouer ».
- La doc ne dit pas explicitement que le dossier mods d'un dossier séparé est `home/<nom>/mods` : c'est une déduction.
- Les jars qui contiennent seulement `META-INF/mods.toml` sont affichés comme Forge, mais peuvent être NeoForge (ancienne génération).
- Sur CurseForge, la liste des loaders d'un résultat de recherche vient de ses derniers fichiers : elle peut être incomplète (un mod n'est alors pas grisé par erreur).
- Pas encore : mise à jour automatique des mods d'un modpack, shaders et resource packs.
- Les fichiers `config/` d'un `.mrpack` ne sont pas importés (seuls les mods le sont).
- L'installeur n'est pas encore signé (avertissement SmartScreen au premier lancement).

## Développement

Prérequis : [Rust](https://rustup.rs/) et les outils de compilation Windows (build tools Visual Studio recommandés). Rien d'autre : pas de Node.js.

```powershell
cd app
cargo run              # lance l'appli en développement
cargo build --release  # compile app/target/release/legacy-mod-manager.exe
# installeur : iscc /DAppVersion=x.y.z installer\legacy-mod-manager.iss  (Inno Setup 6) -> installer/Output
```

Vérifications : `cargo fmt`, `cargo clippy --all-targets` et `cargo test` dans `app/`. Un test réseau optionnel : `cargo test -- --ignored`.

En développement, `LMM_SHOTS=<dossier> cargo run` parcourt les écrans, enregistre une capture de chacun puis ferme l'appli (aucun réglage modifié).

> Si tu compiles avec la chaîne GNU de Rust et que ton chemin contient des espaces, `windres` échoue : définis `CARGO_TARGET_DIR` vers un dossier sans espace (ex. `C:\lmm-target`).

### Structure

```
assets/logo.svg      logo « Cube Émeraude »
app/src/
  main.rs            démarrage (fenêtre, runtime tokio)
  ui/                interface native egui : thème, composants, un fichier par écran
  services/          fonctions appelées par l'interface (recherche, installation, modpacks, réglages, mises à jour)
  sources/           trait ModSource + Modrinth + CurseForge
  modpacks/          création, « Jouer » (sauvegarde/restauration), export/import
  loaders/           détection des versions et loaders installés
  fs/                téléchargement vérifié, lecture des jars, dossier mods
```

Pour ajouter une source de mods : implémenter le trait `ModSource` (`search`, `get_project`, `get_versions`, avec `get_dependencies` fourni) et l'ajouter dans `sources::source`.

### Sécurité

- Téléchargements uniquement depuis les CDN officiels (`cdn.modrinth.com`, `*.forgecdn.net`), en HTTPS, avec vérification sha1/sha512.
- Noms de fichiers validés et extraction d'archives protégée contre le path traversal.
- Pages web ouvertes depuis une liste de sites autorisés.
- Pas de navigateur intégré : aucune page web ni script distant exécuté par l'appli.
- Aucune clé ni secret dans le dépôt.

## Licence

[MIT](LICENSE)

---

<div align="center">

<sub>⭐ Si le projet te plaît, laisse une étoile sur GitHub !</sub>

<sub>Développé par <a href="https://github.com/Hamidlegardien">Hamid</a></sub>

</div>
