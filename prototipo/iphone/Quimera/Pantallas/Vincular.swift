import SwiftUI
#if os(iOS)
import AuthenticationServices

private enum ResultadoWebGithub: Sendable {
    case retorno(URL)
    case cancelado
    case fallo
}

@MainActor
private final class SesionWebGithub: NSObject, ASWebAuthenticationPresentationContextProviding {
    private var sesion: ASWebAuthenticationSession?
    private var continuacion: CheckedContinuation<ResultadoWebGithub, Never>?
    private var cancelado = false

    func presentationAnchor(for session: ASWebAuthenticationSession) -> ASPresentationAnchor {
        UIApplication.shared.connectedScenes
            .compactMap { $0 as? UIWindowScene }
            .flatMap(\.windows)
            .first(where: \.isKeyWindow) ?? ASPresentationAnchor()
    }

    func iniciar(url: URL, esquema: String) async -> ResultadoWebGithub {
        await withTaskCancellationHandler {
            await withCheckedContinuation { cont in
                if cancelado || Task.isCancelled {
                    cont.resume(returning: .cancelado)
                    return
                }
                continuacion = cont
                let s = ASWebAuthenticationSession(url: url, callbackURLScheme: esquema) { [weak self] retorno, error in
                    let resultado: ResultadoWebGithub
                    if let retorno {
                        resultado = .retorno(retorno)
                    } else if let err = error as? ASWebAuthenticationSessionError, err.code == .canceledLogin {
                        resultado = .cancelado
                    } else {
                        resultado = .fallo
                    }
                    Task { @MainActor in self?.terminar(resultado) }
                }
                s.presentationContextProvider = self
                s.prefersEphemeralWebBrowserSession = true
                sesion = s
                if !s.start() {
                    terminar(.fallo)
                }
            }
        } onCancel: {
            Task { @MainActor in self.cancelar() }
        }
    }

    func cancelar() {
        cancelado = true
        sesion?.cancel()
        terminar(.cancelado)
    }

    private func terminar(_ resultado: ResultadoWebGithub) {
        sesion = nil
        guard let cont = continuacion else { return }
        continuacion = nil
        cont.resume(returning: resultado)
    }
}
#endif

struct PantallaVincular: View {
    @Environment(Almacen.self) private var almacen
    @State private var escaneando = false
    @State private var armado = 0.0
    @Environment(\.accessibilityReduceMotion) private var quieto
    @State private var tarea: Task<Void, Never>?
    @State private var equiposGithub: [EquipoMovil] = []
    @State private var tokenGithub: String?
    @State private var enviandoGithub = false
    private let configSupabase = ConfigSupabase.actual

