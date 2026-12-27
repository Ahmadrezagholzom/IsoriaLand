const bar = document.querySelector('progress[data-rate]');
if (bar) {
  const start = Date.now(), base = +bar.dataset.energy, max = +bar.max, rate = +bar.dataset.rate;
  const text = document.getElementById('energy-text');
  const tick = () => {
    const energy = Math.min(max, base + (Date.now() - start) / 60000 * rate);
    const left = Math.ceil((max - energy) / rate * 60);
    bar.value = energy;
    text.textContent = `⚡ انرژی ${Math.floor(energy)} از ${max} | ` +
      (left > 0 ? `${Math.floor(left / 60)} دقیقه و ${left % 60} ثانیه تا پر شدن` : 'پر است');
  };
  tick();
  setInterval(tick, 1000);
}

try {
  const saved = JSON.parse(sessionStorage.getItem('pos'));
  sessionStorage.removeItem('pos');
  if (saved && saved.path === location.pathname) {
    const tab = saved.tab && document.getElementById(saved.tab);
    if (tab) tab.checked = true;
    scrollTo(0, saved.y);
  }
} catch (e) {}
addEventListener('submit', () => {
  const tab = document.querySelector('.auth > input:checked');
  try {
    sessionStorage.setItem('pos', JSON.stringify({ path: location.pathname, y: scrollY, tab: tab && tab.id }));
  } catch (e) {}
});

const fight = document.querySelector('.fight');
if (fight) {
  const box = fight.querySelector('.log'), lines = [...box.children];
  const result = fight.querySelector('.result');
  lines.forEach(line => line.hidden = true);
  result.hidden = true;
  let i = 0;
  const timer = setInterval(() => {
    if (i < lines.length) {
      lines[i++].hidden = false;
      box.scrollTop = box.scrollHeight;
    } else {
      result.hidden = false;
      clearInterval(timer);
    }
  }, 600);
  fight.querySelector('.close').onclick = () => { clearInterval(timer); fight.remove(); };
}
