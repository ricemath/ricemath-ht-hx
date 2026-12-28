Imports System
Imports RiceMath.HtHx

Module Example
    Sub Main()
        Dim plain As Double = Hthx.CounterflowEffectiveness(2.0, 0.5)
        Console.WriteLine(plain.ToString("R", Globalization.CultureInfo.InvariantCulture))
        Dim rating As Rating = Hthx.Rate(Arrangement.Counterflow, 1UI, 400.0, 300.0, 10.0, 20.0, 15.0)
        Console.WriteLine("Duty: " & rating.Duty.ToString("F3", Globalization.CultureInfo.InvariantCulture))
        Dim result As UncertainResult = Hthx.CounterflowEffectiveness(New Measured(2.0, 0.01), Measured.Exact(0.5))
        Console.WriteLine(result)
        Try
            Hthx.CounterflowEffectiveness(-1.0, 1.0)
        Catch ex As HtHxException
            Console.WriteLine(ex.Kind.ToString() & " " & ex.Field & " " & ex.InputPosition.ToString(Globalization.CultureInfo.InvariantCulture))
        End Try
    End Sub
End Module
