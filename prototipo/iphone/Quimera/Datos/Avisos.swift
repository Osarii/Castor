import Foundation
import UserNotifications

/// Avisos locales. Sin cuenta de desarrollador paga no hay notificaciones push, así que
/// la app compara el estado anterior cada vez que iOS le permite revisar en segundo plano.
enum Avisos {
    static let tarea = "cr.quimera.iphone.revisar"
    private static let clave = "estados-vistos"

    static var hayQueRevisar: Bool {
        #if os(iOS)
        if Bloqueada.encendida { return true }
        #endif
        return UserDefaults.standard.bool(forKey: "avisos")
    }

    static func pedirPermiso() async -> Bool {
        (try? await UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound])) ?? false
    }

    /// Cambios que merecen aviso respecto de lo último visto. Un proyecto nuevo no avisa.
    static func novedades(antes: [String: String], ahora: [Proyecto]) -> [Proyecto] {
        ahora.filter { p in
            guard let previo = antes[p.id], previo != p.estado.rawValue else { return false }
            return p.estado == .atencion || p.estado == .terminado
        }
    }

    static func recordar(_ proyectos: [Proyecto]) {
        UserDefaults.standard.set(Dictionary(proyectos.map { ($0.id, $0.estado.rawValue) }) { $1 }, forKey: clave)
    }

    static func revisar() async {
        guard hayQueRevisar, let c = Llavero.leer(), let l = try? await Cliente(conexion: c).lista() else { return }
        #if os(iOS)
        await Bloqueada.sincronizar(l.proyectos, con: c, abierta: false)
        #endif
        guard UserDefaults.standard.bool(forKey: "avisos") else { return }
        let antes = UserDefaults.standard.dictionary(forKey: clave) as? [String: String] ?? [:]
        for p in novedades(antes: antes, ahora: l.proyectos) {
            let n = UNMutableNotificationContent()
            n.title = p.estado == .terminado ? "\(p.titulo) terminó" : "\(p.titulo) te necesita"
            n.body = p.estado == .terminado ? "Todas las fases quedaron verificadas." : p.aviso?.titulo ?? ""
            n.sound = .default
            try? await UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: p.id, content: n, trigger: nil))
        }
        recordar(l.proyectos)
    }
}
