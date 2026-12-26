import Foundation

/// Datos del QR que muestra la Mac: `quimera:<ip>:<puerto>#<código>`.
struct CodigoMac: Equatable {
    let direccion: String
    let codigo: String

    init?(_ texto: String) {
        let t = texto.trimmingCharacters(in: .whitespacesAndNewlines)
        guard t.hasPrefix("quimera:"), t.utf8.count <= 80 else { return nil }
        let partes = t.dropFirst("quimera:".count).split(separator: "#", omittingEmptySubsequences: false)
        guard partes.count == 2, partes[1].count >= 16, partes[1].allSatisfy(\.isHexDigit), Self.esPrivada(partes[0]) else { return nil }
        direccion = String(partes[0])
        codigo = String(partes[1])
    }

    /// Un QR ajeno no puede llevar la app a otro servidor: solo se aceptan direcciones de Tailscale (100.64.0.0/10).
    static func esPrivada(_ destino: Substring) -> Bool {
        let hp = destino.split(separator: ":", omittingEmptySubsequences: false)
        guard hp.count == 2, let puerto = UInt16(hp[1]), puerto > 0 else { return false }
        let o = hp[0].split(separator: ".", omittingEmptySubsequences: false).compactMap { UInt8($0) }
        #if targetEnvironment(simulator) || os(macOS)
        if o == [127, 0, 0, 1] { return true }
        #endif
        return o.count == 4 && hp[0].split(separator: ".", omittingEmptySubsequences: false).count == 4 && o[0] == 100 && (64..<128).contains(o[1])
    }
}

enum Falla: Error, Equatable {
    case sinConexion, porAprobar, sinVinculo, mensaje(String)

    var texto: String {
        switch self {
        case .sinConexion: "No llego a la Mac. Revisá que esté encendida, con Quimera abierta, y que Tailscale esté activo en los dos."
        case .porAprobar: "Falta aprobar este iPhone en la Mac."
        case .sinVinculo: "Este iPhone ya no está vinculado."
        case .mensaje(let m): m
        }
    }
}

struct Conexion: Codable, Equatable {
    let direccion: String
    let token: String
    var equipo: String
}

struct Vinculo: Decodable { let token: String; let comprobacion: String; let equipo: String }

struct Cliente: Sendable {
    private static let sesion = crearSesion(espera: 12)
    /// Para lo que la Mac le consulta a un agente y puede tardar.
    private static let sesionPaciente = crearSesion(espera: 75)

    private static func crearSesion(espera: TimeInterval) -> URLSession {
        let c = URLSessionConfiguration.ephemeral
        c.timeoutIntervalForRequest = espera
        c.waitsForConnectivity = false
        c.httpCookieStorage = nil
        c.urlCache = nil
        return URLSession(configuration: c)
    }

    static func vincular(_ codigo: CodigoMac, nombre: String) async throws -> Vinculo {
        try await pedir(codigo.direccion, "/v1/vincular", metodo: "POST", cuerpo: ["codigo": codigo.codigo, "nombre": nombre])
    }

    static func vincularCuenta(direccion: String, tokenSupabase: String, nombre: String) async throws -> Conexion {
        guard AccesoGithub.esDireccionSegura(direccion) else {
            throw Falla.mensaje("Encontré tu Mac, pero no llego a ella. Activá Tailscale en los dos.")
        }
        struct Respuesta: Decodable { let token: String; let equipo: String }
        do {
            let r: Respuesta = try await pedir(direccion, "/v1/vincular-cuenta", metodo: "POST", cuerpo: ["token": tokenSupabase, "nombre": nombre])
            return Conexion(direccion: direccion, token: r.token, equipo: r.equipo)
        } catch Falla.sinConexion {
            throw Falla.mensaje("Encontré tu Mac, pero no llego a ella. Activá Tailscale en los dos.")
        }
    }

    let conexion: Conexion

