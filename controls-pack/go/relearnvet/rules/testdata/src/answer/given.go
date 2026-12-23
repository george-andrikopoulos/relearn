package answer

import (
	"errors"
	"net/http"
)

type api interface {
	respondError(w http.ResponseWriter, code int, err error)
	RenderError(w http.ResponseWriter, code int)
	write(w http.ResponseWriter, v any)
}

// After vault 512398206, prometheus c20c88e0d and caddy c35ba558.
func given(a api, w http.ResponseWriter, sealed bool, onError func(http.ResponseWriter, *http.Request, error)) {
	if sealed {
		a.respondError(w, 400, errors.New("sealed")) // want "the handler goes on"
	}
	if sealed {
		a.RenderError(w, 400) // want "the handler goes on"
	}
	if sealed {
		onError(w, nil, errors.New("sealed")) // want "the handler goes on"
	}
	if sealed {
		a.respondError(w, 400, errors.New("sealed"))
		return
	}
	a.write(w, 1)
	a.write(w, 2)
}
