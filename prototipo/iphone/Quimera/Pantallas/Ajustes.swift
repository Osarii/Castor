import SwiftUI

struct PantallaAjustes: View {
    @Environment(Almacen.self) private var almacen
    @AppStorage("avisos") private var avisos = false
    #if os(iOS)
    @AppStorage(Bloqueada.clave) private var bloqueada = false
    #endif
    @State private var confirmar = false

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                Text(almacen.conexion?.equipo ?? "").font(.system(size: 40, weight: .bold)).tracking(-1).foregroundStyle(Color.texto)
                Group {
                    if let f = almacen.falla { Text(f.texto).foregroundStyle(Color.rojoTexto) } else { Text("Conectada por Tailscale").foregroundStyle(Color.verde) }
                }
                .font(.body.weight(.medium)).padding(.top, 6)
                VStack(spacing: 22) {
                    interruptor("Avisarme", "Cuando un proyecto te necesite o termine. Con la app cerrada, el iPhone decide cada cuánto revisar y puede tardar.", $avisos)
                    #if os(iOS)
                    if Bloqueada.disponible {
                        interruptor("Mostrar en la pantalla bloqueada", "Empieza al abrir la app con un proyecto trabajando. El nombre del proyecto y de la fase se ven sin desbloquear el iPhone.", $bloqueada)
                    }
                    #endif
                }
                .padding(22).background(Color.panel, in: .rect(cornerRadius: 28)).padding(.top, 34)
                Button("Desvincular este iPhone") { confirmar = true }
                    .buttonStyle(BotonLleno(fondo: .panel, tinta: .rojoTexto)).padding(.top, 14)
            }
            .padding(.horizontal, 24).padding(.top, 20).padding(.bottom, 120)
        }
        .background(Color.fondo)
        .onChange(of: avisos) { _, activo in
            guard activo else { return }
            Task { if await !Avisos.pedirPermiso() { avisos = false; almacen.mensaje = "Activá las notificaciones de Quimera en Ajustes del iPhone." } }
        }
        #if os(iOS)
        .onChange(of: bloqueada) { _, activa in
            Task {
                if !activa { return await Bloqueada.quitar() }
                if Bloqueada.permitida { await almacen.actualizar() } else { bloqueada = false; almacen.mensaje = "Activá las actividades en vivo de Quimera en Ajustes del iPhone." }
            }
        }
        #endif
        .confirmationDialog("¿Desvincular este iPhone?", isPresented: $confirmar, titleVisibility: .visible) {
            Button("Desvincular", role: .destructive) { Task { await almacen.desvincular() } }
            Button("Volver", role: .cancel) {}
        } message: { Text("Los proyectos siguen en la Mac. Para volver tenés que escanear otro código.") }
    }

    private func interruptor(_ titulo: String, _ detalle: String, _ valor: Binding<Bool>) -> some View {
        Toggle(isOn: valor) {
            VStack(alignment: .leading, spacing: 3) {
                Text(titulo).font(.headline).foregroundStyle(Color.texto)
                Text(detalle).font(.subheadline).foregroundStyle(Color.texto3)
            }
        }
        .toggleStyle(.switch).tint(Color.rojoClaro)
    }
}
