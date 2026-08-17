/**
 * Main component of the application. It will contain the whole application, and orchestrate top level changes of activity, if any.
 */
class CompanionApp extends HTMLElement {
	static observedAttributes = ["lang"];
	static getInstance() { return document.querySelector('companion-app'); }

	screen = undefined;

	constructor() {
		super();
		this.setAttribute('lang', LanguageSelector.getLanguage());

		document.addEventListener(State.events.SELECTED_LANGUAGE.name, () => {
			this.setAttribute('lang', LanguageSelector.getLanguage());
		});
	}

	connectedCallback() {
		this.render();
	}

	attributeChangedCallback(name, oldValue, newValue) {
		if (name === 'lang') {
			// FIXME : Ask underlying components to re-render to preserves their states. Re-rendering at the CompanionApp level would replace child node by a new node.
			//  This could be done, but, then state must be stored outside of UI. Which In fact might be a better idea... Wanna perform that refactoring later and put back a render here.
			document.title = Regiment.gameTitle();
			this.querySelector('header-line').render();
			this.querySelector('.screen').render();
		}
	}

	render() {
		document.title = Regiment.gameTitle();
		this.innerHTML = `
			<div>
				<header-line></header-line>
				<hr/>
				<${this.currentScreen()} class="screen"></${this.currentScreen()}>
			</div>
		`;
	}

	currentScreen() {
		if (this.screen === undefined) {
			return 'activity-selector';
		} else {
			return this.screen;
		}
	}

	//FIXME handle that by a monitored dom attribute update
	navigateTo(screen) {
		this.screen = screen;
		this.render();
	}
}

customElements.define('companion-app', CompanionApp);
