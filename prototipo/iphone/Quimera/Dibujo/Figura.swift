import SwiftUI

/// Geometría de la figura imposible: cada viga ocupa la cara exterior de un lado y la interior del siguiente.
/// Es la misma de `src/lib/ui/orbe/figura.ts`, para que el teléfono y la Mac se muevan igual.
enum Vigas {
    typealias Recta = (lado: Int, distancia: Double)
    static let interior = 118.0 / 186, arista = 148.0 / 186
    static let ciclo = 2.6, tramo = 0.72

    static func corte(_ n: Int, _ giro: Double, _ u: Recta, _ v: Recta) -> CGPoint {
        let p = giro + 2 * .pi / Double(n) * Double(u.lado), q = giro + 2 * .pi / Double(n) * Double(v.lado)
        let d = cos(p) * sin(q) - cos(q) * sin(p)
        return CGPoint(x: (u.distancia * sin(q) - v.distancia * sin(p)) / d, y: (cos(p) * v.distancia - cos(q) * u.distancia) / d)
    }

    static func viga(_ n: Int, _ giro: Double, _ i: Int, arista a: Double, interior b: Double) -> [CGPoint] {
        let c = { (u: Recta, v: Recta) in corte(n, giro, u, v) }
        return [
            c((i, 1), (i - 1, a)), c((i, 1), (i + 1, 1)), c((i, a), (i + 1, 1)), c((i, a), (i + 1, a)),
            c((i + 1, a), (i + 2, b)), c((i + 1, b), (i + 2, b)), c((i, a), (i + 1, b)), c((i, a), (i - 1, a)),
        ]
    }

    static func suave(_ k: Double) -> Double { k * k * (3 - 2 * k) }

    /// La viga rueda hacia adentro y termina en el lado siguiente: el ciclo no tiene costura.
    static func rodando(_ n: Int, _ i: Int, tiempo t: Double, interior b: Double) -> [CGPoint] {
        let giro = -Double.pi / 2 + t / 18 * 2 * .pi
        let vuelta = Int(t / ciclo), u = t.truncatingRemainder(dividingBy: ciclo) / ciclo
        if u < tramo { return viga(n, giro, i + vuelta, arista: b + (1 - b) * suave(u / tramo), interior: b) }
        let k = suave((u - tramo) / (1 - tramo)), l = i + vuelta + 1
        let c = { (x: Recta, y: Recta) in corte(n, giro, x, y) }
        let junta = { (j: Int) -> (punta: CGPoint, movil: CGPoint, dentro: CGPoint) in
            let punta = c((j, 1), (j + 1, 1))
            let (de, a, s) = k < 0.5 ? (c((j, 1), (j + 1, b)), punta, k * 2) : (punta, c((j, b), (j + 1, 1)), k * 2 - 1)
            return (punta, CGPoint(x: de.x + (a.x - de.x) * s, y: de.y + (a.y - de.y) * s), c((j, b), (j + 1, b)))
        }
        let antes = junta(l - 1), despues = junta(l)
        return k < 0.5 ? [antes.dentro, antes.movil, antes.punta, despues.movil, despues.dentro]
            : [antes.dentro, antes.movil, despues.punta, despues.movil, despues.dentro]
    }

    static func camino(_ puntos: [CGPoint], centro: CGPoint, radio: Double, fuera: CGVector = .zero) -> Path {
        var p = Path()
        p.addLines(puntos.map { CGPoint(x: centro.x + ($0.x + fuera.dx) * radio, y: centro.y + ($0.y + fuera.dy) * radio) })
        p.closeSubpath()
        return p
    }
}

extension Vigas {
    /// Al armarse, cada viga llega desde afuera un poco después de la anterior.
    static func llegada(_ i: Int, de n: Int, armado: Double) -> Double {
        let espera = 0.5 * Double(i) / Double(max(1, n - 1))
        return suave(min(1, max(0, (armado - espera) / 0.5)))
    }
}

