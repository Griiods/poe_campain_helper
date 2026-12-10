# Campain Helper

Un carré qui reste posé sur Path of Exile 2 pendant la campagne, et qui laisse la souris au jeu.

L'exécutable déjà construit est `src-tauri/target/release/poe_campain_helper.exe`.

## À l'usage

Tu lances l'app, le carré se place au-dessus du client. Verrouillé, les clics traversent vers le jeu, sauf le cadenas et les quelques boutons prévus pour ça. Tu le déverrouilles pour le déplacer ou le redimensionner, puis il se reverrouille tout seul.

Le volet de texte suit la zone en cours. L'onglet Zone raconte l'endroit où tu es, Général garde le reste du guide. Le menu sert à choisir le dossier de ce guide, à régler l'opacité du fond, et à détacher ce texte. Il se souvient du dossier. S'il a disparu du disque, il le redemande.

## Lancer

Windows seulement. L'exe n'est pas signé, donc Windows peut afficher un avertissement à la première ouverture. C'est le fichier produit par la compilation. Il n'est pas commité dans le dépôt.

Le plein écran exclusif a l'habitude de couvrir les fenêtres posées au-dessus. Le mode fenêtré, ou le plein écran fenêtré, laisse le carré visible. C'est la limite habituelle de ce genre de fenêtre, pas un essai mesuré ici.

## Guides

Les JSON de `data/guides` sont là pour ton usage, dans ce dépôt privé. L'exécutable ne les embarque pas. Une version donnée à quelqu'un d'autre serait le programme seul : chacun apporte son propre dossier de guide.
