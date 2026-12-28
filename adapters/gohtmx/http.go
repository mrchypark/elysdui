package gohtmx

import (
	"bytes"
	"compress/gzip"
	"context"
	"crypto/sha256"
	"crypto/subtle"
	"errors"
	"fmt"
	"html"
	"html/template"
	"io"
	"mime"
	"mime/multipart"
	"net/http"
	"net/url"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"sync"
	"time"

	"github.com/andybalholm/brotli"
	"github.com/klauspost/compress/zstd"
	ui "github.com/mrchypark/elysdui/ui/gohtmx"
	"github.com/mrchypark/elysdui/internal/httpencoding"
)

// Request contains authenticated host context and parsed input. Files are valid
// only until the action returns; applications must copy uploads they retain.
type Request struct {
	Principal   string
	Values      url.Values
	Files       map[string][]*multipart.FileHeader
	HTTPRequest *http.Request
}
type Loader func(context.Context, Request) (map[string]any, error)
type Result struct {
	Data   map[string]any
	Status int
}
type Action struct {
	Targets   []string
	Authorize func(context.Context, Request) error
	Run       func(context.Context, Request) (Result, error)
}

// Config requires host-owned authentication, authorization, and CSRF issuance.
// The in-memory replay cache is a bounded single-process convenience, not a
// durable business transaction or a replacement for database idempotency.
type Config struct {
	Endpoint     string
	Authenticate func(*http.Request) (string, error)
	Authorize    func(context.Context, string) error
	CSRF         func(*http.Request) (string, error)
	Loaders      map[string]Loader
	Actions      map[string]Action
	MaxBodyBytes int64
	// MaxCompressedBodyBytes bounds encoded input independently of MaxBodyBytes (decoded).
	MaxCompressedBodyBytes int64
	// CompressResponses opts into compression of authenticated HTML, which includes
	// CSRF tokens and may reflect input. Enable ONLY after the host mitigates
	// compression side channels (BREACH); no-store alone is not a mitigation.
	CompressResponses bool
	// ResponseCompression controls codecs/levels/thresholds; CompressResponses must
	// still be true. Nil uses the CPU-oriented dynamic profile.
	ResponseCompression *ui.CompressionOptions
	// RequestCompression controls accepted request codecs and the browser policy.
	// Nil uses progressive native defaults. Disabled rejects compressed requests.
	RequestCompression    *RequestCompressionOptions
	IdempotencyTTL        time.Duration
	MaxIdempotencyEntries int
	MaxReplayBytes        int64
	OnPanic               func(context.Context, any)
	// FragmentOnHXRequest configures ServeHTTP GET requests carrying
	// HX-Request: true (and not HX-Boosted: true) to return only the
	// [data-sdui-screen] fragment instead of a full HTML document.
	FragmentOnHXRequest bool
}

// Fragment holds rendered [data-sdui-screen] markup and its required asset
// bundle so custom layout shells can embed SDUI screens without slicing a full
// HTML document.
type Fragment struct {
	ScreenID string
	Title    string
	Revision string
	Body     template.HTML
	Assets   AssetBundle
}
type replay struct {
	key         string
	fingerprint [32]byte
	done        chan struct{}
	canceled    bool
	body        []byte
	status      int
	expires     time.Time
	reserved    int64
}
type replayCache struct {
	mu          sync.Mutex
	replays     map[string]*replay
	order       []*replay
	orderHead   int
	replayBytes int64
}

type Handler struct {
	plan           *Plan
	config         Config
	revision       string
	allowedActions map[string]map[string]struct{}
	zstdPool       sync.Pool
	*replayCache
}

var requestKey = regexp.MustCompile(`^[A-Za-z0-9_-]{1,128}$`)

