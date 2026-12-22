# Itsuki Study Club — Desktop + Android (experiment) (Rust)

Cliente de escritorio nativo y ligero para **https://itsukistudyclub.com/** hecho en Rust
(`tao` + `wry` / WebView2). No es Electron: el ejecutable pesa **~1 MB** y el instalador **~0.9 MB**.

También hay una **app para Android (experiment)** en [`mobile/`](mobile/), hecha en Rust + [Tauri v2](https://v2.tauri.app/).
El APK pesa **~6 MB** y abre el sitio oficial en el navegador del teléfono (con WebView integrado como respaldo), así
el login con Google funciona y la sesión queda iniciada.

## Qué hace

- Abre el sitio oficial en una ventana nativa con sesión persistente (cookies guardadas en el perfil WebView2 del usuario).
- **No copia ni rehospeda contenido**: la web, el login, los videos, los pagos y las suscripciones siguen siendo los del sitio. Si alguien compra un plan, el pago entra directamente al Stripe del creador.
- Instancia única: si se abre dos veces, enfoca la ventana existente.
- Recuerda tamaño, posición, estado maximizado y zoom entre sesiones (`%LOCALAPPDATA%\ItsukiStudyClub\state.json`).
- Enlaces externos (los que no son del sitio, Stripe, Google, Cloudflare) se abren en el navegador del sistema.
- Ventanas emergentes internas (login de Google, checkout de Stripe) se cargan dentro de la app.
- En la página de pago de Stripe (`checkout.stripe.com`), si la ventana se estrecha (por ejemplo, encajada en media pantalla), la app reduce un poco el zoom de esa página para que Stripe mantenga el formato compacto de dos columnas en vez del formato largo apilado. En el resto del sitio el zoom vuelve a la normalidad.
- Atajos: `F5` / `Ctrl+R` recargar · `F11` pantalla completa · `Esc` salir de pantalla completa · `Ctrl +` / `Ctrl -` zoom · `Ctrl+0` zoom 100 % · `Ctrl+Q` salir.

## Estructura

```
itsuki-desktop/
├─ src/main.rs            Código de la app (ventana, WebView2, atajos, estado)
├─ build.rs               Icono y metadatos del .exe (winres)
├─ assets/
│  ├─ logo-192.png        Icono oficial público del sitio (itsukistudyclub.com/site/icons/icon-192.png)
│  ├─ icon.ico            Icono multi-tamaño (16–256) generado desde logo-192.png
│  ├─ icon_256.rgba       Icono de ventana en runtime
│  ├─ icon-preview-256.png  Vista previa del icono
│  └─ make_icon.ps1       Generador del icono
├─ installer/installer.nsi  Script NSIS (instalador por usuario, sin admin)
└─ dist/
   ├─ ItsukiStudyClub.exe
   └─ ItsukiStudyClub-Setup-1.0.6.exe
```

## Compilar

Requisitos: Rust estable (MSVC), Visual Studio Build Tools con C++ y Windows SDK.

```powershell
cargo build --release
Copy-Item target\release\itsuki-desktop.exe dist\ItsukiStudyClub.exe
```

Para el instalador (NSIS 3.x):

```powershell
cd installer
makensis installer.nsi
```

## Dónde se instala

- Programa: `%LOCALAPPDATA%\Programs\Itsuki Study Club\` (por usuario, sin permisos de administrador)
- Accesos directos: Escritorio y Menú Inicio
- Datos: `%LOCALAPPDATA%\ItsukiStudyClub\`
- Desinstalar: Configuración → Aplicaciones, o el acceso directo "Desinstalar Itsuki Study Club".

## Android (experiment)

- Descarga `ItsukiStudyClub-Android-1.1.0.apk` desde la página de [Releases](../../releases) y ábrelo en el teléfono.
- Android pedirá permitir instalar apps desconocidas para el navegador/archivos: acéptalo, instala y listo.
- **Android 7.0+ (API 24), teléfonos arm64** (la mayoría de los teléfonos de los últimos años). Unos 6 MB.
- Solo pide permiso de Internet. Está firmado con clave propia (no es de Google Play), así que Play Protect puede
  avisar: toca "Instalar de todos modos" / "Más detalles" → "Instalar de todos modos".
- **Cómo arranca:** la app abre el sitio oficial en el navegador real del teléfono (pestaña personalizada de Chrome
  o tu navegador predeterminado). La primera vez entra directo al inicio de sesión oficial "Continue with Google",
  donde inicias sesión y aceptas los permisos de Google. La sesión queda guardada en ese navegador, así que a partir
  de ahí, al abrir la app se abre el sitio ya con la sesión iniciada y la cuenta lista.
- Por qué el navegador: Google bloquea su página de inicio de sesión dentro de navegadores integrados como el
  WebView de la app (dice "no seguro" o se queda cargando), y la cookie de sesión pertenece al navegador donde
  iniciaste sesión, así que no se puede copiar a un WebView dentro de la app. No se muestra ningún aviso de error.
- Si el teléfono no tiene ningún navegador instalado, la app usa su WebView integrado como respaldo (ahí funciona el
  inicio de sesión con correo y contraseña). El login, los pagos con Stripe, los videos y el chat siguen siendo los
  del sitio oficial.

## Aviso importante

Esta app es una **carcasa nativa** del sitio: muestra su web tal cual y no redistribuye su código, contenido ni marca.
Los Términos de itsukistudyclub.com prohíben el scraping automatizado y la reventa de acceso, por lo que cualquier
publicación o venta de la app debe hacerse **con permiso del creador del sitio** (por ejemplo, como app oficial o
con un acuerdo de reparto). Los pagos van al Stripe del sitio, no a un tercero.
