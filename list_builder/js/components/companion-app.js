/**
 * Main component of the application. It will contain the whole application, and orchestrate top level changes of activity, if any.
 */
class CompanionApp extends HTMLElement {

	activity = undefined;

	constructor() {
		super();

		document.addEventListener(Regiment.events.SELECTED_LANGUAGE.name, () => {
			this.render();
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
				${this.activityNode()}
			</div>
		`;
	}

	activityNode() {
		if (this.activity === undefined) {
			return '<activity-selector></activity-selector>'
		} else if (this.activity === 'BUILD_A_LIST') {
			return '<new-army-selector></new-army-selector>'
		} else if (this.activity === 'CONSULT_RULES') {
			return '<rulebook></rulebook>'
		} else {
			log.error('unknown activity : ', this.activity);
		}
	}
}

customElements.define('companion-app', CompanionApp);
