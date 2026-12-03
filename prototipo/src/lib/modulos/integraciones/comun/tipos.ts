export type Proveedor = 'trello' | 'gmail' | 'spotify';
export type EstadoIntegracion = { proveedor: Proveedor; conectado: boolean };
export type TableroTrello = { id: string; name: string; url?: string };
export type ListaTrello = { id: string; name: string };
export type TarjetaTrello = { id: string; idList: string; name: string; desc: string; url?: string };
export type MensajeGmail = { id: string; snippet?: string; headers?: { name: string; value: string }[] };
export type DetalleGmail = { id: string; de: string; asunto: string; fecha: string; texto: string };
