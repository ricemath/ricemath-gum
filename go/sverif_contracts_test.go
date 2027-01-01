package gum

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// TestSverifItemContracts guards item-local metadata on the audited Go surface.
func TestSverifItemContracts(t *testing.T) {
	for _, name := range []string{"budget", "combine", "coverage", "dual", "jet", "normal", "student_t", "second_order", "sampling", "summary", "monte_carlo", "welch", "scalar", "gum", "errors"} {
		file, err := parser.ParseFile(token.NewFileSet(), name+".go", nil, parser.ParseComments)
		if err != nil {
			t.Fatal(err)
		}
		ast.Inspect(file, func(node ast.Node) bool {
			var doc *ast.CommentGroup
			var label string
			switch n := node.(type) {
			case *ast.FuncDecl:
				if ast.IsExported(n.Name.Name) {
					doc, label = n.Doc, n.Name.Name
				}
			case *ast.TypeSpec:
				if ast.IsExported(n.Name.Name) {
					doc, label = n.Doc, n.Name.Name
				}
			}
			if label == "" {
				return true
			}
			text := doc.Text()
			// Type comments belong to the enclosing declaration in Go's AST.
			if text == "" {
				text = stringMustRead(t, name+".go")
				text = strings.Split(text, "type "+label)[0]
				text = text[strings.LastIndex(text, "\n\n")+2:]
			}
			for _, key := range []string{"Contract:", "Citation:", "Precision:", "Example:"} {
				if !strings.Contains(text, key) {
					t.Errorf("%s.%s lacks %s", name, label, key)
				}
			}
			return true
		})
	}
}

func stringMustRead(t *testing.T, name string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(name))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}