func NewHandler(plan *Plan, c Config) (*Handler, error) {
	if plan == nil || plan.core == nil || plan.templates == nil || c.Authenticate == nil || c.Authorize == nil || c.CSRF == nil {
		return nil, fmt.Errorf("plan, authentication, authorization and CSRF callbacks are required")
	}
	if !validEndpoint(c.Endpoint) {
		return nil, fmt.Errorf("endpoint must be a local absolute path")
	}
	if c.MaxBodyBytes == 0 {
		c.MaxBodyBytes = 1 << 20
	}
	if c.MaxBodyBytes < 1 || c.MaxBodyBytes > 64<<20 {
		return nil, fmt.Errorf("MaxBodyBytes must be 1..64 MiB")
	}
	if c.MaxCompressedBodyBytes == 0 {
		c.MaxCompressedBodyBytes = c.MaxBodyBytes
	}
	if c.MaxCompressedBodyBytes < 1 || c.MaxCompressedBodyBytes > 64<<20 {
		return nil, fmt.Errorf("MaxCompressedBodyBytes must be 1..64 MiB")
	}
	responseOptions, err := httpencoding.Normalize(c.ResponseCompression, "dynamic")
	if err != nil {
		return nil, fmt.Errorf("response compression: %w", err)
	}
	responseOptions.Disabled = !c.CompressResponses || (c.ResponseCompression != nil && c.ResponseCompression.Disabled)
	c.ResponseCompression = &responseOptions
	requestOptions := DefaultRequestCompressionOptions()
	if c.RequestCompression != nil {
		requestOptions = *c.RequestCompression
		if requestOptions.Codecs == nil {
			requestOptions.Codecs = DefaultRequestCompressionOptions().Codecs
		}
	}
	if requestOptions.MinBytes < 0 || requestOptions.MinBytes > 64<<20 || requestOptions.MinSavingsBytes < 0 || requestOptions.MinSavingsBytes > 64<<20 || requestOptions.MinSavingsPercent < 0 || requestOptions.MinSavingsPercent > 100 {
		return nil, fmt.Errorf("invalid request compression thresholds")
	}
	seenCodecs := map[string]bool{}
	for _, coding := range requestOptions.Codecs {
		if (coding != "gzip" && coding != "zstd" && coding != "br") || seenCodecs[coding] {
			return nil, fmt.Errorf("invalid or duplicate request compression codec %q", coding)
		}
		seenCodecs[coding] = true
	}
	requestOptions.Codecs = append([]string{}, requestOptions.Codecs...)
	c.RequestCompression = &requestOptions
	if c.IdempotencyTTL == 0 {
		c.IdempotencyTTL = 10 * time.Minute
	}
	if c.IdempotencyTTL < time.Second || c.IdempotencyTTL > 24*time.Hour {
		return nil, fmt.Errorf("IdempotencyTTL must be 1 second..24 hours")
	}
	if c.MaxIdempotencyEntries == 0 {
		c.MaxIdempotencyEntries = 1024
	}
	if c.MaxIdempotencyEntries < 1 || c.MaxIdempotencyEntries > 100000 {
		return nil, fmt.Errorf("MaxIdempotencyEntries must be 1..100000")
	}
	if c.MaxReplayBytes == 0 {
		c.MaxReplayBytes = 64 << 20
	}
	if c.MaxReplayBytes < MaxRenderBytes || c.MaxReplayBytes > 512<<20 {
		return nil, fmt.Errorf("MaxReplayBytes must be 2..512 MiB")
	}
	actions := make(map[string]Action, len(c.Actions))
	allowed := make(map[string][]string, len(c.Actions))
	for name, a := range c.Actions {
		if a.Run == nil || a.Authorize == nil {
			return nil, fmt.Errorf("action %q needs Run and Authorize", name)
		}
		a.Targets = append([]string(nil), a.Targets...)
		actions[name] = a
		allowed[name] = a.Targets
	}
	if err := plan.ValidateActions(allowed); err != nil {
		return nil, err
	}
	c.Actions = actions
	loaders := make(map[string]Loader, len(c.Loaders))
	for n, l := range c.Loaders {
		loaders[n] = l
	}
	c.Loaders = loaders
	if plan.Loader() != "" && c.Loaders[plan.Loader()] == nil {
		return nil, fmt.Errorf("unknown loader %q", plan.Loader())
	}
	allowedActions := make(map[string]map[string]struct{}, len(actions))
	for _, e := range plan.Events() {
		if _, ok := actions[e.Action]; !ok {
			continue
		}
		targets := allowedActions[e.Action]
		if targets == nil {
			targets = map[string]struct{}{}
			allowedActions[e.Action] = targets
		}
		targets[e.Target] = struct{}{}
	}
	return &Handler{plan: plan, config: c, allowedActions: allowedActions, replayCache: &replayCache{replays: make(map[string]*replay)}}, nil
}
func validEndpoint(path string) bool {
	return path != "" && validateEndpoint(path) == nil
}

