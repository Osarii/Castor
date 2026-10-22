export async function getHealth() {
  const res = await fetch('/api/health');
  if (!res.ok) {
    let message = `Error HTTP ${res.status}`;
    try {
      const data = await res.json();
      if (data && data.error) {
        message = data.error;
      }
    } catch {
      // Ignorar fallo de parseo JSON
    }
    throw new Error(message);
  }
  return res.json();
}
