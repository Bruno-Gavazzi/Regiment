class LanguageSelector extends HTMLElement {
    static LANGUAGES = [
        { code: 'fr', label: 'FR' },
        { code: 'en', label: 'EN' }
    ];

    static getLanguage() {
        return localStorage.getItem('selectedLanguage') || 'fr';
    }

    _selected;

    constructor() {
        super();
        this._selected = LanguageSelector.getLanguage();
    }

    connectedCallback() {
        this.render();
    }

    set selected(langCode) {
        if (this._selected !== langCode) {
            this._selected = langCode;
            this.setLanguage(langCode);
            this.render();
            this.dispatchEvent(new CustomEvent(Regiment.events.SELECTED_LANGUAGE.name, {
                bubbles: true,
                composed: true
            }));
        }
    }

    setLanguage(langCode) {
        localStorage.setItem('selectedLanguage', langCode);
    }

    static style = `
        <style>
            language-selector {
                display: flex;
                border-radius: 8px;
                overflow: hidden;
            }
            
            language-selector button {
                padding: 8px 16px;
                border: none;
            }
            
            language-selector button.selected {
                background-color: lightgray;
            }
            
            language-selector button.unselected {
                cursor: pointer;
                background-color: #2a2a3e;
            }
            
            language-selector button.unselected:hover {
                background-color: white;
            }
        </style>
    `

    render() {
        this.innerHTML = LanguageSelector.style + LanguageSelector.LANGUAGES.map(lang => {
            const activeClass = lang.code === this._selected ? 'selected' : 'unselected';
            return `<button data-lang="${lang.code}" class="${activeClass}">${lang.label}</button>`;
        }).join('');

        this.querySelectorAll('button').forEach(btn => {
            btn.addEventListener('click', () => {
                this.selected = btn.dataset.lang;
            });
        });
    }
}

customElements.define('language-selector', LanguageSelector);

