package gum

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readText(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// fenced returns the bodies of the fenced blocks of one language in text.
func fenced(text, lang string) []string {
	parts := strings.Split(text, "```"+lang+"\n")[1:]
	out := make([]string, 0, len(parts))
	for _, part := range parts {
		out = append(out, strings.SplitN(part, "```", 2)[0])
	}
	return out
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	var code, output []string
	for _, ex := range strings.Split(readText(t, "example_test.go"), "\nfunc ")[1:] {
		if !strings.Contains(ex, "// docs:start") {
			continue
		}
		var part []string
		in, out := false, false
		for _, line := range strings.Split(ex, "\n") {
			trimmed := strings.TrimSpace(line)
			switch {
			case trimmed == "// docs:start":
				in = true
			case trimmed == "// docs:end":
				in = false
			case in:
				part = append(part, strings.TrimPrefix(line, "\t"))
			case trimmed == "// Output:":
				out = true
			case out && strings.HasPrefix(trimmed, "// "):
				output = append(output, strings.TrimPrefix(trimmed, "// "))
			}
		}
		code = append(code, strings.Join(part, "\n")+"\n")
	}
	if len(code) != 2 {
		t.Fatalf("want 2 marked examples, got %d", len(code))
	}
	blocks := strings.Join(fenced(doc, "go"), "\n")
	for _, c := range code {
		if !strings.Contains(blocks, c) {
			t.Errorf("docs/go.md has no go block with this code:\n%s", c)
		}
	}
	_, after, ok := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n")
	if !ok {
		t.Fatal("docs/go.md has no marker line for the expected output")
	}
	text := strings.Split(strings.TrimSuffix(fenced(after, "text")[0], "\n"), "\n")
	if len(text) != len(output) {
		t.Fatalf("docs/go.md has %d output lines, the examples print %d", len(text), len(output))
	}
	for i := range output {
		if text[i] != output[i] {
			t.Errorf("output line %d: docs/go.md has %q, the example has %q", i+1, text[i], output[i])
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	count := 0
	for _, module := range []string{"budget", "combine", "coverage", "dual", "jet", "monte_carlo", "normal", "sampling", "second_order", "student_t", "summary", "welch"} {
		src := strings.SplitN(string(repoFile(t, "src/"+module+".rs")), "#[cfg(test)]", 2)[0]
		for _, m := range pattern.FindAllStringSubmatch(src, -1) {
			count++
			var name string
			for _, word := range strings.Split(m[1], "_") {
				name += strings.ToUpper(word[:1]) + word[1:]
			}
			if m[1] == "mc_summary" || m[1] == "gum_validation" {
				name = "New" + name
			}
			if !strings.Contains(doc, "`"+name+"`") || !strings.Contains(doc, "`"+m[1]+"`") {
				t.Errorf("docs/go.md does not name %s and %s", m[1], name)
			}
		}
	}
	if count != 43 {
		t.Errorf("want 43 functions, got %d", count)
	}
}