func isHTMXFragmentRequest(r *http.Request) bool {
	return r != nil &&
		strings.EqualFold(strings.TrimSpace(r.Header.Get("HX-Request")), "true") &&
		!strings.EqualFold(strings.TrimSpace(r.Header.Get("HX-Boosted")), "true")
}

// Assets returns the structured asset bundle required by this handler's plan.
func (h *Handler) Assets() (AssetBundle, error) {
	if h == nil || h.plan == nil {
		return AssetBundle{}, fmt.Errorf("sdui: screen unavailable")
	}
	return h.plan.Assets()
}

// RenderFragment authenticates the request, executes the screen loader, and
// returns the rendered [data-sdui-screen] fragment alongside its AssetBundle and
// HTTP status code (200 on success, or 4xx/5xx on failure).
func (h *Handler) RenderFragment(r *http.Request) (Fragment, int, error) {
	if h == nil || h.plan == nil || h.config.Authenticate == nil || h.config.Authorize == nil || h.config.CSRF == nil {
		return Fragment{}, http.StatusServiceUnavailable, errors.New("screen unavailable")
	}
	if r == nil {
		return Fragment{}, http.StatusBadRequest, errors.New("invalid page request")
	}
	principal, csrf, status, err := h.authenticateRequest(r)
	if err != nil {
		return Fragment{}, status, err
	}
	return h.renderFragment(r, principal, csrf)
}

// ServeFragment serves only the rendered [data-sdui-screen] markup for GET
// requests with the handler's security, revision, and compression policies.
func (h *Handler) ServeFragment(w http.ResponseWriter, r *http.Request) {
	if h == nil || h.plan == nil || h.config.Authenticate == nil || h.config.Authorize == nil || h.config.CSRF == nil {
		http.Error(w, "screen unavailable", http.StatusServiceUnavailable)
		return
	}
	if r == nil {
		http.Error(w, "invalid page request", http.StatusBadRequest)
		return
	}
	if !h.prepareResponse(w, r, false) {
		return
	}
	if r.Method != http.MethodGet {
		w.Header().Set("Allow", http.MethodGet)
		http.Error(w, "method not allowed", http.StatusMethodNotAllowed)
		return
	}
	principal, csrf, status, err := h.authenticateRequest(r)
	if err != nil {
		http.Error(w, err.Error(), status)
		return
	}
	frag, status, err := h.renderFragment(r, principal, csrf)
	if err != nil {
		http.Error(w, err.Error(), status)
		return
	}
	h.writeHTML(w, r, http.StatusOK, []byte(frag.Body))
}

func (h *Handler) prepareResponse(w http.ResponseWriter, r *http.Request, varyHX bool) bool {
	w.Header().Set("Cache-Control", "no-store, no-transform")
	vary := "Cookie, Authorization, Accept-Encoding"
	if varyHX {
		vary = "Cookie, Authorization, Accept-Encoding, HX-Request, HX-Boosted"
	}
	w.Header().Add("Vary", vary)
	available := []string{"identity"}
	if !h.config.ResponseCompression.Disabled {
		available = append(available, h.config.ResponseCompression.Codecs...)
	}
	if _, ok := httpencoding.NegotiateAvailable(strings.Join(r.Header.Values("Accept-Encoding"), ","), available...); !ok {
		http.Error(w, "no acceptable content encoding", http.StatusNotAcceptable)
		return false
	}
	w.Header().Set("X-Content-Type-Options", "nosniff")
	if w.Header().Get("X-Frame-Options") == "" {
		w.Header().Set("X-Frame-Options", "DENY")
	}
	w.Header().Set("Referrer-Policy", "strict-origin-when-cross-origin")
	w.Header().Set("Cross-Origin-Resource-Policy", "same-origin")
	if h.revision != "" {
		w.Header().Set("X-SDUI-Revision", h.revision)
	}
	return true
}

func (h *Handler) authenticateRequest(r *http.Request) (principal, csrf string, status int, err error) {
	principal, err = h.config.Authenticate(r)
	if err != nil || principal == "" {
		return "", "", http.StatusUnauthorized, errors.New("authentication required")
	}
	if err = h.config.Authorize(r.Context(), principal); err != nil {
		return "", "", http.StatusForbidden, errors.New("forbidden")
	}
	csrf, err = h.config.CSRF(r)
	if err != nil || csrf == "" {
		return "", "", http.StatusForbidden, errors.New("CSRF unavailable")
	}
	return principal, csrf, 0, nil
}

