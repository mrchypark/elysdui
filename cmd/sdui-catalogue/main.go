// Command sdui-catalogue regenerates reviewed catalogue contracts and test data.
package main

import (
	"encoding/json"
	"flag"
	"fmt"
	"github.com/mrchypark/elysdui/internal/sduicatalogue"
	"os"
	"path/filepath"
)

func main() {
	check := flag.Bool("check", false, "fail if committed generated files differ")
	root := flag.String("root", ".", "repository root")
	describe := flag.String("describe", "", "print the readable contract for one qualified name")
	flag.Parse()
	if flag.NArg() != 0 {
		fmt.Fprintln(os.Stderr, "unexpected positional arguments")
		os.Exit(2)
	}
	if *describe != "" && *check {
		fmt.Fprintln(os.Stderr, "-describe and -check cannot be used together")
		os.Exit(2)
	}
	if *describe != "" {
		m, _, err := sduicatalogue.Build()
		if err != nil {
			fail(err)
		}
		for _, c := range m.Contracts {
			if c.Name == *describe {
				data, err := json.MarshalIndent(c, "", "  ")
				if err != nil {
					fail(err)
				}
				if _, err := fmt.Println(string(data)); err != nil {
					fail(err)
				}
				return
			}
		}
		fail(fmt.Errorf("unknown component %q", *describe))
	}
	manifest, fixtures, err := sduicatalogue.Encode()
	if err != nil {
		fail(err)
	}
	for _, file := range []struct {
		name string
		data []byte
	}{{"adapters/gohtmx/catalogue_manifest.json.gz", manifest}, {"adapters/gohtmx/testdata/catalogue_fixtures.json.gz", fixtures}} {
		path := filepath.Join(*root, file.name)
		if *check {
			current, err := os.ReadFile(path)
			if err != nil {
				fail(fmt.Errorf("check %s: %w", file.name, err))
			}
			equal, err := sduicatalogue.EqualGzip(current, file.data)
			if err != nil {
				fail(fmt.Errorf("check %s: %w", file.name, err))
			}
			if !equal {
				fail(fmt.Errorf("%s is stale; run go generate ./adapters/gohtmx", file.name))
			}
		} else {
			if err := writeAtomic(path, file.data); err != nil {
				fail(err)
			}
		}
	}
	verb := "written"
	if *check {
		verb = "verified"
	}
	fmt.Printf("catalogue contracts %s: %d bytes; fixtures: %d bytes\n", verb, len(manifest), len(fixtures))
}

func writeAtomic(path string, data []byte) error {
	dir := filepath.Dir(path)
	if err := os.MkdirAll(dir, 0755); err != nil {
		return err
	}
	tmp, err := os.CreateTemp(dir, ".sdui-catalogue-*")
	if err != nil {
		return err
	}
	tmpName := tmp.Name()
	cleanup := true
	defer func() {
		if cleanup {
			_ = os.Remove(tmpName)
		}
	}()
	if _, err := tmp.Write(data); err != nil {
		_ = tmp.Close()
		return err
	}
	if err := tmp.Chmod(0644); err != nil {
		_ = tmp.Close()
		return err
	}
	if err := tmp.Close(); err != nil {
		return err
	}
	if err := os.Rename(tmpName, path); err != nil {
		return err
	}
	cleanup = false
	return nil
}
func fail(err error) { fmt.Fprintln(os.Stderr, err); os.Exit(1) }
