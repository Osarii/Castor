const app = document.querySelector('.app');
const trigger = document.querySelector('.devsec-trigger');
const sidebar = document.querySelector('.devsec-sidebar');
const projects = document.querySelector('.projects-sidebar');
const back = document.querySelector('.back-projects');
function setDevsec(open) {
  app.classList.toggle('devsec-open', open);
  trigger.setAttribute('aria-expanded', String(open));
  sidebar.inert = !open;
  projects.inert = open;
  (open ? back : trigger).focus();
}
trigger.addEventListener('click', () => setDevsec(true));
back.addEventListener('click', () => setDevsec(false));
document.addEventListener('keydown', event => {
  if (event.key === 'Escape' && app.classList.contains('devsec-open')) setDevsec(false);
});
projects.inert = app.classList.contains('devsec-open');

document.querySelectorAll('.sidebar-stack .nav').forEach(nav => {
  const links = [...nav.querySelectorAll('a')];
  links.forEach((link, i) => { link.style.setProperty('--i', i); link.addEventListener('pointerenter', () => move(link)); link.addEventListener('focus', () => move(link)); });
  const indicator = document.createElement('span'); indicator.className = 'nav-indicator'; indicator.setAttribute('aria-hidden', 'true'); nav.prepend(indicator);
  const active = nav.querySelector('.active') || links[0];
  function move(link) { indicator.style.height = `${link.offsetHeight}px`; indicator.style.setProperty('--indicator-y', `${link.offsetTop}px`); }
  move(active); nav.addEventListener('pointerleave', () => move(active)); nav.addEventListener('focusout', event => { if (!nav.contains(event.relatedTarget)) move(active); });
});