func (h *Handler) renderFragment(r *http.Request, principal, csrf string) (Fragment, int, error) {
	data := map[string]any{}
	if load := h.config.Loaders[h.plan.Loader()]; load != nil {
		var err error
		data, err = load(r.Context(), Request{Principal: principal, Values: r.URL.Query(), HTTPRequest: r})
		if err != nil {
			return Fragment{}, http.StatusBadRequest, errors.New("invalid page request")
		}
	}
	assets, err := h.plan.Assets()
	if err != nil {
		return Fragment{}, http.StatusInternalServerError, errors.New("render failed")
	}
	body := getBoundedBuffer()
	defer putBoundedBuffer(body)
	if err := h.plan.Render(body, RenderContext{Data: data, CSRF: csrf, Endpoint: h.config.Endpoint, Revision: h.revision, RequestCompression: h.config.RequestCompression}); err != nil {
		return Fragment{}, http.StatusInternalServerError, errors.New("render failed")
	}
	screenID := h.plan.ScreenID()
	title := screenID
	if title == "" {
		title = "SDUI"
	}
	return Fragment{
		ScreenID: screenID,
		Title:    title,
		Revision: h.revision,
		Body:     template.HTML(body.String()),
		Assets:   assets,
	}, http.StatusOK, nil
}

