# PoE Campain Helper

PoE Campain Helper est une application qui permet de vous orienter pendant la campagne de Path of Exile 2, en affichant des guides pré-écrits au format JSON, contenant les layouts des maps de la campagne. Cette interface est pensée comme un compagnon, et est en affichage au premier plan, pour éviter de devoir changer de fenêtre pour voir les images. Cette optimisation est pensée pour les joueurs ne disposant que d'un seul écran.

Pour les joueurs possédant plusieurs écrans, rien ne vous empêche de déplacer l'application sur votre deuxième moniteur, et de l'opacifier à votre guise via le menu d'options.

L'application reste verrouillée pendant que vous jouez. Un clic sur le cadenas permet de déverrouiller l'application, et d'interagir avec les éléments de menus. Vous devez déverrouiller l'application pour déplacer la fenêtre par sa barre du haut, la redimensionner via un extendeur sur les bords, ou utiliser les fonctionnalités de l'application :

- Ouvrir le menu via le premier bouton à droite du cadenas,
- Afficher dans une deuxième fenêtre le texte associé à la map où vous vous trouvez via le second bouton à droite du cadenas,
- Lorsque c'est nécessaire, faire défiler les images et le texte via des flèches, situées à gauche de la croix,
- La croix pour fermer entièrement l'application.

<p>
  <img src="docs/images/square-unlocked.png" width="280" alt="Carré déverrouillé : cadenas ouvert, menu, texte, flèches et fermeture">
  <img src="docs/images/square-locked.png" width="280" alt="Carré verrouillé : cadenas fermé">
</p>

À gauche, le carré est déverrouillé. Le cadenas est ouvert. À sa droite, le menu, puis le bouton qui ouvre le texte. À droite de la fenêtre, les flèches, puis la croix. Au centre, l'emplacement de l'image. À droite, le même carré verrouillé : le cadenas est fermé, les boutons du haut se retirent, et la croix reste visible sans prendre le clic. Les textes au centre du carré et dans le volet sont des repères, pas un guide.

Le guide suit la zone dans laquelle vous entrez automatiquement via les logs de Path of Exile 2. Quand une zone a plusieurs images, des flèches les font défiler une fois le carré déverrouillé. Si vous le souhaitez, un volet de texte peut s'ouvrir et être positionné où vous le souhaitez de la même manière que l'application principale. Dans ce volet texte, deux boutons supplémentaires :

- Zone décrit l'endroit où vous êtes
- Général décrit le reste des conseils, optionnels dans le guide.
- Ce volet a son propre cadenas.

<p>
  <img src="docs/images/notes-unlocked.png" width="280" alt="Volet de texte déverrouillé, onglet Zone actif">
  <img src="docs/images/notes-locked.png" width="280" alt="Volet de texte verrouillé, onglets Zone et Général grisés">
</p>

Verrouillé, les deux onglets passent au gris et ne sont plus modifiables. Attention cependant, les clics de la souris peuvent être pris par l'application au lieu de Path of Exile 2 si vous positionnez votre souris dessus.

Pour charger un guide, rendez-vous dans le menu de l'application.

<img src="docs/images/menu.png" width="320" alt="Menu : charger un guide, opacité, détacher le texte">

L'application retient le dossier de vos guides, l'opacité, la place et la taille des deux fenêtres, et le fait que le volet texte soit ouvert (ou non).

À chaque lancement, les fenêtres repartent verrouillées.

## L'exécutable

Le fichier est [`poe_campain_helper.exe`](src-tauri/target/release/poe_campain_helper.exe), dans le dossier [`src-tauri/target/release/`](src-tauri/target/release/).

