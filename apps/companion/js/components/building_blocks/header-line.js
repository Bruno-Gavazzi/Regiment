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

        @media ${Screens.SMALL_SCREEN} {
            header-line .menu-button,
            header-line .gameTitle {
                font-size: x-large;
            }

            header-line .menu-button {
                min-width: 44px;
                min-height: 44px;
            }

            header-line .gameTitle {
                align-self: center;
            }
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
            CompanionApp.getInstance().navigateTo('activity-selector')
        })
    }
}

customElements.define("header-line", HeaderLine);