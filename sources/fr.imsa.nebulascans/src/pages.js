(() => {
  const images = [...document.querySelectorAll('#pages img[data-p]')];
  if (!images.length) return '';
  images.sort((a,b) => Number(a.dataset.p) - Number(b.dataset.p));
  const urls = images.map(img => img.dataset.originalSrc || img.src);
  if (!urls.every(url => url && url.startsWith('https://'))) return '';
  return JSON.stringify(urls);
})()
