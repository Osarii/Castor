import CryptoKit
import Foundation

struct ConfigSupabase: Equatable, Sendable {
    let url: URL
    let anonKey: String

    static func leer(de info: [String: Any]) -> ConfigSupabase? {
        guard let rawUrl = (info["QUIMERA_SUPABASE_URL"] as? String)?.trimmingCharacters(in: .whitespacesAndNewlines),
              let rawKey = (info["QUIMERA_SUPABASE_ANON_KEY"] as? String)?.trimmingCharacters(in: .whitespacesAndNewlines),
              !rawUrl.isEmpty, !rawKey.isEmpty,
              let url = URL(string: rawUrl), url.scheme == "https" || url.scheme == "http" else { return nil }
        return ConfigSupabase(url: url, anonKey: rawKey)
    }

    static var actual: ConfigSupabase? {
        leer(de: Bundle.main.infoDictionary ?? [:])
    }
}

struct PKCE: Equatable, Sendable {
    let verifier: String
    let challenge: String

    static func generar() -> PKCE {
        let v = base64url(Data((0..<32).map { _ in UInt8.random(in: 0...255) }))
        let c = base64url(Data(SHA256.hash(data: Data(v.utf8))))
        return PKCE(verifier: v, challenge: c)
    }

    static func base64url(_ data: Data) -> String {
        data.base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")
    }
}

struct EquipoMovil: Decodable, Identifiable, Equatable, Sendable {
    let equipoId: String
    let nombre: String
    let direccion: String
    var id: String { equipoId }
}

enum AccesoGithub {
    static let retorno = "quimera://auth/callback"
    static let mensajeSinMac = "No encontré una Mac con tu cuenta. Abrí Quimera en la Mac, entrá con GitHub y activá Tailscale."

    private static let sesion: URLSession = {
        let c = URLSessionConfiguration.ephemeral
        c.timeoutIntervalForRequest = 12
        c.waitsForConnectivity = false
        c.httpCookieStorage = nil
        c.urlCache = nil
        return URLSession(configuration: c)
    }()

    static func esDireccionSegura(_ direccion: String) -> Bool {
        guard CodigoMac.esPrivada(Substring(direccion)) else { return false }
        return direccion.hasSuffix(":8790")
    }

    static func urlAutorizacion(config: ConfigSupabase, pkce: PKCE) -> URL? {
        var c = URLComponents(url: config.url.appendingPathComponent("/auth/v1/authorize"), resolvingAgainstBaseURL: false)
        c?.queryItems = [
            URLQueryItem(name: "provider", value: "github"),
            URLQueryItem(name: "redirect_to", value: retorno),
            URLQueryItem(name: "code_challenge", value: pkce.challenge),
            URLQueryItem(name: "code_challenge_method", value: "S256"),
        ]
        return c?.url
    }

    static func validarRetorno(_ url: URL) -> String? {
        guard url.scheme == "quimera", url.host == "auth", url.path == "/callback",
              let items = URLComponents(url: url, resolvingAgainstBaseURL: false)?.queryItems else { return nil }
        if items.contains(where: { $0.name == "error" }) { return nil }
        guard let code = items.first(where: { $0.name == "code" })?.value, !code.isEmpty else { return nil }
        return code
    }

    static func intercambiarCodigo(config: ConfigSupabase, codigo: String, verifier: String) async throws -> String {
        var c = URLComponents(url: config.url.appendingPathComponent("/auth/v1/token"), resolvingAgainstBaseURL: false)!
        c.queryItems = [URLQueryItem(name: "grant_type", value: "pkce")]
        var req = URLRequest(url: c.url!)
        req.httpMethod = "POST"
        req.setValue(config.anonKey, forHTTPHeaderField: "apikey")
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        req.httpBody = try JSONSerialization.data(withJSONObject: ["auth_code": codigo, "code_verifier": verifier])
        let (data, resp) = try await sesion.data(for: req)
        let status = (resp as? HTTPURLResponse)?.statusCode ?? 0
        guard (200..<300).contains(status) else {
            throw Falla.mensaje("No se pudo iniciar sesión con GitHub. Intentá de nuevo.")
        }
        struct TokenResp: Decodable { let accessToken: String }
        return try JSONDecoder.quimera.decode(TokenResp.self, from: data).accessToken
    }

    static func listarEquipos(config: ConfigSupabase, accessToken: String) async throws -> [EquipoMovil] {
        var c = URLComponents(url: config.url.appendingPathComponent("/rest/v1/equipos_movil"), resolvingAgainstBaseURL: false)!
        c.queryItems = [
            URLQueryItem(name: "select", value: "equipo_id,nombre,direccion"),
            URLQueryItem(name: "order", value: "actualizado.desc"),
        ]
        var req = URLRequest(url: c.url!)
        req.setValue(config.anonKey, forHTTPHeaderField: "apikey")
        req.setValue("Bearer \(accessToken)", forHTTPHeaderField: "Authorization")
        let (data, resp) = try await sesion.data(for: req)
        let status = (resp as? HTTPURLResponse)?.statusCode ?? 0
        if status == 404 { return [] }
        guard (200..<300).contains(status) else { return [] }
        return (try? JSONDecoder.quimera.decode([EquipoMovil].self, from: data)) ?? []
    }

    static func cerrarSesionLocal(config: ConfigSupabase, accessToken: String) async {
        var c = URLComponents(url: config.url.appendingPathComponent("/auth/v1/logout"), resolvingAgainstBaseURL: false)!
        c.queryItems = [URLQueryItem(name: "scope", value: "local")]
        var req = URLRequest(url: c.url!)
        req.httpMethod = "POST"
        req.setValue(config.anonKey, forHTTPHeaderField: "apikey")
        req.setValue("Bearer \(accessToken)", forHTTPHeaderField: "Authorization")
        _ = try? await sesion.data(for: req)
    }
}
