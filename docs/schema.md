# Schéma : cadre overlay PoE 2

## États

| État | Carré | Clics | Topmost | Détection |
| --- | --- | --- | --- | --- |
| `Locked` | visible | le cadenas seulement | oui si le client est devant | active |
| `Unlocked` | visible, a le focus | tout le rectangle | non requis, la fenêtre est active | active |
| `Moving` | visible, suit le curseur | capture du glisser | inchangé | active |
| `Minimized` | minimisé | aucun | non | active |
| `Menu` | caché, absent d'Alt-Tab | la fenêtre menu, classique | non | suspendue |

`Menu` suspend la minimisation automatique et le placement automatique sur l'écran du client.

## Transitions

```mermaid
stateDiagram-v2
  [*] --> Locked
  Locked --> Unlocked: clicCourtCadenas
  Locked --> Moving: glisserCadenas
  Moving --> Locked: relacher
  Unlocked --> Locked: perteFocus
  Unlocked --> Locked: secondClicCadenas
  Unlocked --> Moving: glisserCadenas
  Unlocked --> Menu: boutonMenu
  Menu --> Unlocked: retourOuCroix
  Locked --> Minimized: niClientNiCarre
  Minimized --> Locked: retourClient
```

Règles qui ne tiennent pas dans le dessin :

