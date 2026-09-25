package main

import (
	"os"
	"path/filepath"

	"gopkg.in/yaml.v3"
)

type departmentConfig struct {
	ServiceName string `yaml:"service_name"`
	ApiPrefix   string `yaml:"api_prefix"`
	ApiVersion  string `yaml:"api_version"`
	Host        string `yaml:"host"`
	Port        int    `yaml:"port"`
}

type rootConfig struct {
	Environment string `yaml:"environment"`
	Mode        string `yaml:"mode"`
}

type Settings struct {
	RepoRoot    string
	ServiceName string
	ApiPrefix   string
	ApiVersion  string
	Host        string
	Port        int
	Environment string
	Mode        string
}

func NewSettings() *Settings {
	repoRoot := resolveRepoRoot()

	department := departmentConfig{ServiceName: "gutla-api-go", ApiPrefix: "/go/api", ApiVersion: "v1", Host: "0.0.0.0", Port: 8093}
	readYaml(filepath.Join(repoRoot, "api/go/config/config.yaml"), &department)

	root := rootConfig{Environment: "dev", Mode: "mock"}
	readYaml(filepath.Join(repoRoot, "config/config.yaml"), &root)

	return &Settings{
		RepoRoot:    repoRoot,
		ServiceName: department.ServiceName,
		ApiPrefix:   department.ApiPrefix,
		ApiVersion:  department.ApiVersion,
		Host:        department.Host,
		Port:        department.Port,
		Environment: root.Environment,
		Mode:        root.Mode,
	}
}

func resolveRepoRoot() string {
	if appRoot := os.Getenv("GUTLA_APP_ROOT"); appRoot != "" {
		return appRoot
	}
	workingDir, err := os.Getwd()
	if err != nil {
		return "."
	}
	return filepath.Join(workingDir, "..", "..")
}

func readYaml(path string, target interface{}) {
	contents, err := os.ReadFile(path)
	if err != nil {
		return
	}
	_ = yaml.Unmarshal(contents, target)
}
