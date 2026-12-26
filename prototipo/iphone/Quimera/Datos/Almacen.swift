import Foundation
import Observation

/// Pantallas a las que se entra desde la lista de proyectos.
enum Destino: Hashable {
    case proyecto(String), fase(proyecto: String, fase: String)
    /// La figura o la fila de la que crece la pantalla.
    var origen: String { switch self { case .proyecto(let id): id; case .fase(let p, let f): "\(p)/\(f)" } }
}

/// Una pregunta a la IA y lo que contestó. Vive hasta que se cierra la app.
struct Turno: Identifiable, Equatable {
    enum Estado: Equatable { case esperando, lista(String), fallida(String) }
    let id = UUID()
    let pregunta: String
    var estado = Estado.esperando
}

/// Estado de la app. Consulta la Mac mientras está a la vista y nunca supone el resultado de una acción.
@MainActor @Observable
final class Almacen {
    enum Vinculacion: Equatable { case ninguna, enviando, esperando(Conexion, comprobacion: String) }

    private(set) var conexion: Conexion?
    private(set) var vinculacion = Vinculacion.ninguna
    private(set) var proyectos: [Proyecto] = []
    private(set) var detalles: [String: Detalle] = [:]
    private(set) var fases: [Destino: DetalleFase] = [:]
    private(set) var cuotas: [Cuota]?
    private(set) var fallaCuotas: String?
    private(set) var cargado = false
    private(set) var falla: Falla?
    private(set) var ultimaLectura: Date?
    /// Proyectos con una acción enviada cuyo efecto aún no se ve.
    private(set) var ocupados: Set<String> = []
    private(set) var charlas: [Destino: [Turno]] = [:]
    /// La Mac atiende una consulta a la vez, sin importar la fase.
    private(set) var preguntando = false
    var mensaje: String?
    /// Con una hoja abierta el mensaje lo muestra ella: dos alertas a la vez cerraban la hoja sin decir nada.
    var hojaMuestraMensaje = false
    /// Respuestas a medio escribir, por pregunta: cerrar la hoja o perder la señal no las borra.
    var borradores: [String: String] = [:]
    /// Portadas que ya se armaron: volver de otra pestaña no repite la entrada.
    @ObservationIgnored var armadas: Set<String> = []

    init(conexion: Conexion? = Llavero.leer()) { self.conexion = conexion }

    var pendientes: [Proyecto] { proyectos.filter { $0.estado == .atencion } }
    /// El que protagoniza la portada: primero lo que se mueve.
    var conjuntos: [Conjunto] { agrupar(proyectos) }
    var destacado: Conjunto? {
        let lista = conjuntos
        for estado in [EstadoProyecto.trabajando, .enEspera, .pausado, .atencion] {
            if let p = lista.last(where: { $0.principal.estado == estado }) { return p }
        }
        return lista.last
    }
    func proyecto(_ id: String) -> Proyecto? { proyectos.first { $0.id == id } }

    // MARK: Lectura

    func seguir() async {
        while !Task.isCancelled {
            await actualizar()
            try? await Task.sleep(for: .seconds(falla == nil ? 3 : 6))
        }
    }

    func actualizar() async {
        guard let conexion else { return }
        do {
            let l = try await Cliente(conexion: conexion).lista()
            guard conexion == self.conexion else { return }
            if l.proyectos != proyectos { proyectos = l.proyectos }
            cargado = true
            falla = nil
            ultimaLectura = .now
            #if os(iOS)
            await Bloqueada.sincronizar(l.proyectos, con: conexion, abierta: true)
            #endif
        } catch { recibir(error, de: conexion) }
    }

    func seguirDetalle(_ id: String) async {
        while !Task.isCancelled {
            if let conexion {
                do {
                    let d = try await Cliente(conexion: conexion).detalle(id)
                    if detalles[id] != d { detalles[id] = d }
                } catch { recibir(error, de: conexion) }
            }
            try? await Task.sleep(for: .seconds(3))
        }
    }

    /// La fase se vuelve a leer solo mientras puede cambiar; una verificada se lee una vez.
    func seguirFase(_ destino: Destino) async {
        guard case .fase(let proyecto, let id) = destino else { return }
        while !Task.isCancelled {
            if let conexion {
                do {
                    let f = try await Cliente(conexion: conexion).fase(id, de: proyecto)
                    if fases[destino] != f { fases[destino] = f }
                    if f.estado == .verificada { return }
                } catch Falla.mensaje(let m) {
                    // Una Mac con una versión anterior no conoce esta ruta.
                    mensaje = m
                    return
                } catch { recibir(error, de: conexion) }
            }
            try? await Task.sleep(for: .seconds(4))
        }
    }

    func leerCuotas() async {
        guard let conexion else { return }
        do {
            let c = try await Cliente(conexion: conexion).cuotas()
            guard conexion == self.conexion else { return }
            cuotas = c
            fallaCuotas = nil
        } catch is CancellationError {} catch {
            guard !Task.isCancelled else { return }
            if case .mensaje(let m) = error as? Falla { fallaCuotas = m } else {
                fallaCuotas = Falla.sinConexion.texto
                recibir(error, de: conexion)
            }
        }
    }

    func captura(_ cual: Captura, de destino: Destino) async throws -> Data {
        guard let conexion, case .fase(let proyecto, let id) = destino else { throw Falla.sinConexion }
        return try await Cliente(conexion: conexion).captura(cual, fase: id, de: proyecto)
    }

    private func recibir(_ error: Error, de usada: Conexion) {
        guard !(error is CancellationError), usada == conexion else { return }
        let f = error as? Falla ?? .sinConexion
        if f == .sinVinculo { olvidar(); mensaje = "Este iPhone se quitó desde la Mac. Escaneá un código nuevo para volver." } else { falla = f }
    }

