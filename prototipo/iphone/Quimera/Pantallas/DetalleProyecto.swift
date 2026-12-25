import SwiftUI

struct PantallaProyecto: View {
    @Environment(Almacen.self) private var almacen
    let id: String
    let salto: Namespace.ID
    let irAtencion: () -> Void
    var body: some View {
        let conjunto = almacen.conjuntos.first { grupo in grupo.rondas.contains { $0.id == id } }
        let actual = conjunto?.principal.id ?? id
        DetalleRonda(id: actual, rondas: conjunto?.rondas ?? [], salto: salto, irAtencion: irAtencion)
            .id(actual)
    }
}

private struct DetalleRonda: View {
    @Environment(Almacen.self) private var almacen
    @Environment(\.dismiss) private var cerrar
    let id: String
    let rondas: [Proyecto]
    let salto: Namespace.ID
    let irAtencion: () -> Void
    @State private var porConfirmar: AccionPosible?
    @State private var preguntando = false

    private var detalle: Detalle? { almacen.detalles[id] }
    /// La lista se renueva para toda la app; el detalle solo mientras se mira.
    private var proyecto: Proyecto? { detalle?.proyecto ?? almacen.proyecto(id) }

    var body: some View {
        ScrollView {
            if let p = proyecto {
                VStack(alignment: .leading, spacing: 0) {
                    cabecera(p)
                    Text(rotulo(p)).font(.headline).foregroundStyle(p.estado == .trabajando ? Color.verde : p.estado == .atencion ? Color.rojoTexto : Color.texto2).padding(.top, 30)
                    Text(p.fase?.titulo ?? p.nombre).font(.system(size: 40, weight: .bold)).tracking(-1).foregroundStyle(Color.texto)
                        .minimumScaleFactor(0.7).fixedSize(horizontal: false, vertical: true).padding(.top, 4)
                    if p.estado == .atencion { atencion(p).padding(.top, 24).transition(Asomar()) } else if let d = detalle, p.estado == .trabajando { Actividad(detalle: d).padding(.top, 24).transition(Asomar()) }
                    else if detalle == nil { Cargador(tamano: 64).frame(maxWidth: .infinity).padding(.top, 40).transition(.opacity) }
                    controles(p).padding(.top, 20)
                    if p.fase != nil { Button("Preguntarle a la IA") { preguntando = true }.buttonStyle(BotonLleno(fondo: .panel, tinta: .texto)).padding(.top, 12) }
                    ForEach(rondas.isEmpty ? [p] : rondas) { ronda in
                        let r = ronda.id == id ? p : ronda
                        let fases = Fases(proyecto: r.id, fases: r.fases, actual: r.faseActual, salto: salto)
                        VStack(alignment: .leading, spacing: 16) {
                            if r.grupo == nil {
                                fases
                            } else if r.estado == .terminado || r.estado == .cancelado {
                                DisclosureGroup {
                                    fases.padding(.top, 12)
                                } label: {
                                    Text("\(r.tituloRonda) · \(r.fases.count) \(r.fases.count == 1 ? "fase" : "fases")").font(.headline)
                                }.tint(Color.texto2).foregroundStyle(Color.texto)
                            } else {
                                Text(r.tituloRonda).font(.headline).foregroundStyle(Color.texto)
                                fases
                            }
                        }.padding(.top, 34)
                    }
                }
                .padding(.horizontal, 24)
                .padding(.bottom, 60)
                .contentTransition(.opacity)
                .animation(.cambio, value: detalle)
                .animation(.cambio, value: p)
                .animation(.cambio, value: almacen.ocupados)
            } else {
                Vacio(titulo: "Este proyecto ya no existe", detalle: "Se quitó en la Mac.")
            }
        }
        .scrollIndicators(.hidden)
        .background(Color.fondo)
        .task { await almacen.seguirDetalle(id) }
        .sheet(isPresented: $preguntando) { if let f = proyecto?.fase { PantallaPreguntar(destino: .fase(proyecto: id, fase: f.id), titulo: f.titulo) } }
        .confirmationDialog(pregunta.titulo, isPresented: Binding(get: { porConfirmar != nil }, set: { if !$0 { porConfirmar = nil } }), titleVisibility: .visible, presenting: porConfirmar) { a in
            Button(pregunta.boton, role: a.accion == .cancelarFase ? .destructive : nil) { Task { await almacen.actuar(a, en: id) } }
            Button("Volver", role: .cancel) {}
        } message: { _ in Text(pregunta.detalle) }
    }

