package main

import (
	"encoding/json"
	"net/http"
)

type HealthHandler struct {
	settings *Settings
}

func NewHealthHandler(settings *Settings) *HealthHandler {
	return &HealthHandler{settings: settings}
}

func (h *HealthHandler) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	response := HealthResponse{
		Service:     h.settings.ServiceName,
		Status:      "ok",
		Version:     h.settings.ApiVersion,
		Environment: h.settings.Environment,
		Mode:        h.settings.Mode,
	}
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(response)
}
