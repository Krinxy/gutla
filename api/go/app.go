package main

import (
	"net/http"
	"strconv"
)

type Application struct {
	settings *Settings
	mux      *http.ServeMux
}

func NewApplication(settings *Settings) *Application {
	mux := http.NewServeMux()
	mux.Handle(settings.ApiPrefix+"/v1/health", NewHealthHandler(settings))
	return &Application{settings: settings, mux: mux}
}

func (a *Application) Run() error {
	address := a.settings.Host + ":" + strconv.Itoa(a.settings.Port)
	return http.ListenAndServe(address, a.mux)
}
