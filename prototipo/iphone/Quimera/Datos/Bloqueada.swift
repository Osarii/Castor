#if os(iOS)
import ActivityKit
import Foundation

/// Avance en la pantalla bloqueada. Sin notificaciones push solo cambia con la app abierta o cuando iOS deja revisar.
@MainActor
enum Bloqueada {
    static let clave = "pantalla-bloqueada"
    private static let claveIniciada = "pantalla-bloqueada-iniciada"
    private static var ultima = Date.distantPast
    private static var inicios: [String: Date] = [:]

    /// La app se puede instalar sin la extensión si la firma gratis no la admite.
    static var disponible: Bool {
        guard let carpeta = Bundle.main.builtInPlugInsURL else { return false }
        return FileManager.default.fileExists(atPath: carpeta.appending(path: "Actividad.appex").path)
    }
    static var permitida: Bool { ActivityAuthorizationInfo().areActivitiesEnabled }
    nonisolated static var encendida: Bool { UserDefaults.standard.bool(forKey: "pantalla-bloqueada") }

    /// iOS solo deja empezar con la app a la vista; en segundo plano se actualiza o se cierra lo que ya hay.
    static func sincronizar(_ proyectos: [Proyecto], con conexion: Conexion, abierta: Bool) async {
        guard encendida, disponible else { return }
        let actual = Activity<AvanceAtributos>.activities.first { $0.activityState == .active || $0.activityState == .stale }
        if let actual {
            guard let p = proyectos.first(where: { $0.id == actual.attributes.proyecto }) else { return await cerrar(actual.id, nil) }
            guard p.estado == .trabajando else { return await cerrar(actual.id, Avance(p, inicio: nil)) }
            let nuevo = Avance(p, inicio: await inicio(p, conexion))
            // Un dato igual se vuelve a enviar cada minuto para que no se dé por viejo.
            guard nuevo != actual.content.state || Date.now.timeIntervalSince(ultima) > 60 else { return }
            await enviar(contenido(nuevo), a: actual.id)
            UserDefaults.standard.set(marca(p), forKey: claveIniciada)
            ultima = .now
        } else if abierta, permitida, let p = Avance.elegir(actual: nil, proyectos) {
            // Si se quitó a mano de la pantalla, no vuelve hasta la fase siguiente.
            guard UserDefaults.standard.string(forKey: claveIniciada) != marca(p) else { return }
            let avance = Avance(p, inicio: await inicio(p, conexion))
            await quitar() // La tarjeta de una pausa anterior ya no dice la verdad.
            guard (try? Activity.request(attributes: AvanceAtributos(proyecto: p.id, titulo: String(p.titulo.prefix(120))), content: contenido(avance))) != nil else { return }
            UserDefaults.standard.set(marca(p), forKey: claveIniciada)
            ultima = .now
        }
    }

    nonisolated static func quitar() async {
        UserDefaults.standard.removeObject(forKey: "pantalla-bloqueada-iniciada")
        for a in Activity<AvanceAtributos>.activities { await a.end(nil, dismissalPolicy: .immediate) }
    }

    /// Lo que terminó o pide una decisión queda a la vista; iOS lo retira a las cuatro horas.
    private nonisolated static func cerrar(_ id: String, _ final: Avance?) async {
        UserDefaults.standard.removeObject(forKey: "pantalla-bloqueada-iniciada")
        for a in Activity<AvanceAtributos>.activities where a.id == id { await a.end(final.map { ActivityContent(state: $0, staleDate: nil) }, dismissalPolicy: final == nil ? .immediate : .default) }
    }

    private nonisolated static func enviar(_ c: ActivityContent<Avance>, a id: String) async {
        for a in Activity<AvanceAtributos>.activities where a.id == id { await a.update(c) }
    }

    private static func contenido(_ a: Avance) -> ActivityContent<Avance> { ActivityContent(state: a, staleDate: .now.addingTimeInterval(Avance.vigencia)) }
    private static func marca(_ p: Proyecto) -> String { "\(p.id)/\(p.fase?.id ?? "")" }

    /// La lista no trae la hora de inicio; se pide el detalle una vez por fase.
    private static func inicio(_ p: Proyecto, _ conexion: Conexion) async -> Date? {
        if let i = inicios[marca(p)] { return i }
        let i = try? await Cliente(conexion: conexion).detalle(p.id).inicio
        if let i { inicios[marca(p)] = i }
        return i
    }
}
#endif
