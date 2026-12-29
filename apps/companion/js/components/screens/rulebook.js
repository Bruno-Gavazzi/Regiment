/**
 * Lets the user read the rules of the game, chapter by chapter.
 * It displays the book as written: the content and its order come from the bundle.
 */
class RuleBook extends HTMLElement {
    get #currentChapter() {
        return State.getScreenState()['chapter'] || Regiment.chapters()[0]?.id;
    }

    get #scrollContainer() {
        return this.closest('main');
    }

    get #readingLine() {
        return this.#scrollContainer.getBoundingClientRect().top;
    }

    get #blocks() {
        return [...this.querySelector('.content').children];
    }

    connectedCallback() {
        this.render();
        if (this.#hasPreviousReadingPosition()) {
            this.#restoreReadingPosition();
        }
    }

    saveState() {
        State.setScreenState('readingPosition', this.#readingPosition());
    }

    static style = `
    <style>
        rule-book {
            display: flex;
            max-width: 1200px;
            margin: 0 auto;
            gap: 24px;
            padding: 16px;
            text-align: left;
        }

        rule-book .sidebar {
            flex: 0 0 220px;
            display: flex;
            flex-direction: column;
            gap: 4px;
            position: sticky;
            top: 16px;
            align-self: flex-start;
        }

        rule-book .sidebar button {
            text-align: left;
            padding: 8px 12px;
            border: 1px solid #ddd;
            border-radius: 4px;
            background: white;
            cursor: pointer;
            font-size: 0.9em;
        }

        rule-book .sidebar button:hover {
            background: #f4f4f4;
        }

        rule-book .sidebar button.active {
            background: #990000;
            color: white;
            border-color: #990000;
            font-weight: bold;
        }

        rule-book .chapter-select {
            display: none;
        }

        rule-book .content {
            flex: 1;
            min-width: 0;
            line-height: 1.5;
        }

        rule-book .content h1 { color: #990000; font-size: 1.8em; margin-top: 0.5em; }
        rule-book .content h2 { color: #222; font-size: 1.4em; margin-top: 1.2em; }
        rule-book .content h3 { color: #990000; font-size: 1.1em; margin-top: 1em; }

        rule-book .content blockquote {
            border-left: 3px solid #990000;
            background: #f8f8f8;
            padding: 8px 12px;
            margin: 1em 0;
        }

        rule-book .content .centered {
            text-align: center;
            margin: 1em 0;
            font-style: italic;
        }

        rule-book .content table {
            border-collapse: collapse;
            margin: 1em 0;
            width: 100%;
        }

        rule-book .content th {
            background: #f0f0f0;
            padding: 6px 10px;
            border: 1px solid #ddd;
        }

        rule-book .content td {
            padding: 6px 10px;
            border: 1px solid #ddd;
            text-align: center;
        }

        rule-book .content figure {
            text-align: center;
            margin: 1em 0;
        }

        rule-book .content figure img {
            max-width: 80%;
            height: auto;
        }

        rule-book .content figcaption {
            font-style: italic;
            color: #666;
            font-size: 0.9em;
        }

        rule-book .content .term {
            font-style: italic;
            cursor: help;
            border-bottom: 1px dotted #990000;
        }

        @media ${Screens.SMALL_SCREEN} {
            rule-book {
                flex-direction: column;
                gap: 8px;
                padding: 0 8px 8px;
            }

            rule-book .sidebar {
                display: none;
            }

            rule-book .chapter-select {
                display: block;
                position: sticky;
                top: 0;
                width: 100%;
                padding: 10px 12px;
                border: 1px solid #990000;
                border-radius: 4px;
                background: white;
                color: #990000;
                font-size: 16px;
                font-weight: bold;
            }
        }
    </style>
    `;

    render() {
        const chapters = Regiment.chapters();
        const chaptersHtml = chapters.map(c =>
            `<button data-chapter="${c.id}" class="${c.id === this.#currentChapter ? 'active' : ''}">${c.title}</button>`
        ).join('');
        const optionsHtml = chapters.map(c =>
            `<option value="${c.id}" ${c.id === this.#currentChapter ? 'selected' : ''}>${c.title}</option>`
        ).join('');

        const nodes = this.#currentChapter ? Regiment.chapterNodes(this.#currentChapter) : [];
        const contentHtml = RuleBook.renderNodes(nodes);

        this.innerHTML = RuleBook.style + `
            <div class="sidebar">
                ${chaptersHtml}
            </div>
            <select class="chapter-select" aria-label="${Regiment.label('rule-book', 'CHAPTER_SELECT')}">
                ${optionsHtml}
            </select>
            <div class="content">
                ${contentHtml || `<p><em>${Regiment.label('rule-book', 'EMPTY_CHAPTER')}</em></p>`}
            </div>
        `;

        this.querySelectorAll('[data-chapter]').forEach(btn => {
            btn.addEventListener('click', () => this.#openChapter(btn.dataset.chapter));
        });
        this.querySelector('.chapter-select').addEventListener('change', e => this.#openChapter(e.target.value));
    }

    // FIXME: render() replaces the element that had the focus, so keyboard navigation is interrupted at each chapter.
    #openChapter(id) {
        State.setScreenState('chapter', id);
        this.render();
        this.#scrollToChapterStart();
    }

    #scrollToChapterStart() {
        this.scrollIntoView();
    }

    #readingPosition() {
        const blockIndex = this.#blocks.findIndex(block => block.getBoundingClientRect().bottom > this.#readingLine);
        const { top, height } = this.#blocks[blockIndex].getBoundingClientRect();
        return { blockIndex, progress: (this.#readingLine - top) / height };
    }

    #hasPreviousReadingPosition() {
        return State.getScreenState().hasOwnProperty('readingPosition');
    }

    #restoreReadingPosition() {
        const { blockIndex, progress } = State.getScreenState()['readingPosition'];
        const block = this.#blocks[blockIndex];
        if (!block) return;

        const { top, height } = block.getBoundingClientRect();
        this.#scrollContainer.scrollTop += top + progress * height - this.#readingLine;
    }

    static renderNodes(nodes) {
        return nodes.map(n => RuleBook.renderNode(n)).join('');
    }

    static renderNode(n) {
        const t = n.t;
        switch (t) {
            case 'titre':
                return `<h${n.niveau}>${n.texte}</h${n.niveau}>`;
            case 'para':
                return `<p>${RuleBook.renderNodes(n.c)}</p>`;
            case 'texte':
                return n.v;
            case 'gras':
                return `<strong>${RuleBook.renderNodes(n.c)}</strong>`;
            case 'emph':
                return `<em>${RuleBook.renderNodes(n.c)}</em>`;
            case 'liste': {
                const tag = n.ordonnee ? 'ol' : 'ul';
                const items = n.items.map(item => `<li>${RuleBook.renderNodes(item)}</li>`).join('');
                return `<${tag}>${items}</${tag}>`;
            }
            case 'encadre':
                return `<blockquote>${RuleBook.renderNodes(n.c)}</blockquote>`;
            case 'centre':
                return `<div class="centered">${RuleBook.renderNodes(n.c)}</div>`;
            case 'tableau': {
                const headers = n.entetes.map(c => `<th>${RuleBook.renderNodes(c)}</th>`).join('');
                const rows = n.lignes.map(r =>
                    `<tr>${r.map(c => `<td>${RuleBook.renderNodes(c)}</td>`).join('')}</tr>`
                ).join('');
                return `<table><thead><tr>${headers}</tr></thead><tbody>${rows}</tbody></table>`;
            }
            case 'figure':
                return `<figure>
                    <img src="../../${n.src}" alt="${n.legende}" />
                    ${n.legende ? `<figcaption>${n.legende}</figcaption>` : ''}
                </figure>`;
            // TODO: the definition only shows on hover, make it reachable on touch screens once chapters use glossary terms.
            case 'terme': {
                const term = Regiment.glossaryTerm(n.id);
                const name = term ? Regiment.localized({fr: term.fr, en: term.en}) : n.affiche;
                const definition = term ? Regiment.localized(term.def) : '';
                return `<span class="term" title="${definition.replace(/"/g, '&quot;')}">${name}</span>`;
            }
            case 'label':
                return Regiment.bundleLabel(n.cle);
            case 'capacites': {
                const items = Regiment.abilities().map(ability => {
                    const name = Regiment.localized(ability.nom);
                    const text = Regiment.localized(ability.texte)
                        .replace(/\{val\}/g, 'X')
                        .replace(/\{val_x2\}/g, '2X');
                    const takesValue = (ability.texte?.fr || '').includes('{val}');
                    const displayedName = takesValue ? `${name} (X)` : name;
                    return `<li><strong>${displayedName}</strong> : ${text}</li>`;
                }).join('');
                return `<ul>${items}</ul>`;
            }
            case 'ref':
                return n.affiche;
            default:
                console.warn('[rule-book] unhandled node:', t, n);
                return '';
        }
    }
}

customElements.define('rule-book', RuleBook);
