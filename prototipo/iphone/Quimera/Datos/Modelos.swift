import Foundation

/// Un valor nuevo que esta versión no conoce no debe impedir leer el resto.
protocol ConRespaldo: RawRepresentable, Decodable where RawValue == String { static var respaldo: Self { get } }
extension ConRespaldo {
    init(from decoder: Decoder) throws {
        self = Self(rawValue: try decoder.singleValueContainer().decode(String.self)) ?? .respaldo
    }
}

enum EstadoFase: String, ConRespaldo {
    case verificada, enCurso = "en_curso", atencion, pendiente, descartada
    static let respaldo = EstadoFase.pendiente
}

enum EstadoProyecto: String, ConRespaldo {
    case trabajando, atencion, pausado, enEspera = "en_espera", terminado, cancelado
    static let respaldo = EstadoProyecto.enEspera
}

enum Accion: String, ConRespaldo {
    case continuar, volverAAuditar = "volver_a_auditar", pausar, cancelarFase = "cancelar_fase", desconocida
    static let respaldo = Accion.desconocida
}

enum EstadoPaso: String, ConRespaldo {
    case hecho, enCurso = "en_curso", pendiente
    static let respaldo = EstadoPaso.pendiente
}

struct AccionPosible: Decodable, Hashable { let accion: Accion; let fase: String?; let usaCuota: Bool }
struct Fase: Decodable, Hashable, Identifiable { let id: String; let titulo: String; let estado: EstadoFase }
/// `mision` identifica la corrida que preguntó: la Mac rechaza una respuesta a una pregunta que ya cambió.
struct Pregunta: Decodable, Hashable, Identifiable { let mision: String; let texto: String; var id: String { mision } }
struct Aviso: Decodable, Hashable {
    let fase: String; let titulo: String; let detalle: String; let revisor: String?; let pregunta: Pregunta?
    /// Lo que hay que leer para decidir. El detalle de una pregunta manda a la Mac: el teléfono ya la puede responder.
    var cuerpo: String { pregunta?.texto ?? detalle }
}

struct Grupo: Decodable, Hashable {
    let id: String
    let titulo: String
    let ronda: Int
}

struct Proyecto: Decodable, Hashable, Identifiable {
    var grupo: Grupo?
    var nombre: String { grupo?.titulo ?? titulo }
    var tituloRonda: String {
        guard let grupo else { return titulo }
        let resto = titulo.hasPrefix(grupo.titulo) ? String(titulo.dropFirst(grupo.titulo.count)) : titulo
        let texto = resto.trimmingCharacters(in: CharacterSet(charactersIn: ",:–—- ").union(.whitespacesAndNewlines))
        return texto.isEmpty ? "Ronda \(grupo.ronda)" : texto.prefix(1).uppercased() + texto.dropFirst()
    }
    let id: String
    let titulo: String
    let estado: EstadoProyecto
    let fases: [Fase]
    let faseActual: Int?
    let ahora: String?
    let agente: String?
    let aviso: Aviso?
    let acciones: [AccionPosible]

    var fase: Fase? { faseActual.flatMap { fases.indices.contains($0) ? fases[$0] : nil } }
    var verificadas: Int { fases.filter { $0.estado == .verificada }.count }
    /// Número que se muestra sobre el total: la fase en la que va.
    var posicion: Int { estado == .terminado ? verificadas : min((faseActual ?? 0) + 1, max(fases.count, 1)) }
    func puede(_ accion: Accion) -> AccionPosible? { acciones.first { $0.accion == accion } }

    var resumen: String {
        switch estado {
        case .trabajando: ahora ?? "Trabajando"
        case .atencion: aviso?.titulo ?? "Te necesita"
        case .pausado: "En pausa"
        case .enEspera: ahora ?? "En espera"
        case .terminado: "Terminado"
        case .cancelado: "Cancelado"
        }
    }
}

struct Paso: Decodable, Hashable { let texto: String; let estado: EstadoPaso }
struct Evento: Decodable, Hashable { let texto: String; let cantidad: Int; let fallo: Bool; let momentoMs: Double? }

struct Detalle: Decodable, Hashable {
    let proyecto: Proyecto
    let inicio: Date?
    let pasos: [Paso]
    let eventos: [Evento]
    let pruebasPasadas: Int?
    let archivosCambiados: Int?

    private enum Clave: String, CodingKey { case inicioMs, pasos, eventos, pruebasPasadas, archivosCambiados }
    init(from decoder: Decoder) throws {
        proyecto = try Proyecto(from: decoder)
        let c = try decoder.container(keyedBy: Clave.self)
        inicio = try c.decodeIfPresent(Double.self, forKey: .inicioMs).map { Date(timeIntervalSince1970: $0 / 1000) }
        pasos = try c.decode([Paso].self, forKey: .pasos)
        eventos = try c.decode([Evento].self, forKey: .eventos)
        pruebasPasadas = try c.decodeIfPresent(Int.self, forKey: .pruebasPasadas)
        archivosCambiados = try c.decodeIfPresent(Int.self, forKey: .archivosCambiados)
    }
}

