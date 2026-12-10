# Plan d'implémentation : cadre overlay PoE 2

## Vue d'ensemble

Le cadre est deux fenêtres Windows : un carré flottant au-dessus du client PoE 2, et un menu de réglage d'opacité. Le comportement est fixé par [docs/prd.md](../docs/prd.md), le socle par [docs/trd.md](../docs/trd.md), les états par [docs/schema.md](../docs/schema.md). Les guides restent dehors.

## Décisions

- Tauri 2 en premier. Electron seulement si l'essai de fenêtre échoue sur l'alpha du fond ou le clic partiel.
- Une fenêtre pour le hit-test, avec lecture du curseur par la coque. Seconde fenêtre cadenas seulement si l'essai le demande.
- Machine d'états pure, source de premier plan remplaçable.
- Un fichier, une clé : `opacity`.

## Ordre

1. Essai de fenêtre.
2. Chrome du carré.
3. Machine d'états testée sans le jeu.
4. Détection réelle branchée sur cette source.
5. Menu.
6. Opacité persistée.
7. Instance unique.
8. Vérification sur le client en fenêtré sans bordure.

Chaque tranche laisse l'app lançable. Le détail des critères est dans [tasks/todo.md](todo.md).

## Risques

| Risque | Impact | Parade |
| --- | --- | --- |
| Tauri incapable du clic partiel sur Windows | Bloque le cadre | Essai en tête. Electron si échec, TRD mis à jour. |
| Rust absent de la machine | L'essai ne démarre pas | Installer rustup avant de conclure à un échec de Tauri. |
| PoE 1 homonyme | Mauvais jeu ciblé | Chemin ou titre en plus du nom de processus. |

## Questions ouvertes

Aucune question produit. L'API exacte du clic traversant se tranche dans l'essai, pas avant.
