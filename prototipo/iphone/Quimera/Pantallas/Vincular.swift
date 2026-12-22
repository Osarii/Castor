import SwiftUI

struct PantallaVincular: View {
    @Environment(Almacen.self) private var almacen
    @State private var escaneando = false
    @State private var armado = 0.0
    @Environment(\.accessibilityReduceMotion) private var quieto
    @State private var tarea: Task<Void, Never>?

    var body: some View {
        ZStack {
            // El logo se sale de la pantalla a propósito; como capa superpuesta no ensancha el contenido.
            Color.fondo.overlay(alignment: .topTrailing) { Logo(tamano: 480, armado: quieto ? 1 : armado).offset(x: 130, y: 44) }.clipped().ignoresSafeArea()
            Group {
                switch almacen.vinculacion {
                case .ninguna:
                    bloque {
                    Text("Tus proyectos, en el bolsillo").font(.system(size: 48, weight: .bold)).tracking(-1.4).foregroundStyle(Color.texto)
                    Text("En la Mac abrí Quimera, entrá a Teléfono y elegí Vincular iPhone. Después escaneá el código.").font(.title3).foregroundStyle(Color.texto2)
                    Button("Escanear código") { escaneando = true }.buttonStyle(BotonLleno()).padding(.top, 14)
                    }
                case .enviando:
                    bloque {
                    Cargador(tamano: 96)
                    Text("Conectando con la Mac").font(.title2.bold()).foregroundStyle(Color.texto)
                    cancelar
                    }
                case .esperando(let c, let numero):
                    bloque {
                    Text(numero).font(.system(size: 104, weight: .bold)).monospacedDigit().tracking(2).foregroundStyle(Color.crema).minimumScaleFactor(0.5).lineLimit(1)
                        .accessibilityLabel("Número \(numero.map(String.init).joined(separator: " "))")
                    Text("Aprobá este iPhone en \(c.equipo)").font(.title.bold()).foregroundStyle(Color.texto)
                    Text("Comprobá que la Mac muestre este mismo número.").font(.title3).foregroundStyle(Color.texto2)
                    cancelar
                    }
                }
            }
            .animation(.cambio, value: almacen.vinculacion)
        }
        .onAppear { withAnimation(.smooth(duration: 1.3)) { armado = 1 } }
        #if os(iOS)
        .fullScreenCover(isPresented: $escaneando) {
            Escaner { codigo in
                escaneando = false
                vincular(codigo)
            }
        }
        #endif
        #if DEBUG
        // El simulador no tiene cámara: el código llega como variable de entorno.
        .task { if let c = ProcessInfo.processInfo.environment["QUIMERA_CODIGO"].flatMap(CodigoMac.init) { vincular(c) } }
        #endif
    }

    private func bloque(@ViewBuilder _ contenido: () -> some View) -> some View {
        VStack(alignment: .leading, spacing: 14, content: contenido)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottomLeading)
            .padding(.horizontal, 28)
            .padding(.bottom, 28)
            .transition(Asomar(desde: 24))
    }

    private var cancelar: some View {
        Button("Cancelar") { tarea?.cancel() }.buttonStyle(BotonLleno(fondo: .panel, tinta: .texto)).padding(.top, 14)
    }

    private func vincular(_ codigo: CodigoMac) {
        tarea?.cancel()
        tarea = Task { await almacen.vincular(codigo, nombre: nombreDelAparato) }
    }

    private var nombreDelAparato: String {
        #if os(iOS)
        UIDevice.current.name
        #else
        "iPhone"
        #endif
    }
}
