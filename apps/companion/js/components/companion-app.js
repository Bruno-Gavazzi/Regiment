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
	// Async because the first render has to wait for the bundle.
	async connectedCallback() {
        try {
            await Regiment.init();
        } catch (e) {
            // FIXME: hardcoded French, should go through Regiment.i18n, like the error thrown by Regiment.init().
            this.innerHTML = `<p style="color:red;padding:1em">Erreur : ${e.message}</p>`;
            return;
        }
        this.render();
    }

	// FIXME: changing the language recreates the whole screen, which loses the focus.
	attributeChangedCallback(name, oldValue, newValue) {
		if ('lang' === name) {
			document.title = Regiment.gameTitle();
			// upon a lang change, we will re-render the same screen in a different language.
			// We might need to keep some data about the current screen state to preserve user flow despite lang change.
			this.#saveScreenState();
		}
		// The first attribute change happens before the bundle is loaded, when rendering would crash.
        if (Regiment.gameData) {
            this.render();
        }
	}

	#saveScreenState() {
		this.querySelector('.screen')?.saveState?.();
	}

	static style = `
		<style>
			companion-app .layout {
				position: fixed;
				inset: 0;
				display: flex;
				flex-direction: column;
				padding: 8px;
			}

			companion-app .layout > hr {
				width: 100%;
			}

			companion-app .layout > main {
				flex: 1;
				min-height: 0;
				margin-right: -8px;
				overflow-y: auto;
			}
		</style>
	`;

	render() {
		let screen = this.getAttribute('screen') || 'activity-selector';

    document.title = Regiment.gameTitle();

    if (!Regiment.gameData) {
                // FIXME: hardcoded French, should go through Regiment.i18n.
                this.innerHTML = `<p>Chargement des données...</p>`;
                return;
            }

		this.innerHTML = CompanionApp.style + `
			<div class="layout">
				<header-line></header-line>
				<hr/>
				<main>
					<${screen} class="screen"></${screen}>
				</main>
			</div>
		`;
	}

	navigateTo(screen) {
		State.resetScreenState();
		this.setAttribute('screen', screen);
	}
}

customElements.define('companion-app', CompanionApp);
