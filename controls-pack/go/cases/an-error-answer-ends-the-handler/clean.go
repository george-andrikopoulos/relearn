package cases

import (
	"net/http"

	"example.com/controls/held"
)

func Remove(remove func(string)) held.Handler {
	return func(r *http.Request) (held.Answer, error) {
		id := r.URL.Query().Get("id")
		if id == "" {
			return held.Answer{}, held.Refuse(http.StatusBadRequest, "id is required", nil)
		}
		remove(id)
		return held.Text(http.StatusOK, "deleted"), nil
	}
}