    func lista() async throws -> Lista { try await Self.pedir(conexion.direccion, "/v1/proyectos", token: conexion.token) }
    func detalle(_ id: String) async throws -> Detalle { try await Self.pedir(conexion.direccion, "/v1/proyectos/\(id)", token: conexion.token) }
    func cuotas() async throws -> [Cuota] { (try await Self.pedir(conexion.direccion, "/v1/cuotas", token: conexion.token, paciente: true) as Cuotas).cuentas }
    func fase(_ id: String, de proyecto: String) async throws -> DetalleFase { try await Self.pedir(conexion.direccion, "/v1/proyectos/\(proyecto)/fases/\(id)", token: conexion.token) }
    func captura(_ cual: Captura, fase: String, de proyecto: String) async throws -> Data {
        try await Self.datos(conexion.direccion, "/v1/proyectos/\(proyecto)/fases/\(fase)/capturas/\(cual.rawValue)", token: conexion.token)
    }
    func desvincular() async throws { let _: Vacio = try await Self.pedir(conexion.direccion, "/v1/vinculo", metodo: "DELETE", token: conexion.token) }

    /// Solo se llama después de la confirmación del usuario.
    func actuar(_ accion: AccionPosible, en proyecto: String) async throws {
        var cuerpo: [String: Any] = ["accion": accion.accion.rawValue, "confirmado": true]
        if let fase = accion.fase { cuerpo["fase"] = fase }
        let _: Vacio = try await Self.pedir(conexion.direccion, "/v1/proyectos/\(proyecto)/acciones", metodo: "POST", cuerpo: cuerpo, token: conexion.token)
    }

    /// Solo se llama después de la confirmación del usuario.
    func responder(_ texto: String, a pregunta: Pregunta, fase: String, en proyecto: String) async throws {
        let cuerpo: [String: Any] = ["fase": fase, "mision": pregunta.mision, "respuesta": texto, "confirmado": true]
        let _: Vacio = try await Self.pedir(conexion.direccion, "/v1/proyectos/\(proyecto)/respuestas", metodo: "POST", cuerpo: cuerpo, token: conexion.token)
    }

    /// Solo se llama después de la confirmación del usuario: gasta cuota.
    func preguntar(_ texto: String, fase: String, en proyecto: String) async throws -> String {
        struct R: Decodable { let respuesta: String }
        let r: R = try await Self.pedir(conexion.direccion, "/v1/proyectos/\(proyecto)/preguntas", metodo: "POST", cuerpo: ["fase": fase, "pregunta": texto, "confirmado": true], token: conexion.token, paciente: true)
        return r.respuesta
    }

    private struct Vacio: Decodable {}
    private struct Rechazo: Decodable { let error: String; let mensaje: String }

    private static func pedir<T: Decodable>(_ destino: String, _ ruta: String, metodo: String = "GET", cuerpo: [String: Any]? = nil, token: String? = nil, paciente: Bool = false) async throws -> T {
        let datos = try await datos(destino, ruta, metodo: metodo, cuerpo: cuerpo, token: token, paciente: paciente)
        do { return try JSONDecoder.quimera.decode(T.self, from: datos) } catch { throw Falla.mensaje("Actualizá la app: la Mac respondió algo que esta versión no entiende.") }
    }

    private static func datos(_ destino: String, _ ruta: String, metodo: String = "GET", cuerpo: [String: Any]? = nil, token: String? = nil, paciente: Bool = false) async throws -> Data {
        guard let url = URL(string: "http://\(destino)\(ruta)") else { throw Falla.sinConexion }
        var p = URLRequest(url: url)
        p.httpMethod = metodo
        if let token { p.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization") }
        if let cuerpo {
            p.httpBody = try JSONSerialization.data(withJSONObject: cuerpo)
            p.setValue("application/json", forHTTPHeaderField: "Content-Type")
        }
        let datos: Data, respuesta: URLResponse
        do { (datos, respuesta) = try await (paciente ? sesionPaciente : sesion).data(for: p) } catch {
            if Task.isCancelled { throw CancellationError() }
            throw Falla.sinConexion
        }
        let estado = (respuesta as? HTTPURLResponse)?.statusCode ?? 0
        if (200..<300).contains(estado) { return datos }
        let rechazo = try? JSONDecoder.quimera.decode(Rechazo.self, from: datos)
        switch rechazo?.error {
        case "pendiente": throw Falla.porAprobar
        case "sin_vincular": throw Falla.sinVinculo
        default: throw Falla.mensaje(rechazo?.mensaje ?? "La Mac no pudo completar el pedido.")
        }
    }
}
