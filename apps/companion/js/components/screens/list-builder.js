/**
 * Lets the user build an army list: choose an army, then the units that compose it.
 *
 * TODO: work in progress, only army selection and the display of its units are implemented.
 */
class ListBuilder extends HTMLElement {
    static observedAttributes = ["army_id"];

    constructor() {
        super();
        let armyId = State.getScreenState() && State.getScreenState().hasOwnProperty('selectedArmy') ? State.getScreenState()['selectedArmy'] : '';
         if (armyId) this.#setArmy(armyId);
    }

    #setArmy(id) {
        let army = Regiment.army(id);
        this.army = army;
        State.setScreenState('selectedArmy', army.id);
    }

    connectedCallback() {
        this.render();
    }

    attributeChangedCallback(name, oldValue, newValue) {
        if (name === 'army_id' && newValue !== oldValue) {
            this.#setArmy(newValue);
        }
        if (oldValue !== newValue) {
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
        if (!this.army) {
            this.renderArmySelector();
        } else {
            this.renderListBuilder();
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
    const rows = this.army.listEntries.map(entry => {
      const costs = Object.values(entry.profile.sizes)
        .map(s => s.points)
        .filter(p => p !== undefined);
      const price = costs.length ? costs.join(' / ') + ' pts' : '?';

      // FIXME: the unit type is always blank, entry.type is an identifier whose label is in gameData.libelles.type.
      return `<li>
            <strong>${Regiment.localized(entry.name)}</strong>
            <span style="color:#888; margin-left:0.5em;">${Regiment.localized(entry.type)}</span>
            <span style="float:right; font-weight:bold;">${price}</span>
        </li>`;
    }).join('');

    this.innerHTML = ListBuilder.style + `
        <h2>${Regiment.localized(this.army.name)}</h2>
        <ul style="max-width:800px; width:100%; padding:0; list-style:none; text-align:left;">
                        ${rows}
                    </ul>
        `;
    }
}

customElements.define('list-builder', ListBuilder);
