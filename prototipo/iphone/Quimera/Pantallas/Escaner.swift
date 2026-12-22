#if os(iOS)
import AVFoundation
import SwiftUI

struct Escaner: View {
    let alLeer: (CodigoMac) -> Void
    @Environment(\.dismiss) private var cerrar
    @Environment(\.openURL) private var abrir
    @State private var permiso = AVCaptureDevice.authorizationStatus(for: .video)
    @State private var ajeno = false

    var body: some View {
        ZStack {
            Color.fondo.ignoresSafeArea()
            if permiso == .authorized {
                Camara { texto in
                    if let c = CodigoMac(texto) { alLeer(c); return true }
                    ajeno = true
                    return false
                }
                .ignoresSafeArea()
                RoundedRectangle(cornerRadius: 36).stroke(Color.crema, lineWidth: 4).frame(width: 260, height: 260)
            }
            VStack(spacing: 14) {
                Spacer()
                if permiso == .denied || permiso == .restricted {
                    Text("Quimera necesita la cámara para leer el código").font(.title2.bold()).foregroundStyle(Color.texto)
                    Button("Abrir Ajustes") { if let u = URL(string: UIApplication.openSettingsURLString) { abrir(u) } }.buttonStyle(BotonLleno())
                } else {
                    Text(ajeno ? "Ese código no es de Quimera" : "Apuntá al código de la Mac").font(.title3.bold()).foregroundStyle(Color.crema)
                        .padding(.horizontal, 18).padding(.vertical, 10).background(Color.fondo.opacity(0.85), in: .capsule)
                }
                Button("Cancelar") { cerrar() }.buttonStyle(BotonLleno(fondo: .panel, tinta: .texto))
            }
            .multilineTextAlignment(.center)
            .padding(28)
        }
        .task {
            if permiso == .notDetermined {
                _ = await AVCaptureDevice.requestAccess(for: .video)
                permiso = AVCaptureDevice.authorizationStatus(for: .video)
            }
        }
    }
}

private struct Camara: UIViewRepresentable {
    /// Devuelve `true` si el código sirve y hay que dejar de leer.
    let alLeer: (String) -> Bool

    func makeCoordinator() -> Lector { Lector(alLeer) }
    func makeUIView(context: Context) -> Vista {
        let v = Vista()
        v.capa.session = context.coordinator.sesion
        v.capa.videoGravity = .resizeAspectFill
        context.coordinator.iniciar()
        return v
    }
    func updateUIView(_ v: Vista, context: Context) {}
    static func dismantleUIView(_ v: Vista, coordinator: Lector) { coordinator.detener() }

    final class Vista: UIView {
        override class var layerClass: AnyClass { AVCaptureVideoPreviewLayer.self }
        var capa: AVCaptureVideoPreviewLayer { layer as! AVCaptureVideoPreviewLayer }
    }

    final class Lector: NSObject, AVCaptureMetadataOutputObjectsDelegate, @unchecked Sendable {
        let sesion = AVCaptureSession()
        private let cola = DispatchQueue(label: "quimera.camara")
        private let alLeer: (String) -> Bool
        private var terminado = false
        init(_ alLeer: @escaping (String) -> Bool) { self.alLeer = alLeer }

        func iniciar() {
            cola.async { [self] in
                guard let camara = AVCaptureDevice.default(for: .video), let entrada = try? AVCaptureDeviceInput(device: camara), sesion.canAddInput(entrada) else { return }
                sesion.beginConfiguration()
                sesion.addInput(entrada)
                let salida = AVCaptureMetadataOutput()
                if sesion.canAddOutput(salida) {
                    sesion.addOutput(salida)
                    salida.setMetadataObjectsDelegate(self, queue: .main)
                    if salida.availableMetadataObjectTypes.contains(.qr) { salida.metadataObjectTypes = [.qr] }
                }
                sesion.commitConfiguration()
                sesion.startRunning()
            }
        }
        func detener() { cola.async { [self] in sesion.stopRunning() } }

        func metadataOutput(_ output: AVCaptureMetadataOutput, didOutput objetos: [AVMetadataObject], from connection: AVCaptureConnection) {
            guard !terminado, let texto = (objetos.first as? AVMetadataMachineReadableCodeObject)?.stringValue else { return }
            terminado = alLeer(texto)
        }
    }
}
#endif
