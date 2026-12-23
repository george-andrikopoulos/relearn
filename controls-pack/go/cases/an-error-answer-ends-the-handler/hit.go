package cases

import (
	"fmt"
	"net/http"
)

func badRequest(w http.ResponseWriter, what string) {
	http.Error(w, what, http.StatusBadRequest) // hit: forbidigo
}

func HitRemove(remove func(string)) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		id := r.URL.Query().Get("id")
		if id == "" {
			badRequest(w, "id is required") // hit: answerreturn
		}
		remove(id)
		fmt.Fprintln(w, "deleted")
	}
}

func HitStatus(w http.ResponseWriter, _ *http.Request) {
	w.WriteHeader(http.StatusForbidden) // hit: forbidigo
	fmt.Fprintln(w, "secret")
}
