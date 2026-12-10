# TRD : cadre overlay PoE 2

## Décision de socle

Tauri 2 est le premier socle. La WebView dessine le carré et le menu. La coque native gère le topmost, la transparence et le clic traversant.

Ce choix n'est pas gravé avant l'essai de fenêtre. Si le fond en alpha ou le clic partiel ne tient pas sur Windows, le socle bascule sur Electron, et ce document est mis à jour avec le constat.

Electron reste le repli, pas le point de départ. Le plafond de poids est souple.

## Essai de fenêtre

Une fenêtre sans bord, fond dont l'alpha est réglable, toujours au premier plan, clics ignorés sauf sur le rectangle du cadenas.

Succès : les trois propriétés tiennent en même temps sur Windows, au-dessus d'une fenêtre quelconque.

Échec : le constat est écrit ici, puis la suite se fait sur Electron avant d'ajouter le chrome du carré.

Les signatures exactes de l'API Tauri sont confirmées pendant cet essai, pas inventées dans ce document.

### Constat d'essai

Essai tenu sur Windows, avec le client Steam au premier plan (`PathOfExileSteam.exe`, titre `Path of Exile 2`).

Une fenêtre Tauri sans bord, fond dessiné en alpha, `WS_EX_LAYERED` et topmost. Verrouillée, `WS_EX_TRANSPARENT` est posé hors du cadenas et retiré quand le curseur est dessus. `WindowFromPoint` tombe alors sur le processus WebView du cadre, et sur `PathOfExileSteam.exe` au centre comme à l'extérieur. Le socle reste Tauri.

Mesure dans l'espace de coordonnées du processus : écran 1463×914, côté 219 px (15 % de la largeur), origine (1220, 24), soit le bord droit moins le côté moins 24 px, et 24 px depuis le haut.

## Hit-test

Cible : une seule fenêtre.

Verrouillée, les clics sont ignorés partout sauf le rectangle du cadenas. Le curseur est lu par la coque (position écran), parce qu'une fenêtre qui ignore les clics ne reçoit plus les mouvements de souris. Quand le curseur entre dans le rectangle, la fenêtre reprend les clics. Au relâchement d'un glisser, elle les ignore de nouveau hors du rectangle.

Si cet aller-retour n'est pas fiable, seconde fenêtre native réduite au cadenas, toujours interactive, et fenêtre de contenu traversante tant qu'elle est verrouillée.

Déverrouillée, la fenêtre reçoit tous les clics de son rectangle.

On ne lit pas la mémoire du client. On n'injecte pas de code dans son processus. On n'installe pas de hook clavier global.

## Détection

Environ 4 fois par seconde :

1. Lire la fenêtre au premier plan.
2. Lire le processus propriétaire et le chemin de son exécutable.
3. Lire le titre de la fenêtre.

Le client est reconnu si le nom du processus est `PathOfExileSteam.exe` ou `PathOfExile.exe`, et si le chemin contient `Path of Exile 2` ou si le titre est `Path of Exile 2`.

La comparaison de chemin est une sous-chaîne, pas un chemin absolu. Le dossier Steam observé sur cette machine n'est pas codé en dur.

La machine d'états ne parle pas à Windows. Elle reçoit une source remplaçable : qui est au premier plan (client, carré, menu, autre). Les tests de transition n'ont pas besoin du jeu.

## Fenêtres

Carré :

- sans décoration, sans ombre portée si l'ombre empêche la transparence ;
- taille calculée sur l'écran d'ouverture, puis figée ;
- position initiale : bord droit moins la largeur moins 24 px, bord haut plus 24 px ;
- topmost seulement quand le client est au premier plan et que le mode menu est inactif.

Menu :

- fenêtre décorée, redimensionnable, pas topmost, pas de clic traversant ;
- taille initiale 960×640, minimum 640×480 ;
- centrée sur l'écran qui contient le carré au moment de l'ouverture ;
- fermer la fenêtre équivaut au bouton retour.

Le carré caché pendant le menu ne reste pas une cible Alt-Tab.

## Opacité

Fichier : `%APPDATA%\poe_campain_helper\settings.json`.

```json
{ "opacity": 0.2 }
```

- Défaut 0.2 si le fichier est absent ou illisible.
- Borne acceptée : 0.05 à 0.8. Une valeur hors borne est ramenée dans l'intervalle.
- Écriture au relâchement du réglage, pas à chaque pas du curseur.
- L'alpha est celui du fond dessiné. La fenêtre hôte reste transparente. Les éléments dessinés par-dessus, plus tard, ne héritent pas de cet alpha.

## Instance unique

Un mutex nommé identifie l'instance. Le second processus signale à la première fenêtre de passer devant, puis quitte.

- Menu ouvert : cette fenêtre passe au premier plan.
- Sinon : le carré est réaffiché. S'il était minimisé, il est restauré.

## Réveil du focus

Second clic sur le cadenas : si une fenêtre du client est trouvée, elle reprend le premier plan. Sinon le carré abandonne le focus, ce qui le reverrouille.

## Risques

| Risque | Impact | Parade |
| --- | --- | --- |
| Transparence ou clic partiel impossible avec Tauri sur Windows | La suite du cadre est bloquée | Essai en premier. Bascule Electron documentée ici. |
| PoE 1 pris pour PoE 2 | Le carré se pose sur le mauvais jeu | Nom d'exécutable et chemin ou titre. |
| Le lanceur Steam (`PathOfExile_x64Steam.exe`, fichier court) pris pour le client | Repli et topmost se déclenchent trop tôt | Ce nom n'est pas dans la liste. |
| Alpha de fenêtre entière | Les futures images deviennent translucides | Alpha limité au fond dessiné. |
| Sondage trop fréquent | CPU inutile à côté du jeu | 4 Hz, arrêt du sondage en mode menu. |
| Second plan qui vole le focus en plein combat | Le jeu perd la souris | Le second lancement ne déverrouille pas un carré déjà visible et verrouillé au-dessus du client. Il ne fait que garantir qu'une instance existe. S'il était minimisé, il est restauré verrouillé. |

Le dernier point précise le PRD : « réafficher le carré » ne vole pas le focus du client quand le carré est déjà la surface active et verrouillée. S'il est minimisé, la restauration le laisse verrouillé, sans lui donner le focus.
