try {
  var saved = localStorage.getItem('color-scheme');
  var meta = document.querySelector('meta[name="color-scheme"]');
  if (meta && (saved === 'light' || saved === 'dark')) {
    meta.content = saved;
  }
} catch (_err) {
  // Ignore storage access errors; default "light dark" follows OS preference.
}
