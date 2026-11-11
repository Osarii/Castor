package modelos

// Los identificadores SQL y las dimensiones sólo salen de esta tabla fija.
type Perfil struct {
	Nombre, Tabla                     string
	Dimension                         int
	PrefijoConsulta, PrefijoDocumento string
}

var perfiles = [...]Perfil{
	{"nomic-embed-text", "casos_vec", 768, "search_query: ", "search_document: "},
	{"bge-m3", "casos_vec_bge_m3", 1024, "", ""},
}

func Obtener(nombre string) (Perfil, bool) {
	for _, p := range perfiles {
		if p.Nombre == nombre {
			return p, true
		}
	}
	return Perfil{}, false
}
func Todos() []Perfil { return append([]Perfil(nil), perfiles[:]...) }
