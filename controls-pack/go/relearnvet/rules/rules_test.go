package rules

import (
	"testing"

	"golang.org/x/tools/go/analysis"
	"golang.org/x/tools/go/analysis/analysistest"
)

// Each testdata package holds the mistake with a want comment and the correct forms without one.
func TestAnalyzers(t *testing.T) {
	for dir, as := range map[string][]*analysis.Analyzer{
		"ctx": {CtxBlock}, "detached": {CtxDetached}, "leak": {LeakOnError}, "loop": {LoopErr},
		"nilptr": {TypedNil}, "recovers": {RecoverDrop}, "must": {MustDynamic}, "pool": {PoolEscape},
		"retry": {RetryBody}, "shares": {AppendShared}, "copies": {RangeCopy}, "writer": {WriterUnwrap},
		"literal": {NoLiteral}, "claim": {ClaimedLen}, "answer": {AnswerReturn}, "limits": {HTTPLimits},
		"status": {StatusRead}, "length": {LenOverflow}, "duration": {FloatDuration},
		"states": {EnumZero}, "convert": {EnumConv}, "decode": {EnumDecode}, "tag": {JSONTag},
		"deferred": {DeferArg}, "message": {ErrText}, "logs": {LogAndReturn}, "raw": {RawGo}, "closes": {RawClose},
		"raw/held": {RawGo, RawClose}, "unlock": {UnlockPath}, "relocks": {Relock}, "blocks": {LockedBlock},
		"old": {LoopVersion}, "unit": {TimeUnit}, "started": {StartWait}, "times": {TimeKey}, "trims": {TrimSet},
		"hosts": {HostJoin}, "splits": {SplitEmpty}, "paths": {RemotePath},
	} {
		t.Run(dir, func(t *testing.T) {
			t.Parallel()
			for _, a := range as {
				analysistest.Run(t, analysistest.TestData(), a, dir)
			}
		})
	}
}
