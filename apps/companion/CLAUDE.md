# Regiment Companion (front end JS)

Application web compagnon du jeu REGIMENT : consultation des règles et construction de listes d'armée.

## Périmètre

- Le travail se limite à `apps/companion/`. Le reste du dépôt (`crates/`, `data/`, `content/`, `livre/`) a son propre mainteneur : le lire si besoin, ne pas le modifier sans demande explicite.
- `bundle/regiment.json` est généré : ne jamais l'éditer à la main. Si une donnée est fausse ou manquante, le signaler plutôt que la corriger ou la dupliquer dans le JS.

## Lancer l'app

Servir depuis la **racine du dépôt** (l'app charge `../../bundle/regiment.json` et les images de `content/`), puis ouvrir http://localhost:8000/apps/companion/ :

```
python -m http.server 8000
```

Le bundle est versionné : pas besoin de Rust ni de `just` pour travailler sur le front. Il n'y a ni build, ni linter, ni tests JS : vérifier les changements dans le navigateur, en FR et en EN, console ouverte.

## Hébergement : GitHub Pages

L'app est destinée à être servie par GitHub Pages, donc comme de simples fichiers statiques. C'est la raison du choix « tout statique » :

- Aucun code côté serveur : pas d'API ni de base de données. Les données du jeu viennent du bundle JSON, celles de l'utilisateur restent dans son navigateur (`localStorage`).
- Chemins toujours relatifs, jamais de `/` initial : un site de projet est servi sous `/<nom-du-dépôt>/`, pas à la racine du domaine.
- Publication prévue depuis la branche `main`, pas encore activée (en attente d'un premier état satisfaisant). L'app a besoin de `bundle/` et `content/` à leur place actuelle : ne pas publier `apps/companion/` seul.
- Respecter la casse exacte des noms de fichiers : une erreur passe inaperçue sous Windows mais donne une 404 en ligne.
- Pas de réécriture d'URL : une route comme `/regles/core` donnerait une 404 au rechargement. Si l'app a besoin d'URL par écran, utiliser le hash (`#...`).

## Contraintes techniques

- JS/HTML/CSS pur : pas de framework, de npm, de bundler ni de TypeScript.
- Scripts classiques, pas de modules ES : pas d'`import`/`export`, les classes sont globales. Tout nouveau fichier doit être ajouté dans `index.html`, les composants avant `companion-app.js`.

## Architecture

- `js/Regiment.js` : seul accès aux données du bundle et aux traductions. Les nouveaux accès passent par une méthode statique ici, pas par `Regiment.gameData` dans un composant.
- `js/State.js` : état de l'application, statique. Les événements applicatifs se déclarent dans `State.events`.
- `js/components/companion-app.js` : composant racine et navigation.
- `js/components/screens/Screens.js` : constantes, méthodes et composants communs à l'ensemble des écrans. Chargé avant les autres composants.
- `js/components/screens/` : un écran par fichier. `js/components/building_blocks/` : composants réutilisables.

Points à connaître :

- `CompanionApp.getInstance().navigateTo('<tag-de-l-écran>')` change d'écran **et vide** le screen state. Un second argument optionnel fournit le screen state initial du nouvel écran, ex. `navigateTo('list-builder', { listId })`.
- Un changement de langue re-rend toute l'app et recrée l'écran courant. Ce qui doit y survivre va dans `State.setScreenState()`, pas dans un champ du composant. Si cet état se lit à l'écran (position de lecture par exemple), l'écran définit `saveState()` : `CompanionApp` l'appelle juste avant de le recréer.
- Pour ajouter un écran : créer le composant et l'ajouter dans `index.html`. S'il est accessible depuis le menu, l'ajouter aussi dans `ACTIVITIES` et `ACTIVITIES_SCREENS` de `activity-selector.js`, avec son libellé dans `Regiment.i18n`.
- Les listes d'armée de l'utilisateur sont sauvegardées dans `localStorage`, via `State` (`armyLists()`, `armyList(id)`, `createArmyList()`, `saveArmyList()`, `deleteArmyList(id)`), séparément du screen state (qui reste jetable). `saveArmyList()` met à jour la date de dernière modification. Ne pas stocker une liste en cours uniquement dans le screen state.
- Illustrations d'unités : `images/units/*.jpg` est généré, ne pas l'éditer à la main. Pour en ajouter ou en remplacer une, déposer le PNG source dans `apps/companion-illustrations/units/<id de l'unité>.png`, ajouter l'id à `#illustratedUnits` dans `Regiment.js`, puis lancer depuis la racine du dépôt `powershell -ExecutionPolicy Bypass -File apps/companion-illustrations/build.ps1`. Les sources restent hors de `apps/companion/`, qui est publié en entier.
- Un texte saisi par l'utilisateur passe par `Screens.escapeHtml()` avant d'être inséré dans `innerHTML`.

## Conventions des composants

- Custom elements sans shadow DOM : `connectedCallback()` appelle `render()`, qui réécrit `innerHTML` puis rebranche les listeners.
- CSS dans un `static style` injecté par `render()`. Sans shadow DOM, il est global : préfixer chaque sélecteur par le nom du tag.
- Affichage sur petit écran : `@media ${Screens.SMALL_SCREEN}`, jamais de seuil en dur (une variable CSS ne fonctionne pas dans une media query).
- Un listener posé sur `document` survit au composant : le retirer dans `disconnectedCallback()`.

## Préférences de code

- Écrire le code en anglais : classes, méthodes, variables, classes CSS, clés du screen state et commentaires. Seule exception, les noms issus du bundle (voir « Textes et langues ») restent en français.
- Pas de commentaire par défaut. Un commentaire n'est utile que pour documenter une exception au design ou du code très complexe. Ne pas commenter du code qui suit simplement le design décrit ici.
- Exception : chaque écran commence par un commentaire qui décrit l'activité qu'il permet à l'utilisateur, et ce qui n'en relève pas. Il décrit l'intention, pas l'implémentation.
- Matérialiser sur place les défauts connus qu'on corrigera plus tard : `FIXME` pour un comportement incorrect, `TODO` pour un manque ou un travail à terminer. Décrire le défaut en une phrase, et retirer le marqueur avec la correction.
- Ne pas utiliser l'opérateur `??` : préférer `||` ou un ternaire.

## Textes et langues

- Tout texte visible existe en `fr` et en `en`, avec repli sur `fr`.
- Textes de l'interface : `Regiment.i18n`, lus par `Regiment.label(...chemin)`. Une clé absente s'affiche `@chemin.cle@`.
- Textes du bundle (`{ fr, en }`) : `Regiment.localized(objet)`.
- Certains champs du bundle sont des identifiants, pas des textes (ex. `unite.type` = `"infanterie"`) : leur libellé se trouve dans `gameData.libelles`.
- Vocabulaire du domaine en français dans le bundle (`unites`, `sommaires`, `formats`) : garder ces noms, ne pas les traduire.
