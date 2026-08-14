/**
 * Main component of the application. It will contain the whole application, and orchestrate top level changes of activity, if any.
 */
class ListBuilder extends HTMLElement {

	constructor() {
		super();

		document.addEventListener('selectedLanguage', () => {
			this.render();
		});
	}

	connectedCallback() {
		this.render();
	}

	render() {
		document.title = Regiment.gameTitle();
		this.innerHTML = `
			<div>
				<header-line></header-line>
				<hr/>
				<new-army-selector></new-army-selector>
			</div>
		`;
	}
}

customElements.define('list-builder', ListBuilder);
