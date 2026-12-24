import ActivityKit
import SwiftUI
import WidgetKit

@main
struct Actividad: WidgetBundle {
    var body: some Widget { AvanceBloqueado() }
}

struct AvanceBloqueado: Widget {
    var body: some WidgetConfiguration {
        ActivityConfiguration(for: AvanceAtributos.self) { c in
            TarjetaAvance(titulo: c.attributes.titulo, avance: c.state, vieja: c.isStale)
                .activityBackgroundTint(.fondo).activitySystemActionForegroundColor(.crema)
        } dynamicIsland: { c in
            DynamicIsland {
                DynamicIslandExpandedRegion(.leading) { figura(c.state).frame(width: 44, height: 44).padding(.leading, 6) }
                DynamicIslandExpandedRegion(.trailing) { RelojAvance(avance: c.state, vieja: c.isStale).font(.title3.bold()).frame(maxWidth: 76).padding(.trailing, 6) }
                DynamicIslandExpandedRegion(.bottom) {
                    VStack(alignment: .leading, spacing: 2) {
                        Text(c.attributes.titulo).font(.headline).foregroundStyle(Color.texto).lineLimit(1)
                        Text(c.state.linea(vieja: c.isStale)).font(.subheadline.weight(.semibold)).foregroundStyle(c.state.color(vieja: c.isStale))
                    }
                    .frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 6)
                }
            } compactLeading: {
                figura(c.state).frame(width: 24, height: 24)
            } compactTrailing: {
                Text(c.state.proyecto == .terminado ? "Listo" : "\(c.state.posicion)/\(c.state.total)").font(.subheadline.bold()).monospacedDigit().foregroundStyle(c.state.color(vieja: c.isStale))
                    .accessibilityLabel(c.state.linea(vieja: c.isStale))
            } minimal: {
                figura(c.state).frame(width: 22, height: 22).accessibilityLabel(c.state.linea(vieja: c.isStale))
            }
        }
    }

    private func figura(_ a: Avance) -> some View { FiguraProyecto(fases: a.fases, fondo: .black, gruesa: true) }
}
