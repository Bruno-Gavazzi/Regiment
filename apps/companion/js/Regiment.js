/**
 * Holds the game model and localization keys, and gives access to the game data to the parts of the app that need it.
 *
 * Works closely with Language Selector to serves data into proper locale.
 **/
 class Regiment {
     // Plus de données en dur : on les charge depuis le bundle
     static gameData = null;

     // Charge le bundle généré par regiment-gen. À appeler une fois au démarrage.
     static async init() {
         try {
             const response = await fetch('../../bundle/regiment.json');
             if (!response.ok) {
                 throw new Error(`Bundle introuvable (HTTP ${response.status}). Lance "just gen" ou "cargo run -p regiment-gen".`);
             }
             Regiment.gameData = await response.json();
             console.info(`✅ Bundle chargé : ${Object.keys(Regiment.gameData.unites).length} unités, ${Object.keys(Regiment.gameData.factions).length} factions.`);
         } catch (e) {
             console.error("Erreur de chargement du bundle:", e);
             throw e;
         }
     }

     static i18n = {
         'game_title': { 'fr': 'Régiment', 'en': 'Regiment' },
         'activity-selector': {
             'SELECT_ACTIVITY': { 'fr': 'Menu', 'en': 'Menu' },
             'BUILD_A_LIST': { 'fr': 'Construire une liste', 'en': 'Build a list' },
             'CONSULT_RULES': { 'fr': 'Consulter les règles', 'en': 'Consult Rules' },
         },
         'new-army-selector': {
             title: { 'fr': 'Sélectionnez une armée', 'en': 'Choose an Army' }
         },
         'rule-book': {
             'EMPTY_CHAPTER': { 'fr': 'Chapitre vide.', 'en': 'Empty chapter.' },
             'CHAPTER_SELECT': { 'fr': 'Choisir un chapitre', 'en': 'Choose a chapter' },
         },
     }

     static gameTitle() {
         return Regiment.label('game_title');
     }

     // Liste des factions jouables (extraite du bundle).
     static armyList() {
         if (!Regiment.gameData) return [];
         return Object.entries(Regiment.gameData.factions).map(([id, faction]) => ({
             id,
             name: Regiment.localized(faction.nom),
         }));
     }

     // Détail d'une faction (avec ses unités mappées depuis le bundle).
     static army(id) {
         if (!Regiment.gameData) return null;
         const faction = Regiment.gameData.factions[id];
         if (!faction) return null;

         const unitIds = Regiment.gameData.sommaires[id] || [];
         const listEntries = unitIds.map(uid => {
             const u = Regiment.gameData.unites[uid];
             return {
                 id: u.id,
                 name: u.nom,
                 type: u.type,
                 // Structure mappée vers ce que list-builder.js attendait
                 profile: {
                     speed: String(u.mouvement),
                     shoot: u.tir ? `${u.tir}+` : '-',
                     combat: u.combat ? `${u.combat}+` : '-',
                     defense: u.defense ? String(u.defense) : '-',
                     sizes: u.formats.reduce((acc, f) => {
                         acc[f.id] = { attacks: f.attaques, nerve: f.moral, points: f.points };
                         return acc;
                     }, {})
                 },
                 description: u.lore || { fr: '', en: '' },
                 options: u.options,
                 _raw: u, // on garde la donnée brute pour plus tard
             };
         });

         return {
             id,
             name: faction.nom,
             listEntries,
         };
     }

     static label(...path) {
         let current = Regiment.i18n;
         for (let elem of path) {
             current = current?.[elem];
         }
         return current === undefined ? Regiment.#localizationKey(path) : Regiment.localized(current);
     }

     static localized(element) {
         if (!element) return '';
         return element[`${State.getLanguage()}`] || element['fr'] || '';
     }

     static #localizationKey(path) {
         return '@' + path.join('.') + '@';
     }

     // liste des chapitres de regles dans la langue courante
     // que intro + rules car generique et factions le list builder se suffit
     static chapitres() {
        if (!Regiment.gameData) return [];
       const lang = State.getLanguage();
       const ordre = [
           ...Regiment.gameData.livre.hors_partie,
           ...Regiment.gameData.livre.partie_regles,
       ];
       return ordre.map(id => {
           const chap = Regiment.gameData.livre.chapitres[`${lang}/${id}`]
                     || Regiment.gameData.livre.chapitres[`fr/${id}`];
           if (!chap) return null;
           const titre = chap.noeuds.find(n => n.t === 'titre'); // la sidebar
           return { id, titre: titre ? titre.texte : id };
       }).filter(c => c !== null);
     }
     static chapitre(id) {
         if (!Regiment.gameData) return [];
         const lang = State.getLanguage();
         const chap = Regiment.gameData.livre.chapitres[`${lang}/${id}`]
                   || Regiment.gameData.livre.chapitres[`fr/${id}`];
         return chap ? chap.noeuds : [];
     }

     static terme(id) {
         if (!Regiment.gameData) return null;
         return Regiment.gameData.glossaire[id] || null;
     }

     static libelle(cle) {
         if (!Regiment.gameData) return cle;
         const { stat, livre } = Regiment.gameData.libelles;
         const libelle = stat[cle] || livre?.[cle];
         return libelle ? Regiment.localized(libelle) : cle;
     }

     static capacites() {
         if (!Regiment.gameData) return [];
         return Object.values(Regiment.gameData.capacites);
     }
 }