    private var pregunta: (titulo: String, detalle: String, boton: String) {
        switch porConfirmar?.accion {
        case .pausar: ("¿Pausar el proyecto?", "El agente se detiene y su trabajo queda guardado.", "Pausar")
        case .cancelarFase: ("¿Cancelar esta fase?", "El agente se detiene. Después podés continuarla desde acá.", "Cancelar la fase")
        default: ("¿Continuar el proyecto?", "Los agentes siguen trabajando y usan cuota de tus cuentas.", "Continuar")
        }
    }

    private func rotulo(_ p: Proyecto) -> String {
        guard let i = p.faseActual else { return p.resumen }
        let estado = switch p.estado {
        case .trabajando: "en curso"
        case .atencion: "te necesita"
        case .pausado: "en pausa"
        case .enEspera: "en espera"
        case .terminado: "terminada"
        case .cancelado: "cancelada"
        }
        return "Fase \(i + 1), \(estado)"
    }

    private func cabecera(_ p: Proyecto) -> some View {
        HStack(spacing: 14) {
            BotonVolver { cerrar() }
            Text(p.nombre).font(.headline).foregroundStyle(Color.texto).lineLimit(1)
            Spacer(minLength: 8)
            FiguraProyecto(fases: p.fases, gruesa: true).frame(width: 46)
        }
    }

    private func atencion(_ p: Proyecto) -> some View {
        Button(action: irAtencion) {
            HStack {
                VStack(alignment: .leading, spacing: 3) {
                    Text(p.aviso?.titulo ?? "Te necesita").font(.title3.bold()).foregroundStyle(Color.crema)
                    Text(p.aviso?.cuerpo ?? "").font(.subheadline).foregroundStyle(Color.sobreRojo).lineLimit(3)
                }
                .multilineTextAlignment(.leading)
                Spacer(minLength: 12)
                Image(systemName: "arrow.right").font(.title3.bold()).foregroundStyle(Color.crema)
            }
            .padding(20).background(Color.rojo, in: .rect(cornerRadius: 28))
        }
        .buttonStyle(Tocable())
    }

    @ViewBuilder private func controles(_ p: Proyecto) -> some View {
        let ocupado = almacen.ocupados.contains(id)
        HStack(spacing: 12) {
            if p.estado != .atencion, let a = p.puede(.continuar) {
                Button("Continuar") { porConfirmar = a }.buttonStyle(BotonLleno())
            }
            if let a = p.puede(.pausar) { Button("Pausar") { porConfirmar = a }.buttonStyle(BotonLleno()) }
            if let a = p.puede(.cancelarFase) { Button("Cancelar") { porConfirmar = a }.buttonStyle(BotonLleno(fondo: .panel, tinta: .rojoTexto)) }
        }
        .disabled(ocupado || almacen.falla != nil)
        .overlay { if ocupado { Cargador(tamano: 40).transition(.scale(scale: 0.6).combined(with: .opacity)) } }
        if almacen.falla != nil {
            Text("Sin conexión con la Mac. Los controles vuelven al reconectar.").font(.footnote).foregroundStyle(Color.texto3).padding(.top, 10)
        }
    }
}

struct BotonVolver: View {
    let accion: () -> Void
    var body: some View {
        Button(action: accion) {
            Image(systemName: "chevron.left").font(.headline).foregroundStyle(Color.texto).frame(width: 46, height: 46).background(Color.panel, in: .circle)
        }
        .buttonStyle(Tocable()).accessibilityLabel("Volver")
    }
}

/// Tiempo de la fase. Solo ruedan las cifras que cambian; el ancho fijo evita que el resto se mueva.
struct Cronometro: View {
    let inicio: Date
    @Environment(\.accessibilityReduceMotion) private var quieto

    var body: some View {
        TimelineView(.periodic(from: inicio, by: 1)) { linea in
            let s = max(0, Int(linea.date.timeIntervalSince(inicio).rounded()))
            Text(Self.texto(s))
                .font(.system(size: 52, weight: .bold)).monospacedDigit().tracking(-1.5).foregroundStyle(Color.crema)
                .minimumScaleFactor(0.6).lineLimit(1)
                .contentTransition(quieto ? .identity : .numericText(value: Double(s)))
                .animation(quieto ? nil : .smooth(duration: 0.45), value: s)
                .accessibilityLabel("Tiempo de la fase")
                .accessibilityValue(Duration.seconds(s).formatted(.units(allowed: [.hours, .minutes], width: .wide)))
        }
    }

