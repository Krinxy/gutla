package main

import (
	"fmt"
	"log"
)

func main() {
	settings := NewSettings()
	application := NewApplication(settings)
	fmt.Printf("gutla-api-go listening on %s:%d\n", settings.Host, settings.Port)
	log.Fatal(application.Run())
}
