# Campain Helper

Un carré qui reste posé sur Path of Exile 2 pendant la campagne, et qui laisse la souris au jeu.

## L'exécutable

Le fichier est [`poe_campain_helper.exe`](src-tauri/target/release/poe_campain_helper.exe), dans le dossier [`src-tauri/target/release/`](src-tauri/target/release/).

[Ouvrir l'exe dans le dépôt](src-tauri/target/release/poe_campain_helper.exe)

[Télécharger poe_campain_helper.exe](https://github.com/Griiods/poe_campain_helper/raw/main/src-tauri/target/release/poe_campain_helper.exe)

Windows seulement. L'exe n'est pas signé, donc Windows peut afficher un avertissement à la première ouverture. C'est le fichier produit par la compilation. Le reste du dossier de compilation reste hors du dépôt.

Le plein écran exclusif a l'habitude de couvrir les fenêtres posées au-dessus. Le mode fenêtré, ou le plein écran fenêtré, laisse le carré visible. C'est la limite habituelle de ce genre de fenêtre, pas un essai mesuré ici.

## Mode d'emploi

### Ouvrir

Tu lances l'exe. Le carré se place au-dessus du client. S'il a déjà une place et une taille enregistrées, il les reprend. Il démarre verrouillé.

### Le cadenas

Verrouillé, le cadenas est fermé. La souris traverse le carré et va au jeu. Le seul clic qui reste sur l'app est celui du cadenas.

Un clic l'ouvre. Le cadenas dessiné s'ouvre aussi. Tu peux alors déplacer la fenêtre par la barre du haut, et la redimensionner par les bords. Le bouton pour charger un guide, les flèches du carrousel, le menu et la fermeture répondent dans cet état.

Un second clic sur le cadenas, ou un clic dans la fenêtre de Path of Exile, referme le verrou.

### Le volet de texte

Dans le menu, « Détacher le texte » ouvre un second cadre. L'onglet Zone suit l'endroit où tu es. Général garde le reste du guide. Le volet a son propre cadenas.

Verrouillé, les deux onglets passent au gris, et les clics traversent, sauf son cadenas. Déverrouillé, tu fais défiler le texte, tu changes d'onglet, tu déplaces le volet par sa barre du haut, et tu peux le fermer.

### Le guide

Le menu, « Charger un guide », te fait choisir un fichier JSON. L'app retient le dossier qui le contient, et elle le relit au lancement suivant. « Recharger » relit ce dossier. « Oublier ce dossier » le lâche.

Le même menu règle l'opacité du fond. « Retour vers l'app » revient au carré.

### Ce qui reste

D'un lancement à l'autre, l'app garde l'opacité, le dossier du guide, la place et la taille des deux fenêtres, et le fait que le volet soit ouvert. Le niveau du personnage vient du journal du jeu. À chaque ouverture, les fenêtres repartent verrouillées.

## Guides

Les JSON de `data/guides` sont là pour ton usage, dans ce dépôt privé. L'exécutable ne les embarque pas. Une version donnée à quelqu'un d'autre serait le programme seul : chacun apporte son propre dossier de guide.
