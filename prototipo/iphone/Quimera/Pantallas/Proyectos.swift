import SwiftUI

struct PantallaProyectos: View {
    @Environment(Almacen.self) private var almacen
    let salto: Namespace.ID
    let irAtencion: () -> Void

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                HStack {
                    Logo()
                    Spacer()
                    EstadoMac()
                }
                if let p = almacen.destacado {
                    NavigationLink(value: Destino.proyecto(p.id)) { Portada(conjunto: p, entra: !almacen.armadas.contains(p.id)) }
                        .buttonStyle(Tocable())
                        .origen(p.id, en: salto)
                        .id(p.id)
                        .transition(.opacity)
                        .onAppear { almacen.armadas.insert(p.id) }
                        .padding(.top, 18)
                    if !almacen.pendientes.isEmpty { llamado.padding(.top, 28).transition(Asomar()) }
                    let resto = almacen.conjuntos.reversed().filter { $0.id != p.id && $0.principal.estado != .atencion }
                    VStack(spacing: 0) {
                        ForEach(resto) { q in NavigationLink(value: Destino.proyecto(q.id)) { Fila(conjunto: q) }.buttonStyle(Tocable()).origen(q.id, en: salto).transition(Asomar()) }
                    }
                    .padding(.top, 18)
                } else if almacen.cargado {
                    Vacio(titulo: "Todavía no hay proyectos", detalle: "Creá uno en Quimera, en la Mac, y aparece acá.")
                } else {
                    VStack(spacing: 24) {
                        Cargador(tamano: 120)
                        if let f = almacen.falla { Text(f.texto).foregroundStyle(Color.texto2).multilineTextAlignment(.center) }
                    }
                    .frame(maxWidth: .infinity)
                    .padding(.top, 160)
                }
            }
            .padding(.horizontal, 24)
            .padding(.bottom, 120)
            .animation(.cambio, value: almacen.proyectos)
            .animation(.cambio, value: almacen.cargado)
        }
        .scrollIndicators(.hidden)
        .refreshable { await almacen.actualizar() }
        .background(Color.fondo)
    }

    private var llamado: some View {
        let uno = almacen.pendientes.count == 1 ? almacen.pendientes.first : nil
        return Button(action: irAtencion) {
            HStack(spacing: 14) {
                if let uno { FiguraProyecto(fases: uno.fases, fondo: .rojo, sobreRojo: true, gruesa: true).frame(width: 52) }
                VStack(alignment: .leading, spacing: 2) {
                    Text(uno.map { "\($0.nombre) te necesita" } ?? "\(almacen.pendientes.count) avisos pendientes").font(.title3.bold()).foregroundStyle(Color.crema)
                    if let a = uno?.aviso { Text(a.titulo).font(.subheadline).foregroundStyle(Color.sobreRojo) }
                }
                .multilineTextAlignment(.leading)
                Spacer(minLength: 0)
                Image(systemName: "arrow.right").font(.title3.bold()).foregroundStyle(Color.crema)
            }
            .padding(20)
            .background(Color.rojo, in: .rect(cornerRadius: 28))
        }
        .buttonStyle(Tocable())
    }
}

private struct EstadoMac: View {
    @Environment(Almacen.self) private var almacen
    var body: some View {
        HStack(spacing: 7) {
            Circle().fill(almacen.falla == nil ? Color.verde : Color.rojoClaro).frame(width: 8, height: 8)
            Text(almacen.falla == nil ? almacen.conexion?.equipo ?? "" : "Sin conexión").font(.subheadline.weight(.medium)).foregroundStyle(Color.texto2)
        }
        .contentTransition(.opacity)
        .animation(.cambio, value: almacen.falla)
        .accessibilityElement(children: .combine)
    }
}

private struct Portada: View {
    let conjunto: Conjunto
    private var proyecto: Proyecto { conjunto.principal }
    let entra: Bool
    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            ZStack {
                FiguraProyecto(fases: proyecto.fases, viva: proyecto.estado == .trabajando, entra: entra)
                VStack(spacing: 0) {
                    Text("\(conjunto.posicion)").font(.system(size: 92, weight: .bold)).tracking(-3).foregroundStyle(Color.crema).contentTransition(.numericText())
                    Text("de \(conjunto.total)").font(.title3.weight(.medium)).foregroundStyle(Color.texto3)
                }
            }
            .frame(maxWidth: 350)
            .frame(maxWidth: .infinity)
            Text(proyecto.nombre).font(.system(size: 36, weight: .bold)).tracking(-0.8).foregroundStyle(Color.texto).padding(.top, 14)
            Text(proyecto.estado == .trabajando ? [proyecto.agente, proyecto.resumen].compactMap(\.self).joined(separator: ". ") : proyecto.resumen)
                .font(.body.weight(.medium)).foregroundStyle(proyecto.estado == .trabajando ? Color.verde : Color.texto2).lineLimit(3).contentTransition(.opacity)
        }
        .contentShape(.rect)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("\(proyecto.nombre), fase \(conjunto.posicion) de \(conjunto.total). \(proyecto.resumen)")
    }
}

private struct Fila: View {
    let conjunto: Conjunto
    private var proyecto: Proyecto { conjunto.principal }
    var body: some View {
        HStack(spacing: 16) {
            FiguraProyecto(fases: proyecto.fases, gruesa: true).frame(width: 46)
            VStack(alignment: .leading, spacing: 1) {
                Text(proyecto.nombre).font(.body.weight(.semibold)).foregroundStyle(Color.texto).lineLimit(1)
                Text(proyecto.resumen).font(.subheadline).foregroundStyle(Color.texto3).lineLimit(1).contentTransition(.opacity)
            }
            Spacer(minLength: 8)
            Text("\(conjunto.posicion)/\(conjunto.total)").font(.title3.weight(.semibold)).monospacedDigit().foregroundStyle(Color.texto2).contentTransition(.numericText())
        }
        .padding(.vertical, 11)
        .contentShape(.rect)
        .accessibilityElement(children: .combine)
    }
}

struct Vacio: View {
    let titulo: String
    let detalle: String
    var body: some View {
        VStack(spacing: 10) {
            FiguraProyecto(fases: []).frame(width: 180).padding(.bottom, 14)
            Text(titulo).font(.title2.bold()).foregroundStyle(Color.texto)
            Text(detalle).foregroundStyle(Color.texto2)
        }
        .multilineTextAlignment(.center)
        .frame(maxWidth: .infinity)
        .padding(.top, 110)
    }
}
