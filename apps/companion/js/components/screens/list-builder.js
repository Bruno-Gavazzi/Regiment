/**
 * Lets the user edit one of their army lists: choose the units that compose it, their format and their options, and
 * follow its cost.
 * Creating a list, or choosing which one to edit, belongs to the list selector.
 */
class ListBuilder extends HTMLElement {
    connectedCallback() {
        this.list = State.armyList(State.getScreenState()['listId']);
        this.army = Regiment.army(this.list.armyId);
        this.list.units = Regiment.validUnits(this.list);
        this.render();
        this.addEventListener(State.events.ADDED_UNIT.name, event => this.#add(event.detail.unitId));
    }

    static style = `
    <style>
        list-builder {
            display: flex;
            gap: 16px;
            height: 100%;
            max-width: 1616px;
            margin: 0 auto;
            overflow-anchor: none;
        }

        list-builder > section {
            flex: 1;
            min-width: 0;
            overflow-y: auto;
        }

        /* A right-to-left box has its scrollbar on the left, its content stays left-to-right. */
        list-builder > .catalogue {
            direction: rtl;
        }

        list-builder > .catalogue > * {
            direction: ltr;
        }

        list-builder h2,
        list-builder .army {
            text-align: center;
        }

        list-builder .selection,
        list-builder .available {
            margin: 0;
            padding: 0 8px;
            list-style: none;
        }

        list-builder .summary {
            position: sticky;
            top: 0;
            z-index: 1;
            display: flex;
            justify-content: space-between;
            margin: 16px 0;
            padding: 8px;
            border-bottom: 2px solid black;
            background: white;
            font-size: large;
            font-weight: bold;
        }

        list-builder .selection > li,
        list-builder .available > li {
            margin-bottom: 16px;
        }

        @media ${Screens.SMALL_SCREEN} {
            list-builder {
                flex-direction: column;
                gap: 0;
                height: auto;
            }

            /* Without a box of its own, the list lets its summary stick while the catalogue scrolls. */
            list-builder > .list {
                display: contents;
            }

            list-builder > .catalogue {
                order: 1;
                overflow-y: visible;
            }
        }
    </style>
    `;

    render() {
        const profiles = this.army.listEntries
            .map(entry => `<li><unit-profile unit="${entry.id}"></unit-profile></li>`).join('');

        this.innerHTML = ListBuilder.style + `
            <section class="catalogue">
                <h2>${Regiment.label('list-builder', 'AVAILABLE_UNITS')}</h2>
                <ul class="available">${profiles}</ul>
            </section>
            <section class="list">
                <h2>${Screens.escapeHtml(this.list.name)}</h2>
                <div class="army">${Regiment.localized(this.army.name)}</div>
                <div class="summary" role="status"></div>
                <ul class="selection"></ul>
            </section>
        `;
        this.#renderSelection();
    }

    #renderSummary() {
        this.querySelector('.summary').innerHTML = `
            <span>${Regiment.label('list-builder', 'UNITS')} (${this.list.units.length})</span>
            <span>${Regiment.listPoints(this.list)} pts</span>
        `;
    }

    #renderSelection() {
        const { units } = this.list;
        this.#renderSummary();

        const selection = this.querySelector('.selection');
        selection.innerHTML = units.map(unit => this.#renderUnit(unit)).join('')
            || `<li>${Regiment.label('list-builder', 'NO_UNIT')}</li>`;

        selection.querySelectorAll('selected-unit').forEach((element, index) => {
            element.addEventListener(State.events.CHANGED_UNIT.name, event => {
                units[index] = event.detail;
                this.#save();
                this.#renderSummary();
            });
            element.addEventListener(State.events.REMOVED_UNIT.name, () => {
                units.splice(index, 1);
                this.#update();
            });
        });
    }

    #renderUnit({ unitId, sizeId, optionIds }) {
        return `<li><selected-unit unit="${unitId}" size="${sizeId}" options="${optionIds.join(' ')}"></selected-unit></li>`;
    }

    #add(unitId) {
        const main = this.closest('main');
        const catalogue = this.querySelector('.catalogue');
        const list = this.querySelector('.list');
        const previousTop = catalogue.getBoundingClientRect().top;

        this.list.units.push({ unitId, sizeId: Regiment.unit(unitId).profile.sizes[0].id, optionIds: [] });
        this.#update();

        // On a small screen the list grows above the catalogue: keep the profile the user just tapped under their finger.
        main.scrollTop += catalogue.getBoundingClientRect().top - previousTop;
        list.scrollTop = list.scrollHeight;
    }

    #save() {
        this.list = State.saveArmyList(this.list);
    }

    #update() {
        this.#save();
        this.#renderSelection();
    }
}

customElements.define('list-builder', ListBuilder);
