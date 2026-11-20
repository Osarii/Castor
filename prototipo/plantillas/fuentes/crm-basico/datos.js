// Datos de la empresa: los rellena Castor con los datos del proyecto al generar la plantilla.
window.CRM_CONFIG = {
  empresa: "{{empresa.nombre}}",
  rubro: "{{empresa.rubro}}",
  responsable: "{{contacto.nombre}}",
  correo: "{{contacto.correo}}",
  telefono: "{{contacto.telefono}}",
  diasSeguimiento: "{{seguimiento.dias}}"
};
