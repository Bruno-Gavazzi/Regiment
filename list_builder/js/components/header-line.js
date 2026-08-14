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
        }
    </style>
    `;

    render() {
        this.innerHTML = HeaderLine.style + `
        <span class="gameTitle">${Regiment.gameTitle()}</span>
        <language-selector></language-selector>
        `;
    }
}

customElements.define("header-line", HeaderLine);