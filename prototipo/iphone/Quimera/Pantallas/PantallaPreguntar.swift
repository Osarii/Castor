import SwiftUI

/// Pregunta sobre una fase sin interrumpir al agente que la construye. Cada envío se confirma porque gasta cuota.
struct PantallaPreguntar: View {
    @Environment(Almacen.self) private var almacen
    @Environment(\.dismiss) private var cerrar
    let destino: Destino
    let titulo: String
    @State private var texto = ""
    @State private var porEnviar: String?
    @FocusState private var escribiendo: Bool

    private static let sugerencias = ["¿Cuánto le falta?", "¿Qué hizo hasta ahora?", "¿Hay algo que deba revisar?"]
    private var turnos: [Turno] { almacen.charlas[destino] ?? [] }
    private var disponible: Bool { !almacen.preguntando && almacen.falla == nil }

    var body: some View {
        ScrollViewReader { lector in
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    HStack(alignment: .top, spacing: 14) {
                        VStack(alignment: .leading, spacing: 4) {
                            Text("Preguntale a Claude").font(.system(size: 32, weight: .bold)).tracking(-0.8).foregroundStyle(Color.texto)
                            Text(titulo).foregroundStyle(Color.texto2)
                        }
                        Spacer(minLength: 0)
                        Button { cerrar() } label: { Image(systemName: "xmark").font(.headline).foregroundStyle(Color.texto).frame(width: 46, height: 46).background(Color.panel, in: .circle) }
                            .buttonStyle(Tocable()).accessibilityLabel("Cerrar")
                    }
                    if turnos.isEmpty {
                        VStack(alignment: .leading, spacing: 0) {
                            ForEach(Self.sugerencias, id: \.self) { s in
                                Button { porEnviar = s } label: {
                                    HStack { Text(s).font(.title3.weight(.semibold)).foregroundStyle(Color.texto).multilineTextAlignment(.leading); Spacer(); Image(systemName: "arrow.up").font(.headline).foregroundStyle(Color.texto3) }
                                        .padding(.vertical, 16).contentShape(.rect)
                                }
                                .buttonStyle(Tocable()).disabled(!disponible)
                            }
                        }
                        .padding(.top, 26)
                    }
                    ForEach(turnos) { t in turno(t).id(t.id).transition(Asomar()) }
                }
                .padding(.horizontal, 24).padding(.vertical, 24)
                .animation(.cambio, value: turnos)
            }
            .scrollDismissesKeyboard(.interactively)
            .onChange(of: turnos) { if let u = turnos.last { withAnimation(.cambio) { lector.scrollTo(u.id, anchor: .top) } } }
        }
        .safeAreaInset(edge: .bottom) { entrada }
        .background(Color.fondo)
        .presentationBackground(Color.fondo)
        .confirmationDialog("¿Preguntarle a Claude?", isPresented: Binding(get: { porEnviar != nil }, set: { if !$0 { porEnviar = nil } }), titleVisibility: .visible, presenting: porEnviar) { p in
            Button("Preguntar") {
                escribiendo = false
                if p == Texto.limpio(texto) { texto = "" }
                almacen.preguntar(p, sobre: destino)
            }
            Button("Volver", role: .cancel) {}
        } message: { _ in Text("Usa cuota de tu cuenta de Claude. El agente que construye no se detiene.") }
    }

    private var entrada: some View {
        VStack(alignment: .leading, spacing: 8) {
            if almacen.falla != nil { Text("Sin conexión con la Mac.").font(.footnote).foregroundStyle(Color.rojoTexto) }
            else if Texto.largo(texto) > Texto.maximoPregunta - 100 { Text("\(Texto.largo(texto)) de \(Texto.maximoPregunta) caracteres").font(.footnote).foregroundStyle(Color.texto3) }
            HStack(alignment: .bottom, spacing: 10) {
                TextField("Tu pregunta", text: $texto, prompt: Text("Escribí tu pregunta").foregroundStyle(Color.texto3), axis: .vertical)
                    .textFieldStyle(.plain).foregroundStyle(Color.texto).tint(Color.crema).lineLimit(1...5).focused($escribiendo)
                    .padding(.horizontal, 18).padding(.vertical, 15).background(Color.panel, in: .rect(cornerRadius: 26))
                let sirve = disponible && Texto.sirve(texto, maximo: Texto.maximoPregunta)
                Button { porEnviar = Texto.limpio(texto) } label: { Image(systemName: "arrow.up").font(.title3.bold()).foregroundStyle(Color.tinta).frame(width: 52, height: 52).background(Color.crema, in: .circle).opacity(sirve ? 1 : 0.4) }
                    .buttonStyle(Tocable()).disabled(!sirve).accessibilityLabel("Preguntar")
            }
        }
        .padding(.horizontal, 24).padding(.vertical, 12).background(Color.fondo)
    }

    private func turno(_ t: Turno) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(t.pregunta).font(.headline).foregroundStyle(Color.texto2)
            switch t.estado {
            case .esperando: HStack(spacing: 12) { Cargador(tamano: 32); Text("Claude está leyendo la fase").foregroundStyle(Color.texto3) }
            case .lista(let r): Text(r).font(.title3).foregroundStyle(Color.texto).textSelection(.enabled)
            case .fallida(let m):
                Text(m).foregroundStyle(Color.rojoTexto)
                Button("Preguntar de nuevo") { porEnviar = t.pregunta }.font(.headline).foregroundStyle(Color.crema).disabled(!disponible)
            }
        }
        .fixedSize(horizontal: false, vertical: true)
        .frame(maxWidth: .infinity, alignment: .leading).padding(.top, 30)
    }
}
