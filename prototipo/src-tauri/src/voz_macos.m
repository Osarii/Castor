#import <AppKit/AppKit.h>
#import <Speech/Speech.h>
#import <AVFoundation/AVFoundation.h>
#include <dlfcn.h>
#include <unistd.h>

// Clases resueltas al pulsar: Speech/AVFoundation no añaden carga al lanzamiento.
static AVMediaType audioType;
static BOOL cargarFrameworks(void) {
    static void *speech, *av;
    if (!speech) speech = dlopen("/System/Library/Frameworks/Speech.framework/Speech", RTLD_LAZY | RTLD_LOCAL);
    if (!av) av = dlopen("/System/Library/Frameworks/AVFoundation.framework/AVFoundation", RTLD_LAZY | RTLD_LOCAL);
    if (!speech || !av) return NO;
    AVMediaType const __unsafe_unretained *type = (AVMediaType const __unsafe_unretained *)dlsym(av, "AVMediaTypeAudio");
    if (!type) return NO;
    audioType = *type;
    for (NSString *name in @[@"SFSpeechRecognizer", @"SFSpeechAudioBufferRecognitionRequest", @"AVAudioEngine", @"AVCaptureDevice"])
        if (!NSClassFromString(name)) return NO;
    return YES;
}

static NSString *errorPermisos(NSDictionary *info) {
    for (NSString *key in @[@"NSMicrophoneUsageDescription", @"NSSpeechRecognitionUsageDescription"]) {
        id value = info[key];
        if (![value isKindOfClass:NSString.class] || ![value stringByTrimmingCharactersInSet:NSCharacterSet.whitespaceAndNewlineCharacterSet].length)
            return [NSString stringWithFormat:@"La app no incluye %@. Reconstruye Quimera antes de usar voz.", key];
    }
    return nil;
}

bool quimera_voz_permisos(void) { return errorPermisos(NSBundle.mainBundle.infoDictionary) == nil; }

static NSString *errorLanzamiento(NSBundle *bundle) {
    // Un plist incrustado no cambia el proceso responsable de TCC en tauri dev.
    if (![bundle.bundleURL.pathExtension isEqualToString:@"app"] ||
        ![bundle.executableURL.URLByDeletingLastPathComponent.lastPathComponent isEqualToString:@"MacOS"] || getppid() != 1)
        return @"Por seguridad, la voz solo funciona desde Quimera.app abierta desde Finder. No está disponible con tauri dev ni al ejecutar el binario desde una terminal. Puedes escribir el mensaje.";
    return errorPermisos(bundle.infoDictionary);
}

// Todo el puente se llama en el hilo principal; ningún objeto de audio existe al arrancar.
@interface QuimeraVoz : NSObject
@property(nonatomic, strong) AVAudioEngine *engine;
@property(nonatomic, strong) SFSpeechRecognizer *recognizer;
@property(nonatomic, strong) SFSpeechAudioBufferRecognitionRequest *request;
@property(nonatomic, strong) SFSpeechRecognitionTask *task;
@property(nonatomic, strong) NSTimer *timer;
@property(nonatomic, copy) NSString *text;
@property(nonatomic, copy) NSString *error;
@property(nonatomic, copy) NSString *state;
@property double identifier;
@property BOOL held;
@property BOOL tapped;
@property BOOL remote;
@property BOOL finishing;
@end

