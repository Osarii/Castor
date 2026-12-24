import SwiftUI

/// Cuánto le queda a cada cuenta. Arriba va la que se acaba primero.
struct PantallaCuotas: View {
    @Environment(Almacen.self) private var almacen

    private var ordenadas: [Cuota] {
        (almacen.cuotas ?? []).sorted { ($0.limite?.ventana.disponible ?? 101, $0.id) < ($1.limite?.ventana.disponible ?? 101, $1.id) }
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                if almacen.cuotas != nil {
                    if let c = ordenadas.first, let l = c.limite { foco(c, l) } else {
                        Vacio(titulo: "Sin datos de cuota", detalle: "Ninguna cuenta informó cuánto le queda.")
                    }
                    if let f = almacen.fallaCuotas { Text(f).font(.subheadline).foregroundStyle(Color.rojoTexto).padding(.top, 18) }
                    VStack(spacing: 0) { ForEach(ordenadas.first?.limite == nil ? ordenadas : Array(ordenadas.dropFirst())) { fila($0) } }.padding(.top, 30)
                    Text("Los datos pueden tener hasta 5 minutos.").font(.footnote).foregroundStyle(Color.texto3).padding(.top, 24)
                } else {
                    VStack(spacing: 22) {
                        if let f = almacen.fallaCuotas {
                            Text(f).foregroundStyle(Color.texto2).multilineTextAlignment(.center)
                            Button("Probar de nuevo") { Task { await almacen.leerCuotas() } }.buttonStyle(BotonLleno(fondo: .panel, tinta: .texto))
                        } else {
                            Cargador(tamano: 96)
                            Text("Preguntando a cada cuenta").foregroundStyle(Color.texto2)
                        }
                    }
                    .frame(maxWidth: .infinity).padding(.top, 180)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, 24).padding(.top, 20).padding(.bottom, 120)
            .animation(.cambio, value: almacen.cuotas)
        }
        .scrollIndicators(.hidden)
        .refreshable { await almacen.leerCuotas() }
        .background(Color.fondo)
        .task { await almacen.leerCuotas() }
    }

    private func foco(_ c: Cuota, _ l: (ventana: Ventana, nombre: String)) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(nombre(c)).font(.title2.bold()).foregroundStyle(Color.texto)
            Text("\(l.ventana.disponible) %").font(.system(size: 104, weight: .bold)).tracking(-3).monospacedDigit()
                .foregroundStyle(l.ventana.disponible < 15 ? Color.rojoTexto : .crema).lineLimit(1).minimumScaleFactor(0.5).contentTransition(.numericText())
            Text(l.ventana.disponible == 0 ? "Se acabó la cuota \(l.nombre)" : "Queda \(l.nombre)").font(.title3.weight(.semibold)).foregroundStyle(Color.texto)
            if let r = l.ventana.cuando() { Text(r).font(.title3).foregroundStyle(Color.texto2).padding(.top, 2) }
            if let otra = otra(c, l.nombre) { Text(otra).foregroundStyle(Color.texto3).padding(.top, 10) }
        }
        .accessibilityElement(children: .combine)
    }

    private func fila(_ c: Cuota) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: 16) {
            VStack(alignment: .leading, spacing: 2) {
                Text(nombre(c)).font(.body.weight(.semibold)).foregroundStyle(Color.texto)
                Group {
                    if let l = c.limite {
                        Text([("Queda \(l.nombre)"), l.ventana.cuando()].compactMap(\.self).joined(separator: ". "))
                        if let otra = otra(c, l.nombre) { Text(otra) }
                    } else { Text(c.motivo ?? "No informó cuánto queda.") }
                }
                .font(.subheadline).foregroundStyle(Color.texto3).fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 8)
            if let d = c.limite?.ventana.disponible {
                Text("\(d) %").font(.title2.bold()).monospacedDigit().foregroundStyle(d < 15 ? Color.rojoTexto : .crema)
            } else { Text("Sin dato").font(.subheadline.weight(.semibold)).foregroundStyle(Color.texto3) }
        }
        .padding(.vertical, 14)
        .accessibilityElement(children: .combine)
    }

    /// La ventana que no manda, para no esconder el otro límite.
    private func otra(_ c: Cuota, _ mostrada: String) -> String? {
        let (v, que) = mostrada == "de la semana" ? (c.sesion, "De la sesión") : (c.semana, "De la semana")
        return v.map { "\(que) queda \($0.disponible) %" }
    }

    /// El nombre de la cuenta solo hace falta cuando un agente tiene varias.
    private func nombre(_ c: Cuota) -> String {
        (almacen.cuotas ?? []).filter { $0.agente == c.agente }.count > 1 ? "\(c.agente), \(c.cuenta.lowercased() == "predeterminada" ? "predeterminada" : c.cuenta)" : c.agente
    }
}