    var body: some View {
        ZStack {
            // El logo se sale de la pantalla a propósito; como capa superpuesta no ensancha el contenido.
            Color.fondo.overlay(alignment: .topTrailing) { Logo(tamano: 480, armado: quieto ? 1 : armado).offset(x: 130, y: 44) }.clipped().ignoresSafeArea()
            Group {
                switch almacen.vinculacion {
                case .ninguna:
                    if !equiposGithub.isEmpty {
                        bloque {
                        Text("Elegí tu Mac").font(.system(size: 40, weight: .bold)).tracking(-1.0).foregroundStyle(Color.texto)
                        Text("Encontré varias Macs con tu cuenta.").font(.title3).foregroundStyle(Color.texto2)
                        ForEach(equiposGithub) { eq in
                            Button(eq.nombre) { conectarEquipo(eq) }.buttonStyle(BotonLleno(fondo: .panel, tinta: .texto))
                        }
                        Button("Cancelar") { limpiarGithub() }.buttonStyle(BotonLleno(fondo: .panel, tinta: .texto2)).padding(.top, 6)
                        }
                    } else if enviandoGithub {
                        bloque {
                        Cargador(tamano: 96)
                        Text("Conectando con la Mac").font(.title2.bold()).foregroundStyle(Color.texto)
                        Button("Cancelar") { tarea?.cancel(); limpiarGithub() }.buttonStyle(BotonLleno(fondo: .panel, tinta: .texto)).padding(.top, 14)
                        }
                    } else {
                        bloque {
                        Text("Tus proyectos, en el bolsillo").font(.system(size: 48, weight: .bold)).tracking(-1.4).foregroundStyle(Color.texto)
                        Text("En la Mac abrí Quimera, entrá a Teléfono y elegí Vincular iPhone. Después escaneá el código.").font(.title3).foregroundStyle(Color.texto2)
                        if configSupabase != nil {
                            Button("Continuar con GitHub") { iniciarGithub() }.buttonStyle(BotonLleno()).padding(.top, 14)
                            Button("Escanear código") { escaneando = true }.buttonStyle(BotonLleno(fondo: .panel, tinta: .texto))
                        } else {
                            Button("Escanear código") { escaneando = true }.buttonStyle(BotonLleno()).padding(.top, 14)
                        }
                        }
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

    private func limpiarGithub() {
        let token = tokenGithub
        let config = configSupabase
        tokenGithub = nil
        equiposGithub = []
        enviandoGithub = false
        if let token, let config {
            Task { await AccesoGithub.cerrarSesionLocal(config: config, accessToken: token) }
        }
    }

    private func iniciarGithub() {
        guard let config = configSupabase else { return }
        #if os(iOS)
        tarea?.cancel()
        let pkce = PKCE.generar()
        guard let url = AccesoGithub.urlAutorizacion(config: config, pkce: pkce) else { return }
        enviandoGithub = true
        tarea = Task {
            let web = SesionWebGithub()
            let resultado = await web.iniciar(url: url, esquema: "quimera")
            guard !Task.isCancelled else {
                enviandoGithub = false
                return
            }
            guard case let .retorno(retorno) = resultado else {
                enviandoGithub = false
                if case .fallo = resultado {
                    almacen.mensaje = "No se pudo iniciar sesión con GitHub. Intentá de nuevo."
                }
                return
            }
            guard let code = AccesoGithub.validarRetorno(retorno) else {
                enviandoGithub = false
                almacen.mensaje = "No se pudo iniciar sesión con GitHub. Intentá de nuevo."
                return
            }
            var accessToken: String?
            do {
                let token = try await AccesoGithub.intercambiarCodigo(config: config, codigo: code, verifier: pkce.verifier)
                accessToken = token
                if Task.isCancelled {
                    await AccesoGithub.cerrarSesionLocal(config: config, accessToken: token)
                    enviandoGithub = false
                    return
                }
                let equipos = try await AccesoGithub.listarEquipos(config: config, accessToken: token)
                if Task.isCancelled {
                    await AccesoGithub.cerrarSesionLocal(config: config, accessToken: token)
                    enviandoGithub = false
                    return
                }
                if equipos.isEmpty {
                    await AccesoGithub.cerrarSesionLocal(config: config, accessToken: token)
                    enviandoGithub = false
                    almacen.mensaje = AccesoGithub.mensajeSinMac
                } else if equipos.count == 1 {
                    tokenGithub = token
                    conectarEquipo(equipos[0])
                } else {
                    tokenGithub = token
                    equiposGithub = equipos
                    enviandoGithub = false
                }
            } catch {
                if let token = accessToken {
                    await AccesoGithub.cerrarSesionLocal(config: config, accessToken: token)
                }
                enviandoGithub = false
                if !Task.isCancelled {
                    almacen.mensaje = (error as? Falla)?.texto ?? "No se pudo iniciar sesión con GitHub. Intentá de nuevo."
                }
            }
        }
        #endif
    }

    private func conectarEquipo(_ equipo: EquipoMovil) {
        guard let accessToken = tokenGithub, let config = configSupabase else { limpiarGithub(); return }
        enviandoGithub = true
        equiposGithub = []
        tarea?.cancel()
        tarea = Task {
            do {
                try await almacen.vincularCuenta(direccion: equipo.direccion, tokenSupabase: accessToken, nombre: nombreDelAparato)
                await AccesoGithub.cerrarSesionLocal(config: config, accessToken: accessToken)
                tokenGithub = nil
                enviandoGithub = false
                almacen.mensaje = nil
            } catch {
                await AccesoGithub.cerrarSesionLocal(config: config, accessToken: accessToken)
                tokenGithub = nil
                enviandoGithub = false
                if !Task.isCancelled {
                    almacen.mensaje = (error as? Falla)?.texto ?? "Encontré tu Mac, pero no llego a ella. Activá Tailscale en los dos."
                }
            }
        }
    }

    private var nombreDelAparato: String {
        #if os(iOS)
        UIDevice.current.name
        #else
        "iPhone"
        #endif
    }
}
