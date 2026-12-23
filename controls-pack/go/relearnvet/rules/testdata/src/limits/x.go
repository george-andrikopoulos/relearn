package limits

import (
	"net/http"
	"time"
)

var global = http.Client{} // want `http.Client has no Timeout`

type holder struct{ c *http.Client }

func bad() {
	_ = &http.Client{Transport: http.DefaultTransport} // want `http.Client has no Timeout`
	_ = new(http.Server)                               // want `http.Server has no ReadHeaderTimeout`
	var s http.Server                                  // want `http.Server has no ReadHeaderTimeout`
	_ = s.ListenAndServe()
}

func good() {
	_ = &http.Client{Timeout: time.Second}
	_ = http.Server{ReadHeaderTimeout: time.Second}
	var c *http.Client
	_ = c
	_ = holder{}
}

func later() *http.Client {
	c := &http.Client{}
	c.Timeout = time.Second
	return c
}
