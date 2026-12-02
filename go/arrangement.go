package hthx

// Rating holds Q = effectiveness*Cmin*(THotIn-TColdIn) and outlet temperatures.
// With capacity rates in W/K and temperatures in K or Celsius, Duty is in W.
// It is a value container; construction performs no checks and returns no errors.
type Rating[T Float] struct {
	// Duty is the heat transferred from the hot stream per unit time.
	Duty T
	// THotOut = THotIn - Duty/CHot, in the input temperature unit.
	THotOut T
	// TColdOut = TColdIn + Duty/CCold, in the input temperature unit.
	TColdOut T
}

// ArrangementKind identifies the dimensionless flow geometry, with no calculation
// or errors. For mixed crossflow, Cmax and Cmin identify capacity rates.
type ArrangementKind uint8

const (
	// ArrangementCounterflow identifies streams flowing in opposite directions.
	ArrangementCounterflow ArrangementKind = iota
	// ArrangementParallelFlow identifies streams flowing in the same direction.
	ArrangementParallelFlow
	// ArrangementShellTube identifies equal shells in counterflow series.
	ArrangementShellTube
	// ArrangementCrossflowUnmixed identifies two unmixed crossflow streams.
	ArrangementCrossflowUnmixed
	// ArrangementCrossflowCmaxMixed identifies the larger capacity stream as mixed.
	ArrangementCrossflowCmaxMixed
	// ArrangementCrossflowCminMixed identifies the smaller capacity stream as mixed.
	ArrangementCrossflowCminMixed
	// ArrangementCrossflowBothMixed identifies two mixed crossflow streams.
	ArrangementCrossflowBothMixed
)

// Arrangement describes a two-stream exchanger; it has no units or formula.
// Like the Rust enum, construction does not validate or return errors.
type Arrangement struct {
	// Kind selects the flow geometry.
	Kind ArrangementKind
	// ShellPasses is the dimensionless shell count for ArrangementShellTube only.
	// Computations require at least one shell, each with an even tube-pass count.
	ShellPasses uint32
}

// Counterflow constructs opposite-direction flow, with no calculation or errors.
func Counterflow() Arrangement { return Arrangement{Kind: ArrangementCounterflow} }

// ParallelFlow constructs same-direction flow, with no calculation or errors.
func ParallelFlow() Arrangement { return Arrangement{Kind: ArrangementParallelFlow} }

// ShellTube constructs shellPasses equal shells in counterflow series.
// The count is dimensionless. Like the Rust enum, this stores zero without an
// error; calculations validate shell_passes before using it.
func ShellTube(shellPasses uint32) Arrangement {
	return Arrangement{Kind: ArrangementShellTube, ShellPasses: shellPasses}
}

// CrossflowUnmixed constructs two unmixed streams, with no calculation or errors.
func CrossflowUnmixed() Arrangement { return Arrangement{Kind: ArrangementCrossflowUnmixed} }

// CrossflowCmaxMixed constructs crossflow with Cmax mixed, with no calculation or errors.
func CrossflowCmaxMixed() Arrangement { return Arrangement{Kind: ArrangementCrossflowCmaxMixed} }

// CrossflowCminMixed constructs crossflow with Cmin mixed, with no calculation or errors.
func CrossflowCminMixed() Arrangement { return Arrangement{Kind: ArrangementCrossflowCminMixed} }

// CrossflowBothMixed constructs two mixed streams, with no calculation or errors.
func CrossflowBothMixed() Arrangement { return Arrangement{Kind: ArrangementCrossflowBothMixed} }
