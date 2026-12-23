package retry

import (
	"io"
	"net/http"
	"strings"
)

func sameRequest(c *http.Client, req *http.Request) {
	for range 2 {
		c.Do(req) // want `uses up its body`
	}
}

func sameBody(c *http.Client, url string, body io.Reader) {
	for range 2 {
		req, _ := http.NewRequest("POST", url, body) // want `reads it to its end`
		c.Do(req)
	}
}

func fresh(c *http.Client, url, body string) {
	for range 2 {
		req, _ := http.NewRequest("POST", url, strings.NewReader(body))
		c.Do(req)
	}
}

func getBody(c *http.Client, req *http.Request) {
	for range 2 {
		req.Body, _ = req.GetBody()
		c.Do(req)
	}
}

func noBody(c *http.Client, url string) {
	req, _ := http.NewRequest("GET", url, nil)
	for range 2 {
		c.Do(req)
	}
}

func many(c *http.Client, reqs []*http.Request) {
	for _, r := range reqs {
		c.Do(r)
	}
}
