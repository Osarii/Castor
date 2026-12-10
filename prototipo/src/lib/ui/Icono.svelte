<script module lang="ts">
  import { Activity, ArrowDown, Bell, Check, ChevronDown, CircleCheck, CircleHelp, Clock3, Copy, MessageSquare, Globe, Settings, Download, Expand, Eye, FolderKanban, Hand, LibraryBig, LockKeyhole, Menu, Mic, MicOff, Minus, MoreHorizontal, MousePointer2, Network, PanelLeft, Paperclip, Play, Plus, QrCode, RotateCcw, RotateCw, Search, Send, ShieldCheck, Smartphone, Sun, Moon, Users, Video, Wifi, X, Zap, ChevronLeft, ChevronRight, Terminal, Monitor, FileCode2, StickyNote, PanelsTopLeft, Grid2X2, Pause, Bot, Cpu, Wrench, Image } from 'lucide-svelte';
  import type { NombreIcono } from '$lib/iconos';
  const mapa: Record<NombreIcono, any> = {
    panel: PanelLeft, cal: Clock3, onda: Activity, libro: LibraryBig, mas: Plus, menos: Minus, buscar: Search, sol: Sun, luna: Moon,
    atras: ChevronLeft, sig: ChevronRight, ajustar: Expand, play: Play, escudo: ShieldCheck, cursor: MousePointer2, mano: Hand,
    nodo: Network, video: Video, check: Check, candado: LockKeyhole, portatil: Terminal, monitor: Monitor, girando: RotateCw,
    reloj: Clock3, hecho: CircleCheck, alerta: CircleHelp, maletin: FolderKanban, adjunto: Paperclip, enviar: Send, descargar: Download,
    ojo: Eye, micOff: MicOff, mic: Mic, celular: Smartphone, qr: QrCode, campana: Bell, fijar: Zap, menu: Menu, cerrar: X,
    ordenar: MoreHorizontal, wifi: Wifi, usuario: Users, chat: MessageSquare, globo: Globe, ajustes: Settings,
    codigo: FileCode2, notas: StickyNote, ventanas: PanelsTopLeft, mosaico: Grid2X2,
    pausa: Pause, agente: Bot, modelo: Cpu, herramienta: Wrench, imagen: Image,
    copiar: Copy, abajo: ChevronDown, bajar: ArrowDown, reintentar: RotateCcw,
  };
</script>
<script lang="ts">
  let { nombre, clase = '', tamano = 18, trazo = 1.75 }: { nombre: NombreIcono; clase?: string; tamano?: number; trazo?: number } = $props();
  const Icon = $derived(mapa[nombre] ?? CircleHelp);
</script>
<Icon class="ic {clase}" size={tamano} strokeWidth={trazo} aria-hidden="true" />
