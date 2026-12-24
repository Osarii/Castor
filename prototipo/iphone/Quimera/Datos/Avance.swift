import Foundation
#if os(iOS)
import ActivityKit
#endif

/// Lo que se ve en la pantalla bloqueada. Son textos y no tipos del modelo para que una versión vieja se pueda leer.
struct Avance: Codable, Hashable {
    let fase: String
    let titulo: String
    let posicion: Int
    let total: Int
    let estado: String
    let estados: [String]
    let inicio: Date?

    /// Pasado este tiempo sin leer la Mac, la pantalla lo dice en vez de mostrar un dato viejo como actual.
    static let vigencia: TimeInterval = 15 * 60

    init(_ p: Proyecto, inicio: Date?) {
        fase = p.fase?.id ?? ""
        titulo = String((p.fase?.titulo ?? "").prefix(120))
        posicion = p.posicion
        total = p.fases.count
        estado = p.estado.rawValue
        estados = p.fases.map(\.estado.rawValue)
        self.inicio = p.estado == .trabajando ? inicio : nil
    }

    var proyecto: EstadoProyecto { EstadoProyecto(rawValue: estado) ?? .respaldo }
    var fases: [Fase] { estados.enumerated().map { Fase(id: "\($0)", titulo: "", estado: EstadoFase(rawValue: $1) ?? .respaldo) } }

    /// Se sigue el mismo proyecto mientras trabaje; si no, el último que esté trabajando.
    static func elegir(actual: String?, _ proyectos: [Proyecto]) -> Proyecto? {
        let activos = proyectos.filter { $0.estado == .trabajando }
        return activos.first { $0.id == actual } ?? activos.last
    }
}

#if os(iOS)
struct AvanceAtributos: ActivityAttributes {
    typealias ContentState = Avance
    let proyecto: String
    let titulo: String
}
#endif
