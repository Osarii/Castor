# Especificación del Formato de Plantillas para Weir / Fiber

Esta especificación define el estándar técnico, las restricciones de seguridad, el modelo de datos y las directrices de empaquetado para las plantillas visuales deterministas utilizadas por el motor de orquestación **Weir / Fiber**.

---

## 1. Visión General y Filosofía de Diseño

Las plantillas en Weir permiten desacoplar el diseño visual y la estructura estética de la generación de contenido por modelos de lenguaje.

- **Determinismo estricto**: El agente de IA no genera código ejecutable ni escribe archivos arbitrarios; únicamente produce un objeto JSON que satisface el contrato de campos declarado en `plantilla.json`.
- **Renderizado del lado del motor**: Fiber se encarga de leer el paquete ZIP, validar los tipos y longitudes de los datos, aplicar el escape contextual correspondiente y renderizar los archivos en el árbol de trabajo final.
- **Seguridad por diseño**: Toda plantilla se somete a validación estricta de rutas, candado HTML y verificación de licencias antes de su ejecución o integración.

---

## 2. Estructura del Paquete ZIP

Cada plantilla es un archivo comprimido en formato ZIP estándar con las siguientes características estructurales:

```text
mi-plantilla.zip
├── plantilla.json             (Obligatorio: manifiesto de la plantilla)
├── LICENSE-ATRIBUCION.md      (Obligatorio: licencia permisiva y créditos)
├── index.html                 (Archivo de salida por defecto, o según "salida")
├── config.json                (Opcional: configuración o datos dinámicos)
├── assets/
│   ├── app.js                 (Opcional: JS ya precompilado y empaquetado)
│   ├── estilos.css            (Opcional: hojas de estilo CSS locales)
│   └── logo.svg               (Opcional: imágenes o recursos locales)
```

### 2.1. Archivos Obligatorios en la Raíz
1. **`plantilla.json`**: Manifiesto descriptivo en formato JSON que declara el nombre, la versión, el archivo de salida, las URLs externas autorizadas y el esquema de campos permitidos.
2. **`LICENSE-ATRIBUCION.md`**: Archivo de texto Markdown que contiene la licencia de código abierto aprobada y los créditos explícitos al autor o repositorio original.

### 2.2. Archivo de Salida (`salida`)
- Define la ruta relativa del archivo principal generado (por ejemplo, `index.html` o `dashboard.html`).
- Si no se especifica en `plantilla.json`, el valor predeterminado es `index.html`.
- El archivo indicado por `salida` **debe existir** dentro del archivo ZIP.

---

## 3. Límites de Capacidad y Restricciones Estructurales

Para garantizar la estabilidad del motor y prevenir ataques de denegación de servicio (ZIP bombs, agotamiento de memoria):

| Parámetro | Límite Máximo | Descripción |
| :--- | :--- | :--- |
| **Cantidad de archivos** | 64 archivos | Total de entradas dentro del ZIP (archivos y directorios). |
| **Tamaño total descomprimido** | 1 MB (1,048,576 bytes) | Suma de los bytes de todos los archivos descomprimidos. |
| **Tamaño del archivo ZIP** | 1 MB (1,048,576 bytes) | Tamaño del archivo comprimido en disco o memoria. |
| **Elementos por lista** | 20 elementos | Límite `max_items` para campos de tipo colección/lista. |
| **Longitud de campo simple** | 80 caracteres | Límite `max` para valores de texto en campos simples. |
| **Longitud de nombre de campo** | 32 caracteres | Identificadores en minúsculas: `^[a-z][a-z0-9_]*$`. |

En `modo: "repo"`, los límites del paquete son 800 archivos y 16 MiB tanto para el ZIP como para el total descomprimido. Los demás límites de campos no cambian.

