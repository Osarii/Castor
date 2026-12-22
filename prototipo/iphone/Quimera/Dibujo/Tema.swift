import SwiftUI

extension Color {
    init(hex: UInt32) {
        self.init(.sRGB, red: Double(hex >> 16 & 255) / 255, green: Double(hex >> 8 & 255) / 255, blue: Double(hex & 255) / 255)
    }
    static let fondo = Color(hex: 0x12161f)
    static let panel = Color(hex: 0x1e2534)
    static let apagado = Color(hex: 0x343e54)
    static let barra = Color(hex: 0x293246)
    static let rojo = Color(hex: 0x992f3d)
    static let rojoClaro = Color(hex: 0xc04a57)
    static let rojoHondo = Color(hex: 0x7a2430)
    static let rojoTexto = Color(hex: 0xeb8f9b)
    static let crema = Color(hex: 0xf1ebec)
    static let verde = Color(hex: 0xa8b64f)
    static let tinta = Color(hex: 0x171c26)
    static let texto = Color(hex: 0xe5e1e6)
    static let texto2 = Color(hex: 0xb9b6c4)
    static let texto3 = Color(hex: 0xa3a6b7)
    static let sobreRojo = Color(hex: 0xf7dfe2)
}

/// Un solo ritmo para toda la app, con muelles que se pueden interrumpir a mitad de camino.
extension Animation {
    static let cambio = Animation.smooth(duration: 0.38)
    static let seleccion = Animation.snappy(duration: 0.32, extraBounce: 0.06)
    static let armado = Animation.smooth(duration: 1.0)
}

/// Entrada y salida breves de textos y tarjetas. Con «Reducir movimiento» queda solo el fundido.
struct Asomar: Transition {
    var desde: CGFloat = 14
    @Environment(\.accessibilityReduceMotion) private var quieto
    func body(content: Content, phase: TransitionPhase) -> some View {
        content.opacity(phase.isIdentity ? 1 : 0).offset(y: phase.isIdentity || quieto ? 0 : phase == .willAppear ? desde : -desde / 2)
    }
}

/// Para tarjetas y filas: ceden un poco bajo el dedo.
struct Tocable: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .scaleEffect(configuration.isPressed ? 0.975 : 1)
            .opacity(configuration.isPressed ? 0.85 : 1)
            .animation(.snappy(duration: 0.2), value: configuration.isPressed)
    }
}

struct BotonLleno: ButtonStyle {
    var fondo = Color.crema
    var tinta = Color.tinta
    @Environment(\.isEnabled) private var activo
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(.headline)
            .foregroundStyle(tinta)
            .frame(maxWidth: .infinity, minHeight: 58)
            .background(fondo, in: .capsule)
            .opacity(activo ? 1 : 0.5)
            .scaleEffect(configuration.isPressed ? 0.97 : 1)
            .animation(.snappy(duration: 0.18), value: configuration.isPressed)
    }
}
