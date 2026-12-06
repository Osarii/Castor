(() => {
  document.querySelectorAll('[data-castor-ref]').forEach(e => e.removeAttribute('data-castor-ref'));
  const visible = e => {
    if (e.closest('[hidden], [inert], [aria-hidden="true"]')) return false;
    const r = e.getBoundingClientRect();
    const s = getComputedStyle(e);
    return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none';
  };
  const rol = e => e.getAttribute('role') || (
    e.tagName === 'INPUT' && ['checkbox', 'radio'].includes(e.type) ? e.type
      : { BUTTON: 'button', SUMMARY: 'button', A: 'link', INPUT: 'textbox', TEXTAREA: 'textbox', SELECT: 'combobox' }[e.tagName] || e.tagName.toLowerCase()
  );
  const nombre = e => {
    const referencias = (e.getAttribute('aria-labelledby') || '').split(/\s+/).filter(Boolean);
    const referido = referencias.map(id => document.getElementById(id)?.textContent?.trim()).filter(Boolean).join(' ');
    const etiquetas = Array.from(e.labels || [], label => label.innerText?.trim()).filter(Boolean).join(' ');
    return (referido || e.getAttribute('aria-label')?.trim() || etiquetas || e.innerText?.trim() || e.title || e.placeholder || '').slice(0, 120);
  };
  const elementos = [...document.querySelectorAll(
    'button,summary,a[href],input,textarea,select,[role="button"],[role="link"],[role="checkbox"],[role="radio"],[role="switch"],[role="tab"],h1,h2,h3,h4,h5,h6'
  )].filter(visible).slice(0, 300);
  return { titulo: document.title, url: location.href, elementos: elementos.map((e, i) => {
    const ref = 'e' + (i + 1);
    e.setAttribute('data-castor-ref', ref);
    return { ref, rol: rol(e), texto: nombre(e), habilitado: !e.disabled, visible: true };
  }) };
})()
