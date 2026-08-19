/**
 * Main component of the application. It will contain the whole application.
 * Child that triggers a screen navigation are expected to do so using CompanionApp.getInstance().navigateTo()
 * Screen that need to maintain a state are supposed to store it within State as they may be periodically replaced by fresh instance
 * of the same screen.
 */
class CompanionApp extends HTMLElement {
	static observedAttributes = ['lang', 'screen'];
	static getInstance() { return document.querySelector('companion-app'); }

	constructor() {
		super();
		this.setAttribute('lang', State.getLanguage());

		document.addEventListener(State.events.SELECTED_LANGUAGE.name, () => {
			this.setAttribute('lang', State.getLanguage());
		});
	}

	connectedCallback() {
		this.render();
	}

	attributeChangedCallback(name, oldValue, newValue) {
		if ('lang' === name) {
			document.title = Regiment.gameTitle();
		}
		this.render();
	}

	render() {
		let screen = this.getAttribute('screen') || 'activity-selector';

		document.title = Regiment.gameTitle();
		this.innerHTML = `
			<div>
				<header-line></header-line>
				<hr/>
				<${screen} class="screen"></${screen}>
			</div>
		`;
	}

	navigateTo(screen) {
		State.resetScreenState();
		this.setAttribute('screen', screen);
	}
}

customElements.define('companion-app', CompanionApp);
