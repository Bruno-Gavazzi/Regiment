class RuleBook extends HTMLElement {
    get #chapitreCourant() {
        return State.getScreenState()['chapitre'] || Regiment.chapitres()[0]?.id;
    }

    connectedCallback() {
        this.render();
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

        rule-book .content .centre {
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

        rule-book .content .terme {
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
        const chapitres = Regiment.chapitres();
        const chapitresHtml = chapitres.map(c =>
            `<button data-chap="${c.id}" class="${c.id === this.#chapitreCourant ? 'active' : ''}">${c.titre}</button>`
        ).join('');
        const optionsHtml = chapitres.map(c =>
            `<option value="${c.id}" ${c.id === this.#chapitreCourant ? 'selected' : ''}>${c.titre}</option>`
        ).join('');

        const noeuds = this.#chapitreCourant ? Regiment.chapitre(this.#chapitreCourant) : [];
        const contenuHtml = RuleBook.renderNoeuds(noeuds);

        this.innerHTML = RuleBook.style + `
            <div class="sidebar">
                ${chapitresHtml}
            </div>
            <select class="chapter-select" aria-label="${Regiment.label('rule-book', 'CHAPTER_SELECT')}">
                ${optionsHtml}
            </select>
            <div class="content">
                ${contenuHtml || `<p><em>${Regiment.label('rule-book', 'EMPTY_CHAPTER')}</em></p>`}
            </div>
        `;

        this.querySelectorAll('[data-chap]').forEach(btn => {
            btn.addEventListener('click', () => this.#ouvrirChapitre(btn.dataset.chap));
        });
        this.querySelector('.chapter-select').addEventListener('change', e => this.#ouvrirChapitre(e.target.value));
    }

    #ouvrirChapitre(id) {
        State.setScreenState('chapitre', id);
        this.render();
        this.#revenirAuDebutDuChapitre();
    }

    #revenirAuDebutDuChapitre() {
        this.scrollIntoView();
    }

    static renderNoeuds(noeuds) {
        return noeuds.map(n => RuleBook.renderNoeud(n)).join('');
    }

    static renderNoeud(n) {
        const t = n.t;
        switch (t) {
            case 'titre':
                return `<h${n.niveau}>${n.texte}</h${n.niveau}>`;
            case 'para':
                return `<p>${RuleBook.renderNoeuds(n.c)}</p>`;
            case 'texte':
                return n.v;
            case 'gras':
                return `<strong>${RuleBook.renderNoeuds(n.c)}</strong>`;
            case 'emph':
                return `<em>${RuleBook.renderNoeuds(n.c)}</em>`;
            case 'liste': {
                const tag = n.ordonnee ? 'ol' : 'ul';
                const items = n.items.map(item => `<li>${RuleBook.renderNoeuds(item)}</li>`).join('');
                return `<${tag}>${items}</${tag}>`;
            }
            case 'encadre':
                return `<blockquote>${RuleBook.renderNoeuds(n.c)}</blockquote>`;
            case 'centre':
                return `<div class="centre">${RuleBook.renderNoeuds(n.c)}</div>`;
            case 'tableau': {
                const headers = n.entetes.map(c => `<th>${RuleBook.renderNoeuds(c)}</th>`).join('');
                const rows = n.lignes.map(r =>
                    `<tr>${r.map(c => `<td>${RuleBook.renderNoeuds(c)}</td>`).join('')}</tr>`
                ).join('');
                return `<table><thead><tr>${headers}</tr></thead><tbody>${rows}</tbody></table>`;
            }
            case 'figure':
                return `<figure>
                    <img src="../../${n.src}" alt="${n.legende}" />
                    ${n.legende ? `<figcaption>${n.legende}</figcaption>` : ''}
                </figure>`;
            case 'terme': {
                const terme = Regiment.terme(n.id);
                const nom = terme ? Regiment.localized({fr: terme.fr, en: terme.en}) : n.affiche;
                const def = terme ? Regiment.localized(terme.def) : '';
                return `<span class="terme" title="${def.replace(/"/g, '&quot;')}">${nom}</span>`;
            }
            case 'label':
                return Regiment.libelle(n.cle);
            case 'capacites': {
                const items = Regiment.capacites().map(cap => {
                    const nom = Regiment.localized(cap.nom);
                    const txt = Regiment.localized(cap.texte)
                        .replace(/\{val\}/g, 'X')
                        .replace(/\{val_x2\}/g, '2X');
                    const prendVal = (cap.texte?.fr || '').includes('{val}');
                    const nomAffiche = prendVal ? `${nom} (X)` : nom;
                    return `<li><strong>${nomAffiche}</strong> : ${txt}</li>`;
                }).join('');
                return `<ul>${items}</ul>`;
            }
            case 'ref':
                return n.affiche;
            default:
                console.warn('[rule-book] nœud non géré :', t, n);
                return '';
        }
    }
}

customElements.define('rule-book', RuleBook);