@implementation QuimeraVoz
- (instancetype)init {
    if ((self = [super init])) {
        _text = @""; _error = @""; _state = @"reposo";
        NSNotificationCenter *nc = NSNotificationCenter.defaultCenter;
        for (NSString *name in @[NSApplicationDidResignActiveNotification, NSApplicationDidHideNotification, NSWindowWillCloseNotification, NSWindowDidMiniaturizeNotification, NSWindowDidResignKeyNotification]) {
            [nc addObserver:self selector:@selector(interrupted:) name:name object:nil];
        }
    }
    return self;
}
- (void)stop {
    self.held = NO; self.finishing = NO;
    [self.timer invalidate]; self.timer = nil;
    @try {
    [self.engine stop];
    if (self.tapped) { [self.engine.inputNode removeTapOnBus:0]; self.tapped = NO; }
    [self.request endAudio]; [self.task cancel];
    } @catch (NSException *exception) { self.error = @"El sistema no pudo cerrar el dispositivo de audio correctamente."; }
    self.tapped = NO;
    self.task = nil; self.request = nil; self.engine = nil; self.recognizer = nil;
    self.state = @"reposo";
}
- (void)finish {
    if (self.finishing) return;
    if (!self.task) { [self stop]; return; }
    self.held = NO; self.finishing = YES;
    [self.timer invalidate];
    [self.engine stop];
    if (self.tapped) { [self.engine.inputNode removeTapOnBus:0]; self.tapped = NO; }
    self.engine = nil;
    [self.request endAudio]; [self.task finish];
    self.state = @"transcribiendo";
    self.timer = [NSTimer scheduledTimerWithTimeInterval:3 repeats:NO block:^(NSTimer *timer) { [self stop]; }];
}
- (void)interrupted:(NSNotification *)notification { [self stop]; self.text = @""; }
- (void)fail:(NSString *)message { [self stop]; self.error = message; }
- (void)capture:(double)identifier {
    if (!self.held || self.identifier != identifier) return;
    @try {
    if (!NSApp.active) { [self stop]; return; }
    if (!self.recognizer.available) { [self fail:@"El reconocimiento de voz en español no está disponible."]; return; }
    self.request = [NSClassFromString(@"SFSpeechAudioBufferRecognitionRequest") new];
    self.request.shouldReportPartialResults = YES;
    self.request.requiresOnDeviceRecognition = !self.remote;
    self.engine = [NSClassFromString(@"AVAudioEngine") new];
    AVAudioInputNode *input = self.engine.inputNode;
    AVAudioFormat *format = [input outputFormatForBus:0];
    if (format.sampleRate <= 0 || format.channelCount == 0) { [self fail:@"No hay un micrófono disponible."]; return; }
    SFSpeechAudioBufferRecognitionRequest *request = self.request;
    [input installTapOnBus:0 bufferSize:1024 format:format block:^(AVAudioPCMBuffer *buffer, AVAudioTime *when) {
        [request appendAudioPCMBuffer:buffer];
    }];
    self.tapped = YES;
    __weak QuimeraVoz *weak = self;
    self.task = [self.recognizer recognitionTaskWithRequest:request resultHandler:^(SFSpeechRecognitionResult *result, NSError *error) {
        dispatch_async(dispatch_get_main_queue(), ^{
            QuimeraVoz *s = weak;
            if ((!s.held && !s.finishing) || s.identifier != identifier) return;
            if (result) s.text = result.bestTranscription.formattedString;
            if (error) [s fail:@"No se pudo reconocer la voz. Revisa los permisos, el micrófono y la disponibilidad de español."];
            else if (result.final) [s stop];
        });
    }];
    if (!self.task) { [self fail:@"No se pudo iniciar el reconocimiento de voz."]; return; }
    NSError *error = nil;
    if (![self.engine startAndReturnError:&error]) { [self fail:@"No se pudo iniciar el micrófono."]; return; }
    self.state = @"escuchando";
    } @catch (NSException *exception) { [self fail:@"El sistema no pudo abrir el dispositivo de audio."]; }
}
- (void)authorizeMicrophone:(double)identifier {
    if (!self.held || self.identifier != identifier) return;
    Class device = NSClassFromString(@"AVCaptureDevice");
    AVAuthorizationStatus status = [device authorizationStatusForMediaType:audioType];
    if (status == AVAuthorizationStatusAuthorized) { [self capture:identifier]; return; }
    if (status != AVAuthorizationStatusNotDetermined) { [self fail:@"Permiso de micrófono denegado. Revísalo en Ajustes del Sistema > Privacidad y seguridad."]; return; }
    [device requestAccessForMediaType:audioType completionHandler:^(BOOL granted) {
        dispatch_async(dispatch_get_main_queue(), ^{
            if (!self.held || self.identifier != identifier) return;
            if (granted) [self capture:identifier];
            else [self fail:@"No se concedió permiso de micrófono."];
        });
    }];
}
- (void)begin:(double)identifier accept:(BOOL)accept {
    if (identifier <= self.identifier) return;
    [self stop]; self.identifier = identifier; self.text = @""; self.error = @"";
    // TCC termina el proceso si falta una clave: comprobar ANTES de cualquier API de permisos/audio.
    NSString *permissionError = errorLanzamiento(NSBundle.mainBundle);
    if (permissionError) { [self fail:permissionError]; return; }
    if (!NSApp.active) { [self fail:@"Vuelve a Quimera y mantén pulsado Hablar."]; return; }
    if (!cargarFrameworks()) { [self fail:@"Este macOS no ofrece los frameworks necesarios para voz."]; return; }
    Class recognizer = NSClassFromString(@"SFSpeechRecognizer");
    self.recognizer = [[recognizer alloc] initWithLocale:[NSLocale localeWithLocaleIdentifier:@"es-ES"]];
    if (!self.recognizer) { [self fail:@"Este equipo no dispone de reconocimiento en español."]; return; }
    self.remote = !self.recognizer.supportsOnDeviceRecognition;
    if (self.remote && !accept) { [self stop]; self.state = @"consentimiento"; return; }
    self.held = YES; self.state = @"preparando";
    self.timer = [NSTimer scheduledTimerWithTimeInterval:30 repeats:NO block:^(NSTimer *timer) {
        if (self.identifier == identifier) [self finish];
    }];
    SFSpeechRecognizerAuthorizationStatus status = (SFSpeechRecognizerAuthorizationStatus)[recognizer authorizationStatus];
    if (status == SFSpeechRecognizerAuthorizationStatusAuthorized) { [self authorizeMicrophone:identifier]; return; }
    if (status != SFSpeechRecognizerAuthorizationStatusNotDetermined) { [self fail:@"Permiso de reconocimiento de voz denegado. Revísalo en Ajustes del Sistema > Privacidad y seguridad."]; return; }
    [recognizer requestAuthorization:^(SFSpeechRecognizerAuthorizationStatus result) {
        dispatch_async(dispatch_get_main_queue(), ^{
            if (!self.held || self.identifier != identifier) return;
            if (result == SFSpeechRecognizerAuthorizationStatusAuthorized) [self authorizeMicrophone:identifier];
            else [self fail:@"No se concedió permiso de reconocimiento de voz."];
        });
    }];
}
@end

// La cadena es válida hasta la próxima llamada; Rust la copia antes de devolver el control.
const char *quimera_voz(int operation, double identifier, bool accept) {
    static QuimeraVoz *voice;
    static NSString *json;
    if (!voice) voice = [QuimeraVoz new];
    @try {
        if (operation == 0) [voice begin:identifier accept:accept];
        if (operation == 1 && identifier >= voice.identifier) { [voice finish]; voice.identifier = identifier; }
        if (operation == 3 && identifier >= voice.identifier) {
            [voice stop]; voice.identifier = identifier; voice.text = @""; voice.error = @"";
        }
    } @catch (NSException *exception) { [voice fail:@"El sistema no pudo abrir el dispositivo de audio."]; }
    NSDictionary *snapshot = @{@"estado":voice.state, @"texto":voice.text, @"error":voice.error};
    json = [[NSString alloc] initWithData:[NSJSONSerialization dataWithJSONObject:snapshot options:0 error:nil] encoding:NSUTF8StringEncoding];
    return json.UTF8String;
}
