package status

import (
	"encoding/json"
	"io"
	"net/http"
)

func bad(c *http.Client, r *http.Request) (v map[string]int, err error) {
	resp, err := c.Do(r) // want `nothing reads resp.StatusCode`
	if err != nil {
		return nil, err
	}
	defer resp.Body.Close()
	return v, json.NewDecoder(resp.Body).Decode(&v)
}

func good(c *http.Client, r *http.Request) ([]byte, error) {
	resp, err := c.Do(r)
	if err != nil {
		return nil, err
	}
	defer resp.Body.Close()
	if resp.StatusCode != 200 {
		return nil, io.EOF
	}
	return io.ReadAll(resp.Body)
}

func handedOn(c *http.Client, r *http.Request) error {
	resp, err := c.Do(r)
	if err != nil {
		return err
	}
	_, err = io.ReadAll(resp.Body)
	check(resp)
	return err
}

func check(*http.Response) {}
