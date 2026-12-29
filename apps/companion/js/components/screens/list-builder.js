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
            flex-direction: column;
            align-items: center;
            overflow-anchor: none;
        }

        list-builder .summary,
        list-builder > ul {
            box-sizing: border-box;
            width: 100%;
            max-width: 800px;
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
            margin-top: 16px;
            padding: 8px;
            border-bottom: 2px solid black;
            background: white;
            font-size: large;
            font-weight: bold;
        }

        list-builder .selection > li {
            display: flex;
            flex-wrap: wrap;
            align-items: center;
            gap: 8px;
            padding: 8px 0;
            border-bottom: 1px solid #ddd;
        }

        list-builder .selection .description {
            flex: 1;
            min-width: 0;
            display: flex;
            flex-wrap: wrap;
            align-items: center;
            gap: 4px 8px;
        }

        list-builder .selection .name {
            flex: 1 1 200px;
            font-weight: bold;
        }

        list-builder .selection .size {
            box-sizing: border-box;
            width: 180px;
        }

        list-builder .selection select,
        list-builder .selection .remove {
            min-height: 44px;
            border-radius: 8px;
            font-size: large;
        }

        list-builder .selection select {
            padding: 8px;
            border: 1px solid #ccc;
            background: white;
        }

        list-builder .selection .remove {
            padding: 8px 16px;
            border: none;
            cursor: pointer;
        }

        list-builder .selection .remove:hover {
            background-color: lightgray;
        }

        list-builder .selection .points {
            min-width: 60px;
            text-align: right;
        }

        list-builder .selection .options {
            flex: 1 0 100%;
        }

        list-builder .selection .option {
            display: flex;
            align-items: center;
            gap: 8px;
            min-height: 44px;
            cursor: pointer;
        }

        list-builder .selection .option input {
            flex: none;
            width: 20px;
            height: 20px;
            margin: 0;
        }

        list-builder .selection .cost {
            margin-left: auto;
            white-space: nowrap;
        }

        list-builder .available > li {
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
            <div class="summary" role="status"></div>
            <ul class="selection"></ul>
            <h2>${Regiment.label('list-builder', 'AVAILABLE_UNITS')}</h2>
            <ul class="available">${profiles}</ul>
        `;
        this.#renderSelection();
    }

    #renderSelection() {
        const { units } = this.list;
        this.querySelector('.summary').innerHTML = `
            <span>${Regiment.label('list-builder', 'UNITS')} (${units.length})</span>
            <span>${Regiment.listPoints(this.list)} pts</span>
        `;

        const selection = this.querySelector('.selection');
        selection.innerHTML = units.map(unit => this.#renderUnit(unit)).join('')
            || `<li>${Regiment.label('list-builder', 'NO_UNIT')}</li>`;

        units.forEach((unit, index) => {
            const row = selection.children[index];
            row.querySelector('select')?.addEventListener('change', event => {
                unit.sizeId = event.target.value;
                unit.optionIds = Regiment.validOptionIds(unit);
                this.#update();
            });
            row.querySelectorAll('.option input').forEach(input => {
                input.addEventListener('change', () => {
                    this.#toggleOption(unit, input.value, input.checked);
                    this.#update();
                });
            });
            row.querySelector('.remove').addEventListener('click', () => {
                units.splice(index, 1);
                this.#update();
            });
        });
    }

    #renderUnit(unit) {
        const { name, profile } = Regiment.unit(unit.unitId);
        const sizes = profile.sizes.map(size =>
            `<option value="${size.id}" ${size.id === unit.sizeId ? 'selected' : ''}>${Regiment.localized(size.name)}</option>`
        ).join('');
        const size = profile.sizes.length > 1
            ? `<select class="size" aria-label="${Regiment.label('unit-profile', 'FORMAT')}">${sizes}</select>`
            : `<span class="size">${Regiment.localized(profile.sizes[0].name)}</span>`;

        return `<li>
            <div class="description">
                <span class="name">${Regiment.localized(name)}</span>
                ${size}
            </div>
            <span class="points">${Regiment.unitPoints(unit) || '?'} pts</span>
            ${Screens.iconButton('remove', 'trash', Regiment.label('list-builder', 'REMOVE'))}
            ${this.#renderOptions(unit)}
        </li>`;
    }

    #renderOptions(unit) {
        const options = Regiment.availableOptions(unit);
        if (!options.length) return '';

        return `<div class="options">${options.map(option => `
            <label class="option">
                <input type="checkbox" value="${option.id}" ${unit.optionIds.includes(option.id) ? 'checked' : ''}>
                <span>${Regiment.optionLabel(option)}</span>
                <span class="cost">+${option.costs[unit.sizeId]} pts</span>
            </label>`).join('')}
        </div>`;
    }

    #toggleOption(unit, optionId, isSelected) {
        const { conflicts } = Regiment.availableOptions(unit).find(option => option.id === optionId);
        unit.optionIds = unit.optionIds.filter(id => id !== optionId && !(isSelected && conflicts.includes(id)));
        if (isSelected) unit.optionIds.push(optionId);
    }

    #add(unitId) {
        const main = this.closest('main');
        const catalogue = this.querySelector('.available');
        const previousTop = catalogue.getBoundingClientRect().top;

        this.list.units.push({ unitId, sizeId: Regiment.unit(unitId).profile.sizes[0].id, optionIds: [] });
        this.#update();

        // The selection grows above the catalogue: keep the profile the user just tapped under their finger.
        main.scrollTop += catalogue.getBoundingClientRect().top - previousTop;
    }

    #update() {
        this.list = State.saveArmyList(this.list);
        this.#renderSelection();
    }
}

customElements.define('list-builder', ListBuilder);
