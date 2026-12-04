// Package httpencoding implements HTTP content coding for explicitly public data.
// It is not response middleware: callers must not compress secrets by default.
package httpencoding

import (
	"bytes"
	"compress/gzip"
	"fmt"
	"io"
	"net/http"
	"strconv"
	"strings"
	"sync"

	"github.com/andybalholm/brotli"
	"github.com/klauspost/compress/zstd"
)

var (
	gzipPools   sync.Map // int -> *sync.Pool
	brotliPools sync.Map // int -> *sync.Pool
	zstdCache   sync.Map // int -> *zstd.Encoder
)

func gzipPoolFor(level int) *sync.Pool {
	if p, ok := gzipPools.Load(level); ok {
		return p.(*sync.Pool)
	}
	p := &sync.Pool{}
	actual, _ := gzipPools.LoadOrStore(level, p)
	return actual.(*sync.Pool)
}

func brotliPoolFor(level int) *sync.Pool {
	if p, ok := brotliPools.Load(level); ok {
		return p.(*sync.Pool)
	}
	p := &sync.Pool{
		New: func() any { return brotli.NewWriterLevel(io.Discard, level) },
	}
	actual, _ := brotliPools.LoadOrStore(level, p)
	return actual.(*sync.Pool)
}

func zstdEncoderFor(level int) (*zstd.Encoder, error) {
	if enc, ok := zstdCache.Load(level); ok {
		return enc.(*zstd.Encoder), nil
	}
	enc, err := zstd.NewWriter(nil, zstd.WithEncoderLevel(zstd.EncoderLevelFromZstd(level)))
	if err != nil {
		return nil, err
	}
	actual, loaded := zstdCache.LoadOrStore(level, enc)
	if loaded {
		_ = enc.Close()
		return actual.(*zstd.Encoder), nil
	}
	return enc, nil
}

// Encode encodes one complete representation. identity returns data unchanged.
func Encode(data []byte, coding string) ([]byte, error) {
	o, _ := Normalize(nil, "static")
	return EncodeWithOptions(data, coding, o)
}

// EncodeWithOptions encodes using validated, normalized options.
func EncodeWithOptions(data []byte, coding string, options Options) ([]byte, error) {
	switch coding {
	case "identity":
		return data, nil
	case "gzip":
		if options.GzipLevel < gzip.HuffmanOnly || options.GzipLevel > gzip.BestCompression {
			return nil, fmt.Errorf("gzip: invalid compression level: %d", options.GzipLevel)
		}
		var b bytes.Buffer
		if n := len(data) / 2; n > 0 {
			b.Grow(n)
		}
		pool := gzipPoolFor(options.GzipLevel)
		var w *gzip.Writer
		if pooled := pool.Get(); pooled != nil {
			w = pooled.(*gzip.Writer)
			w.Reset(&b)
		} else {
			var err error
			w, err = gzip.NewWriterLevel(&b, options.GzipLevel)
			if err != nil {
				return nil, err
			}
		}
		defer func() {
			w.Reset(io.Discard)
			pool.Put(w)
		}()
		if _, err := w.Write(data); err != nil {
			return nil, err
		}
		if err := w.Close(); err != nil {
			return nil, err
		}
		return b.Bytes(), nil
	case "br":
		if options.BrotliLevel < brotli.BestSpeed-1 || options.BrotliLevel > brotli.BestCompression {
			return nil, fmt.Errorf("brotli: invalid compression level: %d", options.BrotliLevel)
		}
		var b bytes.Buffer
		if n := len(data) / 2; n > 0 {
			b.Grow(n)
		}
		pool := brotliPoolFor(options.BrotliLevel)
		w := pool.Get().(*brotli.Writer)
		w.Reset(&b)
		defer func() {
			w.Reset(io.Discard)
			pool.Put(w)
		}()
		if _, err := w.Write(data); err != nil {
			return nil, err
		}
		if err := w.Close(); err != nil {
			return nil, err
		}
		return b.Bytes(), nil
	case "zstd":
		w, err := zstdEncoderFor(options.ZstdLevel)
		if err != nil {
			return nil, err
		}
		return w.EncodeAll(data, nil), nil
	default:
		return nil, fmt.Errorf("unsupported content coding %q", coding)
	}
}

