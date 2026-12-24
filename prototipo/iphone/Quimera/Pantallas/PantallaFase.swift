import ImageIO
import SwiftUI

/// Qué dejó una fase: resultado, capturas, pasos y archivos. Es solo lectura.
struct PantallaFase: View {
    @Environment(Almacen.self) private var almacen
    @Environment(\.dismiss) private var cerrar
    let destino: Destino
    @State private var preguntando = false

    private var fase: DetalleFase? { almacen.fases[destino] }
    private var proyecto: Proyecto? { if case .fase(let id, _) = destino { almacen.proyecto(id) } else { nil } }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                HStack(spacing: 14) {
                    BotonVolver { cerrar() }
                    Text(proyecto?.titulo ?? "").font(.headline).foregroundStyle(Color.texto).lineLimit(1)
                    Spacer(minLength: 0)
                }
                if let f = fase { contenido(f).transition(.opacity) } else {
                    Cargador(tamano: 64).frame(maxWidth: .infinity).padding(.top, 120)
                    if let falla = almacen.falla { Text(falla.texto).foregroundStyle(Color.texto2).multilineTextAlignment(.center).frame(maxWidth: .infinity).padding(.top, 20) }
                }
            }
            .padding(.horizontal, 24).padding(.bottom, 60)
            .animation(.cambio, value: fase)
        }
        .scrollIndicators(.hidden)
        .background(Color.fondo)
        .task { await almacen.seguirFase(destino) }
        .sheet(isPresented: $preguntando) { if let f = fase { PantallaPreguntar(destino: destino, titulo: f.titulo) } }
    }

    @ViewBuilder private func contenido(_ f: DetalleFase) -> some View {
        Text("Fase \(f.posicion) de \(f.total), \(f.estado.nombre)").font(.headline).foregroundStyle(f.estado == .enCurso ? Color.verde : f.estado == .atencion ? Color.rojoTexto : Color.texto2).padding(.top, 30)
        Text(f.titulo).font(.system(size: 40, weight: .bold)).tracking(-1).foregroundStyle(Color.texto)
            .minimumScaleFactor(0.7).fixedSize(horizontal: false, vertical: true).padding(.top, 4)
        Text(quienes(f)).foregroundStyle(Color.texto2).padding(.top, 10)
        let datos = [f.revision?.texto, f.pruebasPasadas.map { $0 == 1 ? "1 prueba pasa" : "\($0) pruebas pasan" }, f.duracion.map { "\($0) de trabajo" }].compactMap(\.self)
        if !datos.isEmpty {
            VStack(alignment: .leading, spacing: 4) { ForEach(datos, id: \.self) { Text($0) } }
                .font(.title3.weight(.semibold)).foregroundStyle(Color.crema).padding(.top, 20)
        }
        Button("Preguntarle a la IA") { preguntando = true }.buttonStyle(BotonLleno(fondo: .panel, tinta: .texto)).padding(.top, 24)
        if !f.capturas.isEmpty { Capturas(destino: destino, disponibles: f.capturas.filter { $0 != .desconocida }).padding(.top, 30) }
        if !f.pasos.isEmpty { parte("Pasos del plan") { ForEach(Array(f.pasos.enumerated()), id: \.offset) { _, p in paso(p) } } }
        if !f.supuestos.isEmpty {
            parte("Lo que el agente supuso") {
                ForEach(f.supuestos, id: \.self) { Text($0).foregroundStyle(Color.texto2).fixedSize(horizontal: false, vertical: true) }
            }
        }
        if let total = f.totalArchivos {
            parte(total == 1 ? "1 archivo cambiado" : "\(total) archivos cambiados") {
                ForEach(f.archivos) { a in archivo(a) }
                if f.otrosArchivos > 0, !f.archivos.isEmpty { Text("Y \(f.otrosArchivos) más, en la Mac.").font(.subheadline).foregroundStyle(Color.texto3) }
            }
        }
    }

    private func quienes(_ f: DetalleFase) -> String {
        switch f.estado {
        case .pendiente: "Todavía no empezó. La construye \(f.agente) y la revisa \(f.revisor)."
        case .enCurso: "\(f.agente) está trabajando. Después la revisa \(f.revisor)."
        case .descartada: "Esta fase se descartó."
        case .verificada: "La construyó \(f.agente) y la revisó \(f.revisor)."
        case .atencion: "La construyó \(f.agente) y la revisa \(f.revisor)."
        }
    }

    private func parte(_ titulo: String, @ViewBuilder _ contenido: () -> some View) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text(titulo).font(.title3.bold()).foregroundStyle(Color.texto).accessibilityAddTraits(.isHeader)
            contenido()
        }
        .padding(.top, 34)
    }

    private func paso(_ p: Paso) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: 14) {
            RoundedRectangle(cornerRadius: 2).fill(p.estado == .hecho ? Color.crema : p.estado == .enCurso ? .verde : .apagado).frame(width: 11, height: 11).rotationEffect(.degrees(45))
            Text(p.texto).foregroundStyle(p.estado == .pendiente ? Color.texto3 : .texto).fixedSize(horizontal: false, vertical: true)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("\(p.texto), \(p.estado == .hecho ? "hecho" : p.estado == .enCurso ? "en curso" : "pendiente")")
    }

    private func archivo(_ a: Archivo) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: 12) {
            Text(a.ruta).font(.subheadline).foregroundStyle(Color.texto2).lineLimit(1).truncationMode(.head)
            Spacer(minLength: 0)
            Text("+\(a.agregadas)").foregroundStyle(Color.verde)
            Text("−\(a.eliminadas)").foregroundStyle(Color.rojoTexto)
        }
        .font(.subheadline.weight(.medium)).monospacedDigit()
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("\(a.ruta), \(a.agregadas) líneas agregadas y \(a.eliminadas) quitadas")
    }
}