- Un glisser qui part de `Unlocked` se termine aussi en `Locked`. Le mouvement ne laisse pas le carré déverrouillé.
- `Unlocked` vers `Minimized` n'existe pas : perdre le focus passe d'abord par `Locked`. Si, une fois verrouillé, ni le client ni le carré n'est devant, la transition suivante est `Minimized`.
- En `Menu`, un changement de fenêtre au premier plan ne change pas l'état.
- `retourClient` ne s'applique qu'hors `Menu`, et seulement si le carré n'a pas déjà été déplacé par le cadenas avant le premier placement automatique de la session.
- Le placement automatique (haut droite de l'écran du client) est un effet de `retourClient` la première fois, pas un état.

## Seuil du glisser

Un déplacement du curseur de plus de 4 px entre l'appui et le relâchement est un glisser. En dessous, c'est un clic court.

## Événements

| Événement | Effet |
| --- | --- |
| `clicCourtCadenas` depuis `Locked` | `Unlocked`, le carré prend le focus |
| `secondClicCadenas` depuis `Unlocked` | focus au client si une de ses fenêtres existe, sinon le carré perd le focus, état `Locked` |
| `glisserCadenas` | `Moving`, la position suit le curseur |
| `relacher` | `Locked`, la position de session est celle du relâchement |
| `perteFocus` | `Locked` |
| `boutonMenu` | `Menu`, carré caché |
| `retourOuCroix` | `Unlocked`, carré visible et focalisé, menu fermé |
| `niClientNiCarre` | `Minimized` |
| `retourClient` | `Locked`, visible, topmost, même position de session |
| `croixCarre` | le processus quitte, depuis `Unlocked` seulement |

## Objet persisté

Un seul fichier.

```json
{ "opacity": 0.2, "guide_dir": null }
```

Chemin : `%APPDATA%\poe_campain_helper\settings.json`.

| Champ | Type | Défaut | Borne |
| --- | --- | --- | --- |
| `opacity` | nombre | `0.2` | `0.05` à `0.8` |
| `guide_dir` | chemin ou absent | absent | un dossier qui existe au moment de l'écriture |

Le fichier contient aussi la progression lue dans le journal, et la disposition du carré et du volet : position, taille, et si le volet est ouvert. Ne sont pas écrits : l'état du cadenas, ni un choix d'écran séparé de ces coordonnées.

## Source de premier plan

Entrée de la machine, produite par la détection ou par un double de test.

```text
foreground =
  client    le client PoE 2 est la fenêtre active
  square    le carré est la fenêtre active
  menu      le menu est la fenêtre active
  other     une autre fenêtre, ou aucune
```

`menu` n'est consulté qu'en état `Menu`, où la détection est suspendue et où cet événement est ignoré pour les transitions.

Une icône reste dans la zone de notification tant que le processus tourne. Un clic la rouvre, déverrouillée, même si le client est fermé. Un clic droit, Fermer, quitte le processus même quand le carré est caché.

## Guide

Décisions du 10 décembre 2026. Le contenu des zones n'est pas encore figé : les fichiers de `data/guides/` sont une base, pas ce contrat.

### Dossier

Un seul dossier, choisi dans le menu, puis retenu. Au lancement suivant il est relu s'il existe encore et contient au moins un JSON. S'il a disparu, le chemin est oublié et le carré redemande un chargement. Si un JSON ne se lit pas, le chemin reste et le menu affiche l'erreur. Le menu peut recharger ce dossier, ou l'oublier pour le prochain lancement.

Sans dossier chargé, le carré montre un gros bouton. Il ne reçoit le clic qu'une fois le carré déverrouillé, et ouvre le menu. Il disparaît dès que le dossier est chargé.

### Fichier

Le dossier peut contenir plusieurs JSON, un par acte. Chaque fichier a des `sections`.

| Champ | Rôle |
| --- | --- |
| `kind` | `zone` ou `general` |
| `names` | noms exacts écrits par le client. Vide pour une page générale |
| `slides` | vues du carrousel, dans l'ordre |
| `blocks` | texte, listes, bannières et photos d'indices |
| `note` | indication écrite, optionnelle |
| `level` | niveau conseillé, optionnel, ignoré tant qu'on n'en a pas décidé |

Une slide :

| Champ | Requis | Rôle |
| --- | --- | --- |
| `name` | non | nom de client qui ouvre cette slide |
| `id` | non | identifiant interne. S'il est présent et égal à celui du journal, il gagne sur le nom |
| `label` | non | indication écrite sur le carré |
| `image` | non | schéma de layout. Absent : cette vue n'a pas d'image |

Le carrousel ne lit que `slides`. Une bannière, une photo d'indice, un boss ou un objet restent dans `blocks`. Le schéma de layout est opaque. L'opacité du menu ne s'applique qu'au fond.

### Carré

Le carrousel ne montre que `slides`. Les bannières de titre n'en font pas partie. Les photos d'indices restent dans le texte.

Une seule slide : pas de flèches. Plusieurs : flèches en haut du carré, pastilles juste au-dessus de la ligne du nom de zone, et le `label` de la slide s'il existe. Les flèches ne reçoivent le clic qu'une fois le carré déverrouillé. Entrer dans une zone ouvre la slide dont le `name` ou l'`id` correspond. Sinon, la première.

Slide sans image, ou zone sans slide : le carré affiche le texte brut de la section. Si la fenêtre de texte est ouverte, elle reste vide et le texte reste dans le carré.

Une slide dont `image` est une adresse `https://cdn.mobalytics.gg` est chargée par le carré, sans référent. Si le fichier ne répond pas, le carré affiche le texte brut.

Le bouton texte est à côté du bouton menu. Il n'existe qu'en `Unlocked`. Il ouvre une modale à deux onglets, Zone et Général.

Zone absente du guide : pas d'image, pas de flèches, le schéma précédent disparaît. Le nom en bas reste. L'onglet Zone le dit. Général reste ouvert. Le gros bouton de chargement ne revient pas.

### Fenêtre de texte

Option du menu, coupée par défaut, oubliée à la fermeture.

Coupée : le bouton du carré ouvre la modale.

Activée : une fenêtre s'ouvre à gauche du carré. Elle suit sa visibilité, son dessus et l'opacité du fond. Elle n'a ni cadenas, ni flèches, ni menu. Le bouton texte du carré est caché tant qu'elle est ouverte. Exception : une vue sans image laisse cette fenêtre vide, et le texte reste dans le carré.

Barre de titre native pour la déplacer et la fermer, bords pour la taille. Endroit et taille valent pour la session, jusqu'à la fermeture de cette fenêtre. La fermer réaffiche le bouton texte, qui la rouvre à gauche du carré.

La molette y défile. Ce clic ne déverrouille pas le carré et ne compte pas comme quitter le jeu. La fenêtre se cache seulement quand le carré se cache. Son contenu suit la zone en cours, avec les deux mêmes onglets.
