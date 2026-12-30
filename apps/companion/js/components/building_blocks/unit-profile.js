class UnitProfile extends HTMLElement {
    connectedCallback() {
        this.unit = Regiment.unit(this.getAttribute('unit'));
        this.render();
    }

    // Scoped to a class rather than to the tag: the components extending this one share its look.
    static style = `
    <style>
        .unit-profile {
            display: block;
            container-type: inline-size;
            border: 2px solid black;
            background: white top / cover no-repeat;
            color: black;
            font-family: Tinos, 'Times New Roman', serif;
        }

        .unit-profile table {
            width: 100%;
            table-layout: fixed;
            border-collapse: collapse;
            background-color: rgba(255, 255, 255, 0.7);
            font-size: clamp(15px, 2.75cqi, 22px);
        }

        .unit-profile th,
        .unit-profile td {
            padding: 4px 0;
            text-align: center;
        }

        .unit-profile th {
            font-family: Anton, Impact, sans-serif;
            font-weight: normal;
        }

        .unit-profile col:first-child {
            width: 34%;
        }

        .unit-profile tr > :first-child {
            padding-left: 8px;
            text-align: left;
        }

        .unit-profile tr > :last-child {
            padding-right: 8px;
        }

        .unit-profile tr > .name {
            border-bottom: 2px solid black;
            background-color: rgba(255, 255, 255, 0.6);
            font-size: clamp(24px, 5.5cqi, 44px);
            line-height: 1.1;
            text-align: center;
        }

        .unit-profile .title {
            position: relative;
            display: flex;
            align-items: center;
            justify-content: center;
            min-height: 44px;
            padding: 0 48px;
        }

        .unit-profile plus-button {
            position: absolute;
            right: 0;
        }

        .unit-profile tbody + tbody {
            border-top: 2px solid rgba(102, 102, 102, 0.46);
        }

        .unit-profile tbody.description {
            border-top: none;
        }

        .unit-profile ul {
            margin: 0;
            padding: 0 8px;
            list-style: none;
            font-style: italic;
        }

        .unit-profile ul li::before {
            content: '· ';
        }

        .unit-profile tr > .lore {
            padding-top: 24px;
            overflow-wrap: anywhere;
            font-style: italic;
            text-align: justify;
        }
    </style>
    `;

    render() {
        const { name, type, height, illustration, profile } = this.unit;

        this.classList.add('unit-profile');
        this.style.backgroundImage = illustration ? `url("${illustration}")` : '';
        this.innerHTML = this.constructor.style + `
            <table>
                <colgroup><col><col span="4"></colgroup>
                <thead>
                    <tr><th class="name" colspan="5">
                        <div class="title">
                            ${Regiment.localized(name)}
                            ${this.renderAction()}
                        </div>
                    </th></tr>
                </thead>
                <tbody>
                    ${this.#renderRow('th', [
                        Regiment.label('unit-profile', 'TYPE'),
                        Regiment.bundleLabel('combat'),
                        Regiment.bundleLabel('tir'),
                        Regiment.bundleLabel('defense'),
                        Regiment.label('unit-profile', 'MOVEMENT'),
                    ])}
                    ${this.#renderRow('td', [
                        `${Regiment.localized(type)} · ${Regiment.bundleLabel('taille')}&nbsp;${height}`,
                        profile.combat,
                        profile.shoot,
                        profile.defense,
                        profile.speed,
                    ])}
                </tbody>
                <tbody>
                    ${this.#renderRow('th', [
                        Regiment.label('unit-profile', 'FORMAT'),
                        Regiment.bundleLabel('attaques'),
                        Regiment.bundleLabel('moral'),
                        Regiment.bundleLabel('pu_court'),
                        Regiment.label('unit-profile', 'COST'),
                    ])}
                    ${this.renderSizes()}
                </tbody>
                ${this.renderDetails()}
            </table>
        `;

        this.bindEvents();
    }

    bindEvents() {
        this.querySelector('plus-button').addEventListener('click', () => {
            this.dispatchEvent(new CustomEvent(State.events.ADDED_UNIT.name, {
                bubbles: true,
                detail: { unitId: this.unit.id },
            }));
        });
    }

    renderAction() {
        return `<plus-button label="${Regiment.label('unit-profile', 'ADD')}"></plus-button>`;
    }

    renderSizes() {
        return this.unit.profile.sizes.map(size => this.renderSize(size, this.sizeName(size), size.points)).join('');
    }

    renderSize(size, name, points) {
        return this.#renderRow('td', [name, size.attacks, size.nerve, size.strength, points ? `${points} pts` : '?']);
    }

    sizeName(size) {
        return `${Regiment.localized(size.name)} ${this.sizeBase(size)}`;
    }

    sizeBase({ base }) {
        return `(${base.replaceAll(' ', '')})`;
    }

    renderDetails() {
        return this.renderAbilities()
            + this.renderSection('options', this.#renderItems(this.unit.options.map(option => this.#optionText(option))))
            + this.#renderLore();
    }

    renderAbilities() {
        return this.renderSection('capacites', this.#renderItems(this.unit.abilities.map(ability => this.#abilityText(ability))));
    }

    #renderLore() {
        const lore = Regiment.localized(this.unit.description);
        return lore ? `<tbody class="description"><tr><td class="lore" colspan="5">${lore}</td></tr></tbody>` : '';
    }

    #renderRow(tag, cells) {
        return `<tr>${cells.map(cell => `<${tag}>${cell}</${tag}>`).join('')}</tr>`;
    }

    #renderItems(items) {
        return items.length ? `<ul>${items.map(item => `<li>${item}</li>`).join('')}</ul>` : '';
    }

    renderSection(titleKey, content) {
        if (!content) return '';
        return `<tbody>
            <tr><th colspan="5">${Regiment.bundleLabel(titleKey)}</th></tr>
            <tr><td colspan="5">${content}</td></tr>
        </tbody>`;
    }

    #abilityText({ name, value, qualifier }) {
        const details = [value, qualifier && Regiment.label('unit-profile', 'QUALIFIER', qualifier)].filter(Boolean);
        return Regiment.localized(name) + (details.length ? ` (${details.join(', ')})` : '');
    }

    #optionText(option) {
        const { costs } = option;
        const { sizes } = this.unit.profile;
        const pricedSizes = sizes.filter(size => costs[size.id] !== undefined);
        const price = pricedSizes.map(size => costs[size.id]).join('/');
        const sizeNames = sizes.length > 1
            ? ` (${pricedSizes.map(size => Regiment.localized(size.name)).join('/')})`
            : '';

        return `${Regiment.optionLabel(option)} ${Regiment.bundleLabel('pour')} +${price} pts${sizeNames}`;
    }
}

customElements.define('unit-profile', UnitProfile);
