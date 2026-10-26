import { readFileSync } from 'node:fs';
import { createApp } from './app.js';
import { openDatabase } from './db.js';

const PORT = process.env.PORT || 3000;
const db = openDatabase();
const seed = readFileSync(new URL('./seed.sql', import.meta.url), 'utf8');
db.exec(seed);

const app = createApp(db);

app.listen(PORT, () => {
  console.log(`Backend escuchando en puerto ${PORT}`);
});
