// Pruebas de la lógica y vistas previas sin Xcode. Se ejecutan con ./probar.sh
import AppKit
import SwiftUI

nonisolated(unsafe) var fallos = 0
func comprobar(_ ok: Bool, _ que: String) { print(ok ? "ok    \(que)" : "FALLA \(que)"); if !ok { fallos += 1 } }

func fase(_ n: Int, _ t: String, _ e: String) -> String { #"{"id":"fase-\#(n)","titulo":"\#(t)","estado":"\#(e)"}"# }
func fases(_ nombres: [String], hechas: Int, siguiente: String) -> String {
    "[" + nombres.enumerated().map { i, t in fase(i + 1, t, i < hechas ? "verificada" : i == hechas ? siguiente : "pendiente") }.joined(separator: ",") + "]"
}
let vigilia = fases(["Datos locales y alineación de palabras", "Biblioteca de escritorio", "Reproductor karaoke y sincronización", "Servidor de libros", "Escuchar juntos", "Instaladores locales"], hechas: 2, siguiente: "en_curso")
let brujula = fases(["Contenido educativo", "Partidos e historia", "Navegación y corrientes", "Explorador de partidos", "Test privado y glosario", "Auditoría de neutralidad"], hechas: 2, siguiente: "atencion")
let cenit = fases(["Servidor y globo 3D", "Costa Rica con sismos", "Satélites", "Por dentro", "Acabado", "App completa", "Ajustes finales"], hechas: 6, siguiente: "pendiente")
let play = fases(["Catálogo", "Descubrimiento", "API local", "Biblioteca", "Integración"], hechas: 5, siguiente: "pendiente")
let suelta = fases(["Arreglo del menú"], hechas: 1, siguiente: "pendiente")
let vivo = #""id":"v","titulo":"Vigilia de libros","estado":"trabajando","fases":\#(vigilia),"fase_actual":2,"ahora":"Ejecutando las pruebas del reproductor.","agente":"Codex","acciones":[{"accion":"pausar","usa_cuota":false},{"accion":"cancelar_fase","fase":"fase-3","usa_cuota":false}]"#
let revisar = #""id":"b","titulo":"Brújula Tica","estado":"atencion","fases":\#(brujula),"fase_actual":2,"aviso":{"fase":"fase-3","titulo":"La revisión quedó incompleta","detalle":"El cambio es muy grande y el revisor no pudo leerlo completo. Al volver a auditar se revisa por partes.","revisor":"Claude"},"acciones":[{"accion":"volver_a_auditar","fase":"fase-3","usa_cuota":true}]"#
let json = #"""
{"equipo":"Mac mini","proyectos":[
{"id":"s","titulo":"Landing de empanadas","estado":"terminado","fases":\#(suelta),"fase_actual":0,"acciones":[]},
{"id":"p","titulo":"Quimera Play","estado":"terminado","fases":\#(play),"fase_actual":4,"acciones":[]},
{"id":"c","titulo":"Cenit","estado":"pausado","fases":\#(cenit),"fase_actual":6,"acciones":[{"accion":"continuar","usa_cuota":true}]},
{\#(revisar)},{\#(vivo)}]}
"""#
let inicio = Int((Date.now.timeIntervalSince1970 - 724) * 1000)
let detalleVivo = #"{\#(vivo),"inicio_ms":\#(inicio),"pasos":[{"texto":"a","estado":"hecho"},{"texto":"b","estado":"hecho"},{"texto":"c","estado":"en_curso"}],"eventos":[{"texto":"Editó src/lib/reproductor.ts","cantidad":2,"fallo":false},{"texto":"Leyó la guía de estilo","cantidad":1,"fallo":false},{"texto":"Falló una prueba","cantidad":1,"fallo":true},{"texto":"Pasaron 48 pruebas","cantidad":1,"fallo":false}]}"#
let detalleRevisar = #"{\#(revisar),"pasos":[],"eventos":[],"pruebas_pasadas":48,"archivos_cambiados":23}"#
func leer<T: Decodable>(_ t: T.Type, _ s: String) throws -> T { try JSONDecoder.quimera.decode(t, from: Data(s.utf8)) }

let lista = try leer(Lista.self, json), dv = try leer(Detalle.self, detalleVivo), dr = try leer(Detalle.self, detalleRevisar)

comprobar(lista.proyectos.count == 5 && lista.proyectos[4].puede(.cancelarFase)?.fase == "fase-3", "lee la lista y sus acciones")
comprobar(dv.proyecto.agente == "Codex" && dv.eventos.count == 4 && dv.inicio != nil, "lee el detalle con el proyecto incluido")
comprobar(dr.pruebasPasadas == 48 && dr.archivosCambiados == 23 && dr.proyecto.aviso?.revisor == "Claude", "lee pruebas, archivos y revisor")
comprobar(dr.proyecto.aviso?.pregunta == nil, "una Mac anterior sin preguntas se lee igual")
let conPregunta = try leer(Aviso.self, #"{"fase":"fase-2","titulo":"Hay una pregunta por responder","detalle":"d","pregunta":{"mision":"m","texto":"¿Mapa?\n1. Sí"}}"#)
comprobar(conPregunta.pregunta?.texto == "¿Mapa?\n1. Sí" && conPregunta.fase == "fase-2", "lee la pregunta con sus renglones")
comprobar(!Texto.sirve(" \n ", maximo: 900) && Texto.sirve(String(repeating: "ñ", count: 900), maximo: 900) && !Texto.sirve(String(repeating: "👨‍👩‍👧", count: 200), maximo: 900), "mide el texto igual que la Mac")
let futuro = try leer(Proyecto.self, #"{"id":"x","titulo":"X","estado":"nuevo","fases":[{"id":"f","titulo":"F","estado":"otro"}],"acciones":[{"accion":"borrar_todo","usa_cuota":false}]}"#)
comprobar(futuro.estado == .enEspera && futuro.fases[0].estado == .pendiente && futuro.puede(.continuar) == nil, "un valor desconocido no rompe la lectura")

let clave = String(repeating: "a", count: 24)
comprobar(CodigoMac("quimera:100.111.187.113:8790#\(clave)")?.direccion == "100.111.187.113:8790", "acepta el código de la Mac")
for malo in ["quimera:8.8.8.8:8790#\(clave)", "quimera:100.128.0.1:8790#\(clave)", "quimera:100.64.0.1.evil.com:8790#\(clave)", "quimera:100.64.0.1@evil.com:80#\(clave)",
             "https://100.64.0.1:8790#\(clave)", "quimera:100.64.0.1:0#\(clave)", "quimera:100.64.0.1:8790#corto", "quimera:100.64.0.1:8790/x#\(clave)", ""] {
    comprobar(CodigoMac(malo) == nil, "rechaza «\(malo.prefix(44))»")
}
comprobar(futuro.grupo == nil && agrupar([futuro]).first?.id == futuro.id, "Mac sin grupo")
func rondaPrueba(_ n: Int) throws -> Proyecto {
    try leer(Proyecto.self, #"{"id":"r\#(n)","titulo":"Glosa, segunda ronda","grupo":{"id":"r1","titulo":"Glosa","ronda":\#(n)},"estado":"atencion","fases":\#(brujula),"acciones":[{"accion":"volver_a_auditar","fase":"fase-3","usa_cuota":true}]}"#)
}
let rondas = try [rondaPrueba(2), rondaPrueba(1)]
var otra = lista.proyectos.first { $0.estado == .trabajando }!
otra.grupo = Grupo(id: "r1", titulo: "Glosa", ronda: 3)
comprobar(agrupar(rondas + [otra]).first?.id == "r2", "un aviso manda sobre una ronda trabajando")
let juntos = agrupar(rondas)
comprobar(juntos.count == 1 && juntos[0].principal.nombre == "Glosa" && juntos[0].principal.tituloRonda == "Segunda ronda", "una entrada por proyecto")
comprobar(juntos[0].total == 12, "suma las fases")
comprobar(juntos[0].id == "r2" && juntos[0].principal.puede(.volverAAuditar) != nil, "acción de la ronda más reciente")
comprobar(Almacen.muestra(Lista(equipo: "Mac", proyectos: rondas)).pendientes.count == 2, "dos avisos")
let novedades = Avisos.novedades(antes: ["v": "trabajando", "b": "trabajando", "c": "pausado", "p": "terminado"], ahora: lista.proyectos).map(\.id)
comprobar(novedades == ["b"], "avisa solo por cambios que importan")
for n in [3, 4, 6, 7, 12] {
    let v = (0..<n).flatMap { Vigas.viga(n, 0, $0, arista: Vigas.arista, interior: Vigas.interior) }
    comprobar(v.allSatisfy { $0.x.isFinite && hypot($0.x, $0.y) <= 1 / cos(.pi / Double(n)) + 1e-9 }, "la figura de \(n) lados cabe en su espacio")
}
comprobar((0..<400).allSatisfy { t in (0..<6).allSatisfy { Vigas.rodando(6, $0, tiempo: Double(t) * 0.1, interior: 0.5).allSatisfy { hypot($0.x, $0.y) < 1.16 } } }, "el cargador nunca se sale")

let faseLista = try leer(DetalleFase.self, #"{"id":"fase-1","titulo":"Datos locales y alineación de palabras","estado":"verificada","posicion":1,"total":6,"agente":"Codex","revisor":"Claude","revision":"aprobada","pruebas_pasadas":48,"duracion_ms":4320000,"pasos":[{"texto":"Guardar cada libro en la Mac","estado":"hecho"},{"texto":"Alinear el audio con el texto","estado":"hecho"}],"supuestos":["Los libros se guardan sin conexión."],"archivos":[{"ruta":"src/lib/reproductor/alineacion.ts","agregadas":212,"eliminadas":18},{"ruta":"src/lib/datos.ts","agregadas":40,"eliminadas":0}],"total_archivos":5,"capturas":["antes","despues","movil","otra"]}"#)
comprobar(faseLista.capturas == [.antes, .despues, .movil, .desconocida] && faseLista.otrosArchivos == 3 && faseLista.revision == .aprobada, "lee una fase con capturas y archivos")
comprobar(faseLista.duracion?.contains("1") == true && faseLista.duracion?.contains("12") == true, "la fase dice cuánto trabajó")
let faseNueva = try leer(DetalleFase.self, #"{"id":"f","titulo":"F","estado":"pendiente","posicion":2,"total":2,"agente":"Codex","revisor":"Claude","pasos":[],"supuestos":[],"archivos":[],"capturas":[]}"#)
comprobar(faseNueva.totalArchivos == nil && faseNueva.duracion == nil && faseNueva.revision == nil, "una fase sin correr no inventa datos")
let cuotas = try leer(Cuotas.self, #"{"cuentas":[{"id":"claude:p","agente":"Claude","cuenta":"Predeterminada","sesion":{"disponible":72,"reinicio":\#(Int(Date.now.timeIntervalSince1970) + 5000)},"semana":{"disponible":64,"reinicio":null},"motivo":null},{"id":"codex:p","agente":"Codex","cuenta":"Predeterminada","sesion":{"disponible":46,"reinicio":null},"semana":{"disponible":8,"reinicio":\#(Int(Date.now.timeIntervalSince1970) + 200_000)}},{"id":"claude:2","agente":"Claude","cuenta":"Trabajo","sesion":{"disponible":91,"reinicio":null}},{"id":"agy:p","agente":"Gravity","cuenta":"Predeterminada","sesion":null,"semana":null,"motivo":"No se pudo leer la cuota."}]}"#).cuentas
comprobar(cuotas[1].limite?.nombre == "de la semana" && cuotas[2].limite?.nombre == "de la sesión" && cuotas[3].limite == nil, "manda la ventana que se acaba primero")
var tico = Calendar(identifier: .gregorian)
tico.timeZone = TimeZone(identifier: "America/Costa_Rica")!
let base = Date(timeIntervalSince1970: 1_798_135_200) // jueves 24 de diciembre de 2026, 12:00 en Costa Rica
@MainActor func reinicio(_ s: Double) -> String { Ventana(disponible: 1, reinicio: base.timeIntervalSince1970 + s).cuando(ahora: base, calendario: tico) ?? "nada" }
comprobar(reinicio(3600).contains("hoy, 1:00") && reinicio(86_400).contains("mañana") && reinicio(3 * 86_400).contains("domingo") && reinicio(9 * 86_400).contains("9 días") && reinicio(-5) == "nada", "dice cuándo se reinicia: \(reinicio(3600))")
let trabajando = lista.proyectos.first { $0.estado == .trabajando }!
let avance = Avance(trabajando, inicio: .now.addingTimeInterval(-734))
comprobar(try JSONDecoder().decode(Avance.self, from: JSONEncoder().encode(avance)) == avance && avance.inicio != nil, "el avance llega igual a la pantalla bloqueada")
comprobar(Avance.elegir(actual: trabajando.id, lista.proyectos)?.id == trabajando.id && Avance.elegir(actual: nil, lista.proyectos.filter { $0.estado != .trabajando }) == nil, "solo se muestra un proyecto que trabaja")
comprobar(avance.linea(vieja: true) == "Sin datos recientes" && avance.linea(vieja: false).contains("en curso"), "un dato viejo lo dice")
let destinoFase = Destino.fase(proyecto: "v", fase: "fase-1")
let a = Almacen.muestra(lista, detalles: [dv, dr], fases: [destinoFase: faseLista], cuotas: cuotas, charlas: [destinoFase: [Turno(pregunta: "¿Qué hizo hasta ahora?", estado: .lista("Guardó los libros en la Mac y alineó el audio con el texto. Las 48 pruebas pasan.")), Turno(pregunta: "¿Cuánto le falta?")]])
comprobar(a.destacado?.id == "v" && a.pendientes.map(\.id) == ["b"], "la portada muestra lo que se mueve")

comprobar(Cronometro.texto(65) == "1:05" && Cronometro.texto(3_725) == "1:02:05", "el cronómetro muestra minutos y horas")
// Recorrido completo contra `cargo run --example demo` en movil-rs, con el cliente real de la app.
if let codigo = ProcessInfo.processInfo.environment["QUIMERA_CODIGO"].flatMap(CodigoMac.init) {
    do {
        let v = try await Cliente.vincular(codigo, nombre: "Prueba")
        let c = Cliente(conexion: Conexion(direccion: codigo.direccion, token: v.token, equipo: v.equipo))
        comprobar(v.comprobacion.count == 4 && v.equipo == "Mac de prueba", "se vincula con el código")
        do { _ = try await c.lista(); comprobar(false, "espera la aprobación") } catch { comprobar(error as? Falla == .porAprobar, "espera la aprobación") }
        do { _ = try await Cliente.vincular(codigo, nombre: "Otro"); comprobar(false, "el código no se reutiliza") } catch { comprobar(true, "el código no se reutiliza") }
        try await Task.sleep(for: .seconds(3))
        let l = try await c.lista()
        comprobar(l.proyectos.count == 4, "aprobado, lee los proyectos")
        comprobar(try await c.cuotas().count == 4, "lee las cuotas")
        comprobar(try await c.preguntar("¿lenta?", fase: "fase-3", en: "v").contains("Falta un paso"), "espera una respuesta que tarda 14 segundos")
        do { _ = try await c.preguntar("ocupada", fase: "fase-3", en: "v"); comprobar(false, "si Claude está ocupado lo dice") } catch { comprobar((error as? Falla)?.texto.contains("otra pregunta") == true, "si Claude está ocupado lo dice") }
        let f = try await c.fase("fase-1", de: "v")
        comprobar(f.capturas.count == 3, "lee una fase")
        comprobar(try await c.captura(.despues, fase: "fase-1", de: "v").starts(with: [0x89, 0x50]), "trae la captura")
        do { _ = try await c.captura(.antes, fase: "fase-6", de: "v"); comprobar(false, "sin captura lo dice") } catch { comprobar((error as? Falla)?.texto.contains("ya no está") == true, "sin captura lo dice") }
        let avisoN = l.proyectos.first { $0.id == "n" }!.aviso!
        try await c.responder("La 3", a: avisoN.pregunta!, fase: avisoN.fase, en: "n")
        comprobar(try await c.detalle("n").proyecto.estado == .trabajando, "responde la pregunta y el proyecto sigue")
        do { try await c.responder("La 3", a: avisoN.pregunta!, fase: avisoN.fase, en: "n"); comprobar(false, "una pregunta ya respondida se rechaza") } catch { comprobar((error as? Falla)?.texto.contains("ya se respondió") == true, "una pregunta ya respondida se rechaza") }
        let b = l.proyectos.first { $0.id == "b" }!
        let vuelta = b.puede(.volverAAuditar)!
        try await c.actuar(vuelta, en: "b")
        comprobar(try await c.detalle("b").proyecto.estado == .trabajando, "vuelve a auditar y ve el cambio")
        do { try await c.actuar(vuelta, en: "b"); comprobar(false, "una acción repetida se rechaza") } catch { comprobar((error as? Falla)?.texto.contains("ya no está disponible") == true, "una acción repetida se rechaza") }
        try await c.desvincular()
        do { _ = try await c.lista(); comprobar(false, "desvinculado, pierde el acceso") } catch { comprobar(error as? Falla == .sinVinculo, "desvinculado, pierde el acceso") }
        let lejos = Cliente(conexion: Conexion(direccion: "127.0.0.1:1", token: "x", equipo: ""))
        do { _ = try await lejos.lista(); comprobar(false, "sin Mac avisa que no hay conexión") } catch { comprobar(error as? Falla == .sinConexion, "sin Mac avisa que no hay conexión") }
    } catch { comprobar(false, "recorrido completo: \(error)") }
}

struct EnProyecto: View {
    var id = "v"
    @Namespace private var salto
    var body: some View { NavigationStack { PantallaProyecto(id: id, salto: salto, irAtencion: {}) } }
}

if CommandLine.arguments.count > 1 {
    let carpeta = URL(fileURLWithPath: CommandLine.arguments[1])
    _ = NSApplication.shared
    func foto<V: View>(_ nombre: String, _ vista: V, _ a: Almacen = a) {
        let t = NSSize(width: 440, height: 956)
        let h = NSHostingView(rootView: vista.environment(a).environment(\.colorScheme, .dark).frame(width: 440, height: 956).padding(.top, 0))
        let w = NSWindow(contentRect: NSRect(origin: NSPoint(x: -3000, y: 0), size: t), styleMask: .borderless, backing: .buffered, defer: false)
        w.appearance = NSAppearance(named: .darkAqua)
        w.contentView = h
        w.orderBack(nil)
        RunLoop.main.run(until: .now + 1.2)
        let r = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 880, pixelsHigh: 1912, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        r.size = t
        h.cacheDisplay(in: h.bounds, to: r)
        try! r.representation(using: .png, properties: [:])!.write(to: carpeta.appending(path: "\(nombre).png"))
        w.close()
    }
    let muestras = try [(fases(["Datos", "Biblioteca", "Audio", "Servidor", "Grupos", "Instalación"], hechas: 6, siguiente: "pendiente"), "Glosa"), (play, "Glosa, segunda ronda"), (fases(["Ajustar frases"], hechas: 0, siguiente: "en_curso"), "Glosa, ajustar frases")].enumerated().map { i, datos in
        let estado = i == 2 ? "trabajando" : "terminado"
        let contenido = #"{"id":"r\#(i+1)","titulo":"\#(datos.1)","grupo":{"id":"r1","titulo":"Glosa","ronda":\#(i+1)},"estado":"\#(estado)","fases":\#(datos.0),"pasos":[],"eventos":[],"acciones":[]}"#
        return (try leer(Proyecto.self, contenido), try leer(Detalle.self, contenido))
    }
    let glosa = Almacen.muestra(Lista(equipo: "Mac", proyectos: muestras.map { $0.0 }), detalles: muestras.map { $0.1 })
    foto("1b-rondas", Principal(), glosa)
    foto("2e-rondas", EnProyecto(id: "r3"), glosa)
    foto("1-proyectos", Principal())
    foto("2-proyecto", EnProyecto())
    foto("2b-fase", PantallaFase(destino: destinoFase))
    foto("2c-preguntar", PantallaPreguntar(destino: destinoFase, titulo: faseLista.titulo))
    foto("2d-sugerencias", PantallaPreguntar(destino: .fase(proyecto: "v", fase: "fase-2"), titulo: "Biblioteca de escritorio"))
    foto("3-te-necesita", Principal(seccion: .atencion))
    foto("3b-pregunta", Pedido(proyecto: Proyecto(id: "n", titulo: "NetRadar", estado: .atencion, fases: lista.proyectos[3].fases, faseActual: 2, ahora: nil, agente: nil, aviso: conPregunta, acciones: [])).background(Color.rojo))
    foto("3c-respuesta", PantallaRespuesta(aviso: conPregunta, proyecto: lista.proyectos[3]))
    foto("5-bloqueada", VStack(spacing: 20) {
        TarjetaAvance(titulo: trabajando.titulo, avance: avance, vieja: false).background(Color.fondo, in: .rect(cornerRadius: 24))
        TarjetaAvance(titulo: trabajando.titulo, avance: avance, vieja: true).background(Color.fondo, in: .rect(cornerRadius: 24))
        TarjetaAvance(titulo: "NetRadar", avance: Avance(lista.proyectos.first { $0.estado == .atencion }!, inicio: nil), vieja: false).background(Color.fondo, in: .rect(cornerRadius: 24))
    }.padding(10).frame(maxHeight: .infinity).background(Color.apagado))
    foto("4b-cuotas", Principal(seccion: .cuotas))
    foto("4-ajustes", Principal(seccion: .ajustes))
    foto("5-vincular", PantallaVincular())
    foto("6-cargador", HStack(spacing: 30) { Cargador(tamano: 120); Cargador(tamano: 40); Cargador(tamano: 22); Logo(tamano: 120, fondo: .tinta) }.frame(maxWidth: .infinity, maxHeight: .infinity).background(Color.fondo))
}
let pkce = PKCE.generar()
comprobar(pkce.verifier.count >= 40 && !pkce.challenge.isEmpty && !pkce.verifier.contains("=") && !pkce.challenge.contains("+"), "PKCE se genera en base64url")
comprobar(AccesoGithub.validarRetorno(URL(string: "quimera://auth/callback?code=abc")!) == "abc", "acepta retorno con code y sin state")
comprobar(AccesoGithub.validarRetorno(URL(string: "quimera://auth/callback?code=abc&error=access_denied")!) == nil, "rechaza retorno con error")
comprobar(AccesoGithub.validarRetorno(URL(string: "quimera://auth/callback")!) == nil, "cancelar o sin código devuelve nil")
comprobar(AccesoGithub.validarRetorno(URL(string: "otro://auth/callback?code=abc")!) == nil, "rechaza otro esquema")
comprobar(AccesoGithub.validarRetorno(URL(string: "quimera://otro/callback?code=abc")!) == nil, "rechaza otro host")
comprobar(AccesoGithub.validarRetorno(URL(string: "quimera://auth/otro?code=abc")!) == nil, "rechaza otra ruta")
comprobar(AccesoGithub.esDireccionSegura("100.111.187.113:8790"), "acepta dirección Tailscale puerto 8790")
comprobar(!AccesoGithub.esDireccionSegura("100.111.187.113:8080") && !AccesoGithub.esDireccionSegura("8.8.8.8:8790") && !AccesoGithub.esDireccionSegura("192.168.1.5:8790"), "rechaza dirección fuera de Tailscale o puerto distinto de 8790")
comprobar(ConfigSupabase.leer(de: [:]) == nil && ConfigSupabase.leer(de: ["QUIMERA_SUPABASE_URL": "https://x.supabase.co"]) == nil, "sin configuración no hay botón de GitHub")
let cfgPrueba = ConfigSupabase.leer(de: ["QUIMERA_SUPABASE_URL": "https://x.supabase.co", "QUIMERA_SUPABASE_ANON_KEY": "anon-prueba"])
comprobar(cfgPrueba != nil && AccesoGithub.urlAutorizacion(config: cfgPrueba!, pkce: pkce)?.absoluteString.contains("code_challenge_method=S256") == true, "URL de autorización usa PKCE S256")
comprobar(AccesoGithub.urlAutorizacion(config: cfgPrueba!, pkce: pkce)?.absoluteString.contains("state=") == false, "URL de autorización no envía state")
comprobar(AccesoGithub.urlAutorizacion(config: cfgPrueba!, pkce: pkce)?.absoluteString.contains("scopes=") == false, "no pide acceso a repositorios")
let ceroEquipos = try leer([EquipoMovil].self, "[]")
let unEquipo = try leer([EquipoMovil].self, #"[{"equipo_id":"e1","nombre":"Mac mini","direccion":"100.100.1.2:8790"}]"#)
let variosEquipos = try leer([EquipoMovil].self, #"[{"equipo_id":"e1","nombre":"Mac mini","direccion":"100.100.1.2:8790"},{"equipo_id":"e2","nombre":"MacBook","direccion":"100.100.1.3:8790"}]"#)
comprobar(ceroEquipos.isEmpty && unEquipo.count == 1 && unEquipo[0].equipoId == "e1" && variosEquipos.count == 2, "lee cero, una y varias Macs")

print(fallos == 0 ? "Todo bien" : "\(fallos) fallos")
exit(fallos == 0 ? 0 : 1)
