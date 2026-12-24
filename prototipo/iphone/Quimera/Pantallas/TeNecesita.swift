import SwiftUI

struct PantallaTeNecesita: View {
    @Environment(Almacen.self) private var almacen

    var body: some View {
        Group { contenido }.animation(.smooth(duration: 0.5), value: almacen.pendientes.map(\.id))
    }

    @ViewBuilder private var contenido: some View {
        if almacen.pendientes.isEmpty {
            Vacio(titulo: "Nada te necesita", detalle: "Cuando un proyecto espere una decisión tuya, aparece acá.")
                .padding(.horizontal, 24).frame(maxHeight: .infinity, alignment: .top).background(Color.fondo).transition(.opacity)
        } else {
            ScrollView {
                LazyVStack(spacing: 0) {
                    ForEach(almacen.pendientes) { p in Pedido(proyecto: p).containerRelativeFrame(.vertical, alignment: .top) }
                }
            }
            .scrollTargetBehavior(.paging)
            .scrollIndicators(.hidden)
            .background(Color.rojo)
            .transition(.opacity)
        }
    }
}

struct Pedido: View {
    @Environment(Almacen.self) private var almacen
    let proyecto: Proyecto
    @State private var respondiendo = false

    private var pregunta: Pregunta? { proyecto.aviso?.pregunta }
    private var detalle: Detalle? { almacen.detalles[proyecto.id] }
    private var accion: AccionPosible? {
        proyecto.acciones.first { $0.fase == proyecto.aviso?.fase && ($0.accion == .volverAAuditar || $0.accion == .continuar) }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            FiguraProyecto(fases: proyecto.fases, fondo: .rojo, sobreRojo: true, entra: true).frame(maxWidth: 210)
            Spacer(minLength: 18)
            Text(proyecto.titulo).font(.headline).foregroundStyle(Color.sobreRojo)
            Text(proyecto.aviso?.titulo ?? "Te necesita").font(.system(size: 44, weight: .bold)).tracking(-1.2).foregroundStyle(Color.crema)
                .minimumScaleFactor(0.6).fixedSize(horizontal: false, vertical: true).padding(.top, 4)
            Text(proyecto.aviso?.cuerpo ?? "").font(.title3).foregroundStyle(Color.sobreRojo).minimumScaleFactor(0.8).padding(.top, 12)
            VStack(alignment: .leading, spacing: 4) {
                if let n = detalle?.pruebasPasadas { Text(n == 1 ? "1 prueba pasa" : "\(n) pruebas pasan") }
                if let n = detalle?.archivosCambiados { Text(n == 1 ? "1 archivo cambiado" : "\(n) archivos cambiados") }
            }
            .font(.headline).foregroundStyle(Color.crema).padding(.top, 20).transition(Asomar())
            .animation(.cambio, value: detalle)
            Spacer(minLength: 20)
            if pregunta != nil {
                Button("Responder") { respondiendo = true }.buttonStyle(BotonLleno(tinta: .rojoHondo))
            } else if let accion {
                Text(nota(accion)).font(.subheadline).foregroundStyle(Color.sobreRojo).padding(.bottom, 14)
                Deslizar(texto: accion.accion == .volverAAuditar ? "Deslizá para volver a auditar" : "Deslizá para continuar",
                         ocupado: almacen.ocupados.contains(proyecto.id)) { await almacen.actuar(accion, en: proyecto.id) }
                    .disabled(almacen.falla != nil)
            } else {
                Text("Esto se resuelve en la Mac.").font(.headline).foregroundStyle(Color.crema)
            }
        }
        .padding(.horizontal, 28)
        .padding(.top, 16)
        .padding(.bottom, 118)
        .task(id: proyecto.id) { await almacen.seguirDetalle(proyecto.id) }
        .sheet(isPresented: $respondiendo) { if let a = proyecto.aviso { PantallaRespuesta(aviso: a, proyecto: proyecto) } }
    }

    private func nota(_ a: AccionPosible) -> String {
        guard a.accion == .volverAAuditar else { return "Autoriza un intento más y usa cuota del agente." }
        return "Usa cuota de \(proyecto.aviso?.revisor ?? "el revisor"). No cambia el código."
    }
}

/// El recorrido completo es la confirmación. Con VoiceOver funciona como un botón.
struct Deslizar: View {
    let texto: String
    let ocupado: Bool
    var nombre: String?
    let accion: () async -> Void
    @Environment(\.isEnabled) private var activo
    @State private var avance: CGFloat = 0
    @State private var enviado = 0
    private let boton: CGFloat = 60, margen: CGFloat = 6

    var body: some View {
        GeometryReader { g in
            let recorrido = max(1, g.size.width - boton - margen * 2)
            ZStack(alignment: .leading) {
                Capsule().fill(Color.rojoHondo)
                Text(texto).font(.headline).foregroundStyle(Color.sobreRojo).lineLimit(1).minimumScaleFactor(0.7)
                    .padding(.leading, boton + 18).padding(.trailing, 18).frame(maxWidth: .infinity).opacity(ocupado ? 0 : 1 - avance / recorrido * 1.4)
                Group {
                    if ocupado { Cargador(tamano: 40, claro: .rojo, oscuro: .rojoClaro) } else { Image(systemName: "arrow.right").font(.title3.bold()).foregroundStyle(Color.rojoHondo) }
                }
                .frame(width: boton, height: boton)
                .background(Color.crema, in: .circle)
                .offset(x: margen + (ocupado ? recorrido : avance))
                .gesture(DragGesture(minimumDistance: 4)
                    .onChanged { avance = min(recorrido, max(0, $0.translation.width)) }
                    .onEnded { _ in
                        if avance > recorrido * 0.88 { enviar() }
                        withAnimation(.spring(duration: 0.35)) { avance = 0 }
                    })
            }
        }
        .frame(height: boton + margen * 2)
        .animation(.cambio, value: ocupado)
        .opacity(activo ? 1 : 0.5)
        .allowsHitTesting(!ocupado)
        .sensoryFeedback(.success, trigger: enviado)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(nombre ?? (texto.hasSuffix("auditar") ? "Volver a auditar" : "Continuar"))
        .accessibilityAddTraits(.isButton)
        .accessibilityAction { if !ocupado && activo { enviar() } }
    }

    private func enviar() {
        enviado += 1
        Task { await accion() }
    }
}
