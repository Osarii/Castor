import React from 'react';
import ReactDOM from 'react-dom/client';
import './styles/tokens.css';
import './styles/base.css';
import './styles/components.css';
import './styles/theme.css';
import './styles/tailwind.css';
import { APP } from './app/navegacion.js';
import App from './App.jsx';

if (typeof document !== 'undefined' && APP.paleta) {
  document.documentElement.setAttribute('data-paleta', APP.paleta);
}

ReactDOM.createRoot(document.getElementById('root')).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);
