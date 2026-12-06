export const previewApp = $state<{
  activa: { id: string; url: string; repo: string } | null;
}>({ activa: null });