/// Cada imagen se pide a la Mac al elegirla y vive solo mientras la pantalla está abierta.
private struct Capturas: View {
    @Environment(Almacen.self) private var almacen
    let destino: Destino
    let disponibles: [Captura]
    @State private var elegida: Captura?
    @State private var imagenes: [Captura: CGImage] = [:]
    @State private var error: String?
    @State private var ampliada = false
    @State private var intento = 0
    @Namespace private var marca

    /// Se empieza por el resultado, que es lo que se viene a ver.
    private var actual: Captura { elegida.flatMap { disponibles.contains($0) ? $0 : nil } ?? (disponibles.contains(.despues) ? .despues : disponibles[0]) }

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            if disponibles.count > 1 {
                HStack(spacing: 4) {
                    ForEach(disponibles, id: \.self) { c in
                        Button { withAnimation(.seleccion) { elegida = c } } label: {
                            Text(c.nombre).font(.subheadline.weight(.semibold)).foregroundStyle(c == actual ? Color.tinta : .texto2).lineLimit(1).minimumScaleFactor(0.5).padding(.horizontal, 10)
                                .frame(maxWidth: .infinity, minHeight: 44)
                                .background { if c == actual { Capsule().fill(Color.crema).matchedGeometryEffect(id: "marca", in: marca) } }
                                .contentShape(.capsule)
                        }
                        .buttonStyle(.plain).accessibilityAddTraits(c == actual ? .isSelected : [])
                    }
                }
                .padding(4).background(Color.panel, in: .capsule)
            }
            if let i = imagenes[actual] {
                Button { ampliada = true } label: {
                    Image(decorative: i, scale: 1).resizable().aspectRatio(contentMode: .fit).frame(maxWidth: .infinity, maxHeight: 520).clipShape(.rect(cornerRadius: 18))
                }
                .buttonStyle(Tocable()).accessibilityLabel("Captura, \(actual.nombre)").accessibilityHint("Ampliar")
                .transition(.opacity)
            } else if let error {
                VStack(alignment: .leading, spacing: 10) {
                    Text(error).foregroundStyle(Color.texto2)
                    Button("Probar de nuevo") { intento += 1 }.font(.headline).foregroundStyle(Color.crema)
                }
            } else { Cargador(tamano: 40).frame(maxWidth: .infinity, minHeight: 200) }
        }
        .animation(.cambio, value: actual)
        .task(id: "\(actual.rawValue)-\(intento)") { await cargar(actual) }
        #if os(iOS)
        .fullScreenCover(isPresented: $ampliada) { if let i = imagenes[actual] { Ampliada(imagen: i, nombre: actual.nombre) } }
        #endif
    }

    private func cargar(_ c: Captura) async {
        guard imagenes[c] == nil else { return }
        error = nil
        do {
            let datos = try await almacen.captura(c, de: destino)
            guard let fuente = CGImageSourceCreateWithData(datos as CFData, nil), let i = CGImageSourceCreateImageAtIndex(fuente, 0, nil) else { throw Falla.mensaje("La captura llegó dañada.") }
            imagenes[c] = i
        } catch is CancellationError {} catch {
            if !Task.isCancelled { self.error = (error as? Falla)?.texto ?? Falla.sinConexion.texto }
        }
    }
}

#if os(iOS)
/// Imagen a pantalla completa. Se amplía con dos dedos o con doble toque y se arrastra.
private struct Ampliada: View {
    @Environment(\.dismiss) private var cerrar
    let imagen: CGImage
    let nombre: String
    @State private var escala: CGFloat = 1
    @State private var base: CGFloat = 1
    @State private var lugar = CGSize.zero
    @State private var previo = CGSize.zero

    var body: some View {
        GeometryReader { g in
            Image(decorative: imagen, scale: 1).resizable().aspectRatio(contentMode: .fit)
                .frame(width: g.size.width, height: g.size.height)
                .scaleEffect(escala).offset(lugar)
                .contentShape(.rect)
                .gesture(MagnifyGesture()
                    .onChanged { escala = min(6, max(1, base * $0.magnification)) }
                    .onEnded { _ in base = escala; acomodar(g.size) }
                    .simultaneously(with: DragGesture()
                        .onChanged { if escala > 1 { lugar = CGSize(width: previo.width + $0.translation.width, height: previo.height + $0.translation.height) } }
                        .onEnded { _ in acomodar(g.size) }))
                .onTapGesture(count: 2) {
                    withAnimation(.cambio) { escala = escala > 1 ? 1 : 2.5; base = escala; lugar = .zero; previo = .zero }
                }
                .accessibilityElement().accessibilityLabel("Captura, \(nombre)").accessibilityAddTraits(.isImage)
                .accessibilityZoomAction { a in escala = min(6, max(1, escala * (a.direction == .zoomIn ? 1.5 : 1 / 1.5))); base = escala; acomodar(g.size) }
        }
        .background(Color.fondo.ignoresSafeArea())
        .overlay(alignment: .topLeading) {
            Button { cerrar() } label: { Image(systemName: "xmark").font(.headline).foregroundStyle(Color.texto).frame(width: 46, height: 46).background(Color.panel, in: .circle) }
                .buttonStyle(Tocable()).accessibilityLabel("Cerrar").padding(.leading, 24)
        }
    }

    /// La imagen nunca queda perdida fuera de la pantalla.
    private func acomodar(_ t: CGSize) {
        let x = t.width * (escala - 1) / 2, y = t.height * (escala - 1) / 2
        withAnimation(.cambio) { lugar = CGSize(width: min(x, max(-x, lugar.width)), height: min(y, max(-y, lugar.height))) }
        previo = lugar
    }
}
#endif
