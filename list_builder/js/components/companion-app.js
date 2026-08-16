/**
 * Main component of the application. It will contain the whole application, and orchestrate top level changes of activity, if any.
 */
class CompanionApp extends HTMLElement {

	activity = undefined;

	constructor() {
		super();

		document.addEventListener(Regiment.events.SELECTED_LANGUAGE.name, () => {
			// FIXME : Ask underlying components to re-render to preserves their states. Re-rendering at the CompanionApp level would replace child node by a new node.
			//  This could be done, but, then state must be stored outside of UI. Which In fact might be a better idea... Wanna perform that refactoring later and put back a render here.
			document.title = Regiment.gameTitle();
			this.querySelector('header-line').render();
			this.querySelector('.activityContainer').render();
		});

		document.addEventListener(Regiment.events.SELECTED_ACTIVITY.name, (event) => {
			this.activity = event.detail.selected_activity;
			this.render();
		})
	}

	static ACTIVITIES = [
		'BUILD_A_LIST',
		'CONSULT_RULES',
	];

	connectedCallback() {
		this.render();
	}

	render() {
		document.title = Regiment.gameTitle();
		this.innerHTML = `
			<div>
				<header-line></header-line>
				<hr/>
				<${this.activityNode()} class="activityContainer"></${this.activityNode()}>
			</div>
		`;
	}

	activityNode() {
		if (this.activity === undefined) {
			return 'activity-selector'
		} else if (this.activity === 'BUILD_A_LIST') {
			return 'list-builder'
		} else if (this.activity === 'CONSULT_RULES') {
			return 'rulebook'
		} else {
			log.error('unknown activity : ', this.activity);
		}
	}
}

customElements.define('companion-app', CompanionApp);
