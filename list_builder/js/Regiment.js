/**
 * Holds the game model and localization keys, and gives access to the game data to the parts of the app that need it.
 *
 * Works closely with Language Selector to serves data into proper locale.
 **/
class Regiment {
    /** List application events that user might trigger. */
    static events = {
        SELECTED_LANGUAGE: { name: 'selectedLanguage'},
        SELECTED_ACTIVITY: { name: 'selectedActivities', detail: {selected_activity: 'the selected activity identifier'}},
    }

    // FIXME : at the moment, data are statically define there. Later, we probably will retrieve them through a dedicated data loader that will either
    //  fetch them as JSON, once we would have added a Toml2Json transformation,
    //  or access and parse the toml files directly in js.
    static gameData = {
        armies : [
            {
                id: 'CONFEDERATES',
                name: { 'fr': 'La Confédération', 'en' : 'The Confederate' }
            },
            {
                id: 'DWARVEN_KINGDOMS',
                name: { 'fr': 'Les Royaumes Nains', 'en' : 'The Dwarven Kingdoms' }
            }
        ]
    };

    /**
     * Holds labels used across the app.
     * { 'fr': 'valeur', 'en': 'value' }
     */
    static i18n = {
        'game_title' : { 'fr': 'Régiment', 'en': 'Regiment' },
        'activity-selector': {
            'SELECT_ACTIVITY' : { 'fr': 'Menu', 'en': 'Menu' },
            'BUILD_A_LIST': {'fr' : 'Construire une liste', 'en' : 'Build a list'},
            'CONSULT_RULES': {'fr' : 'Consulter les règles', 'en' : 'Consult Rules'},
        },
        'new-army-selector' : {
            title: { 'fr': 'Sélectionnez une armée', 'en': 'Choose an Army' }
        },
    }

    static gameTitle() {
        return Regiment.label('game_title');
    }

    static armyList() {
        return Regiment.gameData.armies.map(army => { return {id: army.id, name: Regiment.localized(army.name)}; });
    }

    static label(...path) {
        let current = Regiment.i18n;

        for (let elem of path) {
            if (current !== undefined) current = current[`${elem}`] || undefined;
        }

        return current === undefined ? Regiment.#localizationKey(path) : Regiment.localized(current);
    }

    static localized(element) {
        return element[`${LanguageSelector.getLanguage()}`];
    }

    static #localizationKey(path) {
        return '@' + path.join('.') + '@';
    }

    static army(id) {
        return Regiment.gameData.armies.find(army => army.id === id);
    }
}