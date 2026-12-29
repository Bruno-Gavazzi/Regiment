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
	// je change le connectedCallback par un async pour attendre que le bundle soit chargé avant de faire le premier rendu
	async connectedCallback() {
        try {
            await Regiment.init();
        } catch (e) {
            this.innerHTML = `<p style="color:red;padding:1em">Erreur : ${e.message}</p>`;
            return;
        }
        this.render();
    }

	attributeChangedCallback(name, oldValue, newValue) {
		if ('lang' === name) {
			document.title = Regiment.gameTitle();
		}
		// On ne render que si le bundle est prêt pour éviter le crash au 1er attributeChanged)
        if (Regiment.gameData) {
            this.render();
        }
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

    // pour quand ça charge, si jamais
    if (!Regiment.gameData) {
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