enum Revision: String, ConRespaldo {
    case aprobada, conCorrecciones = "con_correcciones", incompleta, desconocida
    static let respaldo = Revision.desconocida
    var texto: String? {
        switch self {
        case .aprobada: "Revisión aprobada"
        case .conCorrecciones: "La revisión pidió correcciones"
        case .incompleta: "Revisión incompleta"
        case .desconocida: nil
        }
    }
}

enum Captura: String, ConRespaldo {
    case antes, despues, movil, desconocida
    static let respaldo = Captura.desconocida
    var nombre: String { switch self { case .antes: "Antes"; case .despues: "Después"; case .movil: "En teléfono"; case .desconocida: "" } }
}

struct Archivo: Decodable, Hashable, Identifiable { let ruta: String; let agregadas: Int; let eliminadas: Int; var id: String { ruta } }

struct DetalleFase: Decodable, Hashable {
    let id: String
    let titulo: String
    let estado: EstadoFase
    let posicion: Int
    let total: Int
    let agente: String
    let revisor: String
    let revision: Revision?
    let pruebasPasadas: Int?
    let duracionMs: Double?
    let pasos: [Paso]
    let supuestos: [String]
    let archivos: [Archivo]
    let totalArchivos: Int?
    let capturas: [Captura]

    /// Los archivos que la Mac no nombra: pasan el tope o tienen nombres reservados.
    var otrosArchivos: Int { max(0, (totalArchivos ?? 0) - archivos.count) }
    var duracion: String? {
        guard let ms = duracionMs else { return nil }
        let unidades: Set<Duration.UnitsFormatStyle.Unit> = ms < 60_000 ? [.seconds] : [.hours, .minutes]
        return Duration.milliseconds(ms).formatted(.units(allowed: unidades, width: .abbreviated).locale(Locale(identifier: "es_CR")))
    }
}

/// Una ventana de uso: la sesión de unas horas o la semana.
struct Ventana: Decodable, Hashable {
    let disponible: Int
    let reinicio: Double?

    func cuando(ahora: Date = .now, calendario: Calendar = .current) -> String? {
        guard let reinicio else { return nil }
        let fecha = Date(timeIntervalSince1970: reinicio)
        guard fecha > ahora else { return nil }
        var hora = Date.FormatStyle(date: .omitted, time: .shortened).locale(Locale(identifier: "es_CR"))
        hora.timeZone = calendario.timeZone
        let dias = calendario.dateComponents([.day], from: calendario.startOfDay(for: ahora), to: calendario.startOfDay(for: fecha)).day ?? 0
        var dia = Date.FormatStyle().weekday(.wide).locale(Locale(identifier: "es_CR"))
        dia.timeZone = calendario.timeZone
        let cual = dias == 0 ? "hoy" : dias == 1 ? "mañana" : dias < 7 ? "el \(fecha.formatted(dia))" : "en \(dias) días"
        return dias < 7 ? "Se reinicia \(cual), \(fecha.formatted(hora))" : "Se reinicia \(cual)"
    }
}

struct Cuota: Decodable, Hashable, Identifiable {
    let id: String
    let agente: String
    let cuenta: String
    let sesion: Ventana?
    let semana: Ventana?
    let motivo: String?

    /// La ventana que frena primero: con la semana agotada no sirve que la sesión esté llena.
    var limite: (ventana: Ventana, nombre: String)? {
        guard let sesion else { return semana.map { ($0, "de la semana") } }
        guard let semana, semana.disponible < sesion.disponible else { return (sesion, "de la sesión") }
        return (semana, "de la semana")
    }
}
struct Cuotas: Decodable { let cuentas: [Cuota] }

struct Lista: Decodable { let equipo: String; let proyectos: [Proyecto] }

extension JSONDecoder {
    static var quimera: JSONDecoder {
        let d = JSONDecoder()
        d.keyDecodingStrategy = .convertFromSnakeCase
        return d
    }
}

struct Conjunto: Identifiable {
    let rondas: [Proyecto]
    let principal: Proyecto
    var id: String { principal.id }
    var total: Int { rondas.reduce(0) { $0 + $1.fases.count } }
    var posicion: Int {
        principal.posicion + rondas.filter { $0.id != id }.reduce(0) { $0 + $1.verificadas }
    }
}

func agrupar(_ proyectos: [Proyecto]) -> [Conjunto] {
    let grupos = Dictionary(grouping: proyectos) { $0.grupo?.id ?? $0.id }
    let prioridad: [EstadoProyecto] = [.atencion, .trabajando, .enEspera, .pausado]
    return proyectos.compactMap { p in
        guard let miembros = grupos[p.grupo?.id ?? p.id], miembros.last?.id == p.id else { return nil }
        let rondas = miembros.sorted { ($0.grupo?.ronda ?? 0) > ($1.grupo?.ronda ?? 0) }
        let principal = prioridad.lazy.compactMap { estado in rondas.first { $0.estado == estado } }.first
        return Conjunto(rondas: rondas, principal: principal ?? rondas[0])
    }
}
