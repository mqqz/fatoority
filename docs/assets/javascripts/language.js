// Remember the reader's language, so old links can open the right site.
(function () {
  var match = location.pathname.match(/^\/(python|javascript|csharp|kotlin|java|dart|rust|c|cli)\//);
  try {
    if (match) localStorage.setItem("fatoority-docs-language", match[1]);
  } catch (error) { /* Storage can be blocked; the switcher still works. */ }
})();
