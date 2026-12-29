/**
 * Lets the user edit one of their army lists: choose the units that compose it.
 * Creating a list, or choosing which one to edit, belongs to the list selector.
 *
 * TODO: work in progress, only the units available to the army are displayed.
 * TODO: once units can be added, save the list with its points through State.saveArmyList().
 */
class ListBuilder extends HTMLElement {
    connectedCallback() {
        this.list = State.armyList(State.getScreenState()['listId']);
        this.army = Regiment.army(this.list.armyId);
        this.render();
    }

    static style = `
    <style>
        list-builder {
            display: flex;
            flex-direction: column;
            align-items: center;
        }

        list-builder > ul {
            box-sizing: border-box;
            width: 100%;
            max-width: 800px;
            padding: 0 8px;
            list-style: none;
        }

        list-builder > ul > li {
            margin-bottom: 16px;
        }
    </style>
    `;

    render() {
        const profiles = this.army.listEntries
            .map(entry => `<li><unit-profile unit="${entry.id}"></unit-profile></li>`).join('');

        this.innerHTML = ListBuilder.style + `
            <h2>${Screens.escapeHtml(this.list.name)}</h2>
            <div>${Regiment.localized(this.army.name)}</div>
            <ul>${profiles}</ul>
        `;
    }
}

customElements.define('list-builder', ListBuilder);
