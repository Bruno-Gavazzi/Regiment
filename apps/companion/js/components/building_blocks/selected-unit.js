class SelectedUnit extends UnitProfile {
    connectedCallback() {
        this.#select({
            unitId: this.getAttribute('unit'),
            sizeId: this.getAttribute('size'),
            optionIds: this.getAttribute('options').split(' ').filter(Boolean),
        });
    }

    static style = UnitProfile.style + `
    <style>
        selected-unit .remove {
            position: absolute;
            right: 0;
            width: 44px;
            height: 44px;
            padding: 0;
            border: none;
            background: none;
            color: inherit;
            font-size: 24px;
            cursor: pointer;
        }

        selected-unit .remove:hover {
            background-color: rgba(0, 0, 0, 0.1);
        }

        selected-unit .size {
            display: flex;
            flex-wrap: wrap;
            align-items: center;
            gap: 4px 8px;
        }

        selected-unit select {
            min-height: 44px;
            padding: 4px;
            border: 1px solid black;
            border-radius: 0;
            background: white;
            color: inherit;
            font-family: inherit;
            font-size: max(16px, 1em);
        }

        selected-unit .option {
            display: flex;
            align-items: center;
            gap: 8px;
            min-height: 44px;
            padding-right: 8px;
            font-style: italic;
            cursor: pointer;
        }

        selected-unit .option input {
            flex: none;
            width: 20px;
            height: 20px;
            margin: 0;
        }

        selected-unit .option .cost {
            margin-left: auto;
            white-space: nowrap;
        }
    </style>
    `;

    bindEvents() {
        this.querySelector('.remove').addEventListener('click', () => {
            this.dispatchEvent(new CustomEvent(State.events.REMOVED_UNIT.name, { bubbles: true }));
        });
        this.querySelector('select')?.addEventListener('change', event => {
            this.#change(Regiment.withSize(this.selection, event.target.value));
        });
        this.querySelectorAll('.option input').forEach(input => {
            input.addEventListener('change', () => {
                this.#change(Regiment.withOption(this.selection, input.value, input.checked));
            });
        });
    }

    renderAction() {
        return Screens.iconButton('remove', 'trash', Regiment.label('selected-unit', 'REMOVE'));
    }

    renderSizes() {
        const { sizes } = this.unit.profile;
        const selected = sizes.find(size => size.id === this.selection.sizeId);
        const name = sizes.length === 1 ? this.sizeName(selected) : `
            <div class="size">
                <select aria-label="${Regiment.label('unit-profile', 'FORMAT')}">
                    ${sizes.map(size => `
                        <option value="${size.id}" ${size === selected ? 'selected' : ''}>${Regiment.localized(size.name)}</option>
                    `).join('')}
                </select>
                <span>${this.sizeBase(selected)}</span>
            </div>
        `;
        return this.renderSize(selected, name, Regiment.unitPoints(this.selection));
    }

    renderDetails() {
        return this.#renderOptions() + this.renderAbilities();
    }

    #renderOptions() {
        const { sizeId, optionIds } = this.selection;
        return this.renderSection('options', Regiment.availableOptions(this.selection).map(option => `
            <label class="option">
                <input type="checkbox" value="${option.id}" ${optionIds.includes(option.id) ? 'checked' : ''}>
                <span>${Regiment.optionLabel(option)}</span>
                <span class="cost">+${option.costs[sizeId]} pts</span>
            </label>
        `).join(''));
    }

    #select(selection) {
        this.selection = selection;
        this.unit = Regiment.selectedUnit(selection);
        this.render();
    }

    #change(selection) {
        this.#select(selection);
        this.dispatchEvent(new CustomEvent(State.events.CHANGED_UNIT.name, { bubbles: true, detail: selection }));
    }
}

customElements.define('selected-unit', SelectedUnit);
