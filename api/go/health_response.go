package main

type HealthResponse struct {
	Service     string `json:"service"`
	Status      string `json:"status"`
	Version     string `json:"version"`
	Environment string `json:"environment"`
	Mode        string `json:"mode"`
}
