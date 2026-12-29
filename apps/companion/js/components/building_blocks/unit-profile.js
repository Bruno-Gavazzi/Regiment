class UnitProfile extends HTMLElement {
    connectedCallback() {
        this.unit = Regiment.unit(this.getAttribute('unit'));
        this.render();
    }

    static style = `
    <style>
        unit-profile {
            display: block;
            border: 2px solid black;
            background: white top / cover no-repeat;
            color: black;
            font-family: 'Times New Roman', Times, serif;
            font-size: 22px;
        }

        unit-profile table {
            width: 100%;
            table-layout: fixed;
            border-collapse: collapse;
            background-color: rgba(255, 255, 255, 0.7);
        }

        unit-profile th,
        unit-profile td {
            padding: 4px 0;
            text-align: center;
        }

        unit-profile th {
            font-family: Impact, Haettenschweiler, 'Arial Narrow Bold', sans-serif;
            font-weight: normal;
        }

        unit-profile col:first-child {
            width: 34%;
        }

        unit-profile tr > :first-child {
            padding-left: 8px;
            text-align: left;
        }

        unit-profile tr > :last-child {
            padding-right: 8px;
        }

        unit-profile tr > .name {
            border-bottom: 2px solid black;
            background-color: rgba(255, 255, 255, 0.6);
            font-size: 2em;
            line-height: 1.1;
            text-align: center;
        }

        unit-profile .title {
            position: relative;
            display: flex;
            align-items: center;
            justify-content: center;
            min-height: 44px;
            padding: 0 48px;
        }

        unit-profile .add {
            position: absolute;
            right: 0;
            width: 44px;
            height: 44px;
            padding: 0;
            border: none;
            border-radius: 8px;
            font-size: 22px;
            cursor: pointer;
        }

        unit-profile .add:hover {
            background-color: lightgray;
        }

        unit-profile tbody + tbody {
            border-top: 2px solid rgba(102, 102, 102, 0.46);
        }

        unit-profile tbody.description {
            border-top: none;
        }

        unit-profile ul {
            margin: 0;
            padding: 0 8px;
            list-style: none;
            font-style: italic;
        }

        unit-profile ul li::before {
            content: '· ';
        }

        unit-profile tr > .lore {
            padding-top: 24px;
            overflow-wrap: anywhere;
            font-style: italic;
            text-align: justify;
        }

        @media ${Screens.SMALL_SCREEN} {
            unit-profile {
                font-size: 15px;
            }

            unit-profile tr > .name {
                font-size: 1.6em;
            }
        }
    </style>
    `;

    render() {
        const { name, type, height, illustration, profile, abilities, options, description } = this.unit;
        const lore = Regiment.localized(description);

        this.style.backgroundImage = illustration ? `url("${illustration}")` : '';
        this.innerHTML = UnitProfile.style + `
            <table>
                <colgroup><col><col span="4"></colgroup>
                <thead>
                    <tr><th class="name" colspan="5">
                        <div class="title">
                            ${Regiment.localized(name)}
                            ${Screens.iconButton('add', 'plus', Regiment.label('unit-profile', 'ADD'))}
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
                    ${profile.sizes.map(size => this.#renderRow('td', [
                        `${Regiment.localized(size.name)} (${size.base.replaceAll(' ', '')})`,
                        size.attacks,
                        size.nerve,
                        size.strength,
                        size.points ? `${size.points} pts` : '?',
                    ])).join('')}
                </tbody>
                ${this.#renderSection('capacites', abilities.map(ability => this.#abilityText(ability)))}
                ${this.#renderSection('options', options.map(option => this.#optionText(option)))}
                ${lore ? `<tbody class="description"><tr><td class="lore" colspan="5">${lore}</td></tr></tbody>` : ''}
            </table>
        `;

        this.querySelector('.add').addEventListener('click', () => {
            this.dispatchEvent(new CustomEvent(State.events.ADDED_UNIT.name, {
                bubbles: true,
                detail: { unitId: this.unit.id },
            }));
        });
    }

    #renderRow(tag, cells) {
        return `<tr>${cells.map(cell => `<${tag}>${cell}</${tag}>`).join('')}</tr>`;
    }

    #renderSection(titleKey, items) {
        if (!items.length) return '';
        return `<tbody>
            <tr><th colspan="5">${Regiment.bundleLabel(titleKey)}</th></tr>
            <tr><td colspan="5"><ul>${items.map(item => `<li>${item}</li>`).join('')}</ul></td></tr>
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
