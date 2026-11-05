package search

import (
	"strings"
	"unicode"
)

// Lista fija ES/EN: artículos, preposiciones, pronombres y auxiliares; incluye negaciones.
// Se aplica sólo al léxico; el embedder y el reranker conservan la consulta original.
var palabrasVacias = func() map[string]bool {
	words := `a al ante aunque bajo como con contra cual cuando de del desde donde el ella ellas ellos en entre era eran eres es esa esas ese eso esos esta estaba estar estas este esto estos estoy fue fueron ha haber han hasta hay la las le les lo los me mi mis muy ni no nos nosotros nuestra nuestro o otra otro para pero por porque que quien se ser si sí sin sobre su sus te tiene tienen toda todas todo todos tu tus un una unas uno unos usted ya y yo
 a an and are as at be been being but by can could did do does for from had has have he her him his how i if in into is it its may might more most my no nor not of on only or our out over she should so some than that the their them then there these they this those to under up us was we were what when where which who why will with would you your`
	out := map[string]bool{}
	for _, w := range strings.Fields(words) {
		out[w] = true
	}
	return out
}()

func sinStopWords(text string) string {
	words := strings.FieldsFunc(text, func(r rune) bool { return !unicode.IsLetter(r) && !unicode.IsDigit(r) })
	useful := []string{}
	for _, w := range words {
		if !palabrasVacias[strings.ToLower(w)] {
			useful = append(useful, w)
		}
	}
	if len(useful) == 0 {
		return text
	}
	return strings.Join(useful, " ")
}