func (h *Handler) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	if h == nil || h.plan == nil || h.config.Authenticate == nil || h.config.Authorize == nil || h.config.CSRF == nil {
		http.Error(w, "screen unavailable", http.StatusServiceUnavailable)
		return
	}
	if !h.prepareResponse(w, r, h.config.FragmentOnHXRequest) {
		return
	}
	if r.Method != http.MethodGet && r.Method != http.MethodPost {
		w.Header().Set("Allow", "GET, POST")
		http.Error(w, "method not allowed", 405)
		return
	}
	principal, csrf, status, err := h.authenticateRequest(r)
	if err != nil {
		http.Error(w, err.Error(), status)
		return
	}
	if r.Method == http.MethodGet {
		h.page(w, r, principal, csrf)
		return
	}
	if r.URL.Path != h.config.Endpoint {
		http.NotFound(w, r)
		return
	}
	h.action(w, r, principal, csrf)
}
func (h *Handler) page(w http.ResponseWriter, r *http.Request, principal, csrf string) {
	frag, status, err := h.renderFragment(r, principal, csrf)
	if err != nil {
		http.Error(w, err.Error(), status)
		return
	}
	if h.config.FragmentOnHXRequest && isHTMXFragmentRequest(r) {
		h.writeHTML(w, r, http.StatusOK, []byte(frag.Body))
		return
	}
	var b bytes.Buffer
	b.WriteString("<!doctype html><html lang=\"")
	b.WriteString(html.EscapeString(h.plan.Locale()))
	b.WriteString("\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>")
	b.WriteString(html.EscapeString(frag.Title))
	b.WriteString("</title>")
	if err := frag.Assets.Render(&b); err != nil {
		http.Error(w, "render failed", 500)
		return
	}
	b.WriteString("</head><body>")
	b.WriteString(string(frag.Body))
	b.WriteString("</body></html>")
	h.writeHTML(w, r, 200, b.Bytes())
}
func (h *Handler) action(w http.ResponseWriter, r *http.Request, principal, csrf string) {
	body, compressed, status, err := h.readBody(w, r)
	if err != nil {
		http.Error(w, err.Error(), status)
		return
	}
	r.Body = io.NopCloser(bytes.NewReader(body))
	r.ContentLength = int64(len(body))
	r.Header.Set("Content-Length", strconv.Itoa(len(body)))
	r.Header.Del("Content-Encoding") // downstream sees decoded bytes exactly once
	if media, _, mediaErr := mime.ParseMediaType(r.Header.Get("Content-Type")); mediaErr == nil && media == "multipart/form-data" {
		err = r.ParseMultipartForm(h.config.MaxBodyBytes)
	} else {
		err = r.ParseForm()
	}
	if r.MultipartForm != nil {
		defer r.MultipartForm.RemoveAll()
	}
	if err != nil {
		http.Error(w, "invalid form", 400)
		return
	}
	// Reserved fields must be unambiguous, and query strings never supply them.
	one := func(key string) string {
		v := r.PostForm[key]
		if len(v) != 1 {
			return ""
		}
		return v[0]
	}
	token := one("_csrf")
	if compressed {
		tokens := r.Header.Values("X-SDUI-CSRF")
		if len(tokens) != 1 || len(r.PostForm["_csrf"]) != 0 {
			http.Error(w, "invalid CSRF token", 403)
			return
		}
		token = tokens[0]
	}
	if subtle.ConstantTimeCompare([]byte(token), []byte(csrf)) != 1 {
		http.Error(w, "invalid CSRF token", 403)
		return
	}
	if compressed {
		r.PostForm.Set("_csrf", token)
		r.Form.Set("_csrf", token)
	}
	if h.revision != "" && one("_revision") != h.revision {
		w.Header().Set("X-SDUI-Reload", "required")
		w.Header().Set("X-SDUI-Revision", h.revision)
		http.Error(w, "screen revision changed; reload before submitting", http.StatusConflict)
		return
	}
	name, target := one("_action"), one("_target")
	action, ok := h.config.Actions[name]
	if !ok || !h.allowed(name, target) {
		http.Error(w, "unknown action or target", 400)
		return
	}
	req := Request{Principal: principal, Values: r.PostForm, HTTPRequest: r}
	if r.MultipartForm != nil {
		req.Files = r.MultipartForm.File
	}
	if err := action.Authorize(r.Context(), req); err != nil {
		http.Error(w, "forbidden", 403)
		return
	}
	key := r.Header.Get("Idempotency-Key")
	if len(r.Header.Values("Idempotency-Key")) != 1 || !requestKey.MatchString(key) {
		http.Error(w, "valid Idempotency-Key required", 400)
		return
	}
	// Multipart boundaries vary across retries; hash canonical field/file content.
	fingerprint, err := fingerprintForm(r)
	if err != nil {
		http.Error(w, "invalid upload", 400)
		return
	}
	csrfSum := sha256.Sum256([]byte(csrf))
	cacheKey := fmt.Sprintf("%d:%s%d:%s%d:%s%x:%s", len(principal), principal, len(name), name, len(target), target, csrfSum[:8], key)
	h.mu.Lock()
	now := time.Now()
	for h.orderHead < len(h.order) && now.After(h.order[h.orderHead].expires) {
		expired := h.order[h.orderHead]
		h.order[h.orderHead] = nil
		h.orderHead++
		if current := h.replays[expired.key]; current == expired {
			h.replayBytes -= expired.reserved
			delete(h.replays, expired.key)
		}
	}
	if h.orderHead == len(h.order) {
		h.order = h.order[:0]
		h.orderHead = 0
	} else if h.orderHead > 64 && h.orderHead*2 >= len(h.order) {
		n := copy(h.order, h.order[h.orderHead:])
		clear(h.order[n:])
		h.order = h.order[:n]
		h.orderHead = 0
	}
	if existing := h.replays[cacheKey]; existing != nil {
		h.mu.Unlock()
		if existing.fingerprint != fingerprint {
			http.Error(w, "idempotency key reused with different input", 409)
			return
		}
		select {
		case <-existing.done:
			if existing.canceled {
				http.Error(w, "request canceled; retry", http.StatusServiceUnavailable)
				return
			}
			h.writeHTML(w, r, existing.status, existing.body)
		case <-r.Context().Done():
		}
		return
	}
	if len(h.replays) >= h.config.MaxIdempotencyEntries || h.replayBytes+MaxRenderBytes > h.config.MaxReplayBytes {
		// Slow actions can complete out of expiry order, so sweep any remaining expired entries before rejecting.
		kept := h.order[:h.orderHead]
		for i := h.orderHead; i < len(h.order); i++ {
			item := h.order[i]
			if now.After(item.expires) {
				if current := h.replays[item.key]; current == item {
					h.replayBytes -= item.reserved
					delete(h.replays, item.key)
				}
			} else {
				kept = append(kept, item)
			}
		}
		clear(h.order[len(kept):])
		h.order = kept
	}
	if len(h.replays) >= h.config.MaxIdempotencyEntries || h.replayBytes+MaxRenderBytes > h.config.MaxReplayBytes {
		h.mu.Unlock()
		http.Error(w, "replay capacity reached; retry later", 503)
		return
	}
	entry := &replay{key: cacheKey, fingerprint: fingerprint, done: make(chan struct{}), expires: now.Add(h.config.IdempotencyTTL), reserved: MaxRenderBytes}
	h.replays[cacheKey] = entry
	h.replayBytes += entry.reserved
	h.mu.Unlock()
	// Finalize every outcome, including a host panic, so duplicate requests cannot
	// wait forever. Panics become generic failures without exposing host internals.
	status = 500
	response := []byte("action failed\n")
	var actionErr error
	var panicking bool
	var panicVal any
	defer func() {
		if panicking && h.config.OnPanic != nil {
			h.config.OnPanic(req.HTTPRequest.Context(), panicVal)
		}
	}()
	defer func() {
		if r := recover(); r != nil {
			panicking = true
			panicVal = r
		}
		h.mu.Lock()
		if errors.Is(actionErr, context.Canceled) {
			// Do not cache client-canceled action errors so retries can proceed.
			entry.canceled = true
			h.replayBytes -= entry.reserved
			entry.reserved = 0
			entry.status = status
			entry.body = append([]byte(nil), response...)
			delete(h.replays, cacheKey)
		} else {
			h.replayBytes += int64(len(response)) - entry.reserved
			entry.reserved = int64(len(response))
			entry.status = status
			entry.body = append([]byte(nil), response...)
			entry.expires = time.Now().Add(h.config.IdempotencyTTL)
			h.order = append(h.order, entry)
		}
		close(entry.done)
		h.mu.Unlock()
		h.writeHTML(w, r, status, response)
	}()
	result, err := action.Run(r.Context(), req)
	if err != nil {
		actionErr = err
		return
	}
	if result.Status == 0 {
		result.Status = 200
	}
	if result.Status != 200 && result.Status != 422 {
		return
	}
	b := getBoundedBuffer()
	defer putBoundedBuffer(b)
	if err = h.plan.RenderRegion(b, target, RenderContext{Data: result.Data, CSRF: csrf, Endpoint: h.config.Endpoint, Revision: h.revision, RequestCompression: h.config.RequestCompression}); err != nil {
		return
	}
	status, response = result.Status, append([]byte(nil), b.Bytes()...)
}
func (h *Handler) allowed(action, target string) bool {
	targets := h.allowedActions[action]
	if targets == nil {
		return false
	}
	_, ok := targets[target]
	return ok
}
func (h *Handler) writeHTML(w http.ResponseWriter, r *http.Request, status int, b []byte) {
	if !h.config.ResponseCompression.Disabled && w.Header().Get("Content-Encoding") == "" {
		body, coding, ok, err := httpencoding.SelectEncoded(b, strings.Join(r.Header.Values("Accept-Encoding"), ","), *h.config.ResponseCompression)
		if err != nil {
			http.Error(w, "compression failed", 500)
			return
		}
		if !ok {
			http.Error(w, "no acceptable content encoding", 406)
			return
		}
		b = body
		if coding != "identity" {
			w.Header().Set("Content-Encoding", coding)
		}
	}
	w.Header().Set("Content-Length", strconv.Itoa(len(b)))
	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	w.WriteHeader(status)
	_, _ = w.Write(b)
}
func fingerprintForm(r *http.Request) ([32]byte, error) {
	h := sha256.New()
	fmt.Fprintf(h, "%d:%s", len(r.URL.RawQuery), r.URL.RawQuery)
	if len(r.PostForm) > 0 {
		keys := make([]string, 0, len(r.PostForm))
		for k := range r.PostForm {
			keys = append(keys, k)
		}
		sort.Strings(keys)
		for _, k := range keys {
			vals := r.PostForm[k]
			fmt.Fprintf(h, "%d:%s%d:", len(k), k, len(vals))
			for _, v := range vals {
				fmt.Fprintf(h, "%d:%s", len(v), v)
			}
		}
	}
	if r.MultipartForm != nil {
		fileKeys := make([]string, 0, len(r.MultipartForm.File))
		for name := range r.MultipartForm.File {
			fileKeys = append(fileKeys, name)
		}
		sort.Strings(fileKeys)
		for _, name := range fileKeys {
			for _, f := range r.MultipartForm.File[name] {
				fmt.Fprintf(h, "\x00%d:%s%d:%s%d:", len(name), name, len(f.Filename), f.Filename, f.Size)
				metadata := url.Values(f.Header).Encode()
				fmt.Fprintf(h, "%d:%s", len(metadata), metadata)
				file, err := f.Open()
				if err != nil {
					return [32]byte{}, err
				}
				_, err = io.Copy(h, file)
				file.Close()
				if err != nil {
					return [32]byte{}, err
				}
			}
		}
	}
	var sum [32]byte
	copy(sum[:], h.Sum(nil))
	return sum, nil
}

