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
