// Autocomprobación nativa sin micrófono. Compilar dos veces: con y sin -sectcreate __TEXT __info_plist.
#import "../src/voz_macos.m"
#include <assert.h>
int main(int argc, char **argv) {
    @autoreleasepool {
        assert(errorPermisos(@{}) != nil);
        assert(errorPermisos(@{@"NSMicrophoneUsageDescription": @"  ", @"NSSpeechRecognitionUsageDescription": @"Voz"}) != nil);
        assert(errorPermisos(@{@"NSMicrophoneUsageDescription": @1, @"NSSpeechRecognitionUsageDescription": @"Voz"}) != nil);
        assert(errorPermisos(@{@"NSMicrophoneUsageDescription": @"Micrófono"}) != nil);
        if (argc > 1) {
            assert(quimera_voz_permisos());
        } else {
            assert(!quimera_voz_permisos());
        }
        assert(errorLanzamiento(NSBundle.mainBundle) != nil);
        NSString *json = [NSString stringWithUTF8String:quimera_voz(0, 1, false)];
        assert([json containsString:@"Finder"]);
        quimera_voz(1, 10, false);
        NSString *stale = [NSString stringWithUTF8String:quimera_voz(0, 9, false)];
        assert([stale containsString:@"reposo"]);
        assert(cargarFrameworks());
        puts("Permisos y cancelación nativos: OK (sin captura).");
    }
}