// readBody authenticates before decoding and bounds both representations. Only
// URL-encoded forms use compressed requests; multipart uploads keep their native
// streaming/form semantics. No stacked encodings or transparent fallback.
func (h *Handler) readBody(w http.ResponseWriter, r *http.Request) ([]byte, bool, int, error) {
	encodings := r.Header.Values("Content-Encoding")
	coding := strings.ToLower(strings.TrimSpace(r.Header.Get("Content-Encoding")))
	compressed := coding != "" && coding != "identity"
	allowed := !compressed
	if compressed && !h.config.RequestCompression.Disabled {
		for _, supported := range h.config.RequestCompression.Codecs {
			if coding == supported {
				allowed = true
			}
		}
	}
	if len(encodings) > 1 || !allowed {
		accepted := "identity"
		if !h.config.RequestCompression.Disabled && len(h.config.RequestCompression.Codecs) > 0 {
			accepted = strings.Join(h.config.RequestCompression.Codecs, ", ")
		}
		w.Header().Set("Accept-Encoding", accepted)
		return nil, false, 415, errors.New("unsupported content encoding")
	}
	limit := h.config.MaxBodyBytes
	if compressed {
		media, _, err := mime.ParseMediaType(r.Header.Get("Content-Type"))
		if err != nil || media != "application/x-www-form-urlencoded" {
			return nil, true, 415, errors.New("compressed requests require URL-encoded forms")
		}
		limit = h.config.MaxCompressedBodyBytes
	}
	limitedBody := http.MaxBytesReader(w, r.Body, limit)
	if !compressed {
		raw, err := io.ReadAll(limitedBody)
		if err != nil {
			var maxErr *http.MaxBytesError
			if errors.As(err, &maxErr) {
				return nil, false, 413, errors.New("request too large")
			}
			return nil, false, 400, errors.New("invalid request body")
		}
		return raw, false, 0, nil
	}
	var reader io.Reader
	switch coding {
	case "br":
		reader = brotli.NewReader(limitedBody)
	case "gzip":
		decoder, err := gzip.NewReader(limitedBody)
		if err != nil {
			var maxErr *http.MaxBytesError
			if errors.As(err, &maxErr) {
				return nil, true, 413, errors.New("request too large")
			}
			return nil, true, 400, errors.New("invalid compressed request")
		}
		defer decoder.Close()
		reader = decoder
	case "zstd":
		var decoder *zstd.Decoder
		if pooled := h.zstdPool.Get(); pooled != nil {
			decoder = pooled.(*zstd.Decoder)
			if err := decoder.Reset(limitedBody); err != nil {
				_ = decoder.Reset(nil)
				h.zstdPool.Put(decoder)
				var maxErr *http.MaxBytesError
				if errors.As(err, &maxErr) {
					return nil, true, 413, errors.New("request too large")
				}
				return nil, true, 400, errors.New("invalid compressed request")
			}
		} else {
			var err error
			decoder, err = zstd.NewReader(limitedBody, zstd.WithDecoderConcurrency(1), zstd.WithDecoderLowmem(true), zstd.WithDecoderMaxMemory(uint64(h.config.MaxBodyBytes)+(8<<20)), zstd.WithDecoderMaxWindow(8<<20))
			if err != nil {
				var maxErr *http.MaxBytesError
				if errors.As(err, &maxErr) {
					return nil, true, 413, errors.New("request too large")
				}
				return nil, true, 400, errors.New("invalid compressed request")
			}
		}
		defer func() {
			_ = decoder.Reset(nil)
			h.zstdPool.Put(decoder)
		}()
		reader = decoder
	}
	decoded, err := io.ReadAll(io.LimitReader(reader, h.config.MaxBodyBytes+1))
	if int64(len(decoded)) > h.config.MaxBodyBytes {
		return nil, true, 413, errors.New("decoded request too large")
	}
	if err != nil {
		var maxErr *http.MaxBytesError
		if errors.As(err, &maxErr) {
			return nil, true, 413, errors.New("request too large")
		}
		return nil, true, 400, errors.New("invalid compressed request")
	}
	return decoded, true, 0, nil
}
