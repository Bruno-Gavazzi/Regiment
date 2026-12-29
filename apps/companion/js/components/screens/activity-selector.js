/**
 * Lets the user choose what to do with the app: this is the entry point, and where the menu button leads back to.
 * Each activity is carried out by its own screen, this one only leads to them.
 */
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

    /** Top level activities the user can perform. */
    static ACTIVITIES = ['BUILD_A_LIST', 'CONSULT_RULES'];
    static ACTIVITIES_SCREENS = {
        'BUILD_A_LIST': 'list-selector',
        'CONSULT_RULES': 'rule-book',
    };

    render() {
        let buttons = ActivitySelector.ACTIVITIES.map((activity, index) => `<Button value="${activity}">${Regiment.label("activity-selector", activity)}</Button>`).join('');
        this.innerHTML = ActivitySelector.style + buttons;

        this.querySelectorAll('button').forEach(button => {
            button.addEventListener('click', () => {
                let selectedActivity = button.getAttribute('value');
                let targetScreen = ActivitySelector.ACTIVITIES_SCREENS[selectedActivity];
                CompanionApp.getInstance().navigateTo(targetScreen);
            });
        });
    }
}

customElements.define('activity-selector', ActivitySelector);