    static func texto(_ s: Int) -> String {
        s < 3600 ? String(format: "%d:%02d", s / 60, s % 60) : String(format: "%d:%02d:%02d", s / 3600, s / 60 % 60, s % 60)
    }
}

private struct Actividad: View {
    let detalle: Detalle
    /// La clave cuenta repeticiones del mismo texto, así el evento nuevo entra y los demás bajan.
    private var recientes: [(clave: String, evento: Evento)] {
        var veces: [String: Int] = [:]
        return detalle.eventos.map { e in
            veces[e.texto, default: 0] += 1
            return ("\(e.texto)#\(veces[e.texto]!)", e)
        }.suffix(4).reversed()
    }
    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            HStack(alignment: .firstTextBaseline) {
                if let inicio = detalle.inicio {
                    Cronometro(inicio: inicio)
                }
                Spacer()
                if let agente = detalle.proyecto.agente { Text(agente).font(.headline).foregroundStyle(Color.verde) }
            }
            if let ahora = detalle.proyecto.ahora { Text(ahora).font(.body.weight(.medium)).foregroundStyle(Color.texto) }
            if !detalle.pasos.isEmpty {
                let hechos = detalle.pasos.filter { $0.estado == .hecho }.count
                Text("\(hechos) de \(detalle.pasos.count) pasos del plan").contentTransition(.numericText()).font(.subheadline).foregroundStyle(Color.texto2)
            }
            VStack(alignment: .leading, spacing: 9) {
                ForEach(recientes, id: \.clave) { _, e in
                    HStack(spacing: 10) {
                        RoundedRectangle(cornerRadius: 1.5).fill(e.fallo ? Color.rojoClaro : Color.apagado).frame(width: 9, height: 9).rotationEffect(.degrees(45))
                        Text(e.cantidad > 1 ? "\(e.texto) (\(e.cantidad) veces)" : e.texto).font(.subheadline).foregroundStyle(e.fallo ? Color.rojoTexto : Color.texto3).lineLimit(1).truncationMode(.middle)
                    }
                    .transition(Asomar(desde: -10))
                }
            }
        }
        .padding(22)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color.panel, in: .rect(cornerRadius: 28))
    }
}

private struct Fases: View {
    let proyecto: String
    let fases: [Fase]
    let actual: Int?
    let salto: Namespace.ID
    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            ForEach(Array(fases.enumerated()), id: \.element.id) { i, f in
                let destino = Destino.fase(proyecto: proyecto, fase: f.id)
                NavigationLink(value: destino) {
                HStack(alignment: .top, spacing: 16) {
                    VStack(spacing: 0) {
                        RoundedRectangle(cornerRadius: 2.5).fill(f.estado.color).frame(width: 15, height: 15).rotationEffect(.degrees(45)).padding(.top, 4)
                        if i < fases.count - 1 { Rectangle().fill(f.estado == .verificada ? Color.crema : Color.apagado).frame(width: 2).frame(minHeight: 24, maxHeight: .infinity).padding(.top, 7).padding(.bottom, 3) }
                    }
                    .frame(width: 22)
                    Text(f.titulo).font(.body.weight(i == actual ? .semibold : .regular)).foregroundStyle(i == actual || f.estado == .verificada ? Color.texto : Color.texto3)
                        .multilineTextAlignment(.leading).fixedSize(horizontal: false, vertical: true).padding(.bottom, 20)
                    Spacer(minLength: 0)
                    Image(systemName: "chevron.right").font(.footnote.weight(.semibold)).foregroundStyle(Color.apagado).padding(.top, 5)
                }
                .contentShape(.rect)
                }
                .buttonStyle(Tocable())
                .origen(destino.origen, en: salto)
                .accessibilityElement(children: .combine)
                .accessibilityLabel("Fase \(i + 1), \(f.titulo), \(f.estado.nombre)")
            }
        }
    }
}

extension EstadoFase {
    var color: Color {
        switch self { case .verificada: .crema; case .enCurso: .verde; case .atencion: .rojoClaro; case .pendiente, .descartada: .apagado }
    }
    var nombre: String {
        switch self { case .verificada: "verificada"; case .enCurso: "en curso"; case .atencion: "te necesita"; case .pendiente: "pendiente"; case .descartada: "descartada" }
    }
}