// Negotiate chooses zstd, br, gzip or identity, in server preference order when
// client qualities tie. An absent/empty header conservatively chooses identity.
func Negotiate(header string) (string, bool) {
	return NegotiateAvailable(header, "zstd", "br", "gzip", "identity")
}

// NegotiateAvailable follows RFC 9110 section 12.5.3. available is ordered by
// server preference. Identity is an implicit fallback unless explicitly ranked
// or excluded; *;q=0 also excludes implicit identity. Malformed qualities are
// treated as zero and conflicting duplicates use the least permissive quality.
func NegotiateAvailable(header string, available ...string) (string, bool) {
	return negotiateParsed(parseAcceptEncoding(header), available...)
}

func parseAcceptEncoding(header string) map[string]int {
	qualities := make(map[string]int)
	count := 0
	for rest := header; rest != "" && count < 64; {
		var item string
		var hasMore bool
		item, rest, hasMore = strings.Cut(rest, ",")
		count++
		rawCoding, rawParams, hasParams := strings.Cut(item, ";")
		coding := strings.ToLower(strings.TrimSpace(rawCoding))
		if coding != "" {
			q := 1000
			if hasParams {
				param, extra, hasExtra := strings.Cut(rawParams, ";")
				_ = extra
				key, value, found := strings.Cut(strings.TrimSpace(param), "=")
				if hasExtra || !found || !strings.EqualFold(strings.TrimSpace(key), "q") {
					q = 0
				} else {
					q = quality(strings.TrimSpace(value))
				}
			}
			if previous, ok := qualities[coding]; !ok || q < previous {
				qualities[coding] = q
			}
		}
		if !hasMore {
			break
		}
	}
	return qualities
}

func codingQuality(qualities map[string]int, coding string) int {
	lower := strings.ToLower(coding)
	if q, explicit := qualities[lower]; explicit {
		return q
	}
	if lower == "identity" {
		wildcard, wildcardSet := qualities["*"]
		if !wildcardSet || wildcard > 0 {
			if wildcardSet {
				return wildcard
			}
			return 1000
		}
		return 0
	}
	return qualities["*"]
}

func negotiateParsed(qualities map[string]int, available ...string) (string, bool) {
	best, bestQ := "", 0
	identity := false
	for _, coding := range available {
		lower := strings.ToLower(coding)
		if lower == "identity" {
			identity = true
		}
		q, explicit := qualities[lower]
		if !explicit {
			if lower == "identity" {
				continue
			}
			q = qualities["*"]
		}
		if q > bestQ {
			best, bestQ = coding, q
		}
	}
	if bestQ > 0 {
		return best, true
	}
	if identity {
		q, explicit := qualities["identity"]
		wildcard, wildcardSet := qualities["*"]
		if (explicit && q > 0) || (!explicit && (!wildcardSet || wildcard > 0)) {
			return "identity", true
		}
	}
	return "", false
}

func quality(s string) int {
	if s == "0" {
		return 0
	}
	if s == "1" {
		return 1000
	}
	if len(s) < 2 || len(s) > 5 || (s[0] != '0' && s[0] != '1') || s[1] != '.' {
		return 0
	}
	digits := s[2:]
	for _, c := range digits {
		if c < '0' || c > '9' || (s[0] == '1' && c != '0') {
			return 0
		}
	}
	if s[0] == '1' {
		return 1000
	}
	n, _ := strconv.Atoi(digits + strings.Repeat("0", 3-len(digits)))
	return n
}

// AddVary preserves existing Vary values, including Vary: *.
func AddVary(h http.Header, name string) {
	for _, line := range h.Values("Vary") {
		for _, token := range strings.Split(line, ",") {
			if strings.EqualFold(strings.TrimSpace(token), name) || strings.TrimSpace(token) == "*" {
				return
			}
		}
	}
	h.Add("Vary", name)
}
