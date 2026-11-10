#!/usr/bin/env bash
# ==============================================================================
# Weir · Script de despliegue en servidor Oracle Cloud Always Free (ARM Ubuntu)
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ORCHESTOR_DIR="$(cd "${SCRIPT_DIR}/../.." && pwd)"
RELEASE_DIR="${ORCHESTOR_DIR}/target/oracle-release"

echo "================================================================="
echo "  Weir · Despliegue en producción (Oracle Cloud)"
echo "================================================================="

# 1. Verificación de permisos de superusuario
if [ "$(id -u)" -ne 0 ]; then
  echo "Error: Este script debe ejecutarse con privilegios de superusuario (sudo)." >&2
  echo "Uso: sudo ./infra/oracle/desplegar.sh" >&2
  exit 1
fi

# 2. Verificación de artefactos compilados
if [ ! -f "${RELEASE_DIR}/weir-server" ]; then
  if [ -f "${ORCHESTOR_DIR}/target/release/weir-server" ]; then
    mkdir -p "${RELEASE_DIR}"
    cp "${ORCHESTOR_DIR}/target/release/weir-server" "${RELEASE_DIR}/weir-server"
  else
    echo "Error: No se encontró el binario '${RELEASE_DIR}/weir-server'." >&2
    echo "Ejecute primero './infra/oracle/build.sh' antes de desplegar." >&2
    exit 1
  fi
fi

# 3. Creación del usuario y grupo del sistema 'weir'
echo "[1/6] Configurando usuario de sistema 'weir'..."
if ! id -u weir >/dev/null 2>&1; then
  useradd --system \
    --home-dir /var/lib/weir \
    --shell /usr/sbin/nologin \
    --user-group \
    --comment "Weir Orchestration Engine" \
    weir
  echo "  -> Creado usuario de sistema: weir"
else
  echo "  -> Usuario 'weir' ya existe."
fi

# 4. Creación de la estructura de directorios
echo "[2/6] Creando directorios en /opt/weir, /var/lib/weir, /etc/weir..."
mkdir -p /opt/weir/bin
mkdir -p /opt/weir/dist
mkdir -p /var/lib/weir/live-projects
mkdir -p /var/lib/weir/evidence
mkdir -p /var/log/weir
mkdir -p /etc/weir

# 5. Instalación de binarios y frontend
echo "[3/6] Instalando binarios y archivos de la interfaz web..."
cp "${RELEASE_DIR}/weir-server" /opt/weir/bin/weir-server
chmod 755 /opt/weir/bin/weir-server

if [ -f "${RELEASE_DIR}/fiber" ]; then
  cp "${RELEASE_DIR}/fiber" /opt/weir/bin/fiber
  chmod 755 /opt/weir/bin/fiber
fi

if [ -f "${RELEASE_DIR}/castor-servidor" ]; then
  cp "${RELEASE_DIR}/castor-servidor" /opt/weir/bin/castor-servidor
  chmod 755 /opt/weir/bin/castor-servidor
elif [ -f "${HOME}/castor-buscador/bin/servidor" ]; then
  cp "${HOME}/castor-buscador/bin/servidor" /opt/weir/bin/castor-servidor
  chmod 755 /opt/weir/bin/castor-servidor
fi

if [ -d "${RELEASE_DIR}/dist" ]; then
  rm -rf /opt/weir/dist/*
  cp -r "${RELEASE_DIR}/dist/"* /opt/weir/dist/
elif [ -d "${ORCHESTOR_DIR}/desktop/ui/dist" ]; then
  rm -rf /opt/weir/dist/*
  cp -r "${ORCHESTOR_DIR}/desktop/ui/dist/"* /opt/weir/dist/
fi

# Copiar base de Castor si está disponible y no existe en destino
if [ ! -f /var/lib/weir/castor-busqueda.db ]; then
  if [ -f "${HOME}/castor-buscador/datos/castor-busqueda.db" ]; then
    echo "  -> Copiando base de datos activa de Castor..."
    cp "${HOME}/castor-buscador/datos/castor-busqueda.db" /var/lib/weir/castor-busqueda.db
  fi
fi

# 6. Configuración de permisos y variables de entorno
echo "[4/6] Configurando permisos restrictivos y entorno..."
chown -R root:root /opt/weir
find /opt/weir -type d -exec chmod 755 {} +
find /opt/weir -type f -exec chmod 644 {} +
find /opt/weir/bin -maxdepth 1 -type f -exec chmod 755 {} +

chown -R weir:weir /var/lib/weir /var/log/weir
chmod 700 /var/lib/weir /var/lib/weir/live-projects /var/lib/weir/evidence
chmod 750 /var/log/weir

if [ ! -f /etc/weir/env ]; then
  echo "  -> Instalando archivo de configuración inicial en /etc/weir/env..."
  cp "${SCRIPT_DIR}/env.example" /etc/weir/env
  # Generar un token aleatorio automático para conveniencia
  AUTO_TOKEN="$(openssl rand -hex 32 2>/dev/null || cat /proc/sys/kernel/random/uuid 2>/dev/null || echo "weir-$(date +%s)")"
  sed -i "s/reemplace_por_un_token_largo_y_aleatorio_de_32_bytes/${AUTO_TOKEN}/" /etc/weir/env
  echo "  Token inicial guardado en /etc/weir/env (solo root y grupo weir)."
fi
chown root:weir /etc/weir/env
chmod 640 /etc/weir/env

# 7. Instalación y habilitación de servicios systemd
echo "[5/6] Instalando servicios systemd..."
cp "${SCRIPT_DIR}/weir-server.service" /etc/systemd/system/weir-server.service
cp "${SCRIPT_DIR}/castor.service" /etc/systemd/system/castor.service
chmod 644 /etc/systemd/system/weir-server.service /etc/systemd/system/castor.service

systemctl daemon-reload
systemctl enable castor.service weir-server.service

echo "[6/6] Iniciando servicios de Weir..."
systemctl restart castor.service || echo "Aviso: castor.service no se pudo iniciar inmediatamente (verifique binario)."
systemctl restart weir-server.service

echo ""
echo "================================================================="
echo "  Despliegue completado con éxito."
echo ""
echo "  Estado de los servicios:"
systemctl status weir-server.service --no-pager || true
echo ""
echo "  Verificación local rápida:"
echo "    curl -s http://127.0.0.1:3000/api/health"
echo "================================================================="
