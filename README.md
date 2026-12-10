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

Windows seulement. L'exe n'est pas signé, donc Windows peut afficher un avertissement à la première ouverture. C'est le fichier produit par la compilation. Le reste du dossier de compilation reste hors du dépôt.

Le plein écran exclusif a l'habitude de couvrir les fenêtres posées au-dessus. Le mode fenêtré, ou le plein écran fenêtré, laisse le carré visible. C'est la limite habituelle de ce genre de fenêtre, pas un essai mesuré ici.

## Mode d'emploi

### Ouvrir

Vous lancez l'exe. Le carré se place au-dessus du client. S'il a déjà une place et une taille enregistrées, il les reprend. Il démarre verrouillé.

### Le cadenas

Verrouillé, le cadenas est fermé. La souris traverse le carré et va au jeu. Le seul clic qui reste sur l'app est celui du cadenas.

Un clic l'ouvre. Le cadenas dessiné s'ouvre aussi. Vous pouvez alors déplacer la fenêtre par la barre du haut, et la redimensionner par les bords. Le bouton pour charger un guide, les flèches du carrousel, le menu et la fermeture répondent dans cet état.

Un second clic sur le cadenas, ou un clic dans la fenêtre de Path of Exile, referme le verrou.

### Le volet de texte

Dans le menu, « Détacher le texte » ouvre un second cadre. L'onglet Zone suit l'endroit où vous êtes. Général garde le reste du guide. Le volet a son propre cadenas.

Verrouillé, les deux onglets passent au gris, et les clics traversent, sauf son cadenas. Déverrouillé, vous faites défiler le texte, vous changez d'onglet, vous déplacez le volet par sa barre du haut, et vous pouvez le fermer.

### Le guide

Le menu, « Charger un guide », vous fait choisir un fichier JSON. L'app retient le dossier qui le contient, et elle le relit au lancement suivant. « Recharger » relit ce dossier. « Oublier ce dossier » le lâche.

Le même menu règle l'opacité du fond. « Retour vers l'app » revient au carré.

### Ce qui reste

D'un lancement à l'autre, l'app garde l'opacité, le dossier du guide, la place et la taille des deux fenêtres, et le fait que le volet soit ouvert. Le niveau du personnage vient du journal du jeu. À chaque ouverture, les fenêtres repartent verrouillées.

## Guides

Les JSON de `data/guides` sont là pour votre usage, dans ce dépôt privé. L'exécutable ne les embarque pas. Une version donnée à quelqu'un d'autre serait le programme seul : chacun apporte son propre dossier de guide.
