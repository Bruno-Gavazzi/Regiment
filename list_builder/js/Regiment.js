/**
 * Holds the game model and localization keys, and gives access to the game data to the parts of the app that need it.
 *
 * Works closely with Language Selector to serves data into proper locale.
 **/
class Regiment {
    // FIXME : at the moment, data are statically define there. Later, we probably will retrieve them through a dedicated data loader that will either
    //  fetch them as JSON, once we would have added a Toml2Json transformation,
    //  or access and parse the toml files directly in js.

    static gameData = {
        game_title : { 'fr': 'Régiment', 'en': 'Regiment' },
        armies : [
            {
                name: { 'fr': 'La Confédération', 'en' : 'The Confederate' }
            },
            {
                name: { 'fr': 'Les Royaumes Nains', 'en' : 'The Dwarven Kingdoms' }
            }
        ]
    };

    /**
     * Holds labels used across the app.
     */
    static i18n = {
        'new-army-selector' : {
            title: { 'fr': 'Sélectionnez une armée', 'en': 'Choose an Army' }
        },
    }

    static gameTitle() {
        return Regiment.#localized(Regiment.gameData.game_title);
    }

    static armiesNames() {
        return Regiment.gameData.armies.map(army => Regiment.#localized(army.name));
    }

    static #localized(element) {
        return element[`${LanguageSelector.getLanguage()}`];
    }

    static label(...path) {
        let current = Regiment.i18n;
        for (let elem of path) {
            current = current[`${elem}`] || {};
        }
        return current !== undefined ? Regiment.#localized(current) : '???' + path.join('') + '???';
    }
}