    // MARK: Acciones

    func actuar(_ accion: AccionPosible, en id: String) async {
        guard let conexion, ocupados.insert(id).inserted else { return }
        defer { ocupados.remove(id) }
        do { try await Cliente(conexion: conexion).actuar(accion, en: id) } catch {
            mensaje = (error as? Falla)?.texto ?? Falla.sinConexion.texto
        }
        if let d = try? await Cliente(conexion: conexion).detalle(id) { detalles[id] = d }
        await actualizar()
    }

    /// Devuelve si la Mac la recibió. Si no, el borrador queda para volver a intentarlo.
    func responder(_ aviso: Aviso, en id: String) async -> Bool {
        guard let conexion, let pregunta = aviso.pregunta, ocupados.insert(id).inserted else { return false }
        defer { ocupados.remove(id) }
        let texto = Texto.limpio(borradores[pregunta.mision] ?? "")
        var enviada = true
        do { try await Cliente(conexion: conexion).responder(texto, a: pregunta, fase: aviso.fase, en: id) } catch {
            enviada = false
            mensaje = (error as? Falla)?.texto ?? Falla.sinConexion.texto
        }
        if enviada { borradores[pregunta.mision] = nil }
        if let d = try? await Cliente(conexion: conexion).detalle(id) { detalles[id] = d }
        await actualizar()
        return enviada
    }

    /// Sigue aunque se cierre la hoja: la cuota ya se está usando y la respuesta no se pierde.
    func preguntar(_ texto: String, sobre destino: Destino) {
        guard let conexion, case .fase(let proyecto, let fase) = destino, !preguntando else { return }
        let turno = Turno(pregunta: Texto.limpio(texto))
        charlas[destino, default: []].append(turno)
        preguntando = true
        Task {
            var estado: Turno.Estado
            do { estado = .lista(try await Cliente(conexion: conexion).preguntar(turno.pregunta, fase: fase, en: proyecto)) } catch {
                estado = .fallida((error as? Falla)?.texto ?? Falla.sinConexion.texto)
            }
            preguntando = false
            guard conexion == self.conexion, let i = charlas[destino]?.firstIndex(where: { $0.id == turno.id }) else { return }
            charlas[destino]?[i].estado = estado
        }
    }

    // MARK: Vinculación

    func vincular(_ codigo: CodigoMac, nombre: String) async {
        vinculacion = .enviando
        do {
            let v = try await Cliente.vincular(codigo, nombre: nombre)
            let nueva = Conexion(direccion: codigo.direccion, token: v.token, equipo: v.equipo)
            vinculacion = .esperando(nueva, comprobacion: v.comprobacion)
            try await esperarAprobacion(nueva)
        } catch is CancellationError {
            vinculacion = .ninguna
        } catch {
            vinculacion = .ninguna
            mensaje = (error as? Falla)?.texto ?? Falla.sinConexion.texto
        }
    }

    private func activarConexion(_ nueva: Conexion) async throws {
        let l = try await Cliente(conexion: nueva).lista()
        try Task.checkCancellation()
        guard Llavero.guardar(nueva) else { throw Falla.mensaje("No se pudo guardar el vínculo en el llavero del iPhone.") }
        conexion = nueva
        proyectos = l.proyectos
        cargado = true
        falla = nil
        ultimaLectura = .now
    }

    func vincularCuenta(direccion: String, tokenSupabase: String, nombre: String) async throws {
        let nueva = try await Cliente.vincularCuenta(direccion: direccion, tokenSupabase: tokenSupabase, nombre: nombre)
        try await activarConexion(nueva)
    }

    private func esperarAprobacion(_ nueva: Conexion) async throws {
        while true {
            try await Task.sleep(for: .seconds(2))
            do {
                try await activarConexion(nueva)
                return
            } catch Falla.porAprobar { continue
            } catch Falla.sinConexion { continue
            } catch Falla.sinVinculo { throw Falla.mensaje("La Mac rechazó la solicitud o venció. Generá otro código.") }
        }
    }

    /// Primero se avisa a la Mac para que el acceso deje de servir. Si no responde, se borra igual del iPhone.
    func desvincular() async {
        guard let conexion else { return }
        do { try await Cliente(conexion: conexion).desvincular() } catch Falla.sinVinculo {} catch {
            mensaje = "Se borró de este iPhone, pero la Mac no respondió. Quitalo también en Quimera, en Teléfono."
        }
        olvidar()
    }

    private func olvidar() {
        #if os(iOS)
        Task { await Bloqueada.quitar() }
        #endif
        Llavero.guardar(nil)
        conexion = nil
        proyectos = []
        detalles = [:]
        fases = [:]
        cuotas = nil
        fallaCuotas = nil
        armadas = []
        borradores = [:]
        charlas = [:]
        vinculacion = .ninguna
        cargado = false
        falla = nil
    }

    #if DEBUG
    static func muestra(_ lista: Lista, detalles: [Detalle] = [], fases: [Destino: DetalleFase] = [:], cuotas: [Cuota]? = nil, charlas: [Destino: [Turno]] = [:]) -> Almacen {
        let a = Almacen(conexion: Conexion(direccion: "100.64.0.1:8790", token: "muestra", equipo: lista.equipo))
        a.proyectos = lista.proyectos
        a.detalles = Dictionary(uniqueKeysWithValues: detalles.map { ($0.proyecto.id, $0) })
        a.fases = fases
        a.cuotas = cuotas
        a.charlas = charlas
        a.cargado = true
        a.ultimaLectura = .now
        return a
    }
    #endif
}
