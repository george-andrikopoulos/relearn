package answer

import (
	"log"
	"net/http"
)

func badRequest(w http.ResponseWriter, what string) { // want badRequest:"writes an error answer"
	log.Print(what)
	http.Error(w, what, 400)
}

func bad(w http.ResponseWriter, r *http.Request) {
	id := r.URL.Query().Get("id")
	if id == "" {
		http.Error(w, "id", 400) // want `the handler goes on at line 18`
	}
	if id == "x" {
		badRequest(w, "x") // want `the handler goes on at line 21`
	}
	remove(id)
	for range 3 {
		if id == "y" {
			http.NotFound(w, r) // want `the handler goes on at line 26`
		}
		remove(id)
	}
}

func remove(string) {}

func good(w http.ResponseWriter, r *http.Request) {
	if r.Method == "PUT" {
		http.Error(w, "method", 405)
		log.Print("refused")
		return
	}
	switch r.URL.Path {
	case "/a":
		badRequest(w, "a")
	default:
		remove("b")
	}
}

func branches(w http.ResponseWriter, r *http.Request) {
	if r.Method == "PUT" {
		http.Error(w, "method", 405)
	} else {
		remove("b")
	}
}
