(() => {
  const cards = [...document.querySelectorAll('#catalog-results article.card')];
  if (!cards.length) return '';
  const total = document.querySelector('#cat-progress')?.textContent.match(/sur\s+(\d+)/);
  if (total && cards.length < Number(total[1])) {
    const more = document.querySelector('#load-more');
    if (more && !more.disabled && more.dataset.requested !== String(cards.length)) {
      more.dataset.requested = String(cards.length);
      more.click();
    }
    return '';
  }
  return JSON.stringify(cards.map(card => {
    const a = card.querySelector('a.card-cover');
    const img = a?.querySelector('img');
    const count = card.querySelector('.card-meta-t')?.textContent.match(/([\d.,]+)\s*(K?)\s*ch/i);
    const chapters = count ? Math.round(Number(count[1].replace(',', '.')) * (count[2] ? 1000 : 1)) : 0;
    return [a?.href, img?.alt || card.querySelector('.card-title')?.textContent.trim(),
      img?.dataset.orig || img?.src, card.querySelector('.type-badge')?.dataset.t,
      Number(card.querySelector('.card-rate b')?.textContent.replace(',', '.')) || 0,
      chapters];
  }));
})()
