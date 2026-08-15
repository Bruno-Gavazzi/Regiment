class NewArmySelector extends HTMLElement {
    constructor() {
        super();
    }

    connectedCallback() {
        this.render();
    }

    static style = `
    <style>
        new-army-selector {
            display: flex;
            flex-direction: column;
            align-items: center;
        }
    
        new-army-selector button {
            border-radius: 8px;
            overflow: hidden;
            font-size: large;
            padding: 8px 16px;
            border: none;
            margin: 5px;
            max-width: 800px;
            width: stretch;
        }
        
        new-army-selector button:hover {
            background-color: lightgray;
            cursor: pointer;
        }
    </style>
    `;

    render() {
        let armyButtons = Regiment.armiesNames().sort().map(name => `<button>${name}</button>`).join('');

        this.innerHTML = NewArmySelector.style + `
            <h2>${Regiment.label('new-army-selector', 'title')}</h2>
            ${armyButtons}
        `;
    }
}

customElements.define('new-army-selector', NewArmySelector);
