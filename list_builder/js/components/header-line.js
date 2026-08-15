class HeaderLine extends HTMLElement {

    constructor() {
        super();
    }

    connectedCallback() {
        this.render();
    }

    static style = `
    <style>
        header-line {
            display: flex;
            justify-content: space-between;
        }

        header-line .gameTitle {
            font-size: xxx-large;
            cursor: pointer;
        }
    </style>
    `;

    render() {
        this.innerHTML = HeaderLine.style + `
        <span class="gameTitle">${Regiment.gameTitle()}</span>
        <language-selector></language-selector>
        `;

        this.querySelector('.gameTitle').addEventListener('click', (e) => {
            this.dispatchEvent(new CustomEvent(Regiment.events.SELECTED_ACTIVITY.name, {
                bubbles: true,
                composed: true,
                detail: {
                    selected_activity: undefined
                }
            }));
        })
    }
}

customElements.define("header-line", HeaderLine);