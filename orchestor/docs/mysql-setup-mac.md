# Instalar y usar MySQL en Mac (MacPorts)

Guía paso a paso para instalar MySQL 8 en un Mac Intel usando MacPorts y conectarlo con DBeaver.

## Requisitos previos

- Mac Intel con macOS
- MacPorts instalado (`port` disponible en terminal)
- DBeaver Community (o Pro) descargado

## Paso 1: Instalar MySQL con MacPorts

### 1.1 Actualizar MacPorts (recomendado)
```bash
sudo port selfupdate
```

### 1.2 Instalar MySQL 8
```bash
sudo port install mysql8-server
```

Esto instala:
- `mysql8`: Cliente MySQL
- `mysql8-server`: Servidor MySQL
- `mysql_select`: Utilidad para seleccionar qué versión de MySQL usar

### 1.3 Inicializar la base de datos (primera vez)
```bash
sudo /opt/local/lib/mysql8/bin/mysqld_safe --user=_mysql &
```

O usar el comando de inicialización:
```bash
sudo /opt/local/lib/mysql8/bin/mysql_install_db --user=_mysql --basedir=/opt/local/share/mysql8 --datadir=/opt/local/var/db/mysql8
```

## Paso 2: Arrancar y detener MySQL

### Arrancar el servidor
```bash
sudo port load mysql8-server
```

O si ya estaba corriendo:
```bash
sudo port start mysql8-server
```

### Detener el servidor
```bash
sudo port unload mysql8-server
```

### Ver estado
```bash
sudo port status mysql8-server
```

## Paso 3: Verificar que MySQL está corriendo

```bash
/opt/local/bin/mysql -u root -p
```

Presiona Enter cuando pida contraseña (por defecto no hay contraseña inicial).

Para salir:
```sql
exit;
```

## Paso 4: Instalar DBeaver

### 4.1 Descargar DBeaver
1. Ve a https://dbeaver.io/download/
2. Descarga la versión Community para Mac Intel
3. Abre el `.dmg` y arrastra DBeaver a Applications

### 4.2 Abrir DBeaver
- Abre Aplicaciones → DBeaver
- O usa Spotlight (Cmd + Espacio) y escribe "DBeaver"

## Paso 5: Conectar MySQL con DBeaver

### 5.1 Crear nueva conexión
1. En DBeaver, ve a **Database** → **New Database Connection**
2. Busca **MySQL** y selecciona
3. Haz click en **Next**

### 5.2 Configurar conexión

Rellena los siguientes campos:

| Campo | Valor |
|-------|-------|
| **Server Host** | `localhost` o `127.0.0.1` |
| **Port** | `3306` (puerto por defecto) |
| **Database** | (dejar vacío inicialmente) |
| **Username** | `root` |
| **Password** | (vacío si es primera vez) |
| **Save password** | Marcar ✓ |

### 5.3 Probar conexión
- Haz click en **Test Connection**
- Si pide descargar drivers, acepta
- Deberías ver "Connected"

### 5.4 Finalizar
- Haz click en **Finish**
- Ahora verás MySQL en la lista de conexiones a la izquierda

## Paso 6: Usar MySQL en DBeaver

### Ver bases de datos existentes
- Expand MySQL en el árbol izquierdo
- Verás carpetas para `Databases`, `Users`, etc.

### Crear nueva base de datos
1. Click derecho en **Databases**
2. **New Database**
3. Asigna un nombre (ej: `mi_proyecto`)
4. Haz click en **Create**

### Ejecutar consultas SQL
1. Click derecho en tu base de datos
2. **SQL Editor** → **New SQL Script**
3. Escribe tu SQL:
   ```sql
   CREATE TABLE usuarios (
     id INT AUTO_INCREMENT PRIMARY KEY,
     nombre VARCHAR(100),
     email VARCHAR(100)
   );
   ```
4. Presiona **Ctrl+Enter** (o Cmd+Enter en Mac) para ejecutar

## Solución de problemas

### MySQL no arranca
```bash
sudo port start mysql8-server
# Si da error, revisa los logs:
tail -f /opt/local/var/db/mysql8/*.err
```

### No puedo conectar desde DBeaver
- Verifica que MySQL está corriendo: `sudo port status mysql8-server`
- Verifica el puerto: debe ser 3306
- Intenta sin contraseña primero

### Cambiar contraseña de root (opcional)
```bash
/opt/local/bin/mysql -u root
```

Luego en MySQL:
```sql
ALTER USER 'root'@'localhost' IDENTIFIED BY 'tu_nueva_contraseña';
FLUSH PRIVILEGES;
EXIT;
```

Después actualiza la contraseña en DBeaver.

## Comandos útiles

```bash
# Ver todas las bases de datos
/opt/local/bin/mysql -u root -e "SHOW DATABASES;"

# Hacer backup de una base de datos
/opt/local/bin/mysqldump -u root -p nombre_db > backup.sql

# Restaurar desde backup
/opt/local/bin/mysql -u root -p nombre_db < backup.sql

# Ver usuarios
/opt/local/bin/mysql -u root -e "SELECT user, host FROM mysql.user;"

# Instalar autocompletar (opcional)
sudo port install mysql8-tools
```

## Referencia rápida

| Acción | Comando |
|--------|---------|
| Instalar | `sudo port install mysql8-server` |
| Arrancar | `sudo port start mysql8-server` |
| Detener | `sudo port stop mysql8-server` |
| Estado | `sudo port status mysql8-server` |
| Conectar CLI | `/opt/local/bin/mysql -u root -p` |
| Cargar al inicio | `sudo port load mysql8-server` |

---

**Nota:** Si prefieres que MySQL se inicie automáticamente al arrancar tu Mac, usa:
```bash
sudo port load mysql8-server
```
