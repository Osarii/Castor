import Foundation
import Security

/// La vinculación vive en el llavero de este iPhone y no pasa a copias de seguridad ni a iCloud.
enum Llavero {
    private static var base: [String: Any] { [
        kSecClass as String: kSecClassGenericPassword,
        kSecAttrService as String: "quimera.vinculo",
        kSecAttrAccount as String: "mac",
    ] }

    static func leer() -> Conexion? {
        var r: CFTypeRef?
        let q = base.merging([kSecReturnData as String: true, kSecMatchLimit as String: kSecMatchLimitOne]) { $1 }
        guard SecItemCopyMatching(q as CFDictionary, &r) == errSecSuccess, let d = r as? Data else { return nil }
        return try? JSONDecoder().decode(Conexion.self, from: d)
    }

    @discardableResult
    static func guardar(_ c: Conexion?) -> Bool {
        SecItemDelete(base as CFDictionary)
        guard let c else { return true }
        guard let d = try? JSONEncoder().encode(c) else { return false }
        let q = base.merging([kSecValueData as String: d, kSecAttrAccessible as String: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly]) { $1 }
        return SecItemAdd(q as CFDictionary, nil) == errSecSuccess
    }
}
