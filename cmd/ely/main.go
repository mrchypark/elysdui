// Command ely exports templates/assets, inspects gohtmx components/templates,
// diagnoses consumer projects, validates themes, swizzles single templates,
// and validates or describes SDUI screens.
package main

import (
	"flag"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"

	ui "github.com/mrchypark/elysdui/ui/gohtmx"
)

const cliUsage = `usage:
  ely search <query> [--json] [--limit N]
  ely component [--list | <name>] [--json] [--detail brief|compact|full]
  ely template <list | show <name> | scaffold <name> -out <file>> [--json] [-force]
  ely doctor [dir] [--json] [-strict] [-preset ely|green] [-theme-file palette.json]
  ely swizzle <template-name> [-dir ./ui/overrides] [-force] [--json]
  ely theme <check | presets> [-preset ely|green] [-file palette.json] [--json]
  ely export -dir ./ely-ui (destination must not exist)
`

func main() {
	if len(os.Args) > 1 {
		switch os.Args[1] {
		case "sdui", "validate", "schema", "catalog":
			os.Exit(runSDUI(os.Args[1:], os.Stdin, os.Stdout, os.Stderr))
		case "search":
			os.Exit(runSearch(os.Args[2:], os.Stdout, os.Stderr))
		case "component":
			os.Exit(runComponent(os.Args[2:], os.Stdout, os.Stderr))
		case "template":
			os.Exit(runTemplate(os.Args[2:], os.Stdout, os.Stderr))
		case "doctor":
			os.Exit(runDoctor(os.Args[2:], os.Stdout, os.Stderr))
		case "swizzle":
			os.Exit(runSwizzle(os.Args[2:], os.Stdout, os.Stderr))
		case "theme":
			os.Exit(runTheme(os.Args[2:], os.Stdout, os.Stderr))
		case "-h", "--help", "help":
			fmt.Fprint(os.Stdout, cliUsage)
			fmt.Fprint(os.Stdout, sduiUsage)
			os.Exit(0)
		}
	}
	if len(os.Args) < 2 || os.Args[1] != "export" {
		fmt.Fprint(os.Stderr, cliUsage)
		fmt.Fprint(os.Stderr, sduiUsage)
		os.Exit(2)
	}
	flags := flag.NewFlagSet("export", flag.ExitOnError)
	dir := flags.String("dir", "./ely-ui", "new destination directory")
	flags.Parse(os.Args[2:])
	if flags.NArg() != 0 {
		fmt.Fprintln(os.Stderr, "export accepts only -dir")
		os.Exit(2)
	}
	if err := export(*dir); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	fmt.Printf("Exported templates, assets and catalogue to %s\n", *dir)
}

func export(dir string) error {
	dir = filepath.Clean(dir)
	if _, err := os.Stat(dir); err == nil {
		return fmt.Errorf("create export directory: %s already exists", dir)
	} else if !os.IsNotExist(err) {
		return fmt.Errorf("create export directory: %w", err)
	}
	// Stage into a sibling temporary directory so failed exports never leave a partial destination.
	tmpDir, err := os.MkdirTemp(filepath.Dir(dir), ".ely-export-*")
	if err != nil {
		return fmt.Errorf("create export directory: %w", err)
	}
	cleanup := true
	defer func() {
		if cleanup {
			_ = os.RemoveAll(tmpDir)
		}
	}()
	if err := os.Chmod(tmpDir, 0755); err != nil {
		return fmt.Errorf("create export directory: %w", err)
	}
	err = fs.WalkDir(ui.Files, ".", func(name string, entry fs.DirEntry, err error) error {
		if err != nil || name == "." {
			return err
		}
		path := filepath.Join(tmpDir, filepath.FromSlash(name))
		if entry.IsDir() {
			return os.Mkdir(path, 0755)
		}
		data, err := ui.Files.ReadFile(name)
		if err != nil {
			return err
		}
		return os.WriteFile(path, data, 0644)
	})
	if err != nil {
		return fmt.Errorf("export incomplete: %w", err)
	}
	if err := os.Rename(tmpDir, dir); err != nil {
		return fmt.Errorf("finalize export directory: %w", err)
	}
	cleanup = false
	return nil
}
