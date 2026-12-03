// Command sdui-playground-static exports the serverless SDUI editor.
package main

import (
	"flag"
	"github.com/mrchypark/elysdui/internal/playground"
	"log"
)

func main() {
	dir := flag.String("dir", "dist/playground", "output directory")
	flag.Parse()
	if flag.NArg() > 0 || *dir == "" {
		log.Fatal("usage: sdui-playground-static [-dir DIR]")
	}
	if err := playground.ExportStatic(*dir); err != nil {
		log.Fatal(err)
	}
}
