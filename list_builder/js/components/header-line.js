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

        header-line .menu-button {
            border-radius: 8px;
            overflow: hidden;
            font-size: xxx-large;
            cursor: pointer;
            border: none;
        }
        
        header-line .gameTitle {
            font-size: xxx-large;
        }
    </style>
    `;

    render() {
        this.innerHTML = HeaderLine.style + `
        <button class="menu-button">
            <i class="fa-solid fa-bars"></i>
        </button>
        <span class="gameTitle">${Regiment.gameTitle()}</span>
        <language-selector></language-selector>
        `;

        this.querySelector('.menu-button').addEventListener('click', (e) => {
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