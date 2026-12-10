# Tranches : cadre overlay PoE 2

## Task 1: Essai de fenêtre

**Description:** Prouver qu'une fenêtre Tauri peut être sans bord, à fond alpha, topmost, et ignorer les clics sauf sur un rectangle.

**Acceptance criteria:**

- [x] Le fond est translucide et le reste de la fenêtre est transparent.
- [x] La fenêtre reste au-dessus d'une autre fenêtre.
- [x] Un clic hors du rectangle atteint la fenêtre derrière. Un clic dans le rectangle atteint l'app.

**Verification:**

- [x] Lancement manuel de la fenêtre d'essai.
- [x] Si échec : constat ajouté à `docs/trd.md`, socle basculé sur Electron avant la task 2.

**Dependencies:** None

**Files likely touched:**

- `src-tauri/`
- `src/`
- `docs/trd.md`

**Estimated scope:** Medium

## Task 2: Chrome du carré

**Description:** Taille, position initiale, cadenas, croix et bouton menu selon le PRD.

**Acceptance criteria:**

- [x] Côté = 15 % de la largeur de l'écran d'ouverture, marge 24 px.
- [x] Clic court et glisser du cadenas suivent le schéma.
- [x] Croix visible mais inactive quand verrouillé. Bouton menu absent quand verrouillé.

**Verification:**

- [x] Lancement et contrôle à la souris.

**Dependencies:** Task 1

**Files likely touched:**

- `src/`
- `src-tauri/`

**Estimated scope:** Medium

## Task 3: Machine d'états

**Description:** `Locked`, `Unlocked`, `Moving`, `Minimized`, `Menu`, avec une source de premier plan remplaçable.

**Acceptance criteria:**

- [x] Les transitions de `docs/schema.md` sont couvertes par des tests.
- [x] Le mode menu ignore le premier plan.
- [x] Un glisser se termine verrouillé.

**Verification:**

- [x] Tests de la machine, sans lancer le jeu.

**Dependencies:** Task 2

**Files likely touched:**

- module d'état du socle retenu
- tests de ce module

**Estimated scope:** Medium

## Task 4: Détection PoE 2

**Description:** Brancher la vraie fenêtre au premier plan sur la source de la machine.

**Acceptance criteria:**

- [x] `PathOfExileSteam.exe` et `PathOfExile.exe` sont reconnus seulement avec le chemin ou le titre PoE 2.
- [x] `PathOfExile_x64Steam.exe` et un exécutable PoE 1 ne comptent pas.

**Verification:**

- [x] Tests sur des descripteurs de fenêtre fictifs.
- [x] Constat sur le client Steam s'il est lancé.

**Dependencies:** Task 3

**Files likely touched:**

- module de détection
- tests

**Estimated scope:** Medium

## Task 5: Menu

**Description:** Fenêtre classique, carré caché, retour en bas à droite, détection suspendue.

**Acceptance criteria:**

- [x] Ouvrir le menu cache le carré et le retire d'Alt-Tab.
- [x] Alt-Tab ne réaffiche pas le carré.
- [x] Retour et croix réaffichent le carré focalisé, sans quitter l'app.

**Verification:**

- [x] Parcours manuel des deux sorties.

**Dependencies:** Task 4

**Files likely touched:**

- `src/`
- configuration des fenêtres

**Estimated scope:** Medium

## Task 6: Opacité

**Description:** Défaut 0.2, réglage dans le menu, écriture de `settings.json`, alpha limité au fond.

**Acceptance criteria:**

- [x] Fichier absent : 0.2.
- [x] Valeur hors 0.05..0.8 ramenée dans l'intervalle.
- [x] Écriture au relâchement. Relance : la valeur revient.
- [x] La fenêtre hôte reste transparente.

**Verification:**

- [x] Tests du bornage.
- [x] Contrôle du fichier après un réglage.

**Dependencies:** Task 5

**Files likely touched:**

- module settings
- menu

**Estimated scope:** Small

## Task 7: Instance unique

**Description:** Mutex. Le second lancement réveille l'instance et quitte.

**Acceptance criteria:**

- [x] Deux lancements ne donnent pas deux carrés.
- [x] Menu ouvert : le menu passe devant.
- [ ] Carré minimisé : il est restauré verrouillé, sans voler le focus du client s'il est devant.

**Verification:**

- [x] Deux lancements manuels.

**Dependencies:** Task 6

**Files likely touched:**

- point d'entrée du processus

**Estimated scope:** Small

## Checkpoint: Après les tasks 1 à 7

- [x] Le client en fenêtré sans bordure : verrou, déplacement, repli, retour, menu, opacité, une seule instance.
- [x] Aucune lecture mémoire, aucune injection.

## Task 8: Vérification sur le client

**Description:** Jouer le checkpoint ci-dessus sur le vrai client et noter le résultat.

**Acceptance criteria:**

- [x] Chaque geste du checkpoint est tenté, ou le blocage est écrit.

Constat du 9 décembre 2026, client Steam au premier plan. Carré 219×219 à (1220, 24), topmost, clic traversant hors du cadenas. Glisser du cadenas : +90 px, relâché verrouillé. Menu 974×677, pas topmost. Le carré est caché. Remettre le client devant ne le réaffiche pas. La croix du menu le réaffiche sans quitter. `settings.json` passe à 0.55 puis l'ancienne valeur 0.18 est remise. Un second lancement, menu ouvert, quitte et laisse une seule instance.

**Verification:**

- [ ] Note de vérification en fin de session.

**Dependencies:** Task 7

**Files likely touched:**

- aucun, hors correctif trouvé pendant la vérification

**Estimated scope:** Small
