package gum

import (
	"fmt"
	"os"
	"os/exec"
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

// firstExample returns the first marked code part and the Output lines of
// the first marked example of example_test.go.
func firstExample(t *testing.T) (code string, outputLines []string) {
	t.Helper()
	for _, e := range strings.Split(readText(t, "example_test.go"), "\nfunc ")[1:] {
		if !strings.Contains(e, "// docs:start") {
			continue
		}
		var part, output []string
		in, out := false, false
		for _, line := range strings.Split(e, "\n") {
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
		return strings.Join(part, "\n"), output
	}
	t.Fatal("example_test.go has no marked example")
	return "", nil
}

func TestReadmeSectionsInOrder(t *testing.T) {
	readme := readText(t, "README.md")
	last := -1
	for _, h := range []string{"# gum, for Go\n", "## Install\n", "## Quick start\n", "## Functions\n", "## Errors\n", "## Number types\n", "## Accuracy\n", "## Release notes\n", "## Help\n", "## Technical notes\n"} {
		i := strings.Index(readme, h)
		if i < 0 || i <= last {
			t.Fatalf("README.md: section %q is missing or out of order", strings.TrimSpace(h))
		}
		last = i
	}
	if !strings.Contains(readme, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/gum.svg)](https://pkg.go.dev/ricemath.com/gum)") {
		t.Error("README.md has no Go Reference badge")
	}
}

func TestReadmeHoldsTheExample(t *testing.T) {
	code, output := firstExample(t)
	readme := readText(t, "README.md")
	blocks := fenced(readme, "go")
	if len(blocks) == 0 {
		t.Fatal("README.md: no go block")
	}
	source := strings.Split(strings.TrimSuffix(blocks[0], "\n"), "\n")
	body := make([]string, 0, len(source))
	skipping := false
	for _, line := range source {
		switch {
		case strings.HasPrefix(line, "package "), strings.HasPrefix(line, "func main()"):
			continue
		case line == "import (":
			skipping = true
			continue
		case skipping:
			skipping = line != ")"
			continue
		}
		body = append(body, strings.TrimPrefix(line, "\t"))
	}
	got := strings.TrimSuffix(strings.Trim(strings.Join(body, "\n"), "\n"), "\n}")
	if !strings.Contains(got, code) {
		t.Errorf("README.md go block does not hold the first example:\n%s", code)
	}
	text := fenced(readme, "text")
	if len(text) == 0 {
		t.Fatal("README.md: no text block")
	}
	lines := strings.Split(strings.TrimSuffix(text[0], "\n"), "\n")
	if len(lines) != len(output) {
		t.Fatalf("README.md has %d output lines, the example has %d", len(lines), len(output))
	}
	for i := range output {
		if lines[i] != output[i] {
			t.Errorf("README.md output line %d: has %q, the example has %q", i+1, lines[i], output[i])
		}
	}
}

func TestMarkdownLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		prose := regexp.MustCompile("(?s)```.*?```").ReplaceAllString(readText(t, name), "")
		prose = regexp.MustCompile("`[^`]*`").ReplaceAllString(prose, "")
		for _, m := range link.FindAllStringSubmatch(prose, -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "../") || strings.HasPrefix(target, "/") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			if _, err := os.Stat(filepath.Clean(strings.SplitN(target, "#", 2)[0])); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	log := readText(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if m == nil {
		t.Fatal("CHANGELOG.md has no version entry")
	}
	if m[1] != Version {
		t.Errorf("CHANGELOG.md top version is %q, Version is %q", m[1], Version)
	}
	if !strings.Contains(log, "go/v"+Version) {
		t.Errorf("CHANGELOG.md does not name the tag go/v%s", Version)
	}
}

func TestNoReplaceLine(t *testing.T) {
	bad := []string{"replace ricemath.com/gum", "github.com/ricemath/ricemath-gum-rust/go"}
	err := filepath.WalkDir(".", func(path string, d os.DirEntry, err error) error {
		if err != nil || d.IsDir() || path == "docs_test.go" || strings.HasPrefix(path, "testdata") {
			return err
		}
		text := readText(t, path)
		for _, b := range bad {
			if strings.Contains(text, b) {
				t.Errorf("%s names %q", path, b)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

// TestDocsGoExamplesRun runs every go block of README.md that a text block
// follows, and compares what it prints with the text block.
func TestDocsGoExamplesRun(t *testing.T) {
	pairs := regexp.MustCompile("(?s)```go\n(.*?)```\n\n```text\n(.*?)```").FindAllStringSubmatch(readText(t, "README.md"), -1)
	if len(pairs) < 40 {
		t.Fatalf("README.md: want at least 40 example pairs, got %d", len(pairs))
	}
	for i, pair := range pairs {
		code, want := pair[1], pair[2]
		t.Run(fmt.Sprintf("example%d", i), func(t *testing.T) {
			t.Parallel()
			dir, err := os.MkdirTemp("internal", "docrun")
			if err != nil {
				t.Fatal(err)
			}
			defer func() {
				if rmErr := os.RemoveAll(dir); rmErr != nil {
					t.Logf("remove %s: %v", dir, rmErr)
				}
			}()
			err = os.WriteFile(filepath.Join(dir, "main.go"), []byte(code), 0o600)
			if err != nil {
				t.Fatal(err)
			}
			got, err := exec.Command("go", "run", "./"+filepath.ToSlash(dir)).CombinedOutput() // #nosec G204 -- fixed command, temporary directory
			if err != nil {
				t.Fatalf("go run: %v\n%s", err, got)
			}
			if string(got) != want {
				t.Errorf("README.md example %d prints:\n%s\nthe block after it shows:\n%s", i, got, want)
			}
		})
	}
}
