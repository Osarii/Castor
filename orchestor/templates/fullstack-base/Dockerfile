# Imagen de producción: compila el frontend y lo sirve desde el backend en un solo contenedor.
#   docker build -t mi-app .
#   docker run -p 3000:3000 -v mi-app-datos:/datos mi-app
# Render y Railway detectan este Dockerfile; configura las variables de .env.example en su panel.

FROM node:24-slim AS frontend
WORKDIR /app/frontend
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci --ignore-scripts
COPY frontend/ ./
RUN npx vite build --outDir /app/dist

FROM node:24-slim
ENV NODE_ENV=production PORT=3000 DB_PATH=/datos/app.db FRONTEND_DIST=/app/dist
WORKDIR /app/backend
COPY backend/package.json backend/package-lock.json ./
RUN npm ci --omit=dev --ignore-scripts
COPY backend/src ./src
COPY --from=frontend /app/dist /app/dist
RUN mkdir -p /datos && chown node:node /datos
USER node
VOLUME ["/datos"]
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=3s CMD node -e "fetch('http://127.0.0.1:'+process.env.PORT+'/api/health').then(r=>process.exit(r.ok?0:1)).catch(()=>process.exit(1))"
CMD ["node", "src/server.js"]
