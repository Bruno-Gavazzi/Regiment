/**
 * Contains relevant data about the state of what the user does.
 * This model allows the view components to focus only on displaying the data.
 * Their transition and state is managed here.
 */
class State {
    /** List application events that user might trigger. */
    static events = {
        SELECTED_LANGUAGE: { name: 'selectedLanguage'},
    }
}