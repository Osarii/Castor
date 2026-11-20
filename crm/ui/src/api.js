export async function api(path, method='GET', data) {
  const response=await fetch('/api/'+path,{method,headers:data?{'Content-Type':'application/json'}:{},...(data?{body:JSON.stringify(data)}:{})});
  const value=await response.json();
  if(!response.ok) throw new Error(value.error || 'No se pudo completar la operación');
  return value;
}
export function download(name, data, mime='application/json') {
  const blob=new Blob([typeof data==='string'?data:JSON.stringify(data,null,2)],{type:mime});
  const url=URL.createObjectURL(blob); const a=document.createElement('a'); a.href=url; a.download=name; a.click(); setTimeout(()=>URL.revokeObjectURL(url),1000);
}
export const statuses={nuevo:'Nuevo',en_revision:'En revisión',planificado:'Planificado',resuelto:'Resuelto',cerrado:'Cerrado'};
export const kinds={bug:'Un error',recomendacion:'Una idea',experiencia:'Mi experiencia'};
