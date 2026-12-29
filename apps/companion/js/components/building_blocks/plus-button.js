class PlusButton extends HTMLElement {
    connectedCallback() {
        this.render();
    }

    static style = `
    <style>
        plus-button {
            display: block;
        }

        plus-button button {
            display: block;
            width: 100%;
            padding: 7px;
            border: none;
            background: none;
            cursor: pointer;
        }

        plus-button button:hover {
            background-color: rgba(0, 0, 0, 0.1);
        }

        plus-button svg {
            display: block;
            width: 30px;
            height: 30px;
            margin: auto;
        }
    </style>
    `;

    // No common font has a "+" with serifs, hence a drawing.
    static #icon = `
        <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M9 2H15V3C13.7 3.1 13.2 3.6 13.2 4.8V10.8H19.2C20.4 10.8 20.9 10.3 21 9H22V15H21C20.9 13.7 20.4 13.2 19.2 13.2H13.2V19.2C13.2 20.4 13.7 20.9 15 21V22H9V21C10.3 20.9 10.8 20.4 10.8 19.2V13.2H4.8C3.6 13.2 3.1 13.7 3 15H2V9H3C3.1 10.3 3.6 10.8 4.8 10.8H10.8V4.8C10.8 3.6 10.3 3.1 9 3Z"/>
        </svg>
    `;

    render() {
        const label = this.getAttribute('label');

        this.innerHTML = PlusButton.style + `
            <button title="${label}" aria-label="${label}">${PlusButton.#icon}</button>
        `;
    }
}

customElements.define('plus-button', PlusButton);
