//go:build cgo

package gumcgo

/*
#include "ricemath_gum.h"
*/
import "C"

import (
	"math"
	"runtime/cgo"
	"unsafe"

	gum "github.com/ricemath/ricemath-gum-rust/go"
)

type callbackState struct {
	rng            gum.RandomSource
	model, failure any
}

func (s *callbackState) repanic() {
	if s.failure != nil {
		panic(s.failure)
	}
}

func state(ctx unsafe.Pointer) *callbackState {
	s, ok := (*cgo.Handle)(ctx).Value().(*callbackState)
	if !ok {
		panic("gumcgo: callback context holds no callback state")
	}
	return s
}

func guarded[T any](s *callbackState, f func() T) (out T) {
	if s.failure != nil {
		return out
	}
	defer func() {
		if v := recover(); v != nil {
			s.failure = v
		}
	}()
	return f()
}

//export goGumRandom
func goGumRandom(ctx unsafe.Pointer) C.uint64_t {
	s := state(ctx)
	return guarded(s, func() C.uint64_t { return C.uint64_t(s.rng.NextU64()) })
}

func eval[T gum.Float](s *callbackState, x []T) T {
	y := guarded(s, func() T {
		plain := make([]gum.Plain[T], len(x))
		for i, v := range x {
			plain[i].V = v
		}
		m, ok := s.model.(gum.Model[gum.Plain[T]])
		if !ok {
			panic("gumcgo: callback model has the wrong type")
		}
		return m.Eval(plain).V
	})
	if s.failure != nil {
		return T(math.NaN())
	}
	return y
}

//export goGumModel
func goGumModel(x *C.double, n C.size_t, ctx unsafe.Pointer) C.double {
	values := unsafe.Slice((*float64)(unsafe.Pointer(x)), int(n))
	return C.double(eval(state(ctx), values))
}

//export goGumModelF32
func goGumModelF32(x *C.float, n C.size_t, ctx unsafe.Pointer) C.float {
	values := unsafe.Slice((*float32)(unsafe.Pointer(x)), int(n))
	return C.float(eval(state(ctx), values))
}

func callback(rng gum.RandomSource, model any) (ctx unsafe.Pointer, release func()) {
	s := &callbackState{rng: rng, model: model}
	h := cgo.NewHandle(s)
	return unsafe.Pointer(&h), func() { defer h.Delete(); s.repanic() }
}