/// Un proyecto como polígono imposible: un lado por fase, desde arriba y en el sentido del reloj.
struct FiguraProyecto: View {
    let fases: [Fase]
    var fondo = Color.fondo
    var sobreRojo = false
    var gruesa = false
    var viva = false
    /// Las vigas llegan una por una la primera vez que se ve.
    var entra = false
    @Environment(\.accessibilityReduceMotion) private var quieto
    @State private var armado: Double?
    @State private var antes: [EstadoFase]?
    @State private var paso = 1.0

    private var estados: [EstadoFase] { fases.map(\.estado) }

    var body: some View {
        TimelineView(.animation(minimumInterval: 1 / 60, paused: !viva || quieto)) { linea in
            Lienzo(estados: estados, antes: antes ?? estados, fondo: fondo, sobreRojo: sobreRojo, gruesa: gruesa,
                   latido: viva && !quieto ? Vigas.suave(0.5 - 0.5 * cos(linea.date.timeIntervalSinceReferenceDate / 2.4 * 2 * .pi)) : 0,
                   armado: armado ?? (entra && !quieto ? 0 : 1), paso: paso)
        }
        .aspectRatio(1, contentMode: .fit)
        .accessibilityHidden(true)
        .onAppear {
            guard entra, !quieto, armado == nil else { return }
            armado = 0
            withAnimation(.armado) { armado = 1 }
        }
        .onChange(of: estados) { viejos, _ in
            antes = viejos
            paso = 0
            withAnimation(.smooth(duration: 0.7)) { paso = 1 }
        }
    }

    private struct Lienzo: View, Animatable {
        let estados: [EstadoFase]
        let antes: [EstadoFase]
        let fondo: Color
        let sobreRojo: Bool
        let gruesa: Bool
        let latido: Double
        var armado: Double
        var paso: Double

        nonisolated var animatableData: AnimatablePair<Double, Double> {
            get { AnimatablePair(armado, paso) }
            set { armado = newValue.first; paso = newValue.second }
        }

        private var lados: Int { switch estados.count { case 0, 1: 6; case 2: 4; default: estados.count } }

        private func color(_ e: EstadoFase) -> Color {
            switch e {
            case .verificada: .crema
            case .enCurso: .verde
            case .atencion: sobreRojo ? .tinta : .rojoClaro
            case .pendiente, .descartada: sobreRojo ? .rojoHondo : .apagado
            }
        }

        var body: some View {
            Canvas { ctx, tamano in
                let n = lados
                let ancho = min(tamano.width, tamano.height)
                // Los polígonos de pocos lados tienen las puntas más lejos del centro.
                let radio = ancho / 2 * cos(.pi / Double(n)) * 0.94
                let centro = CGPoint(x: tamano.width / 2, y: tamano.height / 2)
                let (a, b) = gruesa ? (0.72, 0.5) : (Vigas.arista, Vigas.interior)
                for i in 0..<n {
                    let cual = estados.isEmpty ? 0 : i * estados.count / n
                    let estado = estados.isEmpty ? .pendiente : estados[cual]
                    let previo = cual < antes.count ? antes[cual] : estado
                    let llega = Vigas.llegada(i, de: n, armado: armado)
                    let hacia = -Double.pi / 2 + 2 * .pi / Double(n) * (Double(i) + 0.5)
                    // La viga que cambia de estado se separa un instante y vuelve a encajar.
                    let encaje = previo == estado ? 0 : 0.07 * sin(.pi * min(1, max(0, paso)))
                    let salto = (estado == .enCurso ? 0.06 * latido : 0) + encaje + 0.3 * (1 - llega)
                    let camino = Vigas.camino(Vigas.viga(n, -.pi / 2, i, arista: a, interior: b), centro: centro, radio: radio,
                                              fuera: CGVector(dx: cos(hacia) * salto, dy: sin(hacia) * salto))
                    var capa = ctx
                    capa.opacity = llega
                    capa.fill(camino, with: .color(previo == estado ? color(estado) : color(previo).mix(with: color(estado), by: min(1, max(0, paso)))))
                    capa.stroke(camino, with: .color(fondo), style: StrokeStyle(lineWidth: max(1, ancho * 0.016), lineJoin: .round))
                }
            }
        }
    }
}

