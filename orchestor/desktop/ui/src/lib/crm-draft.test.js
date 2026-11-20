import {test,expect} from 'bun:test';
import {parseCrmDraft} from './crm-draft.js';
const draft={schema:'castor.crm.mission.v1',requires_review:true,report_id:'12345678-1234-1234-1234-123456789abc',title:'Error al abrir',objective:'Reproducir y corregir',criteria:'Prueba de regresión en verde'};
test('CRM imports context without importing execution permissions',()=>{const result=parseCrmDraft(JSON.stringify({...draft,manifiesto:{danger:true},modo:'autonomo_controlado'}));expect(result.title).toBe(draft.title);expect(result.manifiesto).toBeUndefined();expect(result.modo).toBeUndefined();});
test('CRM rejects unreviewed, unrelated and oversized proposals',()=>{expect(()=>parseCrmDraft(JSON.stringify({...draft,requires_review:false}))).toThrow();expect(()=>parseCrmDraft('{}')).toThrow();expect(()=>parseCrmDraft('x'.repeat(24001))).toThrow();});
