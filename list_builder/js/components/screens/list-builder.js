class ListBuilder extends HTMLElement {
    static observedAttributes = ["army_id"];

    constructor() {
        super();
    }

    connectedCallback() {
        this.render();
    }

    attributeChangedCallback(name, oldValue, newValue) {
        if (name === 'army_id') {
            this.army = Regiment.army(newValue);
            this.render();
        }
    }

    static style = `
    <style>
        list-builder {
            display: flex;
            flex-direction: column;
            align-items: center;
        }
    
        list-builder button {
            border-radius: 8px;
            overflow: hidden;
            font-size: large;
            padding: 8px 16px;
            border: none;
            margin: 5px;
            max-width: 800px;
            width: stretch;
            cursor: pointer;
        }
        
        list-builder button:hover {
            background-color: lightgray;
        }
    </style>
    `;

    render() {
        if (this.getAttribute('army_id')) {
            this.renderListBuilder();
        } else {
            this.renderArmySelector();
        }
    }

    renderArmySelector() {
        let armyButtons = Regiment.armyList().sort((a, b) => a.name.localeCompare(b.name))
            .map(army => `<button value="${army.id}">${army.name}</button>`).join('');

        this.innerHTML = ListBuilder.style + `
            <h2>${Regiment.label('new-army-selector', 'title')}</h2>
            ${armyButtons}
        `;

        this.querySelectorAll('button').forEach(button => {
            button.addEventListener('click', () => {this.setAttribute('army_id', button.value);});
        })
    }

    renderListBuilder() {
        this.innerHTML = ListBuilder.style + `
        <h2>${Regiment.localized(this.army.name)}</h2>
        `
    }
}

customElements.define('list-builder', ListBuilder);
