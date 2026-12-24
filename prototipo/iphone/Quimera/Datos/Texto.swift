import Foundation

/// Límites de lo que se escribe en el teléfono. La Mac los vuelve a comprobar.
enum Texto {
    static let maximoRespuesta = 900
    static let maximoPregunta = 1000

    static func limpio(_ s: String) -> String { s.trimmingCharacters(in: .whitespacesAndNewlines) }

    /// La Mac cuenta puntos de código, no letras visibles: un emoji puede valer varios.
    static func largo(_ s: String) -> Int { limpio(s).unicodeScalars.count }

    static func sirve(_ s: String, maximo: Int) -> Bool { (1...maximo).contains(largo(s)) }
}
