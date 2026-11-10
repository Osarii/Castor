# Arreglar «Access denied … (using password: YES)» en DBeaver

MySQL 8 de MacPorts en Mac Intel.

El error quiere decir que la contraseña de `root` que tiene DBeaver no es la correcta. Primero intente escribirla de nuevo: clic derecho en la conexión → **Edit Connection** → **Password**. Si no la recuerda, cámbiela con estos pasos.

## 1. Detener MySQL

```bash
sudo port unload mysql8-server
```

## 2. Arrancarlo sin revisar contraseñas

Con `--skip-networking` solo se puede entrar desde esta Mac, no por la red.

```bash
sudo /opt/local/lib/mysql8/bin/mysqld_safe --skip-grant-tables --skip-networking &
```

Espere unos 5 segundos antes de seguir.

## 3. Entrar como root sin contraseña

```bash
/opt/local/lib/mysql8/bin/mysql -u root
```

## 4. Poner la contraseña nueva

Dentro de MySQL (cambie `su_nueva_clave`):

```sql
FLUSH PRIVILEGES;
ALTER USER 'root'@'localhost' IDENTIFIED BY 'su_nueva_clave';
EXIT;
```

## 5. Apagar el modo sin contraseñas

Le pide la contraseña nueva:

```bash
/opt/local/lib/mysql8/bin/mysqladmin -u root -p shutdown
```

## 6. Arrancar MySQL normal

```bash
sudo port load mysql8-server
```

## 7. Comprobar desde la terminal

```bash
/opt/local/lib/mysql8/bin/mysql -u root -p -h 127.0.0.1 -e "SELECT 1"
```

Si imprime `1`, la contraseña y el puerto están bien.

## 8. DBeaver

| Campo | Valor |
|---|---|
| Server Host | `127.0.0.1` |
| Port | `3306` |
| Username | `root` |
| Password | la contraseña nueva |

Si sale **«Public Key Retrieval is not allowed»**: **Driver properties** → `allowPublicKeyRetrieval` = `true`.

## Si DBeaver no encuentra el servidor

MacPorts trae `skip-networking`, que apaga el puerto 3306. Esto ya está corregido en `/opt/local/etc/mysql8/my.cnf`:

```ini
[mysqld]
skip-networking=0
port = 3306
bind-address = 127.0.0.1
```

Para ver si el puerto está abierto:

```bash
netstat -an -p tcp | grep "\.3306 "
```

Debe aparecer `127.0.0.1.3306 … LISTEN`.
