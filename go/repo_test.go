package gum

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot is the parent folder of go/. Tests of package gum run in go/.
func repoRoot() string {
	wd, err := os.Getwd()
	if err != nil {
		return ".."
	}
	for d := wd; ; d = filepath.Dir(d) {
		if _, e := os.Stat(filepath.Join(d, "go.mod")); e == nil {
			return filepath.Dir(d)
		}
		if filepath.Dir(d) == d {
			return filepath.Dir(wd)
		}
	}
}

func repoMissing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: not found in the repository", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads a file by its path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(repoRoot(), filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel)
	}
	return data
}

func TestRepoDirHelper(t *testing.T) {
	src := repoDir(t, "src")
	if _, err := fs.Stat(src, "budget.rs"); err != nil {
		t.Fatalf("src/budget.rs: %v", err)
	}
}

// repoDir opens a folder by its path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	p := filepath.Join(repoRoot(), filepath.FromSlash(rel))
	if st, err := os.Stat(p); err != nil || !st.IsDir() {
		repoMissing(t, rel)
	}
	return os.DirFS(p)
}
