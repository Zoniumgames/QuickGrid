QuickGrid 0.1.0 - Zonium - prototipo experimental Windows x64
Requiere Rust estable MSVC y Visual Studio Build Tools C++ para compilar.
Ejecutar en PowerShell: powershell -ExecutionPolicy Bypass -File .\COMPILAR.ps1
En REAPER: Options > Show REAPER resource path in explorer/finder.
Cerrar REAPER, copiar reaper_quickgrid.dll a UserPlugins, abrir REAPER.
T activa tresillos; las divisiones se sincronizan con el grid del proyecto.
La deteccion del transporte mediante clase/titulo Win32 y la posicion calculada son experimentales; no se han probado en REAPER. Puede no aparecer o cubrir controles si el tema cambia. Para desinstalar, cerrar REAPER y retirar la DLL.
