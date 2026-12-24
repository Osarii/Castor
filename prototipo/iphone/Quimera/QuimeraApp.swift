import SwiftUI
#if os(iOS)
import BackgroundTasks
#endif

@main
struct QuimeraApp: App {
    @State private var almacen = Almacen()
    @Environment(\.scenePhase) private var fase

    var body: some Scene {
        #if os(iOS)
        ventana.backgroundTask(.appRefresh(Avisos.tarea)) {
            programar()
            await Avisos.revisar()
        }
        #else
        ventana
        #endif
    }

    private var ventana: some Scene {
        WindowGroup {
            Raiz()
                .environment(almacen)
                .preferredColorScheme(.dark)
                .onChange(of: fase) { _, nueva in if nueva == .background { Avisos.recordar(almacen.proyectos); programar() } }
        }
    }

    private nonisolated func programar() {
        #if os(iOS)
        guard UserDefaults.standard.bool(forKey: "avisos") else { return }
        let p = BGAppRefreshTaskRequest(identifier: Avisos.tarea)
        p.earliestBeginDate = .now.addingTimeInterval(15 * 60)
        try? BGTaskScheduler.shared.submit(p)
        #endif
    }
}

struct Raiz: View {
    @Environment(Almacen.self) private var almacen
    @Environment(\.scenePhase) private var fase

    var body: some View {
        @Bindable var almacen = almacen
        Group {
            if let c = almacen.conexion { Principal().id(c.token).transition(.asymmetric(insertion: .opacity.animation(.smooth(duration: 0.45).delay(0.22)), removal: .opacity.animation(.smooth(duration: 0.2)))) } else { PantallaVincular().transition(.asymmetric(insertion: .opacity.animation(.smooth(duration: 0.45).delay(0.22)), removal: .opacity.animation(.smooth(duration: 0.2)))) }
        }
        .animation(.smooth(duration: 0.5), value: almacen.conexion)
        .background(Color.fondo.ignoresSafeArea())
        // Se consulta la Mac solo con la app a la vista.
        .task(id: "\(fase == .active)-\(almacen.conexion?.token ?? "")") { if fase == .active, almacen.conexion != nil { await almacen.seguir() } }
        .alert("Quimera", isPresented: Binding(get: { almacen.mensaje != nil && !almacen.hojaMuestraMensaje }, set: { if !$0 { almacen.mensaje = nil } })) {
            Button("Entendido") {}
        } message: { Text(almacen.mensaje ?? "") }
    }
}

enum Seccion: CaseIterable {
    case proyectos, atencion, cuotas, ajustes
    var icono: String { switch self { case .proyectos: "hexagon.fill"; case .atencion: "bell.fill"; case .cuotas: "gauge.with.dots.needle.50percent"; case .ajustes: "gearshape.fill" } }
    var nombre: String { switch self { case .proyectos: "Proyectos"; case .atencion: "Te necesita"; case .cuotas: "Cuotas"; case .ajustes: "Ajustes" } }
}

struct Principal: View {
    @Environment(Almacen.self) private var almacen
    @State var seccion = Seccion.proyectos
    @State private var ruta: [Destino] = []
    @Namespace private var marca
    @Namespace private var salto

    var body: some View {
        ZStack(alignment: .bottom) {
            switch seccion {
            case .proyectos:
                NavigationStack(path: $ruta) {
                    PantallaProyectos(salto: salto, irAtencion: irAtencion)
                        .ocultarBarra()
                        .navigationDestination(for: Destino.self) { d in
                            Group {
                                switch d {
                                case .proyecto(let id): PantallaProyecto(id: id, salto: salto, irAtencion: irAtencion)
                                case .fase: PantallaFase(destino: d)
                                }
                            }
                            .ocultarBarra().crece(desde: d.origen, en: salto)
                        }
                }
                .transition(.seccion)
            case .atencion: PantallaTeNecesita().transition(.seccion)
            case .cuotas: PantallaCuotas().transition(.seccion)
            case .ajustes: PantallaAjustes().transition(.seccion)
            }
            if ruta.isEmpty || seccion != .proyectos { barra.transition(Asomar(desde: 60)) }
        }
        .background((seccion == .atencion && !almacen.pendientes.isEmpty ? Color.rojo : .fondo).ignoresSafeArea())
        .animation(.cambio, value: ruta.isEmpty)
        .animation(.cambio, value: almacen.pendientes.isEmpty)
        .sensoryFeedback(.selection, trigger: seccion)
    }

    private func irAtencion() {
        withAnimation(.cambio) {
            ruta = []
            seccion = .atencion
        }
    }

    private var barra: some View {
        HStack(spacing: 6) {
            ForEach(Seccion.allCases, id: \.self) { s in
                Button { withAnimation(.seleccion) { seccion = s } } label: {
                    Image(systemName: s.icono).font(.title3).foregroundStyle(s == seccion ? Color.tinta : Color.texto2)
                        .frame(width: 66, height: 52)
                        .background { if s == seccion { Capsule().fill(Color.crema).matchedGeometryEffect(id: "marca", in: marca) } }
                        .contentShape(.capsule)
                        .overlay(alignment: .topTrailing) {
                            if s == .atencion, !almacen.pendientes.isEmpty { Circle().fill(Color.rojoClaro).frame(width: 10, height: 10).offset(x: -16, y: 11).transition(.scale.combined(with: .opacity)) }
                        }
                }
                .buttonStyle(.plain)
                .accessibilityLabel(s == .atencion && !almacen.pendientes.isEmpty ? "\(s.nombre), \(almacen.pendientes.count)" : s.nombre)
                .accessibilityAddTraits(s == seccion ? .isSelected : [])
            }
        }
        .padding(6)
        .background(Color.barra, in: .capsule)
        .padding(.bottom, 10)
    }
}

private extension AnyTransition {
    /// La sección que se va desaparece antes de que entre la otra: sus textos nunca se mezclan.
    static var seccion: AnyTransition { .asymmetric(insertion: .opacity.animation(.smooth(duration: 0.28).delay(0.1)), removal: .opacity.animation(.easeOut(duration: 0.12))) }
}

extension View {
    /// El detalle crece desde la figura o la fila que se tocó, y vuelve a ella al cerrarlo.
    @ViewBuilder func crece(desde id: String, en espacio: Namespace.ID) -> some View {
        #if os(iOS)
        navigationTransition(.zoom(sourceID: id, in: espacio))
        #else
        self
        #endif
    }
    @ViewBuilder func origen(_ id: String, en espacio: Namespace.ID) -> some View {
        #if os(iOS)
        matchedTransitionSource(id: id, in: espacio)
        #else
        self
        #endif
    }

    @ViewBuilder func ocultarBarra() -> some View {
        #if os(iOS)
        toolbar(.hidden, for: .navigationBar)
        #else
        self
        #endif
    }
}