[Ouvrir l'exe dans le dépôt](src-tauri/target/release/poe_campain_helper.exe)

[Télécharger poe_campain_helper.exe](https://github.com/Griiods/poe_campain_helper/raw/main/src-tauri/target/release/poe_campain_helper.exe)

Windows seulement. L'exe n'est pas signé, donc Windows peut afficher un avertissement à la première ouverture.

Votre client de Path of Exile 2 doit être en mode Plein écran fenêtré pour que l'application puisse être au premier plan.

## Mode d'emploi

### Lancez l'application

En double-cliquant sur l'exécutable, vous lancez l'application. Elle se place en haut à droite, et vous êtes libre de la déplacer. Les positions des deux volets sont enregistrées et reprises d'une utilisation à l'autre. L'application démarre verrouillée, aussi vous devrez d'abord cliquer sur le cadenas.

### Le cadenas

Deux icônes différentes matérialisent l'état de l'application : verrouillé et déverrouillé.

<p>
  <img src="docs/images/padlock-locked.svg" width="48" alt="Cadenas fermé">
  <img src="docs/images/padlock-unlocked.svg" width="48" alt="Cadenas ouvert">
</p>

Un clic permet de basculer d'un état à l'autre. Vous pouvez alors modifier la fenêtre, la déplacer, la redimensionner. Une fois déverrouillée, les boutons de l'application répondent. Verrouillée, seul le cadenas répond.

Une fois vos modifications terminées, un clic dans Path of Exile 2 verrouille automatiquement l'application. Vous pouvez aussi cliquer sur le cadenas.

### Le volet texte

Le troisième bouton en partant de la gauche ouvre une seconde fenêtre, avec les textes associés à la carte où vous vous trouvez. Ces textes peuvent contenir des recommandations, des conseils, et d'autres informations utiles sur les quêtes de la carte en cours, les détails, et les éléments à ne pas laisser de côté pendant la campagne. Ce volet a son propre cadenas, qui suit le même comportement que celui du volet principal.

<img src="docs/images/icon-text.svg" width="48" alt="Troisième bouton : ouvrir le volet de texte">

Verrouillé, les deux onglets passent au gris. Déverrouillé, vous pouvez faire défiler le texte, changer d'onglet, déplacer le volet par sa barre du haut, et le fermer.

### Le menu de l'application

Le bouton pour charger le guide ouvre le menu de l'application. Le deuxième bouton à partir de la gauche ouvre le même menu quand un guide est déjà chargé. « Charger un guide » vous permet de sélectionner le guide que vous souhaitez suivre, un fichier au format JSON.

Le même menu vous permet de régler l'opacité du fond. « Retour vers l'app » revient au volet principal.

### Ce qui reste

D'un lancement à l'autre, l'app garde l'opacité, le dossier du guide, la place et la taille des deux fenêtres, et le fait que le volet soit ouvert. Le niveau du personnage vient du journal du jeu. À chaque ouverture, les fenêtres repartent verrouillées.

## Guides

Ces guides de layout sont faits par Lolcohol. Il en a autorisé l'usage dans cette application, sans restriction. Il indique qu'ils ne sont pas entièrement à jour.

- [Chaîne YouTube](https://www.youtube.com/@Lolcohol)
- [Twitter](https://x.com/lolcohol)

Ils sont hébergés sur Mobalytics.

- [PoE 2 Campaign Layout Guide: Act 1](https://mobalytics.gg/poe-2/guides/campaign-layout-act-1), fichier [`campaign-layout-act-1.json`](data/guides/campaign-layout-act-1.json)
- [PoE 2 Campaign Layout Guide: Act 2](https://mobalytics.gg/poe-2/guides/campaign-layout-act-2), fichier [`campaign-layout-act-2.json`](data/guides/campaign-layout-act-2.json)
- [PoE 2 Campaign Layout Guide: Act 3](https://mobalytics.gg/poe-2/guides/campaign-layout-act-3), fichier [`campaign-layout-act-3.json`](data/guides/campaign-layout-act-3.json)
- [PoE 2 Campaign Layout Guide: Act 4](https://mobalytics.gg/poe-2/guides/campaign-layout-act-4), fichier [`campaign-layout-act-4.json`](data/guides/campaign-layout-act-4.json)
