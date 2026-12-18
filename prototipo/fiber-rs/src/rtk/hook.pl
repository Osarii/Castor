use strict;
use warnings;
use JSON::PP qw(decode_json encode_json);
use IPC::Open2;

my ($binario, $binario_citado) = @ARGV;
local $/;
my $entrada = <STDIN>;
my $evento = eval { decode_json($entrada) };
exit 0 unless ref($evento) eq 'HASH' && ref($evento->{tool_input}) eq 'HASH';
my $comando = $evento->{tool_input}{command};
exit 0 unless defined($comando) && !ref($comando) && length($comando) <= 8192;

# Solo comandos simples de pruebas, compilación y git sin efectos remotos.
# Las expresiones de shell, opciones con expansión y comandos compuestos pasan intactos.
exit 0 unless $comando =~ m{
    \A[ \t]*
    (?:
        git[ \t]+(?:status|diff|log|show|branch|rev-parse)
        |(?:bun|npm|pnpm|yarn)[ \t]+(?:test|build|run[ \t]+(?:test|build))
        |cargo[ \t]+(?:test|build|check|clippy)
        |go[ \t]+(?:test|build)
        |make[ \t]+(?:test|build)
        |cmake[ \t]+--build
        |(?:pytest|vitest|jest|tsc|rustc|gcc|clang)
    )
    (?:[ \t]+[-\w./:=,@%+]+)*[ \t]*\z
}ax;

# Mantener las decisiones y el formato de RTK. Anclar la reescritura al
# binario distribuido incluso si el shell de Codex cambia el PATH.
my ($respuesta, $solicitud);
my $pid = eval { open2($respuesta, $solicitud, $binario, 'hook', 'codex') };
exit 0 unless $pid;
local $SIG{PIPE} = 'IGNORE';
print {$solicitud} $entrada;
close $solicitud;
my $salida = <$respuesta>;
close $respuesta;
waitpid($pid, 0);
exit 0 if $? != 0 || !defined($salida);
my $resultado = eval { decode_json($salida) };
exit 0 unless ref($resultado) eq 'HASH';
my $detalle = $resultado->{hookSpecificOutput};
exit 0 unless ref($detalle) eq 'HASH';
my $actualizado = $detalle->{updatedInput};
exit 0 unless ref($actualizado) eq 'HASH' && defined($actualizado->{command});
exit 0 unless $actualizado->{command} =~ s/\Artk /$binario_citado /;
print encode_json($resultado);
