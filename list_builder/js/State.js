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

    static #screenState = {};
    static getScreenState() { return this.#screenState }
    static resetScreenState() { this.#screenState = {}}
    static setScreenState(key, value) { this.#screenState[`${key}`] = value; }

}