/// Indicador de carga: la figura de seis vigas rodando sin fin.
struct Cargador: View {
    var tamano: CGFloat = 64
    var claro = Color.crema
    var oscuro = Color.rojo
    @Environment(\.accessibilityReduceMotion) private var quieto
    @State private var inicio = Date.now

    var body: some View {
        TimelineView(.animation(paused: quieto)) { linea in
            Canvas { ctx, t in
                let centro = CGPoint(x: t.width / 2, y: t.height / 2), radio = t.width / 2 * 0.86
                let b = tamano >= 64 ? Vigas.interior : tamano >= 28 ? 0.54 : 0.44
                let ahora = quieto ? 0.7 : max(0, linea.date.timeIntervalSince(inicio))
                let caminos = (0..<6).map { Vigas.camino(Vigas.rodando(6, $0, tiempo: ahora, interior: b), centro: centro, radio: radio) }
                for (i, c) in caminos.enumerated() { ctx.fill(c, with: .color(i.isMultiple(of: 2) ? claro : oscuro)) }
                ctx.blendMode = .destinationOut
                for c in caminos { ctx.stroke(c, with: .color(.black), style: StrokeStyle(lineWidth: max(0.9, t.width * 0.028), lineJoin: .round)) }
            }
        }
        .frame(width: tamano, height: tamano)
        .accessibilityLabel("Cargando")
    }
}

/// Logo: Q redonda dentro del hexágono imposible. Mismas medidas que `marca/iphone/quimera-q-redonda.svg`.
struct Logo: View, Animatable {
    var tamano: CGFloat = 46
    var fondo = Color.fondo
    /// De 0 a 1: las vigas llegan una por una y al final aparece la Q.
    var armado = 1.0

    nonisolated var animatableData: Double {
        get { armado }
        set { armado = newValue }
    }

    var body: some View {
        Canvas { ctx, t in
            let e = t.width / 440, centro = CGPoint(x: t.width / 2, y: t.height / 2)
            let colores: [Color] = [.crema, .rojoClaro, .rojo]
            for i in 0..<6 {
                let llega = Vigas.llegada(i, de: 6, armado: armado / 0.8), salto = 0.3 * (1 - llega)
                let hacia = Double.pi / 6 + .pi / 3 * (Double(i) + 0.5)
                let c = Vigas.camino(Vigas.viga(6, .pi / 6, i, arista: 156 / 190, interior: 124 / 190), centro: centro, radio: 190 * e,
                                     fuera: CGVector(dx: cos(hacia) * salto, dy: sin(hacia) * salto))
                var capa = ctx
                capa.opacity = llega
                capa.fill(c, with: .color(colores[i % 3]))
                capa.stroke(c, with: .color(fondo), style: StrokeStyle(lineWidth: 5 * e, lineJoin: .round))
            }
            let q = Vigas.suave(min(1, max(0, (armado - 0.55) / 0.45)))
            ctx.opacity = q
            ctx.translateBy(x: centro.x, y: centro.y)
            ctx.rotate(by: .degrees(-40 * (1 - q)))
            ctx.stroke(Path(ellipseIn: CGRect(x: -66 * e, y: -66 * e, width: 132 * e, height: 132 * e)), with: .color(.crema), lineWidth: 32 * e)
            ctx.rotate(by: .degrees(45))
            ctx.fill(Path(CGRect(x: 25 * e, y: -23 * e, width: 92 * e, height: 46 * e)), with: .color(fondo))
            ctx.fill(Path(CGRect(x: 34 * e, y: -14 * e, width: 74 * e, height: 28 * e)), with: .color(.crema))
        }
        .frame(width: tamano, height: tamano)
        .accessibilityHidden(true)
    }
}
