/**
 * Lets the user find the army lists saved on this device, pick the one to edit, delete one, or start a new one.
 * The content of a list is edited in the list builder, not here.
 */
class ListSelector extends HTMLElement {
    connectedCallback() {
        this.render();
    }

    get #isCreating() {
        return !!State.getScreenState()['newList'];
    }

    saveState() {
        if (!this.#isCreating) return;
        State.setScreenState('newList', {
            name: this.querySelector('[name="name"]').value,
            armyId: this.querySelector('[name="army"]').value,
        });
    }

    static style = `
    <style>
        list-selector {
            display: flex;
            flex-direction: column;
            align-items: center;
        }

        list-selector ul,
        list-selector form {
            box-sizing: border-box;
            width: 100%;
            max-width: 800px;
            margin: 0;
            padding: 0 8px;
        }

        list-selector li {
            display: flex;
            align-items: center;
            justify-content: space-between;
            gap: 8px;
            padding: 8px 0;
            border-bottom: 1px solid #ddd;
        }

        list-selector .summary {
            min-width: 0;
            overflow-wrap: anywhere;
        }

        list-selector .name {
            font-weight: bold;
        }

        list-selector .metadata {
            font-size: small;
            color: #666;
        }

        list-selector form {
            display: flex;
            flex-direction: column;
            gap: 8px;
        }

        list-selector input,
        list-selector select,
        list-selector button {
            box-sizing: border-box;
            min-height: 44px;
            padding: 8px 16px;
            border-radius: 8px;
            font-size: large;
        }

        list-selector input,
        list-selector select {
            width: 100%;
            border: 1px solid #ccc;
            background: white;
        }

        list-selector button {
            border: none;
            cursor: pointer;
        }

        list-selector button:hover {
            background-color: lightgray;
        }

        list-selector .actions {
            flex: none;
            display: flex;
            gap: 8px;
        }

        list-selector .new {
            width: calc(100% - 16px);
            max-width: 784px;
            margin-top: 16px;
        }
    </style>
    `;

    render() {
        this.innerHTML = ListSelector.style + `
            <h2>${Regiment.label('list-selector', 'MY_LISTS')}</h2>
            ${this.#renderLists()}
            ${this.#isCreating ? this.#renderForm() : this.#renderNewButton()}
        `;

        this.querySelectorAll('.edit').forEach(button => {
            button.addEventListener('click', () => this.#edit(button.value));
        });
        this.querySelectorAll('.delete').forEach(button => {
            button.addEventListener('click', () => this.#delete(button.value));
        });

        if (this.#isCreating) {
            this.#initForm();
        } else {
            this.querySelector('.new').addEventListener('click', () => {
                State.setScreenState('newList', { name: '', armyId: '' });
                this.render();
                this.querySelector('[name="name"]').focus();
            });
        }
    }

    #initForm() {
        const { name, armyId } = State.getScreenState()['newList'];
        this.querySelector('[name="name"]').value = name;
        this.querySelector('[name="army"]').value = armyId;

        this.querySelector('.cancel').addEventListener('click', () => {
            State.resetScreenState();
            this.render();
        });
        this.querySelector('form').addEventListener('submit', event => {
            event.preventDefault();
            const { name, army } = event.target.elements;
            this.#edit(State.createArmyList(name.value.trim(), army.value).id);
        });
    }

    #renderLists() {
        const lists = State.armyLists().sort((a, b) => b.lastEdit.localeCompare(a.lastEdit));
        if (!lists.length) return `<p>${Regiment.label('list-selector', 'NO_LIST')}</p>`;

        const editLabel = Regiment.label('list-selector', 'EDIT');
        const deleteLabel = Regiment.label('list-selector', 'DELETE');
        const rows = lists.map(list => {
            const lastEdit = new Date(list.lastEdit).toLocaleDateString(State.getLanguage(), { dateStyle: 'medium' });
            return `<li>
                <div class="summary">
                    <div class="name">${Screens.escapeHtml(list.name)}</div>
                    <div class="metadata">${Regiment.armyName(list.armyId)} · ${list.points} pts · ${lastEdit}</div>
                </div>
                <div class="actions">
                    <button class="edit" value="${list.id}" title="${editLabel}" aria-label="${editLabel}">
                        <i class="fa-solid fa-pencil"></i>
                    </button>
                    <button class="delete" value="${list.id}" title="${deleteLabel}" aria-label="${deleteLabel}">
                        <i class="fa-solid fa-trash"></i>
                    </button>
                </div>
            </li>`;
        }).join('');
        return `<ul>${rows}</ul>`;
    }

    #renderNewButton() {
        const label = Regiment.label('list-selector', 'NEW_LIST');
        return `<button class="new" title="${label}" aria-label="${label}"><i class="fa-solid fa-plus"></i></button>`;
    }

    #renderForm() {
        const armies = Regiment.armies().sort((a, b) => a.name.localeCompare(b.name))
            .map(army => `<option value="${army.id}">${army.name}</option>`).join('');
        const nameLabel = Regiment.label('list-selector', 'NAME');

        return `<h2>${Regiment.label('list-selector', 'NEW_LIST')}</h2>
        <form>
            <input name="name" required pattern=".*\\S.*" maxlength="80" autocomplete="off" placeholder="${nameLabel}" aria-label="${nameLabel}">
            <select name="army" required aria-label="${Regiment.label('list-selector', 'CHOOSE_ARMY')}">
                <option value="" disabled>${Regiment.label('list-selector', 'CHOOSE_ARMY')}</option>
                ${armies}
            </select>
            <button>${Regiment.label('list-selector', 'CREATE')}</button>
            <button type="button" class="cancel">${Regiment.label('list-selector', 'CANCEL')}</button>
        </form>`;
    }

    #delete(listId) {
        const { name } = State.armyList(listId);
        if (!confirm(`${Regiment.label('list-selector', 'CONFIRM_DELETE')}\n\n${name}`)) return;
        this.saveState();
        State.deleteArmyList(listId);
        this.render();
    }

    #edit(listId) {
        CompanionApp.getInstance().navigateTo('list-builder', { listId });
    }
}

customElements.define('list-selector', ListSelector);
