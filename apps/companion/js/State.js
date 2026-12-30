/**
 * Contains relevant data about the state of what the user does.
 * This model allows the view components to focus only on displaying the data.
 * Their transition and state is managed here.
 *
 * @implNote : The state was considered unique within the application, hence the choice to make all access to it static.
 * It otherwise would have been needed to reference it from the Root of the app, and reference it deep down to all children
 * nodes, which would have change rendering flow from :
 * > this.innerHtml = `
 * >    <div class='container'>
 * >        <content></content>
 * >    </div>`;
 * to something like :
 * > let content = new Content(this.state);
 * > this.innerHtml = `<div class='container'></div>`
 * > this.querySelector('.container').appendChild(content);
 * And, it felt less explicit. So, considering the application State IS unique, access have been made static for the sake
 * of rendering method simplicity.
 */
class State {
    /** List application events that user might trigger. */
    static events = {
        SELECTED_LANGUAGE: { name: 'selectedLanguage'},
        ADDED_UNIT: { name: 'addedUnit' },
        CHANGED_UNIT: { name: 'changedUnit' },
        REMOVED_UNIT: { name: 'removedUnit' },
    }

    static #supportedLanguages = ['fr', 'en'];
    selectedLanguage = localStorage.getItem('selectedLanguage') || 'fr';
    static getLanguage() {
        return localStorage.getItem('selectedLanguage') || 'fr';
    }
    static setLanguage(langCode) {
        if (State.#supportedLanguages.indexOf(langCode) === -1) { throw `lang ${langCode} is not supported`; }
        localStorage.setItem('selectedLanguage', langCode);
    }

    static armyLists() {
        return JSON.parse(localStorage.getItem('armyLists') || '[]');
    }
    static armyList(id) {
        return State.armyLists().find(list => list.id === id) || null;
    }
    static createArmyList(name, armyId) {
        return State.saveArmyList({ id: String(Date.now()), name, armyId, units: [] });
    }
    static saveArmyList(list) {
        const saved = { ...list, lastEdit: new Date().toISOString() };
        const others = State.armyLists().filter(other => other.id !== list.id);
        localStorage.setItem('armyLists', JSON.stringify([...others, saved]));
        return saved;
    }
    static deleteArmyList(id) {
        localStorage.setItem('armyLists', JSON.stringify(State.armyLists().filter(list => list.id !== id)));
    }

    static #screenState = {};
    static getScreenState() { return this.#screenState }
    static resetScreenState(initialState = {}) { this.#screenState = { ...initialState }; }
    static setScreenState(key, value) { this.#screenState[`${key}`] = value; }

}