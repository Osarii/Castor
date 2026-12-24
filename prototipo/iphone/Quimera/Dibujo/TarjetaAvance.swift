import SwiftUI

extension Avance {
    func linea(vieja: Bool) -> String {
        if vieja { return "Sin datos recientes" }
        return switch proyecto {
        case .trabajando: "Fase \(posicion) de \(total), en curso"
        case .atencion: "Te necesita"
        case .pausado: "En pausa"
        case .enEspera: "En espera"
        case .terminado: "Terminado"
        case .cancelado: "Cancelado"
        }
    }
    func color(vieja: Bool) -> Color {
        if vieja { return .texto3 }
        return switch proyecto { case .trabajando: .verde; case .atencion: .rojoTexto; case .terminado: .crema; default: .texto2 }
    }
}

/// El reloj corre solo, sin que la app lo actualice. Con datos viejos se oculta: la fase pudo haber terminado.
struct RelojAvance: View {
    let avance: Avance
    let vieja: Bool
    var body: some View {
        if !vieja, let i = avance.inicio {
            Text(timerInterval: i...i.addingTimeInterval(24 * 3600), countsDown: false).monospacedDigit().multilineTextAlignment(.trailing).foregroundStyle(Color.crema)
        }
    }
}

/// Tarjeta de la pantalla bloqueada: la figura lleva el avance y el título de la fase dice qué se construye.
struct TarjetaAvance: View {
    let titulo: String
    let avance: Avance
    let vieja: Bool

    var body: some View {
        HStack(spacing: 16) {
            FiguraProyecto(fases: avance.fases, gruesa: true).frame(width: 58, height: 58)
            VStack(alignment: .leading, spacing: 3) {
                Text(titulo).font(.headline).foregroundStyle(Color.texto).lineLimit(1)
                if avance.proyecto != .terminado { Text(avance.titulo).font(.subheadline).foregroundStyle(Color.texto2).lineLimit(2) }
                Text(avance.linea(vieja: vieja)).font(.subheadline.weight(.semibold)).foregroundStyle(avance.color(vieja: vieja))
            }
            Spacer(minLength: 0)
            RelojAvance(avance: avance, vieja: vieja).font(.title2.bold()).frame(maxWidth: 84, alignment: .trailing)
        }
        .padding(18)
        .accessibilityElement(children: .combine)
    }
}