### 3.1. Rutas Seguras (Anti Zip-Slip)
- Todas las rutas dentro del ZIP deben ser relativas y seguras.
- Queda prohibido el uso de segmentos padre (`..`).
- Queda prohibido el uso de barras iniciales absolutas (`/` o `\`).
- Queda prohibido el uso de caracteres de dos puntos (`:`) para prevenir Alternate Data Streams o esquemas de unidad en Windows.
- Queda prohibido el uso de caracteres nulos (`\0`) o caracteres de control ASCII.
- No se permiten enlaces simbólicos (*symlinks*) ni archivos especiales dentro del paquete.

---

## 4. Esquema del Manifiesto `plantilla.json`

El archivo `plantilla.json` define el contrato estricto de datos.

### Modo repo

Una plantilla puede declarar `"modo": "repo"` y `"campos_en": ["src/config.ts"]`. En este modo el ZIP representa un repositorio completo: Fiber solo interpreta como UTF-8, valida marcadores y renderiza los archivos enumerados en `campos_en`. El resto se trata como opaco y se copia byte a byte, incluidos dotfiles, extensiones no reconocidas y archivos no UTF-8. `index.html` y `salida` no son obligatorios; sin `salida`, los archivos se escriben en la raíz del candidato.

Las rutas continúan sujetas a las protecciones contra zip-slip, enlaces simbólicos y límites del paquete. Fiber nunca ejecuta ni compila el código de la plantilla; el usuario instala o compila ese código fuera de Weir.

En un archivo declarado en `campos_en`, `{{@abre}}` representa `{{` literal y `{{@cierra}}` representa `}}` literal. Son marcadores reservados, no se declaran en `campos` ni cuentan como campos usados. Se sustituyen al final del renderizado; las llaves que produzcan, o las que ya vengan dentro de un valor de campo, no se vuelven a interpretar como marcadores.

Dentro de un bloque de lista, `{{@sep}}` divide el cuerpo: el texto posterior se emite solo entre elementos, nunca tras el último (útil para comas en arrays JSON). Ejemplo: `{{#items}}"{{nombre}}"{{@sep}},\n{{/items}}`.

### 4.1. Ejemplo de Manifiesto Completo

```json
{
  "nombre": "Dashboard Métricas Financieras",
  "version": 1,
  "salida": "index.html",
  "permite_externos": [
    "https://fonts.googleapis.com",
    "https://fonts.gstatic.com"
  ],
  "campos": {
    "marca": {
      "descripcion": "Nombre de la marca o empresa",
      "max": 80
    },
    "subtitulo": {
      "descripcion": "Descripción corta bajo la marca",
      "max": 80
    },
    "metricas": {
      "tipo": "lista",
      "descripcion": "Tarjetas con indicadores principales",
      "max_items": 20,
      "campos_item": {
        "etiqueta": {
          "descripcion": "Nombre del indicador",
          "max": 80
        },
        "valor": {
          "descripcion": "Cifra o valor del indicador",
          "max": 40
        }
      }
    }
  }
}
```

### 4.2. Propiedades del Manifiesto
- **`nombre`** *(string, obligatorio)*: Nombre legible de la plantilla.
- **`version`** *(entero positivo, obligatorio)*: Versión del esquema del manifiesto (actualmente `1`).
- **`salida`** *(string, opcional)*: Ruta relativa al archivo principal generado. Valor por defecto: `"index.html"`.
- **`permite_externos`** *(array de strings, opcional)*: Lista blanca de dominios o prefijos de URLs autorizadas para cargar recursos externos (por ejemplo, fuentes tipográficas). Si está ausente o vacío, se prohíbe cualquier petición de red externa.
- **`campos`** *(objeto, obligatorio)*: Diccionario que asocia el nombre de cada marcador con su especificación técnica.

### 4.3. Especificación de Campos
1. **Campos simples de texto**:
   - `descripcion` *(string)*: Instrucción clara para el modelo de lenguaje sobre qué contenido generar.
   - `max` *(entero positivo)*: Límite estricto de caracteres permitido (máximo `80`).
2. **Campos de tipo lista**:
   - `tipo`: Debe ser `"lista"` o `"array"` (o inferido por la presencia de `max_items`).
   - `descripcion` *(string)*: Resumen del propósito de la colección.
   - `max_items` *(entero positivo)*: Cantidad máxima de elementos generables (máximo `20`).
   - `campos_item` *(objeto, opcional)*: Esquema de los subcampos que componen cada elemento de la lista. Cada subcampo individual debe satisfacer las reglas de longitud (`max <= 80`) e identificador válido.

---

## 5. Sintaxis de Marcadores de Renderizado

Los archivos de texto de la plantilla pueden contener marcadores declarativos para la interpolación de datos.

### 5.1. Marcadores de Campos Simples
```html
<h1>{{marca}}</h1>
<p>{{subtitulo}}</p>
```
El motor reemplazará `{{marca}}` por el valor textual validado y escapado según el contexto (por ejemplo, escapando caracteres especiales HTML `&`, `<`, `>`, `"`, `'`).

### 5.2. Marcadores de Bloques de Lista
Para iterar sobre colecciones de elementos, se utiliza la sintaxis de apertura `{{#nombre_lista}}` y cierre `{{/nombre_lista}}`:

```html
<div class="rejilla-metricas">
  {{#metricas}}
  <div class="tarjeta">
    <span class="etiqueta">{{etiqueta}}</span>
    <span class="valor">{{valor}}</span>
  </div>
  {{/metricas}}
</div>
```

### 5.3. Reglas Estrictas de Formación y Correspondencia
1. **Marcadores bien formados**:
   - Todo delimitador de apertura `{{` debe cerrarse con `}}`.
   - No se permiten delimitadores de cierre `}}` huérfanos.
   - Todo bloque de lista abierto con `{{#lista}}` debe cerrarse con `{{/lista}}` en el mismo archivo.
   - No se permite el solapamiento o desbalance de bloques de lista.
2. **Correspondencia Biyectiva Obligatoria**:
   - **Todo marcador presente en los archivos debe estar declarado en `plantilla.json`**. El uso de marcadores no registrados causará un error de validación.
   - **Todo campo declarado en `plantilla.json` debe utilizarse al menos una vez** en alguno de los archivos de la plantilla. Se rechazan campos declarados huérfanos.

---

## 6. Reglas de Licencia y Atribución

Toda plantilla distribuida o utilizada en Weir debe cumplir con criterios estrictos de propiedad intelectual y trazabilidad.

### 6.1. Archivo `LICENSE-ATRIBUCION.md`
- Debe ubicarse obligatoriamente en la raíz del paquete ZIP.
- No puede estar vacío.
- Debe incluir información clara de autoría: autor o proyecto creador original, año de publicación o *copyright*, y enlace o URL de procedencia (por ejemplo, enlace al repositorio de GitHub o sitio web del proyecto base).

### 6.2. Licencias de Código Abierto Permitidas
Únicamente se admiten licencias de código abierto **permisivas** reconocidas:
- **`MIT`**
- **`Apache-2.0`** (o `Apache License, Version 2.0`)
- **`BSD`** (incluyendo `BSD-2-Clause` y `BSD-3-Clause`)
- **`ISC`**

### 6.3. Licencias Excluidas
Queda estrictamente prohibido el uso de:
- Licencias con copyleft recíproco o restrictivo (por ejemplo, `GPL-2.0`, `GPL-3.0`, `AGPL-3.0`, `LGPL`).
- Licencias con cláusulas no comerciales o sin obras derivadas (por ejemplo, `CC-BY-NC`, `CC-BY-ND`).
- Licencias propietarias, código con derechos reservados no licenciados (*All Rights Reserved*) o paquetes sin atribución de licencia explícita.

---

## 7. Reglas de Seguridad y Candado HTML

Para impedir ataques de inyección, ejecución remota de código o fugas de telemetría:

### 7.1. Ausencia de Scripts Remotos
- Ningún archivo HTML o plantilla puede incluir etiquetas `<script src="http...">` apuntando a CDNs externas no autorizadas.
- Todos los recursos ejecutables deben estar contenidos localmente dentro del paquete ZIP.
- Cualquier recurso externo (como hojas de estilos o fuentes) debe estar expresamente listado en `permite_externos`.

### 7.2. Código JavaScript Precompilado
- No se admite código fuente JSX, TSX, TypeScript ni módulos no resueltos que requieran un compilador de Node.js en tiempo de ejecución.
- Los archivos JavaScript deben entregarse ya empaquetados y compilados (*bundled*) en código JavaScript estándar ejecutable directamente por el navegador.

### 7.3. Aislamiento de Marcadores (Ningún Marcador en Código Ejecutable)
> [!IMPORTANT]
> **Regla de oro de seguridad**: Está terminantemente prohibido colocar marcadores `{{...}}` dentro de código JavaScript o TypeScript (archivos `.js`, `.mjs`, `.ts`) o dentro de bloques `<script>` ejecutables en archivos HTML.

- La interpolación de cadenas en código fuente JavaScript minificado introduce riesgos graves de ruptura sintáctica e inyección de código.
- Los marcadores dinámicos solo pueden residir en:
  1. **Archivos de datos JSON desacoplados** (por ejemplo, `config.json` o `datos.json`), que la aplicación cliente cargue mediante una petición relativa `fetch('./config.json')`.
  2. **Atributos de datos HTML o elementos del DOM** (por ejemplo, `<div data-marca="{{marca}}">` o texto plano `<h1>{{marca}}</h1>`), los cuales son leídos por los scripts del cliente al inicializarse.
  3. **Bloques `<script type="application/json">`** con identificador seguro, donde el contenido es puramente interpretado como datos y no como código ejecutable.

### 7.4. Candado HTML (*HTML Lock*)
Los archivos HTML procesados por Weir no deben contener:
- Elementos de incrustación arbitraria o ventanas flotantes: `<iframe`, `<object`, `<embed`.
- Manejadores de eventos JavaScript en línea en atributos HTML (por ejemplo, `onload=`, `onclick=`, `onerror=`).
- Pseudo-protocolos ejecutables en hipervínculos o atributos (por ejemplo, `href="javascript:..."`).

---

## 8. Guía: Cómo Crear una Plantilla desde un Proyecto React

Esta sección describe el procedimiento paso a paso para convertir una aplicación o panel desarrollado en React en una plantilla compatible con Weir / Fiber.

### Paso 1: Configurar la Compilación con Rutas Relativas
En proyectos basados en Vite o Next/Webpack estático, es indispensable asegurar que los enlaces a scripts y estilos utilicen rutas relativas (`./`) en lugar de rutas absolutas a la raíz del servidor (`/assets/...`).

En `vite.config.js` (o `vite.config.ts`):
```javascript
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  base: './', // Genera rutas relativas para que la plantilla funcione en cualquier ruta
  build: {
    outDir: 'dist',
    assetsDir: 'assets',
  },
});
```

### Paso 2: Desacoplar la Inyección de Datos Dinámicos
En lugar de insertar marcadores `{{...}}` en los componentes JSX/TSX, cree un mecanismo de lectura desacoplado:

**Opción A: Archivo `config.json`**
Cree un archivo `public/config.json` con la plantilla de marcadores:
```json
{
  "titulo": "{{titulo}}",
  "usuario": "{{usuario}}",
  "elementos": [
    {{#elementos}}
    {
      "nombre": "{{nombre}}",
      "descripcion": "{{descripcion}}"
    }
    {{/elementos}}
  ]
}
```
En el componente principal de React (`App.jsx`):
```javascript
import React, { useEffect, useState } from 'react';

export function App() {
  const [datos, setDatos] = useState(null);

  useEffect(() => {
    fetch('./config.json')
      .then((res) => res.json())
      .then((data) => setDatos(data))
      .catch((err) => console.error("Error al cargar configuración:", err));
  }, []);

  if (!datos) {
    return <div className="cargando">Cargando interfaz...</div>;
  }

  return (
    <div className="panel">
      <h1>{datos.titulo}</h1>
      <p>Usuario: {datos.usuario}</p>
      <ul>
        {datos.elementos?.map((elem, idx) => (
          <li key={idx}>
            <strong>{elem.nombre}</strong>: {elem.descripcion}
          </li>
        ))}
      </ul>
    </div>
  );
}
```

### Paso 3: Compilar Fuera del Motor Weir
Ejecute la compilación del proyecto React en su entorno local o proceso de CI **una sola vez**:
```bash
npm run build
```
Esto creará el directorio `dist/` con el HTML compilado, los archivos JavaScript agrupados y los estilos CSS.

### Paso 4: Seleccionar Exclusivamente los Artefactos Compilados
Copie únicamente el contenido de `dist/` al directorio de trabajo de la plantilla.
> [!CAUTION]
> **NUNCA** incluya directorios como `node_modules/`, `.git/`, archivos de configuración de desarrollo (`package.json`, `vite.config.js`), ni código fuente `.tsx`/`.jsx` en el paquete de la plantilla. Solo deben incluirse los activos finales estáticos.

### Paso 5: Añadir `plantilla.json` y `LICENSE-ATRIBUCION.md`
1. Cree `plantilla.json` en la raíz de los archivos compilados, declarando los campos correspondientes a los marcadores utilizados en `config.json` o `index.html`.
2. Cree `LICENSE-ATRIBUCION.md` con la atribución formal y licencia MIT/Apache/BSD/ISC de la biblioteca visual o componentes utilizados.

### Paso 6: Empaquetar y Validar
Comprima los archivos en un ZIP:
```bash
cd dist
zip -r ../mi-plantilla-react.zip .
```

Verifique la validez técnica de la plantilla ejecutando el validador oficial de Fiber:
```bash
cargo run -p fiber --example validar_plantilla -- mi-plantilla-react.zip
```
Si el validador emite código de salida `0` y confirma todas las comprobaciones, la plantilla está lista para integrarse en el motor.
