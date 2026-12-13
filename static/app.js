/* Progressive enhancements; navigation, search and submission work without JS. */
try { document.documentElement.dataset.theme = localStorage.getItem('nix-trix-theme') || 'dark'; } catch (_) {}
document.querySelector('#theme')?.addEventListener('click', () => {
  const theme = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
  document.documentElement.dataset.theme = theme;
  try { localStorage.setItem('nix-trix-theme', theme); } catch (_) {}
});
document.addEventListener('click', async (event) => {
  const button = event.target.closest('[data-copy]');
  if (!button) return;
  const text = document.getElementById(button.dataset.copy)?.textContent;
  try { await navigator.clipboard.writeText(text); button.textContent = 'Copied ✓'; }
  catch (_) { button.textContent = 'Select code to copy'; }
});
document.addEventListener('htmx:configRequest', event => {
  // Disable evaluation features; all request destinations are local.
  if (window.htmx) { htmx.config.allowEval = false; htmx.config.allowScriptTags = false; }
});
document.addEventListener('htmx:responseError', () => {
  const results = document.querySelector('#results');
  if (results) results.textContent = 'Search failed. Please reload the page and try again.';
});
