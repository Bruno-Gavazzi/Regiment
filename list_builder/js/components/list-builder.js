class ListBuilder extends HTMLElement {
    constructor() {
        super();
    }

    connectedCallback() {
        this.render();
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
        let armyButtons = Regiment.armyList().sort((a, b) => a.name.localeCompare(b.name))
            .map(army => `<button value="${army.id}">${army.name}</button>`).join('');

        this.innerHTML = ListBuilder.style + `
            <h2>${Regiment.label('new-army-selector', 'title')}</h2>
            ${armyButtons}
        `;
    }
}

customElements.define('list-builder', ListBuilder);
