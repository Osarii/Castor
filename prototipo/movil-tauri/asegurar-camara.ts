const ruta = new URL('./gen/android/app/src/main/AndroidManifest.xml', import.meta.url);
const manifiesto = await Bun.file(ruta).text();
const permiso = '<uses-permission android:name="android.permission.CAMERA" />';

if (!manifiesto.includes('android.permission.CAMERA')) {
  const actualizado = manifiesto.replace(/(<manifest\b[^>]*>)/, `$1\n    ${permiso}`);
  if (actualizado === manifiesto || !actualizado.includes(permiso)) {
    throw new Error('AndroidManifest.xml no tiene raíz manifest');
  }
  await Bun.write(ruta, actualizado);
}
