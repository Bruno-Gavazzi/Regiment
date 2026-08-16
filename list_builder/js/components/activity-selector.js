class ActivitySelector extends HTMLElement {
    constructor() {
        super();
    }

    connectedCallback() {
        this.render();
    }

    static style = `
        <style>
            activity-selector {
                display: flex;
                flex-direction: column;
                align-items: center;
            }
            
            activity-selector button {
                border-radius: 8px;
                overflow: hidden;
                font-size: large;
                padding: 8px 16px;
                border: none;
                margin: 5px;
                max-width: 800px;
                width: stretch;
                cursor: pointer;
            }
            
            activity-selector button:hover {
                background-color: lightgray;
            }
        </style>
    `;

    render() {
        let buttons = CompanionApp.ACTIVITIES.map((activity, index) => `<Button value="${activity}">${Regiment.label("activity-selector", activity)}</Button>`).join('');
        this.innerHTML = ActivitySelector.style + buttons;

        this.querySelectorAll('button').forEach(button => {
            button.addEventListener('click', () => {
                this.dispatchEvent(new CustomEvent(Regiment.events.SELECTED_ACTIVITY.name, {
                    bubbles: true,
                    composed: true,
                    detail: {
                        selected_activity: button.getAttribute('value')
                    }
                }));
            });
        });
    }
}

customElements.define('activity-selector', ActivitySelector);