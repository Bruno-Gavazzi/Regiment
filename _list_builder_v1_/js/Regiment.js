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
        capacities: {
            devastating: () => {return {
                name: {
                    'fr': 'Dévastateur',
                    'en': 'Devastating'
                },
                description: {
                  'fr':'Ignore le malus lié aux couverts et aux terrains (pas de Couvert au tir et/ou pas de malus au mouvement).',
                  'en': 'not yet translated'
                }
            }},
            inspiring: () => {return {
                name: {
                    'fr': 'Inspiration',
                    'en': 'Inspiring'
                },
                description: {
                    'fr': 'Chaque test de moral contre les unités de son camps à X pouces et moins (unité porteuse elle-même incluse) doit être réalisé avec <em>Avantage</em>',
                    'en': 'not yet translated'
                },
            }},
            range: (number) => {return {
                name: {
                    'fr': `Portée(${number})`,
                    'en': `Range(${number})`,
                },
                description: {
                    'fr': `Portée efficace de ${number} pouces. L'unité peut tirer jusqu'à double portée (${number*2}") avec un malus de -1 pour toucher, et jusqu'à triple portée (${number*3}") avec un malus de -2 pour toucher. Si le jet requis dépasse 6+, le tir devient impossible.`,
                    'en': 'not yet translated'
                }
            }},
            powerfull: (number) => {return {
                name: {
                    'fr': `Puissant($number)`,
                    'en': `Powerful(${number})`,
                },
                description: {
                    'fr': `Réduisez la valeur de <em>Défense<em> de l'unité adverse de ${number} (sans pouvoir descendre en dessous de 1). Peut être accompagné d'un qualificatif d'application (Mêlée ou Tir). En l'absence de qualificatif, s'applique pour tous les jets pour blesser.`,
                    'en': 'not yet translated'
                }
            }}
        },
        armies : [
            {
                id: 'CONFEDERATES',
                name: { 'fr': 'La Confédération', 'en': 'The Confederate' },
                listEntries: [
                    {
                        id: 'ARTILLERY',
                        name: { 'fr': 'Artilleurs', 'en': 'Artillery' },
                        type: { 'fr':  'Machine de guerre', 'en': 'War Engine'},
                        profile: {
                            speed:   '10',
                            shoot:   '4',
                            combat:  '-',
                            defense: '2',
                            // capacities: [
                            //     Regiment.gameData.capacities.devastating(),
                            //     Regiment.gameData.capacities.inspiring(),
                            //     Regiment.gameData.capacities.range(12),
                            //     Regiment.gameData.capacities.powerfull(2)
                            // ],
                            sizes: {
                                'large' : {
                                    attacks: '10',
                                    nerve: '5'
                                }
                            },
                            options: [],
                            description: { 'fr': 'BOOM !', 'en': 'BOOM !'}
                        }
                    }
                ]
            },
            {
                id: 'DWARVEN_KINGDOMS',
                name: { 'fr': 'Les Royaumes Nains', 'en' : 'The Dwarven Kingdoms' },
                listEntries: [

                ]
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
        return element[`${State.getLanguage()}`];
    }

    static #localizationKey(path) {
        return '@' + path.join('.') + '@';
    }

    static army(id) {
        return Regiment.gameData.armies.find(army => army.id === id);
    }
}