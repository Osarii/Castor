import SwiftUI

/// Responde la pregunta de un agente. El recorrido del control es la confirmación.
struct PantallaRespuesta: View {
    @Environment(Almacen.self) private var almacen
    @Environment(\.dismiss) private var cerrar
    let aviso: Aviso
    let proyecto: Proyecto
    @FocusState private var escribiendo: Bool

    var body: some View {
        @Bindable var almacen = almacen
        let clave = aviso.pregunta?.mision ?? ""
        let borrador = almacen.borradores[clave] ?? ""
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                HStack {
                    Text(proyecto.titulo).font(.headline).foregroundStyle(Color.sobreRojo).lineLimit(1)
                    Spacer(minLength: 12)
                    Button { cerrar() } label: { Image(systemName: "xmark").font(.headline).foregroundStyle(Color.crema).frame(width: 46, height: 46).background(Color.rojoHondo, in: .circle) }
                        .buttonStyle(Tocable()).accessibilityLabel("Cerrar")
                }
                Text(aviso.pregunta?.texto ?? "").font(.title2.bold()).foregroundStyle(Color.crema).textSelection(.enabled)
                    .fixedSize(horizontal: false, vertical: true).padding(.top, 14)
                TextField("Tu respuesta", text: Binding(get: { almacen.borradores[clave] ?? "" }, set: { almacen.borradores[clave] = $0 }),
                          prompt: Text("Escribí tu respuesta").foregroundStyle(Color.sobreRojo.opacity(0.7)), axis: .vertical)
                    .textFieldStyle(.plain).font(.body).foregroundStyle(Color.crema).tint(Color.crema).lineLimit(4...12)
                    .focused($escribiendo).padding(18).background(Color.rojoHondo, in: .rect(cornerRadius: 24)).padding(.top, 22)
                    .contentShape(.rect).onTapGesture { escribiendo = true }
                if Texto.largo(borrador) > Texto.maximoRespuesta - 100 {
                    Text("\(Texto.largo(borrador)) de \(Texto.maximoRespuesta) caracteres").font(.footnote.weight(.medium)).foregroundStyle(Color.sobreRojo).padding(.top, 8)
                }
            }
            .padding(.horizontal, 28).padding(.vertical, 22)
        }
        .scrollDismissesKeyboard(.interactively)
        .safeAreaInset(edge: .bottom) {
            VStack(alignment: .leading, spacing: 12) {
                Text(almacen.falla == nil ? "Al enviarla, el agente sigue y usa cuota." : "Sin conexión con la Mac. Tu texto queda guardado mientras tanto.")
                    .font(.subheadline).foregroundStyle(Color.sobreRojo)
                Deslizar(texto: "Deslizá para enviar", ocupado: almacen.ocupados.contains(proyecto.id), nombre: "Enviar la respuesta") {
                    escribiendo = false
                    if await almacen.responder(aviso, en: proyecto.id) { cerrar() }
                }
                .disabled(almacen.falla != nil || !Texto.sirve(borrador, maximo: Texto.maximoRespuesta))
            }
            .padding(.horizontal, 28).padding(.top, 12).padding(.bottom, 12).background(Color.rojo)
        }
        .background(Color.rojo)
        .presentationBackground(Color.rojo)
        .interactiveDismissDisabled(almacen.ocupados.contains(proyecto.id))
        .onAppear { almacen.hojaMuestraMensaje = true }
        .onDisappear { almacen.hojaMuestraMensaje = false }
        // El mensaje de la raíz queda tapado por la hoja: acá se muestra el mismo.
        .alert("Quimera", isPresented: Binding(get: { almacen.mensaje != nil }, set: { if !$0 { almacen.mensaje = nil } })) {
            Button("Entendido") {}
        } message: { Text(almacen.mensaje ?? "") }
    }
}
