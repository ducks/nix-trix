/* Static Pages discovery. Content stays readable if this enhancement is disabled. */
(async () => {
  const form = document.querySelector('[data-static-search]');
  const random = document.querySelector('[data-random]');
  if (!form && !random) return;
  try {
    const response = await fetch('/search-index.json');
    if (!response.ok) throw new Error('Index unavailable');
    const index = await response.json();
    if (random) {
      const value = new Uint32Array(1); crypto.getRandomValues(value);
      location.replace(`/trix/${index[value[0] % index.length].slug}/`);
      return;
    }
    const results = document.querySelector('#results');
    const grid = results.querySelector('.grid');
    const cards = new Map([...grid.children].map(card => [card.querySelector('h3 a').getAttribute('href').split('/').filter(Boolean).pop(), card]));
    const count = results.querySelector('.section-head .mono');
    const heading = results.querySelector('h2');
    const empty = document.createElement('div'); empty.className = 'empty'; empty.hidden = true;
    const title = document.createElement('h3'); title.textContent = 'No tricks found. Yet.';
    const hint = document.createElement('p'); hint.textContent = 'Try fewer filters or a different phrase.';
    empty.append(title, hint); results.append(empty);
    const fields = ['q', 'category', 'tag', 'difficulty', 'platform', 'sort'];
    const normalize = value => value.normalize('NFKC').toLocaleLowerCase();
    function update(push) {
      const filters = Object.fromEntries(new FormData(form));
      const terms = normalize(filters.q || '').trim().split(/\s+/).filter(Boolean);
      const matches = index.map(item => {
        const text = normalize([item.title, item.description, item.body, ...item.tags].join(' '));
        const score = terms.reduce((n, word) => n + (normalize(item.title).includes(word) ? 5 : 0) + (normalize(item.description).includes(word) ? 2 : 0), 0);
        const yes = terms.every(t => text.includes(t)) && (!filters.category || item.category === filters.category)
          && (!filters.tag || item.tags.includes(filters.tag)) && (!filters.difficulty || item.difficulty === filters.difficulty)
          && (!filters.platform || item.platforms.includes(filters.platform)) && (filters.sort !== 'featured' || item.featured)
          && (filters.sort !== 'verified' || ['Verified', 'Manually verified'].includes(item.validation_status));
        return { item, score, yes };
      }).filter(row => row.yes);
      matches.sort((a,b) => filters.sort === 'verified' ? (b.item.checked_at || '').localeCompare(a.item.checked_at || '') :
        terms.length && !filters.sort ? b.score - a.score || a.item.slug.localeCompare(b.item.slug) : b.item.published.localeCompare(a.item.published) || a.item.slug.localeCompare(b.item.slug));
      cards.forEach(card => { card.hidden = true; });
      for (const { item } of matches) { const card = cards.get(item.slug); if (card) { card.hidden = false; grid.append(card); } }
      heading.textContent = filters.q ? `Results for “${filters.q}”` : filters.sort === 'featured' ? "Editor's picks" : filters.sort === 'verified' ? 'Recently verified' : 'The collection';
      count.textContent = `${matches.length} tricks`; empty.hidden = matches.length > 0;
      if (push) {
        const params = new URLSearchParams();
        fields.forEach(field => { if (filters[field]) params.set(field, filters[field]); });
        history.pushState(null, '', params.size ? `/?${params}` : '/');
      }
    }
    function restore() { const params = new URLSearchParams(location.search); fields.forEach(field => { form.elements[field].value = params.get(field) || ''; }); update(false); }
    form.addEventListener('submit', event => { event.preventDefault(); update(true); });
    form.addEventListener('change', () => update(true));
    addEventListener('popstate', restore); restore();
  } catch (_) {
    const message = document.createElement('p'); message.className = 'muted'; message.setAttribute('role', 'status');
    message.textContent = 'Search is temporarily unavailable. You can still browse all recipes below.';
    if (form) { form.after(message); form.addEventListener('submit', event => event.preventDefault()); }
    if (random) random.querySelector('#random-status').textContent = 'Could not choose a trick. Browse the collection from the header.';
  }
})();
