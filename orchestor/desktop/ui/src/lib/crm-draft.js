// Imports only human-readable context. Never accepts providers, permissions or S0 from CRM.
export function parseCrmDraft(text) {
  if (new TextEncoder().encode(text).length > 24000) throw new Error('El archivo del CRM es demasiado grande.');
  const d=JSON.parse(text);
  if(d.schema!=='castor.crm.mission.v1'||d.requires_review!==true||!/^[-a-f0-9]{36}$/.test(d.report_id)) throw new Error('No es una propuesta de misión del CRM.');
  for(const [key,max] of [['title',160],['objective',5000],['criteria',3000]]) {
    if(typeof d[key]!=='string'||!d[key].trim()||[...d[key]].length>max)throw new Error('La propuesta tiene campos inválidos.');
  }
  return {title:d.title,objective:d.objective,criteria:d.criteria,reportId:d.report_id};
}
