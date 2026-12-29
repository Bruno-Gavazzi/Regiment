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
    </style>
    `;

  render() {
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
        <h2>${Screens.escapeHtml(this.list.name)}</h2>
        <div>${Regiment.localized(this.army.name)}</div>
        <ul style="max-width:800px; width:100%; padding:0; list-style:none; text-align:left;">
                        ${rows}
                    </ul>
        `;
    }
}

customElements.define('list-builder', ListBuilder);
