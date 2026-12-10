# PRD : cadre overlay PoE 2

## Objectif

Une application Windows légère, pour un joueur, qui reste au-dessus du client Path of Exile 2 sans renvoyer sur le bureau. Cette version livre le cadre : un carré flottant et un menu de réglages. Les guides, les images métier et les autres options viennent ensuite.

Succès : le joueur lance l'app à la main, le carré apparaît au bon endroit, les clics traversent le jeu sauf sur le cadenas, et le menu d'opacité se ferme sans quitter l'app.

## Utilisateur

Un joueur sur Windows, client PoE 2 en fenêtré sans bordure, via Steam ou via le client direct.

## Surfaces

Deux fenêtres.

- Le carré est la surface de jeu.
- Le menu est la surface de réglages.

## Carré

Fenêtre sans barre de titre. Le cadenas, le bouton menu et la croix sont dessinés par l'app.

Taille de départ : côté = 15 % de la largeur de l'écran d'ouverture, hauteur égale au côté. Sur une largeur de 1920 px, le côté vaut 288 px. Déverrouillé, un glisser sur un bord ou un coin change la largeur et la hauteur librement, avec un plancher de 160 px. Verrouillé, ces bords laissent passer le clic. La taille n'est pas mémorisée : au lancement suivant, retour au carré. Un déplacement du cadenas ne recalcule pas la taille.

Position initiale : haut droite de l'écran concerné, avec une marge de 24 px en haut et à droite. Pas de mémoire de position. Chaque lancement repart de ce point.

Écran d'ouverture :

- si le client est déjà là, l'écran du client ;
- sinon l'écran principal, puis un seul placement automatique au premier passage du client au premier plan, sauf si le cadenas a déjà servi pendant cette session.

Fond : opacité de départ 20 %. L'alpha s'applique au fond du carré, pas à la fenêtre entière, pour que de futures images restent opaques. Le joueur règle cette opacité dans le menu. C'est la seule valeur mémorisée.

### Verrouillé

Seul le cadenas, en haut à gauche, reçoit le clic. Le reste traverse jusqu'au jeu, y compris la croix.

- Clic court sur le cadenas : le carré prend le focus et se déverrouille.
- Glisser le cadenas : le carré se déplace et reste verrouillé au relâchement.

La croix reste visible en haut à droite. Le bouton menu n'est pas affiché. Sa place est vide et le clic traverse.

### Déverrouillé

Le fond et les éléments reçoivent les clics.

- Le bouton menu apparaît, même format que le cadenas, immédiatement à sa droite.
- La croix reçoit le clic et quitte l'application.
- Un second clic court sur le cadenas rend le focus au client s'il tourne. Sinon le carré perd le focus.
- Un glisser du cadenas déplace le carré et le laisse verrouillé au relâchement.
- Toute perte de focus (clic sur le jeu, Alt-Tab, autre fenêtre) reverrouille le carré.

## Rapport au client

« Client au premier plan » veut dire : la fenêtre active appartient au client PoE 2, pas au lanceur, pas à Steam, pas à une autre app.

- Client au premier plan : le carré est au-dessus de tout (topmost).
- Ni le client ni le carré, et hors mode menu : le carré se cache sur place, sans animation vers la barre des tâches.
- Retour sur le client : même position de session, verrouillé, de nouveau topmost.
- Tant que le carré a le focus, il reste ouvert.

## Menu

Fenêtre classique, avec sa barre de titre, sans topmost et sans clic traversant.

- Ouverture depuis le bouton menu du carré déverrouillé.
- À l'ouverture, le carré se cache et la détection du client est suspendue.
- Taille de départ environ 960×640, centrée sur l'écran du carré, redimensionnable, avec un minimum qui laisse le bouton retour utilisable.
- Pas de mémoire de position ni de taille. Chaque ouverture repart de la taille par défaut.
- Pendant qu'il est ouvert, lui seul représente l'app dans Alt-Tab.
- Un Alt-Tab ou un clic sur le jeu ne ferme pas le menu et ne réaffiche pas le carré.

Sortie du menu, sans quitter l'app :

- le bouton « retour vers l'app », en bas à droite du contenu ;
- la croix de la barre de titre.

Les deux réaffichent le carré et lui donnent le focus. Il est donc déverrouillé.

Seule la croix du carré quitte l'application.

## Cycle de vie

Une seule instance, lancée à la main. Pas de démarrage avec Windows.

Un second lancement réveille l'instance déjà ouverte : le menu passe au premier plan s'il est ouvert, sinon le carré est réaffiché.

## Détection du client

Le processus est `PathOfExileSteam.exe` ou `PathOfExile.exe`, et l'une de ces conditions est vraie :

- le chemin de l'exécutable contient `Path of Exile 2` ;
- le titre de la fenêtre est `Path of Exile 2`.

Le chemin d'installation n'est pas gravé. PoE 1 est exclu, parce qu'il réutilise les mêmes noms d'exécutable. Le lanceur Steam `PathOfExile_x64Steam.exe`, le client Epic et le client coréen sont exclus.

Constat local, client Steam lancé : processus `PathOfExileSteam.exe`, titre `Path of Exile 2`, dossier `Path of Exile 2`. Le nom `PathOfExile.exe` pour le client direct est recoupé sur le web (forum officiel, outils de détection), pas vérifié en téléchargeant l'installeur.

## Critères de succès

- Sur un écran de 1920 px de large, le carré mesure 288 px de côté et s'ouvre à 24 px du haut et de la droite.
- Verrouillé, un clic hors cadenas atteint la fenêtre qui est derrière.
- Un clic court sur le cadenas déverrouille. Un glisser déplace et laisse le carré verrouillé.
- Déverrouillé, un clic sur le fond ne traverse pas. La perte de focus reverrouille.
- Quitter le client pour une autre fenêtre cache le carré sur place. Revenir au client le réaffiche, verrouillé, à la même position.
- Le menu s'ouvre, cache le carré, et survit à un Alt-Tab. Retour et croix réaffichent le carré sans quitter l'app. La croix du carré quitte tout.
- L'opacité part de 20 %, se règle dans le menu, et revient à la valeur choisie au lancement suivant.
- Un second lancement ne crée pas une deuxième instance.
- L'app ne lit pas la mémoire du jeu et n'injecte rien dans son processus.

## Hors scope

Guides, images métier, options autres que l'opacité, démarrage avec Windows, client Epic, client coréen, mémoire de position, mémoire de taille.
