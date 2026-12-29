/**
 * Holds what is common to all the screens. What serves a single screen belongs to that screen.
 */
class Screens {
    static SMALL_SCREEN = '(max-width: 768px)';

    static escapeHtml(text) {
        const element = document.createElement('div');
        element.textContent = text;
        return element.innerHTML;
    }

    static iconButton(className, icon, label, value = '') {
        return `<button class="${className}" value="${value}" title="${label}" aria-label="${label}">
            <i class="fa-solid fa-${icon}"></i>
        </button>`;
    }
}
