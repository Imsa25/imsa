(() => {
  const links = [...document.querySelectorAll('a.rd-ch[href*="/lecture?c="]')];
  if (!links.length) return '';
  return JSON.stringify(links.map(a => [a.href, a.querySelector('.rd-ch-num')?.textContent.trim() || a.textContent.trim()]));
})()
